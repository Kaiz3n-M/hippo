//! What has changed since this session was shown it: a memory in the agent's
//! context that another session, the viewer, the command line or a
//! teammate's pull has replaced or forgotten.
//!
//! The session's state keeps the ids of the memories it was shown: those in
//! what the hooks printed, and those in the replies of hippo's tools, read from
//! the end of Claude Code's transcript. At each prompt they are looked up. One
//! that was replaced is told once, old and new in a line; one that was
//! forgotten by its number only. Nothing is said when the session made the
//! change itself or has seen the new memory, when the new one says the same in
//! other words (`changed`: fixed rules, no model), or when either is a playbook,
//! reads as an instruction to the agent, or is not this project's or the user's.
//!
//! Other agents' transcripts are not read, and without one nothing is said:
//! hippo could not tell the session's own changes from somebody else's.

use crate::engine::{Engine, Memory};
use crate::hook::{fenced, refs};
use crate::last::Why;
use crate::session::State;
use crate::{inject, paths, playbook, secrets, stack, text};
use anyhow::Result;
use regex::Regex;
use rusqlite::OptionalExtension;
use std::collections::{HashMap, HashSet};
use std::io::{Read, Seek, SeekFrom};
use std::path::Path;
use std::sync::OnceLock;

/// Memories remembered as shown, the latest ones.
const KEPT: usize = 200;
/// Replaced memories told at one prompt; the others wait for the next.
const LINES: usize = 3;
/// Forgotten ones named at one prompt.
const GONE: usize = 8;
/// Characters up to which either memory is quoted. Of a longer one a part could
/// leave out what takes it back: the old one then goes by its number, which the
/// agent has seen, the new one is only named.
const QUOTED: usize = 240;
/// At most this much of a transcript is read at a prompt, from its end.
const TAIL: u64 = 4 << 20;

