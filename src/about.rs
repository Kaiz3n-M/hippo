//! What there is about a subject, for a person who wants all of it forgotten:
//! `hippo-mem forget --about` and the Forget page of `hippo-mem ui`.
//!
//! It lists and never chooses. A subject is rarely named in every memory about
//! it ("Marnie's workshop ships in crates stamped HX-7"), and which of the
//! others belong to it only the person knows (eval/forget). So first come the
//! memories that name it, then those that share a name, a code or a rare word
//! with one of these, then those that are only alike, each with the reason.
//! Nothing makes sure that all are among them, and no text here may say so.

use crate::engine::{Engine, Memory};
use crate::hook::refs;
use crate::mcp::GLOBAL;
use crate::reach;
use crate::{playbook, secrets, session, stack, text, waiting};
use anyhow::Result;
use std::collections::{HashMap, HashSet};
use std::io::{BufRead, Write};
use std::path::Path;

/// Candidates shown at first of those that name the subject, share a word with
/// one that does, and are only alike; the others on request.
const SHOWN: [usize; 3] = [60, 25, 15];
/// Names of the subject looked up.
const NAMES: usize = 6;
/// How far down a search counts.
const DEEP: usize = 30;
/// Memories that name it whose nearest are looked up, and how many of these.
const NEAR: usize = 8;
/// A name in more memories than this says little about any of them, and a
/// plain word in more than that.
const RARE: usize = 8;
const RARE_WORD: usize = 3;

/// What deleting here does not reach, said before it on the Forget page. After
/// it, `reach` says what of this applies.
pub const BEYOND: &str = "This does not reach copies elsewhere: backups, files made by hippo-mem export, the git history \
                          of a memories file shared with a team, and your agent's own transcripts and notes.";

/// Why a memory is listed.
pub enum Why {
    /// It, or an older version of it, has the subject's name.
    Names,
    /// `word` is also in memory `with`, which names it or is so tied itself.
    Shares {
        word: String,
        with: i64,
    },
    Alike,
}

/// A candidate, with the versions it replaced, newest first.
pub struct Found {
    pub mem: Memory,
    pub ns: String,
    pub why: Why,
    pub old: Vec<Memory>,
    /// Shown at first.
    pub first: bool,
    /// What it is, if not a note that holds: ended, replaced, waiting.
    pub state: Option<String>,
}