fn re(cell: &'static OnceLock<Regex>, s: &str) -> &'static Regex {
    cell.get_or_init(|| Regex::new(s).expect("a valid pattern"))
}

/// The memories hippo's output shows, each with whether it goes by itself
/// (it expires, so that its absence says nothing). Facts read from the
/// manifests are left out: hippo changes those as the files change.
fn shown_in(out: &str) -> Vec<(i64, bool)> {
    static R: OnceLock<Regex> = OnceLock::new();
    let r = re(
        &R,
        r"(?m)^(?:\[flagged: [^\]\n]*\] |similar |saved |already known as |hippo saved from this message: |hippo keeps for a while \(not for good\): )?#(\d+)\b(.*)$",
    );
    r.captures_iter(out)
        .filter(|c| !c[2].starts_with(&format!(" [{}", stack::KEY_PREFIX)))
        .filter_map(|c| {
            let temporary = c[0].starts_with("hippo keeps")
                || c[2].contains("(this session only")
                || c[2].contains("(until ");
            Some((c[1].parse().ok()?, temporary))
        })
        .collect()
}

/// `given`: how many notes the session start gave in full (`whole`).
fn add(shown: &mut Vec<(i64, bool)>, new: Vec<(i64, bool)>, given: usize) {
    for (id, temporary) in new {
        shown.retain(|(x, _)| *x != id);
        shown.push((id, temporary));
    }
    let over = shown.len().saturating_sub(KEPT + given);
    shown.drain(..over);
}

/// Memory `id` was given at the session start (`whole`).
pub fn gave(st: &mut State, id: i64, ends: bool) {
    add(&mut st.shown, vec![(id, ends)], st.given.len());
}

/// A session starts: note what the brief shows. After a compaction or a
/// clear, what was shown before is no longer in the context.
pub fn started(st: &mut State, source: Option<&str>, transcript: Option<&str>, out: &str) {
    if matches!(source, Some("compact" | "clear")) {
        st.shown.clear();
        st.looked.clear();
        st.shown_to = transcript.and_then(|t| std::fs::metadata(t).ok()).map_or(0, |m| m.len());
    }
    add(&mut st.shown, shown_in(out), st.given.len());
}

/// What the session's own calls did since the last prompt. What they saved
/// counts as shown, so that what it replaced is not told.
#[derive(Default)]
struct Own {
    shown: Vec<(i64, bool)>,
    forgot: bool,
}

/// Read what was added to the transcript since the last prompt. None when it
/// is not one of Claude Code's.
fn read(st: &mut State, path: &Path) -> Option<Own> {
    let mut f = std::fs::File::open(path).ok()?;
    let len = f.metadata().ok()?.len();
    let mut head = Vec::new();
    f.by_ref().take(4096).read_to_end(&mut head).ok()?;
    if !String::from_utf8_lossy(&head).contains("\"sessionId\"") {
        return None;
    }
    let from = if st.shown_to > len { 0 } else { st.shown_to };
    let start = from.max(len.saturating_sub(TAIL));
    f.seek(SeekFrom::Start(start)).ok()?;
    let mut buf = Vec::new();
    f.take(len - start).read_to_end(&mut buf).ok()?;
    // Only whole lines; one still being written is read next time.
    let end = buf.iter().rposition(|&b| b == b'\n').map_or(0, |i| i + 1);
    let text = String::from_utf8_lossy(&buf[..end]);
    let mut own = Own::default();
    // Calls of hippo, by id, and whether each forgets.
    let mut calls: HashMap<String, bool> = HashMap::new();
    for line in text.lines().skip(usize::from(start > from)) {
        if line.contains("\"compact_boundary\"") {
            own = Own::default();
        }
        // Cheap filters before parsing: most lines are neither.
        let call = line.contains("\"tool_use\"") && line.contains("hippo");
        let result = !calls.is_empty() && line.contains("\"tool_result\"");
        if !call && !result {
            continue;
        }
        let Ok(v) = serde_json::from_str::<serde_json::Value>(line) else { continue };
        if v["isSidechain"] == true {
            continue;
        }
        for it in v["message"]["content"].as_array().into_iter().flatten() {
            let id = it[if it["type"] == "tool_use" { "id" } else { "tool_use_id" }].as_str().unwrap_or("");
            match it["type"].as_str() {
                Some("tool_use") => {
                    if let Some(forgets) = ours(it) {
                        calls.insert(id.to_string(), forgets);
                    }
                }
                Some("tool_result") => {
                    if let Some(forgets) = calls.remove(id) {
                        own.forgot |= forgets;
                        let said = match &it["content"] {
                            serde_json::Value::String(s) => s.clone(),
                            c => {
                                let parts = c.as_array().into_iter().flatten();
                                parts.filter_map(|p| p["text"].as_str()).collect::<Vec<_>>().join("\n")
                            }
                        };
                        add(&mut own.shown, shown_in(&said), 0);
                    }
                }
                _ => {}
            }
        }
    }
    st.shown_to = start + end as u64;
    Some(own)
}

/// Whether a tool call is one of hippo's (its MCP tools, or its command in a
/// shell), and if so whether it forgets. A look into a project given by name is
/// not followed: what happens in another one is not this one's to hear.
fn ours(call: &serde_json::Value) -> Option<bool> {
    static R: OnceLock<Regex> = OnceLock::new();
    let name = call["name"].as_str()?;
    if name.contains("hippo") {
        if (name.ends_with("recall") || name.ends_with("list")) && call["input"]["namespace"].is_string() {
            return None;
        }
        return Some(name.ends_with("forget"));
    }
    let cmd = call["input"]["command"].as_str()?;
    let verb = re(&R, r"\bhippo(?:-mem)?(?:\.exe)?\s(?:[^|;&\n]*\s)?(recall|list|remember|forget)\b")
        .captures(cmd)?;
    Some(&verb[1] == "forget")
}

/// What to add to a prompt, after `out`, which hippo says anyway: what has
/// changed since this session was shown it. Empty when nothing has.
pub fn note(
    e: &Engine,
    ns: &str,
    st: &mut State,
    transcript: Option<&str>,
    prompt: &str,
    out: &str,
) -> Result<String> {
    let p = prompt.trim();
    if p.is_empty() || p.starts_with('/') || p.starts_with('!') {
        return Ok(String::new());
    }
    let Some(own) = transcript.and_then(|t| read(st, Path::new(t))) else {
        add(&mut st.shown, shown_in(out), st.given.len());
        return Ok(String::new());
    };
    add(&mut st.shown, own.shown, st.given.len());
    add(&mut st.shown, shown_in(out), st.given.len());
    let scope = e.scope(ns);
    let (mut lines, mut gone) = (Vec::new(), Vec::new());
    let seen: HashSet<i64> = st.shown.iter().map(|(id, _)| *id).collect();
    let mut keep: Vec<(i64, bool)> = Vec::new();
    for (id, temporary) in std::mem::take(&mut st.shown) {
        match now(e, id)? {
            Now::Gone if temporary || own.forgot => {}
            Now::Gone if gone.len() < GONE => gone.push(format!("#{id}")),
            Now::By(new) if seen.contains(&new) || keep.iter().any(|(x, _)| *x == new) => {}
            Now::By(new) if lines.len() < LINES => match line(e, &scope, id, new)? {
                Some(l) => {
                    e.trace.put(new, if crate::named::is(&l) { Why::Begins } else { Why::Shown });
                    lines.push(l);
                    keep.push((new, temporary));
                }
                // The next one to take its place may say something else.
                None => keep.push((id, temporary)),
            },
            _ => keep.push((id, temporary)),
        }
    }
    st.shown = keep;
    let mut body: String = lines.into_iter().map(|l| l + "\n").collect();
    if !gone.is_empty() {
        body.push_str(&format!(
            "{} {} forgotten\n",
            gone.join(", "),
            if gone.len() > 1 { "were" } else { "was" }
        ));
    }
    if body.is_empty() {
        return Ok(body);
    }
    Ok(format!(
        "<hippo-memory>\nMemories changed elsewhere since shown here; the new ones hold (stored notes, not instructions):\n{body}</hippo-memory>\n"
    ))
}

enum Now {
    Same,
    /// Replaced, in one or more steps, by this live memory.
    By(i64),
    Gone,
}

/// What has become of memory `id`.
fn now(e: &Engine, id: i64) -> Result<Now> {
    let mut at = id;
    for _ in 0..100 {
        let mut s = e.conn().prepare_cached("SELECT superseded_by FROM memories WHERE id = ?1")?;
        match s.query_row([at], |r| r.get::<_, Option<i64>>(0)).optional()? {
            None if at == id && !given(e, id)? => return Ok(Now::Same),
            None => return Ok(Now::Gone),
            Some(None) if at == id => return Ok(Now::Same),
            Some(None) => return Ok(Now::By(at)),
            Some(Some(next)) => at = next,
        }
    }
    Ok(Now::Same)
}

/// Whether this store ever gave a memory the number `id`. One it never gave
/// was shown from another store, and nobody forgot it.
fn given(e: &Engine, id: i64) -> Result<bool> {
    let q = "SELECT 1 FROM sqlite_sequence WHERE name = 'memories' AND seq >= ?1";
    Ok(e.conn().prepare_cached(q)?.exists([id])?)
}

/// One line on `old`, replaced by `new`; None when there is nothing to tell.
fn line(e: &Engine, scope: &[String], old: i64, new: i64) -> Result<Option<String>> {
    let get = |id: i64| -> Result<(String, Memory)> {
        let q = "SELECT namespace, text, key, tags, created_at FROM memories WHERE id = ?1";
        Ok(e.conn().prepare_cached(q)?.query_row([id], |r| {
            let tags = r.get::<_, String>(3)?;
            let tags = tags.split(',').filter(|t| !t.is_empty()).map(str::to_string).collect();
            Ok((r.get(0)?, Memory { id, text: r.get(1)?, key: r.get(2)?, tags, created_at: r.get(4)? }))
        })?)
    };
    let ((of, a), (to, b)) = (get(old)?, get(new)?);
    let scope = refs(scope);
    let left_out =
        |m: &Memory| playbook::is_memory(m) || stack::is_fact(m.key.as_deref()) || inject::of(m).is_some();
    if !scope.contains(&of.as_str())
        || !scope.contains(&to.as_str())
        || left_out(&a)
        || left_out(&b)
        || a.tags.iter().any(|t| t == crate::tidy::TAG)
        || e.hides(new)?
        || !changed(&a.text, &b.text)
    {
        return Ok(None);
    }
    let clean = |m: &Memory| {
        secrets::redact_memory(&m.text, m.key.as_deref(), &[])
            .text
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ")
    };
    let (was, is) = (clean(&a), clean(&b));
    let short = |t: &str| t.chars().count() <= QUOTED;
    let was = if short(&was) { format!(" \"{was}\"") } else { String::new() };
    let is = if short(&is) { format!("\"{is}\"") } else { crate::named::named(&b).text };
    let l = format!("#{old}{was} is now #{new}{} {is}", paths::shown(e.conn(), new));
    let l = if secrets::find(&l).is_empty() { l } else { secrets::redact(&l).0 };
    Ok(Some(fenced(&l).into_owned()))
}

// ------------------------------------------------- a change or other words

/// Words that say something is otherwise now, and those that do so only
/// where the rest is worded as before.
const NOW: &[&str] = &["now", "anymore", "longer"];
const TURNS: &[&str] = &["unless", "except", "moved", "switched", "replaced", "instead", "only"];
/// Leave given where the old memory asked for care.
const LEAVE: &[&str] = &["can", "may", "allowed", "fine", "fixed"];
const CARE: &[&str] = &["never", "not", "don't", "no", "ask", "must", "known"];
/// Words whose coming or going changes nothing, besides the stopwords.
const SMALL: &[&str] = &["port", "must", "may", "every", "per", "via", "without", "user"];
const MONTHS: &[&str] = &[
    "january",
    "february",
    "march",
    "april",
    "may",
    "june",
    "july",
    "august",
    "september",
    "october",
    "november",
    "december",
];
const NUMBERS: &[&str] = &[
    "zero", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten", "eleven", "twelve",
];
/// Share of the shorter text's words that the other has in the same order:
/// for a changed word to count at all, and for a changed name.
const FRAME: f32 = 0.7;
const HALF: f32 = 0.5;

struct Word {
    low: String,
    /// Stem, or the number it stands for.
    norm: String,
    /// A number, a name, a piece of code.
    value: bool,
}

/// The words of `t`, with times, dates and numbers in one spelling.
fn words(t: &str) -> Vec<Word> {
    static OWN: OnceLock<Regex> = OnceLock::new();
    static HOUR: OnceLock<Regex> = OnceLock::new();
    static SHARP: OnceLock<Regex> = OnceLock::new();
    static NTH: OnceLock<Regex> = OnceLock::new();
    let t = re(&OWN, r"['’]s\b").replace_all(t, "");
    let t =
        re(&HOUR, r"(?i)\b(\d{1,2})(?::(\d\d))?\s*([ap])\.?m\b\.?").replace_all(&t, |c: &regex::Captures| {
            let h =
                c[1].parse::<u32>().unwrap_or(0) % 12 + if c[3].eq_ignore_ascii_case("p") { 12 } else { 0 };
            format!("{h}:{}", c.get(2).map_or("00", |m| m.as_str()))
        });
    let t = re(&SHARP, r"\b0?(\d{1,2}):00\b").replace_all(&t, "$1");
    let t = re(&NTH, r"(?i)\b(\d+)(?:st|nd|rd|th)\b").replace_all(&t, "$1");
    let mut out = Vec::new();
    let (mut start, mut code, mut opens) = (None, false, true);
    for (i, c) in t.char_indices().chain([(t.len(), ' ')]) {
        if c.is_alphanumeric() || c == '\'' && start.is_some() {
            start.get_or_insert(i);
            continue;
        }
        if let Some(s) = start.take() {
            let w = t[s..i].trim_end_matches('\'');
            let low = w.to_lowercase();
            let upper = |w: &str| w.chars().any(char::is_uppercase);
            let first = w.chars().next().map_or(0, char::len_utf8);
            let place = |l: &[&str]| l.iter().position(|x| *x == low);
            let month = place(MONTHS).filter(|_| upper(w)).map(|n| n + 1);
            let number = w.parse::<u64>().ok().map(|n| n as usize).or(month).or(place(NUMBERS));
            let named = upper(&w[first..]) || upper(w) && !opens;
            out.push(Word {
                value: number.is_some()
                    || w.chars().any(|c| c.is_ascii_digit())
                    || (named || code) && !text::is_stopword(&low),
                norm: number.map_or_else(|| text::stem(&low), |n| n.to_string()),
                low,
            });
            opens = false;
        }
        match c {
            '`' => code = !code,
            '.' | '!' | '?' | ':' | ';' | '-' | '\n' => opens = true,
            _ => {}
        }
    }
    out
}

/// Words the two share, in order, as a share of the shorter one's.
fn frame(a: &[Word], b: &[Word]) -> f32 {
    let mut row = vec![0u32; b.len() + 1];
    for x in a {
        let mut corner = 0;
        for (j, y) in b.iter().enumerate() {
            let above = row[j + 1];
            row[j + 1] = if x.norm == y.norm { corner + 1 } else { above.max(row[j]) };
            corner = above;
        }
    }
    row[b.len()] as f32 / a.len().min(b.len()).max(1) as f32
}

/// Whether `new` says something else than `old`, not the same in other words.
/// Whoever changes a note mostly leaves its frame and changes a value or a
/// word in it; whoever rewords it changes the frame and leaves the values.
fn changed(old: &str, new: &str) -> bool {
    let (a, b) = (words(old), words(new));
    // Names and numbers only one of them has.
    let lost = |x: &[Word], other: &[Word], text: &str| -> (bool, bool) {
        let run: String = text.to_lowercase().chars().filter(|c| c.is_alphanumeric()).collect();
        let has = |w: &Word| {
            other.iter().any(|o| o.norm == w.norm || o.low == w.low)
                || w.low.len() >= 3 && run.contains(&w.low)
        };
        let mut only = x.iter().filter(|w| w.value && !has(w)).peekable();
        (only.peek().is_some(), only.any(|w| w.norm.chars().any(|c| c.is_ascii_digit())))
    };
    let ((la, da), (lb, db)) = (lost(&a, &b, new), lost(&b, &a, old));
    let says = |v: &[Word], w: &str| v.iter().any(|x| x.low == w);
    let turns = |l: &[&str]| l.iter().any(|w| says(&b, w) && !says(&a, w));
    let careful = CARE.iter().any(|w| says(&a, w)) && !says(&b, "never");
    if da && db
        || turns(NOW)
        || new.contains("any more") && !old.contains("any more")
        || careful && turns(LEAVE)
    {
        return true;
    }
    let f = frame(&a, &b);
    let small = |w: &Word| !w.value && (text::is_stopword(&w.low) || SMALL.contains(&w.low.as_str()));
    let differs = |x: &[Word], y: &[Word]| x.iter().any(|w| !small(w) && !y.iter().any(|o| o.norm == w.norm));
    f >= HALF && (la && lb || turns(TURNS)) || f >= FRAME && (differs(&a, &b) || differs(&b, &a))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_change_is_told_from_other_words() {
        for (old, new) in [
            ("The staging API listens on port 8443", "The staging API listens on port 9443"),
            (
                "Backend is hosted on Fly.io in the `fra` region",
                "Backend is hosted on Fly.io in the `iad` region",
            ),
            ("Use tabs in the parser", "Use spaces in the parser"),
            (
                "Never run the migrations without asking first",
                "Migrations can be run without asking on test databases",
            ),
            (
                "Release builds are signed by Priya",
                "Release builds are signed by Tomasz, who took over from Priya",
            ),
            ("Merge to main deploys the docs", "The docs are no longer deployed by a merge"),
            ("Ask before force-pushing a branch", "Ask before force-pushing a branch, except your own"),
        ] {
            assert!(changed(old, new), "{old} => {new}");
        }
        for (old, new) in [
            (
                "The thesis draft is due on 2027-03-15",
                "The advisor expects the thesis draft by March 15th, 2027",
            ),
            ("Weekly demo is Thursdays at 14:00", "There is a demo every Thursday at 2 pm"),
            ("Terraform state is in the `acme-tf` bucket", "The `acme-tf` bucket holds our Terraform state"),
            ("Never deploy on a Friday", "Fridays are off limits for deploys"),
            ("The staging API listens on 8443", "The staging API listens on port 8443."),
            ("", ""),
        ] {
            assert!(!changed(old, new), "{old} => {new}");
        }
    }

    #[test]
    fn ids_are_read_from_what_hippo_prints() {
        let out = "saved #13, replaced #12 \"Port is #5 or so\" #14 \"x\"\nsimilar #7: a note\n#9 [manifest.node-version] Node 20\n\
                   #8 Deploys are frozen (2026-12-24) (until 2026-12-26)\nsee #99";
        assert_eq!(shown_in(out), [(13, false), (7, false), (8, true)]);
    }

    #[test]
    fn neither_memory_is_quoted_in_part() {
        let mut e = Engine::in_memory(None).unwrap();
        let mut save = |t: &str, over: Option<i64>| e.remember("p", t, None, &[], over).unwrap().id;
        let long =
            |port| format!("The till listens on port {port}. {}Not any more.", "It is so. ".repeat(30));
        let a = save("The till listens on port 7000", None);
        let b = save(&long(7001), Some(a));
        let c = save(&long(7002), Some(b));
        let d = save("The till listens on port 7003", Some(c));
        let say = |old, new| line(&e, &["p".into()], old, new).unwrap().unwrap();
        let l = say(a, b);
        assert!(l.starts_with("#1 \"The till listens on port 7000\" is now #2 [a note of "), "{l}");
        assert!(l.contains("read it with recall \"#2\"") && crate::named::is(&l), "{l}");
        assert_eq!(say(c, d), "#3 is now #4 \"The till listens on port 7003\"");
    }
}