/// Memories that may be about the subject called `names`, in project `ns` and
/// about the user, closest first. Reads only.
pub fn candidates(e: &mut Engine, ns: &str, names: &[String]) -> Result<Vec<Found>> {
    let names: Vec<&str> = names.iter().map(|n| n.trim()).filter(|n| !n.is_empty()).take(NAMES).collect();
    let scope = e.scope(ns);
    let own: Vec<String> = scope.iter().filter(|n| *n != GLOBAL).cloned().collect();
    let own = refs(&own);
    let all = rows(e, &scope)?;
    let at: HashMap<i64, usize> = all.iter().enumerate().map(|(i, r)| (r.mem.id, i)).collect();
    let counts = count(&all);
    let terms = &counts.words;
    let weight = |w: &str| 1.0 / (1.0 + terms.get(w).copied().unwrap_or(0) as f32).sqrt();
    let mut score = vec![0f32; all.len()];
    let mut names_it = vec![false; all.len()];
    let up = |s: &mut f32, v: f32| *s = s.max(v) + 0.1 * s.min(v);
    for (n, name) in names.iter().enumerate() {
        let of: HashSet<String> = text::terms(name).into_iter().collect();
        let whole: f32 = of.iter().map(|w| weight(w)).sum();
        // "supplier", given as another name, is in memories about others too.
        let own_name = n == 0 || of.iter().any(|w| terms.get(w.as_str()).copied().unwrap_or(0) <= RARE);
        if whole > 0.0 {
            for (i, r) in all.iter().enumerate() {
                let share = of.intersection(&r.words).map(|w| weight(w)).sum::<f32>() / whole;
                up(&mut score[i], share);
                // "moving the mast": the mast alone says it, where few memories have the word.
                let part =
                    of.intersection(&r.words).any(|w| terms.get(w.as_str()).is_some_and(|&n| n <= RARE));
                names_it[i] |= own_name && (share > 0.6 || part);
            }
        }
        let called: HashSet<&str> =
            std::iter::once(*name).chain(all.iter().filter_map(|r| long_name(&r.mem.text, name))).collect();
        for (i, r) in all.iter().enumerate() {
            names_it[i] |= called.iter().any(|c| short_for(&r.mem.text, c));
        }
        for (id, place) in search(e, &own, name)? {
            if let Some(&i) = at.get(&id) {
                up(&mut score[i], 0.9 * (1.0 - place as f32 / DEEP as f32));
            }
        }
    }
    // What is close to those that name it, for what tells of it in other words.
    let last = last_of_their_line(&all);
    let mut near: Vec<usize> = (0..all.len()).filter(|&i| names_it[i] && last[i]).collect();
    near.sort_by(|&a, &b| score[b].total_cmp(&score[a]).then(b.cmp(&a)));
    for i in near.into_iter().take(NEAR) {
        for (id, place) in search(e, &own, &all[i].mem.text)?.into_iter().filter(|x| x.1 < NEAR) {
            if let Some(&i) = at.get(&id) {
                up(&mut score[i], 0.8 * (1.0 - place as f32 / NEAR as f32));
            }
        }
    }
    let mut older = older(&all);
    for (&top, before) in &older {
        for &i in before {
            names_it[top] |= names_it[i];
            score[top] = score[top].max(score[i]);
        }
    }
    let mut by: Vec<usize> = (0..all.len()).filter(|&i| last[i]).collect();
    by.sort_by(|&a, &b| score[b].total_cmp(&score[a]).then(b.cmp(&a)));
    let why = ties(&all, &by, &names_it, &counts);
    let mut tied: Vec<usize> = by.iter().copied().filter(|i| why.contains_key(i)).collect();
    tied.sort_by(|a, b| why[b].2.total_cmp(&why[a].2));
    let alike = by.iter().copied().filter(|i| !names_it[*i] && !why.contains_key(i) && score[*i] > 0.0);
    let order: Vec<usize> = by.iter().copied().filter(|&i| names_it[i]).chain(tied).chain(alike).collect();
    let mut left = SHOWN;
    order
        .into_iter()
        .map(|i| {
            let mut old = older.remove(&i).unwrap_or_default();
            old.sort_unstable_by_key(|&b| std::cmp::Reverse(all[b].mem.id));
            let why = match why.get(&i) {
                _ if names_it[i] => Why::Names,
                Some((word, with, _)) => Why::Shares { word: word.clone(), with: *with },
                None => Why::Alike,
            };
            let old = old.into_iter().map(|b| all[b].mem.clone()).collect();
            let left = &mut left[match why {
                Why::Names => 0,
                Why::Shares { .. } => 1,
                Why::Alike => 2,
            }];
            let first = *left > 0;
            *left = left.saturating_sub(1);
            Found { mem: all[i].mem.clone(), ns: all[i].ns.clone(), why, old, first, state: None }
        })
        .map(|f| Ok(Found { state: state(e, &f.mem, at[&f.mem.id], &all)?, ..f }))
        .collect::<Result<_>>()
}

/// Which rows end their line: nothing here took their place.
fn last_of_their_line(all: &[Row]) -> Vec<bool> {
    let there: HashSet<i64> = all.iter().map(|r| r.mem.id).collect();
    all.iter().map(|r| r.next.is_none_or(|n| !there.contains(&n))).collect()
}

fn state(e: &Engine, m: &Memory, i: usize, all: &[Row]) -> Result<Option<String>> {
    if waiting::number(m.id).is_some() {
        return Ok(Some("waiting for your review".into()));
    }
    if all[i].next.is_some() {
        return Ok(Some("replaced".into()));
    }
    let expiry = e.expiry_of(m.id)?;
    Ok(match expiry.at {
        _ if expiry.session.is_some() => Some("kept for one session".into()),
        Some(t) if t <= e.clock() => Some(format!("ended {}", crate::mcp::date(t))),
        _ => None,
    })
}

/// A number as it is typed: `w3` for what waits for review.
fn number(id: i64) -> String {
    waiting::number(id).map_or_else(|| format!("#{id}"), |w| format!("w{w}"))
}

/// `hippo-mem forget --about`: the list, and with `input`, a person's terminal,
/// the question which of them go. Without it nothing can be deleted.
/// When something was: what to look at once the team's file is written, to say
/// what of it is elsewhere (`reach`).
pub fn ask(
    e: &mut Engine,
    home: &Path,
    ns: &str,
    names: &[String],
    limit: Option<usize>,
    input: Option<&mut dyn BufRead>,
    out: &mut dyn Write,
) -> Result<Option<reach::Before>> {
    let mut found = candidates(e, ns, names)?;
    let all = found.len();
    let it = names.join(", ");
    let whose = crate::shell::seen(ns);
    if found.is_empty() {
        writeln!(out, "Found no memory that may be about {it} in {whose} or among those about you.")?;
        return Ok(None);
    }
    match limit {
        Some(n) => found.truncate(n.max(1)),
        None => found.retain(|f| f.first),
    }
    writeln!(out, "Memories that may be about {it}, in {whose} and about you. Nothing is deleted yet.")?;
    let mut head = "";
    let only = crate::paths::of_all(e.conn(), found.iter().map(|f| &f.mem));
    let of = |f: &Found| crate::paths::after(&only, f.mem.id);
    for f in &found {
        let (h, why) = match &f.why {
            Why::Names => ("These name it", String::new()),
            Why::Shares { word, with } => {
                let with = number(*with);
                ("These are tied to it by a name or a word", format!("\n      [{word}, as in {with}]"))
            }
            Why::Alike => ("These are only alike, and most are about something else", String::new()),
        };
        if h != head {
            writeln!(out, "\n{h}:")?;
            head = h;
        }
        writeln!(
            out,
            "  {}{} {} ({}){}{why}",
            number(f.mem.id),
            of(f),
            shown(&f.mem),
            crate::mcp::date(f.mem.created_at),
            f.state.as_ref().map_or(String::new(), |s| format!(" ({s})"))
        )?;
        for o in &f.old {
            writeln!(out, "      before: {}", shown(o))?;
        }
    }
    writeln!(out)?;
    if found.len() < all {
        writeln!(out, "Shown are the closest {} of {all}; --limit {all} shows the others too.", found.len())?;
    }
    writeln!(
        out,
        "hippo goes by names and likeness, so there may be more: look again with another name of it (--about \
         \"a person, product or code from above\")."
    )?;
    let Some(input) = input else {
        writeln!(out, "To delete some of these: hippo-mem forget <number>...")?;
        let waits: Vec<String> =
            found.iter().filter(|f| waiting::number(f.mem.id).is_some()).map(|f| number(f.mem.id)).collect();
        if !waits.is_empty() {
            writeln!(
                out,
                "What waits for your review is dropped with: hippo-mem review drop {}",
                waits.join(" ")
            )?;
        }
        return Ok(None);
    };
    let ids = loop {
        writeln!(
            out,
            "\nChoose all in one go: one that only shares a name with a deleted one is not found again."
        )?;
        write!(out, "Numbers to delete, such as {} (Enter for none): ", number(found[0].mem.id))?;
        out.flush()?;
        let mut l = String::new();
        input.read_line(&mut l)?;
        if l.trim().is_empty() {
            writeln!(out, "Nothing deleted.")?;
            return Ok(None);
        }
        match chosen(&l, &found) {
            Ok(ids) => break ids,
            Err(w) => writeln!(out, "{w} is not a number from the list. Nothing deleted.")?,
        }
    };
    writeln!(out, "\nTo be deleted for good, with their older versions:")?;
    for f in found.iter().filter(|f| ids.contains(&f.mem.id)) {
        writeln!(out, "  {}{} {}", number(f.mem.id), of(f), shown(&f.mem))?;
    }
    write!(out, "Delete {}? This cannot be undone. Type yes: ", many(ids.len()))?;
    out.flush()?;
    let mut l = String::new();
    input.read_line(&mut l)?;
    if !matches!(l.trim().to_lowercase().as_str(), "yes" | "y") {
        writeln!(out, "Nothing deleted.")?;
        return Ok(None);
    }
    let before = reach::look(e, &ids)?;
    let kept = delete(e, home, ns, &ids)?;
    writeln!(out, "Deleted {}.", many(ids.len() - kept.len()))?;
    if let Some(left) = e.left() {
        writeln!(out, "But {left}.")?;
    }
    for id in &kept {
        writeln!(out, "{} was not deleted: it was changed or deleted since. Look again.", number(*id))?;
    }
    Ok((kept.len() < ids.len()).then_some(before))
}

fn many(n: usize) -> String {
    if n == 1 { "1 memory".into() } else { format!("{n} memories") }
}

/// The numbers in `line`, all from the list, or the word that is none.
fn chosen(line: &str, found: &[Found]) -> Result<Vec<i64>, String> {
    let mut ids = Vec::new();
    for w in line.split(|c: char| c.is_whitespace() || c == ',').filter(|w| !w.is_empty()) {
        let id = match w.strip_prefix('w') {
            Some(n) => n.parse::<i64>().ok().map(|n| waiting::FROM + n),
            None => w.trim_start_matches('#').parse::<i64>().ok(),
        };
        let id = id.filter(|id| found.iter().any(|f| f.mem.id == *id)).ok_or_else(|| w.to_string())?;
        if !ids.contains(&id) {
            ids.push(id);
        }
    }
    if ids.is_empty() { Err(line.trim().to_string()) } else { Ok(ids) }
}

/// A memory on one line, whole, for a person deciding about it. Nothing in it
/// can move the cursor or colour the terminal.
fn shown(m: &Memory) -> String {
    let c = secrets::redact_memory(&m.text, m.key.as_deref(), &m.tags);
    let key = c.key.filter(|_| !playbook::is(m.key.as_deref(), &m.text));
    let t = key.map(|k| format!("[{k}] ")).unwrap_or_default() + &c.text;
    let t: String = t.chars().map(|c| if c.is_control() { ' ' } else { c }).collect();
    t.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Of the memories `by`, those tied to one that names the subject, or closely
/// to one so tied: the word, that one's number, and how closely.
fn ties(all: &[Row], by: &[usize], names_it: &[bool], counts: &Counts) -> HashMap<usize, (String, i64, f32)> {
    let mut why: HashMap<usize, (String, i64, f32)> = HashMap::new();
    let mut from: Vec<usize> = by.iter().copied().filter(|&i| names_it[i]).collect();
    for step in 0..2 {
        let mut next = Vec::new();
        for &i in by.iter().filter(|&&i| !names_it[i]) {
            if why.contains_key(&i) && step > 0 {
                continue;
            }
            let ties =
                from.iter().filter_map(|&f| tie(&all[f].mem.text, &all[i], counts).map(|(w, c)| (f, w, c)));
            let Some((f, w, close)) = ties.max_by(|a, b| a.2.total_cmp(&b.2)) else { continue };
            if step == 0 || close >= CLOSE {
                why.insert(i, (w, all[f].mem.id, close - 2.0 * step as f32));
            }
            if close >= CLOSE {
                next.push(i);
            }
        }
        from = next;
    }
    why
}

/// Delete the memories `ids` that the person chose, each with its older
/// versions, and what the sessions' files quote of them. Returns those that
/// were not deleted: gone or replaced since they were listed.
pub fn delete(e: &mut Engine, home: &Path, ns: &str, ids: &[i64]) -> Result<Vec<i64>> {
    // Every note that ends its line, whether it holds or not.
    let scope = e.scope(ns);
    let all = rows(e, &scope)?;
    let last = last_of_their_line(&all);
    let mut live: HashMap<i64, String> =
        all.into_iter().zip(last).filter(|r| r.1).map(|r| (r.0.mem.id, r.0.mem.text)).collect();
    let (waits, ids_here): (Vec<i64>, Vec<i64>) =
        ids.iter().copied().partition(|&id| waiting::number(id).is_some());
    let there: Vec<i64> = ids_here.into_iter().filter(|id| live.contains_key(id)).collect();
    let mut texts = Vec::new();
    let mut gone = HashSet::new();
    let done = e.forget_each(&there, |id, g| {
        if g && gone.insert(id) {
            texts.extend(live.remove(&id));
        }
    });
    session::unsay(home, &texts);
    done?;
    for id in waits {
        if live.contains_key(&id) && waiting::drop_them(e, &[id - waiting::FROM])? > 0 {
            gone.insert(id);
        }
    }
    Ok(ids.iter().copied().filter(|id| !gone.contains(id)).collect())
}

struct Row {
    mem: Memory,
    ns: String,
    next: Option<i64>,
    words: HashSet<String>,
    /// Without what stands around the words: as written, and in lower case.
    written: HashSet<String>,
    tokens: HashSet<String>,
}

/// All that is stored for `nss`: notes that hold, have ended or were replaced,
/// and what waits for review. Not another project's under the same name.
fn rows(e: &mut Engine, nss: &[String]) -> Result<Vec<Row>> {
    let apart = e.kept_apart()?;
    let mut out = Vec::new();
    for w in waiting::all(e.conn())?.into_iter().filter(|w| nss.contains(&w.save.ns)) {
        let Some(mem) = waiting::memory(e.conn(), waiting::FROM + w.id) else { continue };
        let cues = w.save.cues.join("\n");
        let beside = [w.save.quote, w.save.avoid].into_iter().flatten().collect::<Vec<_>>().join(" ");
        out.push(row(mem, w.save.ns, cues, None, beside));
    }
    for ns in nss {
        let q = format!(
            "SELECT id, text, key, tags, created_at, cues, superseded_by, coalesce({}, 0)
             FROM memories WHERE namespace = ?1",
            stack::MADE
        );
        let mut s = e.conn().prepare_cached(&q)?;
        let got = s.query_map([ns], |r| {
            let tags: String = r.get(3)?;
            let mem = Memory {
                id: r.get(0)?,
                text: r.get(1)?,
                key: r.get(2)?,
                tags: tags.split(',').filter(|t| !t.is_empty()).map(str::to_string).collect(),
                created_at: r.get(4)?,
            };
            let cues = r.get::<_, Option<String>>(5)?.unwrap_or_default();
            Ok((mem, cues, r.get::<_, Option<i64>>(6)?, r.get::<_, bool>(7)?))
        })?;
        for r in got {
            let (mem, cues, next, made) = r?;
            if made || apart.contains(&mem.id) {
                continue;
            }
            // The words it was saved from may name what it does not.
            let quote = crate::origin::stored(e.conn(), mem.id).unwrap_or_default();
            out.push(row(mem, ns.clone(), cues, next, quote));
        }
    }
    Ok(out)
}

fn row(mem: Memory, ns: String, cues: String, next: Option<i64>, quote: String) -> Row {
    let key = mem.key.as_deref().unwrap_or("");
    let whole = format!("{} {key} {} {cues} {quote}", mem.text, mem.tags.join(" "));
    let words = text::terms(&whole).into_iter().collect();
    let written = tokens(&whole).map(|(_, w)| w.to_string()).collect();
    let tokens = tokens(&whole).map(|(_, w)| w.to_lowercase()).collect();
    Row { mem, ns, next, words, written, tokens }
}

/// From here on a tie is by a name or a code, and what is tied to that one in
/// turn is listed too.
const CLOSE: f32 = 1.5;

/// The words of `t` without what stands around them, with whether each is the
/// first of a sentence.
fn tokens(t: &str) -> impl Iterator<Item = (bool, &str)> {
    let mut first = true;
    t.split_whitespace().filter_map(move |w| {
        let bare = w.trim_matches(|c: char| !c.is_alphanumeric());
        let bare = bare.strip_suffix("'s").or(bare.strip_suffix("\u{2019}s")).unwrap_or(bare);
        let was = std::mem::replace(&mut first, w.ends_with(['.', '!', '?', ':']));
        (bare.chars().count() > 1).then_some((was, bare))
    })
}

const DATES: &[&str] = &[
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
    "monday",
    "tuesday",
    "wednesday",
    "thursday",
    "friday",
    "saturday",
    "sunday",
];

/// Whether `lower` is a day of the week or a month, which tie nothing.
fn is_date(lower: &str) -> bool {
    DATES.contains(&lower.trim_end_matches('s'))
}

/// What `t` names: words with a capital inside a sentence, codes, files,
/// numbers of three digits and more that are not a year.
fn named(t: &str) -> Vec<&str> {
    let is = |(first, w): &(bool, &str)| {
        let lower = w.to_lowercase();
        let digits = w.chars().filter(char::is_ascii_digit).count();
        let plain = digits == w.len();
        let year = plain && w.len() == 4 && (w.starts_with("19") || w.starts_with("20"));
        let code = w.contains(['.', '_', '/']) && w.chars().any(char::is_alphabetic);
        let upper = w.chars().filter(|c| c.is_uppercase()).count();
        let name = w.chars().next().is_some_and(char::is_uppercase) && (!first || upper > 1);
        !is_date(&lower) && !year && (code || name || digits > 0 && !plain || plain && digits > 2)
    };
    tokens(t).filter(is).map(|(_, w)| w).collect()
}

/// "18,600" and "600 MB" have nothing to do with each other.
fn short_number(w: &str) -> bool {
    w.len() < 4 && w.chars().all(|c| c.is_ascii_digit())
}

/// What ties `r` to the text `t`, and how closely: a name or code in both, two
/// words that few memories have, or one that hardly any has.
fn tie(t: &str, r: &Row, count: &Counts) -> Option<(String, f32)> {
    let rare = |n: &HashMap<&str, usize>, w: &str, most| n.get(w).copied().unwrap_or(0) <= most;
    let of: HashSet<&str> = named(&r.mem.text).into_iter().collect();
    let here: HashSet<&str> = named(t).into_iter().collect();
    // A capital that only starts a sentence makes no name, unless it is one in
    // the other text.
    let name = tokens(t).map(|(_, w)| w).find(|w| {
        (here.contains(w) && r.written.contains(*w) || of.contains(w))
            && rare(&count.tokens, &w.to_lowercase(), RARE)
    });
    let terms: HashSet<String> = text::terms(t).into_iter().collect();
    let mut both: Vec<&String> =
        terms.intersection(&r.words).filter(|w| rare(&count.words, w, RARE) && !short_number(w)).collect();
    both.sort_by_key(|w| (count.words.get(w.as_str()).copied().unwrap_or(0), w.as_str()));
    let close = |w: &&String| 1.0 / count.words.get(w.as_str()).copied().unwrap_or(1).max(1) as f32;
    let sum: f32 = both.iter().map(close).sum();
    if let Some(w) = name {
        return Some((w.to_string(), 2.0 + sum));
    }
    // "Marnie" at the start of both (a word that is nowhere in small letters),
    // or a compound such as "lora-link".
    let odd = tokens(t).map(|(_, w)| w).filter(|w| r.written.contains(*w)).find(|w| {
        let name = w.starts_with(char::is_uppercase) && !count.small.contains(w.to_lowercase().as_str());
        (name || w.contains('-'))
            && !text::terms(w).is_empty()
            && !is_date(&w.to_lowercase())
            && rare(&count.tokens, &w.to_lowercase(), if name { RARE } else { RARE_WORD })
    });
    if let Some(w) = odd {
        return Some((w.to_string(), CLOSE + sum));
    }
    let one = both.first().is_some_and(|w| w.len() > 3 && rare(&count.words, w, RARE_WORD));
    // As the text has them, not as stems.
    let said = |stem: &&&String| {
        let mut w = tokens(&r.mem.text).map(|(_, w)| w);
        w.find(|w| text::terms(w).contains(stem)).map(str::to_string).unwrap_or_else(|| stem.to_string())
    };
    (both.len() > 1 || one)
        .then(|| (both.iter().take(3).map(|w| said(&w)).collect::<Vec<_>>().join(", "), sum.min(CLOSE - 0.1)))
}

/// Whether `t` has a word in capitals that may be short for `name`: FW for
/// Forgewright, TWC for Thistlewood Candle Co.
fn short_for(t: &str, name: &str) -> bool {
    let name: Vec<char> = name.to_lowercase().chars().filter(|c| c.is_alphanumeric()).collect();
    t.split(|c: char| !c.is_alphanumeric()).any(|w| {
        let short: Vec<char> = w.to_lowercase().chars().collect();
        let mut rest = name.iter();
        (2..=5).contains(&short.len())
            && short.len() * 2 < name.len()
            && w.chars().all(char::is_uppercase)
            && short.first() == name.first()
            && short.iter().all(|c| rest.any(|n| n == c))
    })
}

/// The capitalised words of `t` from the one that starts as `name` does on.
fn long_name<'a>(t: &'a str, name: &str) -> Option<&'a str> {
    let first = name.split_whitespace().next().filter(|w| w.chars().count() > 3)?;
    let start = t.find(first)?;
    let mut end = start;
    for w in t[start..].split_inclusive(' ') {
        if !w.chars().next().is_some_and(char::is_uppercase) {
            break;
        }
        end += w.len();
    }
    (end > start + first.len()).then(|| t[start..end].trim())
}

/// Memories by how close they are to `query`, best first, the project and
/// the user apart: beside a project's memories `recall` shows few of the user's.
fn search(e: &mut Engine, own: &[&str], query: &str) -> Result<Vec<(i64, usize)>> {
    let mut out = Vec::new();
    for nss in [own, &[GLOBAL][..]] {
        let (hits, close) = e.recall_asked(nss, query, DEEP, true)?;
        let all = hits.into_iter().chain(close.hits).take(DEEP);
        out.extend(all.enumerate().map(|(i, h)| (h.memory.id, i)));
    }
    Ok(out)
}

/// In how many live memories each word stands: as a stem, and as written; and
/// the words that stand anywhere in small letters.
struct Counts<'a> {
    small: HashSet<&'a str>,
    words: HashMap<&'a str, usize>,
    tokens: HashMap<&'a str, usize>,
}

fn count(all: &[Row]) -> Counts<'_> {
    let (mut words, mut tokens): (HashMap<&str, usize>, HashMap<&str, usize>) = Default::default();
    for r in all.iter().filter(|r| r.next.is_none()) {
        r.words.iter().for_each(|w| *words.entry(w).or_default() += 1);
        r.tokens.iter().for_each(|w| *tokens.entry(w).or_default() += 1);
    }
    let small = all.iter().flat_map(|r| &r.written).map(String::as_str);
    let small = small.filter(|w| w.starts_with(char::is_lowercase)).collect();
    Counts { small, words, tokens }
}

/// Older versions, under the memory that took their place.
fn older(all: &[Row]) -> HashMap<usize, Vec<usize>> {
    let at: HashMap<i64, usize> = all.iter().enumerate().map(|(i, r)| (r.mem.id, i)).collect();
    let mut out: HashMap<usize, Vec<usize>> = HashMap::new();
    for i in 0..all.len() {
        let mut top = i;
        for _ in 0..1000 {
            match all[top].next.and_then(|n| at.get(&n)) {
                Some(&n) => top = n,
                None => break,
            }
        }
        if top != i {
            out.entry(top).or_default().push(i);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn store() -> (Engine, [i64; 4]) {
        let mut e = Engine::in_memory(None).unwrap();
        for i in 0..120 {
            let t = format!("Module {} of the parser reads tokens of kind {}", 100 + i, 300 + i);
            e.remember("shop", &t, None, &[], None).unwrap();
        }
        let mut say = |t: &str, r| e.remember("shop", t, None, &[], r).unwrap().id;
        let boss = say("Thistlewood is led by Marnie Okafor", None);
        let old = say("Marnie ships in crates stamped HX-7", None);
        let crates = say("Marnie ships in crates stamped HX-9", Some(old));
        let other = say("The staging server is called Heron", None);
        (e, [boss, old, crates, other])
    }

    fn run(e: &mut Engine, typed: Option<&str>) -> (bool, String) {
        let home = std::env::temp_dir().join(format!("hippo-about-{}", std::process::id()));
        let mut out = Vec::new();
        let mut typed = typed.map(|t| std::io::Cursor::new(t.to_string()));
        let input = typed.as_mut().map(|t| t as &mut dyn BufRead);
        let done = ask(e, &home, "shop", &["Thistlewood".into()], None, input, &mut out).unwrap();
        (done.is_some(), String::from_utf8(out).unwrap())
    }

    #[test]
    fn what_is_tied_is_listed_with_the_reason_and_its_past() {
        let (mut e, [boss, old, crates, other]) = store();
        let found = candidates(&mut e, "shop", &["thistlewood".into()]).unwrap();
        assert!(found[0].mem.id == boss && matches!(found[0].why, Why::Names));
        let c = found.iter().find(|f| f.mem.id == crates).unwrap();
        assert!(matches!(&c.why, Why::Shares { word, with } if word == "Marnie" && *with == boss));
        assert_eq!(c.old.iter().map(|m| m.id).collect::<Vec<_>>(), [old]);
        assert!(found.iter().all(|f| f.mem.id != old));
        assert!(!found.iter().any(|f| f.mem.id == other && !matches!(f.why, Why::Alike)));
    }

    #[test]
    fn nothing_goes_without_a_choice_and_a_yes() {
        let (mut e, [boss, old, crates, other]) = store();
        let both = format!("{boss} #{crates}");
        let no = format!("{both}\nno\n");
        let end = format!("{both}\n");
        let foreign = format!("{boss} 999999\n\n");
        for typed in [None, Some(""), Some("\n"), Some("all\n"), Some(&no), Some(&end), Some(&foreign)] {
            let (done, said) = run(&mut e, typed);
            assert!(!done && e.get(boss).is_some() && e.get(crates).is_some(), "{typed:?}: {said}");
        }
        let (done, said) = run(&mut e, Some(&format!("{both}\nyes\n")));
        assert!(done && said.contains("Deleted 2 memories.\n"), "{said}");
        assert!([boss, old, crates].iter().all(|&i| e.stored_text(i).is_none()) && e.get(other).is_some());
    }

    #[test]
    fn what_a_reader_keeps_on_disk_is_said_and_goes_with_the_next_write() {
        let dir = std::env::temp_dir().join(format!("hippo-about-left-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let db = dir.join("m.db");
        let mut e = Engine::open(&db, None).unwrap();
        let on_disk = || {
            ["", "-wal"].iter().any(|x| {
                let f = std::fs::read(format!("{}{x}", db.display())).unwrap();
                f.windows(6).any(|w| w == b"Marnie")
            })
        };
        let mut say = |t: &str| e.remember("shop", t, None, &[], None).unwrap().id;
        let (a, b) = (say("Thistlewood is led by Marnie"), say("Marnie ships in crates"));
        let reader = rusqlite::Connection::open(&db).unwrap();
        reader.execute_batch("BEGIN; SELECT count(*) FROM memories").unwrap();
        let t = std::time::Instant::now();
        let (done, said) = run(&mut e, Some(&format!("{a} {b}\nyes\n")));
        assert!(
            done && said.contains("Deleted 2 memories.\n") && said.contains("But the deleted text"),
            "{said}"
        );
        assert!(t.elapsed() < std::time::Duration::from_secs(9), "one wait for both: {:?}", t.elapsed());
        assert!(on_disk());
        reader.execute_batch("COMMIT").unwrap();
        let id = e.remember("shop", "The staging server is called Heron", None, &[], None).unwrap().id;
        assert!(!on_disk());
        assert!(e.forget(id).unwrap() && e.left().is_none());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn one_that_was_replaced_since_is_left() {
        let (mut e, [boss, old, crates, _]) = store();
        let kept = delete(&mut e, Path::new("/nonexistent"), "shop", &[old, boss]).unwrap();
        assert!(kept == [old] && e.get(crates).is_some());
    }

    #[test]
    fn a_text_cannot_steer_the_terminal() {
        let mut e = Engine::in_memory(None).unwrap();
        e.remember("shop", "Thistlewood \u{1b}[2J is here", None, &[], None).unwrap();
        assert!(!run(&mut e, None).1.contains('\u{1b}'));
    }
}
