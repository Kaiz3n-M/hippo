//! Playbooks: procedural memory for multi-step work ("how we release", "how
//! to add a migration"), written by the agent that just did it.
//!
//! A playbook is an ordinary memory with a fixed text form and a key under
//! `playbook.`, so history, export, team sharing, redaction and older
//! versions of hippo handle it like any other:
//!
//! ```text
//! Playbook: release the CLI
//! When: ship, publish or tag a new version
//! Not when: hotfixes, which go out from the hotfix branch
//! 1. Bump the version in Cargo.toml
//! 2. `git tag vX.Y.Z && git push --tags`
//! Check: `gh release view vX.Y.Z` lists the binaries
//! ```
//!
//! What sets it apart from a note (`engine`, `mcp`):
//! - It is searched by its name and `When:` line only, in an index of its
//!   own, so its steps never compete with notes for an ordinary question.
//! - It is shown whole or as a pointer that says how to get it, never cut: a
//!   procedure missing its last steps is worse than none.
//! - An update names the step it changes; the others stay as they were.
//!
//! hippo checks the form (`save`); it never writes or rewrites one itself.

use crate::engine::{Engine, Expiry, Memory, RememberOutcome};
use crate::{inject, newer, routine, secrets, stale, text};
use anyhow::{Result, bail};
use regex::Regex;
use rusqlite::{Connection, params};
use std::collections::HashSet;
use std::sync::OnceLock;

/// Every playbook's key starts with this.
pub const PREFIX: &str = "playbook.";
/// The stored text's first line starts with this.
pub const HEAD: &str = "Playbook: ";
/// Longest playbook `save` accepts, in characters (about 600 tokens), and
/// most steps. Short procedures are the ones that help; a longer one belongs
/// in a script or a document that the playbook names.
pub const MAX_CHARS: usize = 2400;
pub const MAX_STEPS: usize = 20;

/// SQL: whether a row of `memories` is a playbook (never NULL).
pub const SQL: &str = "(key IS NOT NULL AND key GLOB 'playbook.*' AND text GLOB 'Playbook: *')";

/// Whether a stored memory is a playbook; agrees with `SQL`.
pub fn is(key: Option<&str>, text: &str) -> bool {
    key.is_some_and(|k| k.starts_with(PREFIX)) && text.starts_with(HEAD)
}

pub fn is_memory(m: &Memory) -> bool {
    is(m.key.as_deref(), &m.text)
}

/// Whether playbook `a` has half of the commands of `b`.
pub fn same_steps(a: &str, b: &str) -> bool {
    let steps: Vec<String> = parse(b)
        .map(|p| p.steps.iter().flat_map(|s| s.split('`').skip(1).step_by(2)).map(str::to_string).collect())
        .unwrap_or_default();
    let n = steps.len();
    let t = routine::Taught { turns: vec![(String::new(), steps)] };
    n > 0 && t.is_in(a)
}

// ------------------------------------------------------------ how it went on

/// Steps that followed the last one of a playbook in a run of it and are not
/// saved: directed by the user (`sure`), or only run after it, in the session
/// it was saved in. In a table of its own, which an older hippo leaves alone.
const WENT_ON: &str = "CREATE TABLE IF NOT EXISTS playbook_went_on
    (id INTEGER PRIMARY KEY, steps TEXT NOT NULL, sure INTEGER NOT NULL DEFAULT 1);
CREATE TRIGGER IF NOT EXISTS playbook_went_on_gc AFTER DELETE ON memories BEGIN
    DELETE FROM playbook_went_on WHERE id = OLD.id;
END;";
const MAX_WENT_ON: usize = 8;

pub fn went_on(conn: &Connection, id: i64) -> Vec<String> {
    let row =
        conn.query_row("SELECT steps FROM playbook_went_on WHERE id = ?1", [id], |r| r.get::<_, String>(0));
    row.map(|s| s.lines().map(str::to_string).collect()).unwrap_or_default()
}

/// Whether the user is known to have directed the steps noted for `id`.
fn went_on_surely(conn: &Connection, id: i64) -> bool {
    conn.query_row("SELECT sure FROM playbook_went_on WHERE id = ?1", [id], |r| r.get(0)).unwrap_or(false)
}

pub fn without_secrets(steps: &[String]) -> Vec<String> {
    steps.iter().map(|s| secrets::redact(s).0).collect()
}

/// Mask the steps noted for `id` (`hippo-mem scan --apply`).
pub fn mask_went_on(conn: &Connection, id: i64) -> Result<()> {
    let (was, now) = (went_on(conn, id), without_secrets(&went_on(conn, id)));
    if was != now {
        conn.execute("UPDATE playbook_went_on SET steps = ?1 WHERE id = ?2", params![now.join("\n"), id])?;
    }
    Ok(())
}

/// Whether a command only prints: `echo "exit=$?"`, `else echo failed`.
fn prints(cmd: &str) -> bool {
    let first = cmd.split_whitespace().find(|w| !["then", "else", "do", "{", "("].contains(w));
    matches!(first, Some("echo" | "printf"))
}

/// Note that a run of playbook `id` went on with `steps`; nothing that reads
/// as a dangerous instruction. Not `sure`: they came after it, and may be
/// other work; that never replaces what is known.
pub fn set_went_on(e: &Engine, id: i64, steps: &[String], sure: bool) -> Result<()> {
    let conn = e.conn();
    let steps: Vec<String> = steps
        .iter()
        .filter(|s| inject::flag(s).is_none() && !prints(s))
        .filter(|s| !crate::never::on_memory(e, id, s).unwrap_or(true))
        .take(MAX_WENT_ON)
        .map(|s| one_line(s))
        .collect();
    let steps = without_secrets(&steps);
    let known = went_on_surely(conn, id);
    if steps.is_empty() || (known && !sure) || (known == sure && went_on(conn, id) == steps) {
        return Ok(());
    }
    conn.execute_batch(WENT_ON)?;
    conn.execute(
        "INSERT OR REPLACE INTO playbook_went_on (id, steps, sure) VALUES (?1, ?2, ?3)",
        params![id, steps.join("\n"), sure],
    )?;
    Ok(())
}

/// Tag of a playbook whose steps the user said, and of one recorded from a
/// run that nobody directed.
pub const TAUGHT: &str = "taught";
pub const UNGUIDED: &str = "unguided";

/// The form, for error messages and the Stop hook.
pub const FORM: &str = "Playbook: <name>\nWhen: <when to use it, in the words someone would ask>\n\
    1. <step with the exact `command`>\n2. <...>\nCheck: <how to tell it worked>";

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Playbook {
    pub name: String,
    pub when: String,
    pub not_when: String,
    /// Lines that fit nowhere else (prerequisites, notes), as written.
    pub notes: Vec<String>,
    pub steps: Vec<String>,
    pub check: String,
}

/// What a line starts.
#[derive(Clone, Debug, PartialEq)]
enum Mark {
    Name,
    When,
    NotWhen,
    Check,
    Note,
    /// "Steps:", a heading of its own.
    Steps,
    Step(usize),
    Bullet,
    /// Edits only: "After step 3: ...", "Remove step 3".
    After(usize),
    Remove(usize),
}

#[rustfmt::skip]
const LABELS: &[(&str, Mark)] = &[
    ("playbook", Mark::Name),
    ("when", Mark::When), ("use when", Mark::When), ("when to use", Mark::When), ("trigger", Mark::When),
    ("not when", Mark::NotWhen), ("when not", Mark::NotWhen), ("when not to use", Mark::NotWhen),
    ("do not use when", Mark::NotWhen), ("don't use when", Mark::NotWhen),
    ("check", Mark::Check), ("verify", Mark::Check), ("check it worked", Mark::Check),
    ("steps", Mark::Steps),
];
/// Kept as notes, with their label.
#[rustfmt::skip]
const NOTES: &[&str] = &[
    "note", "notes", "needs", "requires", "before", "before you start", "prerequisite", "prerequisites",
    "gotcha", "gotchas", "warning", "rollback", "if it fails", "on failure",
];

/// The mark a line starts with, and the rest of the line.
fn mark(line: &str) -> Option<(Mark, String)> {
    let indent = line.len() - line.trim_start().len();
    if indent >= 2 {
        return None;
    }
    let l = line.trim();
    // Markdown around a label: "**When:** ...", "## Steps", "- Check: ...".
    let bare = l.trim_start_matches(['#', '*', '_', ' ']);
    let undashed = bare.strip_prefix("- ").unwrap_or(bare).trim_start_matches(['*', '_']);
    if let Some((label, rest)) = undashed.split_once(':') {
        let label = label.trim_matches(['*', '_', ' ']).to_lowercase().replace('\u{2019}', "'");
        let rest = rest.trim_start_matches(['*', '_']).trim().to_string();
        if let Some((_, m)) = LABELS.iter().find(|(l, _)| *l == label) {
            return Some((m.clone(), rest));
        }
        if NOTES.contains(&label.as_str()) {
            return Some((Mark::Note, undashed.replacen("**", "", 2).trim().to_string()));
        }
        let number = |s: &str| s.trim().parse::<usize>().ok();
        if let Some(n) = label.strip_prefix("after step ").and_then(number) {
            return Some((Mark::After(n), rest));
        }
        if let Some(n) = label.strip_prefix("step ").and_then(number) {
            return Some((Mark::Step(n), rest));
        }
    }
    if bare.eq_ignore_ascii_case("steps") {
        return Some((Mark::Steps, String::new()));
    }
    let lower = l.to_lowercase();
    if lower.trim_end_matches(['.', ':']) == "remove not when" {
        return Some((Mark::NotWhen, String::new()));
    }
    if let Some(n) = ["remove step ", "drop step ", "delete step "].iter().find_map(|p| lower.strip_prefix(p))
        && let Ok(n) = n.trim_end_matches('.').trim().parse()
    {
        return Some((Mark::Remove(n), String::new()));
    }
    let digits = l.bytes().take_while(u8::is_ascii_digit).count();
    if (1..=2).contains(&digits)
        && let Some(rest) = l[digits..].strip_prefix(['.', ')'])
        && (rest.is_empty() || rest.starts_with(char::is_whitespace))
    {
        return Some((Mark::Step(l[..digits].parse().unwrap_or(0)), rest.trim().to_string()));
    }
    l.strip_prefix("- ").or_else(|| l.strip_prefix("* ")).map(|r| (Mark::Bullet, r.trim().to_string()))
}

/// Whether a line starts a code block, alone or after a step's number or
/// words: "```sh", "2. Run ```".
fn opens_fence(line: &str) -> bool {
    line.matches("```").count() % 2 == 1
        && line.rsplit("```").next().is_some_and(|lang| !lang.trim_end().contains([' ', '`']))
}

/// The text in marked parts, each with the lines that follow it (a command
/// on its own line, a code block); None when it doesn't start with a mark.
fn parts(text: &str) -> Option<Vec<(Mark, String)>> {
    let text = unflatten(text.trim());
    let mut out: Vec<(Mark, String)> = Vec::new();
    let mut fence = false;
    let lines: Vec<&str> = text.lines().collect();
    for (i, line) in lines.iter().copied().enumerate() {
        let closes = |l: &&str| l.trim_start().starts_with("```");
        // One that is never closed would take the steps after it.
        let opens = !fence && opens_fence(line) && lines[i + 1..].iter().any(closes);
        let fenced = fence || (opens && closes(&line));
        fence = opens || (fence && !closes(&line));
        if line.trim().is_empty() {
            continue;
        }
        match mark(line).filter(|_| !fenced) {
            Some(m) => out.push(m),
            None => {
                let (_, s) = out.last_mut()?;
                if !s.is_empty() {
                    s.push('\n');
                }
                // The indentation `render` adds goes; more than that (code
                // in a block) stays.
                let shown = line.strip_prefix("   ").unwrap_or(line);
                s.push_str(if fenced { shown.trim_end() } else { line.trim() });
            }
        }
    }
    (!out.is_empty()).then_some(out)
}

/// Line breaks put back in a playbook that lost them (written on one line, or
/// with "\n" spelled out before its labels and numbers): before each label,
/// and before the next step number, outside backticks. Text with line breaks
/// is left alone.
fn unflatten(text: &str) -> String {
    if text.contains('\n') || !text.to_lowercase().starts_with("playbook:") {
        return text.to_string();
    }
    // A "\n" in a command, or in a path of Windows, is none.
    let mut spelled = String::with_capacity(text.len());
    let mut quoted = false;
    for (i, part) in text.split("\\n").enumerate() {
        if i > 0 {
            spelled.push_str(if quoted { "\\n" } else { "\n" });
        }
        spelled.push_str(part);
        quoted ^= part.replace("```", "").matches('`').count() % 2 == 1;
    }
    let starts = |l: &str| matches!(mark(l), Some((Mark::When | Mark::Step(_), _)));
    if !quoted && spelled.lines().skip(1).any(starts) {
        return spelled;
    }
    let mut out = String::with_capacity(text.len() + 16);
    let (mut quoted, mut next) = (false, 1);
    for (i, c) in text.char_indices() {
        if c == '`' {
            quoted = !quoted;
        }
        let rest = &text[i + c.len_utf8()..];
        if c == ' ' && !quoted {
            let step = rest.strip_prefix(&next.to_string()).is_some_and(|r| r.starts_with(". "));
            if step {
                next += 1;
            }
            const LABELS: &[&str] = &[
                "When: ",
                "Not when: ",
                "Check: ",
                "Note: ",
                "Needs: ",
                "Requires: ",
                "Prerequisites: ",
                "Gotcha: ",
                "Warning: ",
                "Rollback: ",
            ];
            if step || LABELS.iter().any(|l| rest.starts_with(l)) {
                out.push('\n');
                continue;
            }
        }
        out.push(c);
    }
    out
}

fn one_line(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn append(to: &mut String, s: &str) {
    if !to.is_empty() && !s.is_empty() {
        to.push(' ');
    }
    to.push_str(&one_line(s));
}

/// Read a playbook. None when the text has no `Playbook:` line and steps.
/// Nothing in the text is dropped: what fits no field is kept with the
/// step or field before it, or as a note.
pub fn parse(text: &str) -> Option<Playbook> {
    let parts = parts(text)?;
    if parts[0].0 != Mark::Name {
        return None;
    }
    let numbered = parts.iter().any(|(m, _)| matches!(m, Mark::Step(_)));
    let mut p = Playbook::default();
    for (m, s) in parts {
        match m {
            Mark::Name if p.name.is_empty() => p.name = one_line(&s),
            Mark::When => append(&mut p.when, &s),
            Mark::NotWhen => append(&mut p.not_when, &s),
            Mark::Check => append(&mut p.check, &s),
            Mark::Note => p.notes.push(one_line(&s)),
            Mark::Steps if s.is_empty() => {}
            Mark::Step(_) => p.steps.push(s),
            // Bullets are the steps, or belong to the numbered step before them.
            Mark::Bullet if !numbered => p.steps.push(s),
            Mark::Bullet => match p.steps.last_mut() {
                Some(last) => last.push_str(&format!("\n- {s}")),
                None => p.notes.push(format!("Note: {}", one_line(&s))),
            },
            Mark::After(n) => p.notes.push(format!("Note: after step {n}: {}", one_line(&s))),
            Mark::Remove(n) => p.notes.push(format!("Note: remove step {n}")),
            Mark::Name | Mark::Steps => p.notes.push(format!("Note: {}", one_line(&s))),
        }
    }
    (!p.name.is_empty() && !p.steps.is_empty()).then_some(p)
}

impl Playbook {
    /// The stored text. `parse(render(p)) == p`.
    pub fn render(&self) -> String {
        self.render_with(|_| None)
    }

    /// `render`, with a note after the steps that have one (by index).
    fn render_with(&self, note: impl Fn(usize) -> Option<String>) -> String {
        let mut s = format!("{HEAD}{}", self.name);
        for (label, v) in [("When", &self.when), ("Not when", &self.not_when)] {
            if !v.is_empty() {
                s.push_str(&format!("\n{label}: {v}"));
            }
        }
        for n in &self.notes {
            s.push_str(&format!("\n{n}"));
        }
        for (i, st) in self.steps.iter().enumerate() {
            s.push_str(&format!("\n{}. {}", i + 1, st.replace('\n', "\n   ")));
            if let Some(n) = note(i) {
                s.push_str(&format!(" ({n})"));
            }
        }
        if !self.check.is_empty() {
            s.push_str(&format!("\nCheck: {}", self.check));
        }
        s
    }
}

/// What a playbook is searched by: its name and when to use it.
pub fn trigger(text: &str) -> String {
    match parse(text) {
        Some(p) if !p.when.is_empty() => format!("{}. {}", p.name.trim_end_matches('.'), p.when),
        Some(p) => p.name,
        None => text.lines().next().unwrap_or_default().trim_start_matches(HEAD).to_string(),
    }
}

/// The name, for lists and pointers.
pub fn name(text: &str) -> String {
    parse(text).map_or_else(|| trigger(text), |p| p.name)
}

/// A name as it is compared: "Release the  CLI." is "release the CLI", but
/// "the C++ client" is not "the C# client".
fn spoken(name: &str) -> String {
    // Lowercase and without its punctuation a secret is not recognised.
    let name = secrets::redact(name).0.replace(secrets::MASK, "redacted").to_lowercase();
    let name = name.replace('-', " ").replace(['`', '"', '\''], "");
    one_line(name.trim_end_matches(['.', ':', '!', ' ']))
}

/// "playbook.release-the-cli"; with a number of its own (`exact`) where the
/// words alone don't tell the name: "playbook.release-the-c-client-5b0c1d2e".
/// The same on every machine, since a team's playbooks meet by their keys.
fn key_for(name: &str, exact: bool) -> String {
    let name = spoken(name);
    let slug: Vec<&str> = name.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).collect();
    let mut key = format!("{PREFIX}{}", slug.join("-"));
    if exact || slug.is_empty() || name.contains(|c: char| !(c.is_alphanumeric() || c == ' ')) {
        // FNV-1a
        let hash = name.bytes().fold(0x811c_9dc5_u32, |h, b| (h ^ u32::from(b)).wrapping_mul(0x0100_0193));
        key.push_str(&format!("{}{hash:08x}", if slug.is_empty() { "" } else { "-" }));
    }
    key
}

/// The key of a new playbook: one that no other has.
fn new_key(e: &Engine, ns: &str, name: &str) -> Result<String> {
    let key = key_for(name, false);
    Ok(if under(e, ns, &key)?.is_some() { key_for(name, true) } else { key })
}

// ------------------------------------------------------------------- checks

/// Words that say nothing about when to use a playbook.
#[rustfmt::skip]
const VAGUE: &[&str] = &[
    "need", "needed", "necessary", "required", "appropriate", "applicable", "relevant", "asked", "ask", "asks",
    "user", "want", "wants", "use", "using", "used", "task", "thing", "things", "stuff", "work", "always",
    "anytime", "whenever", "something", "similar", "procedure", "process", "steps", "playbook", "project", "time",
];

/// Whether a step says exactly what to do: a command in backticks, a file, a
/// script or an identifier.
fn concrete(step: &str) -> bool {
    let quoted = step.split('`').skip(1).step_by(2).any(|q| q.trim().len() > 1);
    let m = stale::mentions(step);
    quoted || step.contains("```") || !(m.paths.is_empty() && m.commands.is_empty() && m.symbols.is_empty())
}

/// Why a playbook would not help the agent that finds it, if so.
fn problem(p: &Playbook) -> Option<String> {
    let says = |s: &str| text::words(s).iter().any(|(w, _)| !VAGUE.contains(&w.as_str()));
    if !says(&p.when) {
        return Some(
            "no usable When: line. Recall matches it, so write the situations and the words someone \
             would ask with (\"ship, publish or tag a new version\")"
                .into(),
        );
    }
    if p.steps.iter().any(|s| s.trim().is_empty()) {
        return Some("one of its steps is empty".into());
    }
    if p.steps.len() < 2 {
        return Some("it has one step: save it as a plain memory instead".into());
    }
    if !p.steps.iter().any(|s| concrete(s)) {
        return Some("no step names an exact command (in backticks), script or file".into());
    }
    if p.steps.len() > MAX_STEPS || p.render().chars().count() > MAX_CHARS {
        return Some(format!(
            "it is too long (at most {MAX_STEPS} steps and {MAX_CHARS} characters): keep the commands, or \
             put the detail in a script or document and name that"
        ));
    }
    None
}

// -------------------------------------------------------------------- edits

/// `old` with the changes `text` asks for, and what changed: "3. ..."
/// replaces step 3 (or adds it, right after the last), "After step 3: ..."
/// inserts, "Remove step 3" removes, and "When: ...", "Not when: ..." and
/// "Check: ..." replace those lines. None when `text` is none of these.
fn edit(old: &Playbook, text: &str) -> Option<Result<(Playbook, Vec<String>)>> {
    let parts = parts(text)?;
    if parts.iter().any(|(m, _)| matches!(m, Mark::Name | Mark::Bullet | Mark::Steps)) {
        return None;
    }
    Some(apply(old, parts))
}

fn apply(old: &Playbook, parts: Vec<(Mark, String)>) -> Result<(Playbook, Vec<String>)> {
    let mut p = old.clone();
    let n = old.steps.len();
    // Numbers mean the old playbook's steps, whatever else changes with
    // them: each step with what is added after it.
    let mut first: Vec<String> = Vec::new();
    let mut at: Vec<(Option<String>, Vec<String>)> =
        old.steps.iter().map(|s| (Some(s.clone()), vec![])).collect();
    let mut said = Vec::new();
    for (m, s) in parts {
        if s.trim().is_empty() && !matches!(m, Mark::Remove(_) | Mark::NotWhen) {
            bail!("an empty line: say what it should be, or \"Remove step N\"");
        }
        match m {
            Mark::Step(i) if (1..=n).contains(&i) => {
                at[i - 1].0 = Some(s);
                said.push(format!("step {i} changed"));
            }
            Mark::Step(i) if i == at.len() + 1 => {
                at.push((Some(s), vec![]));
                said.push(format!("step {i} added"));
            }
            Mark::After(i) if i <= n => {
                if i == 0 { &mut first } else { &mut at[i - 1].1 }.push(s);
                said.push(format!("a step added after step {i}"));
            }
            Mark::Remove(i) if (1..=n).contains(&i) => {
                at[i - 1].0 = None;
                said.push(format!("step {i} removed"));
            }
            Mark::Step(i) | Mark::After(i) | Mark::Remove(i) => {
                bail!("there is no step {i}: the playbook has {n}")
            }
            Mark::When => {
                p.when = one_line(&s);
                said.push("When changed".into());
            }
            Mark::NotWhen => {
                p.not_when = one_line(&s);
                said.push("Not when changed".into());
            }
            Mark::Check => {
                p.check = one_line(&s);
                said.push("Check changed".into());
            }
            _ => {
                p.notes.push(one_line(&s));
                said.push("a note added".into());
            }
        }
    }
    p.steps =
        first.into_iter().chain(at.into_iter().flat_map(|(s, more)| s.into_iter().chain(more))).collect();
    Ok((p, said))
}

/// Steps of `old` that `new` has nothing like: what a full rewrite lost.
fn lost(old: &Playbook, new: &Playbook) -> Vec<String> {
    let set = |s: &str| -> HashSet<String> { text::terms(s).into_iter().collect() };
    let news: Vec<HashSet<String>> = new.steps.iter().map(|s| set(s)).collect();
    old.steps
        .iter()
        .enumerate()
        .filter(|(_, s)| {
            let a = set(s);
            // Over half of its words, in one step of the new version.
            !new.steps.contains(s) && !news.iter().any(|b| 2 * a.intersection(b).count() > a.len())
        })
        .map(|(i, s)| format!("{}. {}", i + 1, one_line(s)))
        .collect()
}

// ------------------------------------------------------------------- saving

/// A saved playbook, and what to tell the agent about it.
#[derive(Debug)]
pub struct Saved {
    pub outcome: RememberOutcome,
    pub note: String,
    /// The version it takes the place of, and the commands `note` asks for.
    pub old: Option<i64>,
    pub asks: Vec<String>,
}

/// Whether `remember` was given something for `save`: a playbook, or
/// anything that would replace one.
pub fn handles(e: &Engine, ns: &str, text: &str, key: Option<&str>, replaces: Option<i64>) -> Result<bool> {
    let first = text.trim_start().lines().next().unwrap_or_default();
    Ok(matches!(mark(first), Some((Mark::Name, _))) || target(e, ns, key, replaces)?.is_some())
}

/// The live playbook that `replaces`, or else `key`, names.
fn target(e: &Engine, ns: &str, key: Option<&str>, replaces: Option<i64>) -> Result<Option<Memory>> {
    if let Some(id) = replaces
        && let Some(m) = e.live_playbooks(ns)?.into_iter().find(|m| m.id == id)
    {
        return Ok(Some(m));
    }
    match key.map(str::trim).filter(|k| k.starts_with(PREFIX)) {
        Some(k) => under(e, ns, k),
        None => Ok(None),
    }
}

fn under(e: &Engine, ns: &str, key: &str) -> Result<Option<Memory>> {
    Ok(e.live_playbooks(ns)?.into_iter().find(|m| m.key.as_deref() == Some(key)))
}

fn full_key(k: &str) -> String {
    if k.starts_with(PREFIX) { k.to_string() } else { format!("{PREFIX}{k}") }
}

/// Save a new playbook, a new version of one, or a change to some of its
/// steps. The old version stays in the database as history.
///
/// `heard` is what the user said in the session this comes from, when hooks
/// told hippo. A playbook in the user's words is tagged so, and a session
/// in which they said nothing of the kind can't change it: a run that went
/// another way is no reason to forget what they taught.
#[allow(clippy::too_many_arguments)]
pub fn save(
    e: &mut Engine,
    ns: &str,
    text_in: &str,
    key: Option<&str>,
    tags: &[String],
    replaces: Option<i64>,
    expiry: &Expiry,
    heard: Option<&Heard>,
) -> Result<Saved> {
    // One transaction from reading the old version to saving the new one: a
    // step another agent changes at the same moment is not lost.
    let names = crate::engine::indexes_of(ns);
    e.write(&names, |e| save_in(e, ns, text_in, key, tags, replaces, expiry, heard))
}

#[allow(clippy::too_many_arguments)]
fn save_in(
    e: &mut Engine,
    ns: &str,
    text_in: &str,
    key: Option<&str>,
    tags: &[String],
    replaces: Option<i64>,
    expiry: &Expiry,
    heard: Option<&Heard>,
) -> Result<Saved> {
    // Before it is taken apart: a value over two lines is not recognised in one.
    let (masked, kinds) = secrets::redact(text_in);
    let text_in = masked.as_str();
    let key = key.map(str::trim).filter(|k| !k.is_empty());
    let named = target(e, ns, key, replaces)?;
    let mut note = String::new();
    let (new, old) = match parse(text_in) {
        Some(p) => {
            if let Some(why) = problem(&p) {
                bail!("playbook not saved: {why}. Form:\n{FORM}");
            }
            // The same name again is a new version of it.
            let old = match named {
                Some(m) => Some(m),
                None => match key {
                    Some(k) => under(e, ns, &full_key(k))?,
                    None => {
                        e.live_playbooks(ns)?.into_iter().find(|m| spoken(&name(&m.text)) == spoken(&p.name))
                    }
                },
            };
            let gone = old.as_ref().and_then(|m| parse(&m.text)).map(|o| lost(&o, &p)).unwrap_or_default();
            if !gone.is_empty() {
                note = format!(
                    "\nsteps of the old version that this one lacks:\n{}\n(to put one back: replaces=<this id>, \
                     text \"After step N: ...\")",
                    gone.join("\n")
                );
            }
            (p, old)
        }
        None => {
            let Some(m) = named else {
                if let Some(id) = replaces {
                    return Err(e.not_live(ns, id));
                }
                bail!("playbook not saved: it needs numbered steps. Form:\n{FORM}");
            };
            let Some(changed) = parse(&m.text).and_then(|o| edit(&o, text_in)) else {
                bail!(
                    "#{0} is a playbook, and this text would replace all of it. To change one step send \
                     \"3. <new step>\" (or \"After step 3: ...\", \"Remove step 3\", \"When: ...\", \"Check: \
                     ...\"), or forget #{0} first",
                    m.id
                );
            };
            let (p, said) = changed?;
            if let Some(why) = problem(&p) {
                bail!("playbook not changed: {why}");
            }
            note = format!(" ({}; {} steps now, the rest as before)", said.join(", "), p.steps.len());
            (p, Some(m))
        }
    };
    if let Some(h) = heard.filter(|h| !h.replied) {
        let taught = |m: &Memory| m.tags.iter().any(|t| t == TAUGHT);
        let text = new.render();
        let rival = match &old {
            Some(m) => Some(m.clone()).filter(|m| {
                taught(m) && !asked_for(h.turns, m, &new) && !only_adds(&m.text, &new, &(h.asked)(m.id))
            }),
            None => e.live_playbooks(ns)?.into_iter().find(|m| {
                taught(m) && same_steps(&m.text, &text) && !routine::said_by_user(h.turns, &new.steps)
            }),
        };
        if let Some(m) = rival {
            return Err(Held(m.id, name(&m.text)).into());
        }
    }
    // A new version keeps the key, so forgetting by key takes all of them.
    let given = key;
    let key = match (old.as_ref().and_then(|m| m.key.clone()), key) {
        (Some(k), _) => k,
        (None, Some(k)) => full_key(k),
        (None, None) => new_key(e, ns, &new.name)?,
    };
    // Whose steps they are is not for the caller to say.
    let whose = |t: &String| t == TAUGHT || t == UNGUIDED;
    let had = old.as_ref().map(|m| m.tags.clone()).unwrap_or_default();
    let mut tags: Vec<String> = tags.iter().filter(|t| !whose(t)).cloned().collect();
    if tags.is_empty() {
        tags = had;
    } else {
        tags.extend(had.into_iter().filter(whose));
    }
    if let Some(h) = heard {
        if routine::said_by_user(h.turns, &new.steps) {
            tags.retain(|t| t != UNGUIDED && t != TAUGHT);
            tags.push(TAUGHT.into());
        } else if old.is_none() {
            tags.push(UNGUIDED.into());
        }
    }
    // What `replaces` names goes too when it is not a version of this one.
    let replaces = replaces.or(old.as_ref().map(|m| m.id));
    let mut outcome = e.remember_until(ns, &new.render(), Some(&key), &tags, replaces, expiry)?;
    for k in kinds {
        if !outcome.redacted.contains(&k) {
            outcome.redacted.push(k);
        }
    }
    if let (Some(m), None) = (&old, outcome.duplicate_of) {
        keep_marks(e.conn(), m, outcome.id, &new);
    }
    let id = outcome.duplicate_of.unwrap_or(outcome.id);
    if let Some(k) = given.filter(|k| *k != key) {
        // The value a plain memory has under the key it was given: replaced
        // as any key's is, but by an expiring one.
        for m in e.list(ns, usize::MAX, Some(k))?.into_iter().filter(|m| m.key.as_deref() == Some(k)) {
            if (expiry.is_never() || !e.expiry_of(m.id)?.is_never()) && e.supersede(ns, m.id, id)? {
                outcome.superseded.push(m.id);
            }
        }
        note.push_str(&format!("\n(its key is {key})"));
    }
    // It is still asked for by the same words; cues given now replace these.
    if let Some(m) = old.as_ref().filter(|m| m.id != id) {
        e.set_cues(&[(id, outcome.cues(e.cues_of(m.id)?))])?;
    }
    // A new version is as unfinished as the old one until it has the steps.
    if let Some(m) = old.as_ref().filter(|m| m.id != id) {
        let left = routine::after_known(&went_on(e.conn(), m.id), &new.render());
        set_went_on(e, id, &left, went_on_surely(e.conn(), m.id))?;
    }
    // What the user had it run in this session and this doesn't have.
    let missing = heard
        .and_then(|h| routine::taught(h.turns))
        .filter(|t| t.is_in(&new.render()))
        .map(|t| t.missing(&new.render()))
        .unwrap_or_default();
    if !missing.is_empty() {
        let l: Vec<String> = missing.iter().map(|c| format!("`{c}`")).collect();
        note.push_str(&format!(
            "\n(the user also had you run, in this session, what it has no step for: {}. If that belongs to it, send \
             \"After step N: <step>\" or \"{}. <step>\" with replaces={id})",
            l.join(", "),
            new.steps.len() + 1
        ));
    }
    let local: Vec<String> =
        (1..).zip(&new.steps).filter(|(_, s)| only_here(s)).map(|(i, _)| i.to_string()).collect();
    if !local.is_empty() {
        note.push_str(&format!(
            "\n(step {} has an absolute path of this machine, or only checks that a tool exists; send \"N. <step>\" \
             with a path from the project's root, or \"Remove step N\", with replaces={id})",
            local.join(", ")
        ));
    }
    if old.is_none() && outcome.duplicate_of.is_none() {
        if new.check.is_empty() {
            note.push_str(&format!(
                "\n(it has no Check: line; if you saw how to tell it worked, send only that line with replaces={})",
                outcome.id
            ));
        }
        if !new.not_when.is_empty() {
            note.push_str(&format!(
                "\n(Not when: is for a limit the user stated or a failure you saw; if this one is a guess, send \
                 \"Remove Not when\" with replaces={})",
                outcome.id
            ));
        }
    }
    Ok(Saved { outcome, note, old: old.map(|m| m.id), asks: missing })
}

/// What an unchanged step of `old` named and the repository no longer has
/// stays marked in `id`, a new version of it.
pub fn keep_marks(conn: &Connection, old: &Memory, id: i64, new: &Playbook) {
    let kept = |s: &String| new.steps.contains(s) || *s == new.check;
    let kept: Vec<String> = parse(&old.text)
        .map(|o| o.steps.into_iter().chain([o.check]).filter(kept).collect())
        .unwrap_or_default();
    let _ = stale::inherit(conn, old.id, id, &kept);
}

/// Whether a step holds only on the machine it was saved on, or is no step.
fn only_here(step: &str) -> bool {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(
            r"[/\\](?:Users|home)[/\\][^/\\\s<$]+[/\\]|/private/(?:tmp|var)/|/var/folders/|\bcommand -v |^`?which \S+`?$",
        )
        .expect("a valid pattern")
    })
    .is_match(step)
}

/// What the user said in the session a playbook is saved from.
pub struct Heard<'a> {
    pub turns: &'a [routine::Turn],
    /// The user has typed something since a change was held back.
    pub replied: bool,
    /// The commands hippo asked for, in this session, as steps of the
    /// playbook with this id.
    pub asked: &'a dyn Fn(i64) -> Vec<String>,
}

/// A change to a playbook the user taught, in a session where they said
/// nothing of it.
#[derive(Debug)]
pub struct Held(pub i64, pub String);

impl std::error::Error for Held {}

impl std::fmt::Display for Held {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(
            f,
            "not saved: the user taught playbook #{0} \"{1}\", and nothing they said in this session changes it. \
             Tell them what you would change; after their answer, send this again if they agree. If a step failed \
             or went another way, that can be saved as a plain memory.",
            self.0, self.1
        )
    }
}

/// Whether `new` is `old` with nothing but steps that do what hippo `asked`
/// for: it must not ask for a step and then refuse it because the user had
/// another word for it ("let them through again" for `apiron unmute`).
fn only_adds(old: &str, new: &Playbook, asked: &[String]) -> bool {
    let Some(o) = parse(old).filter(|_| !asked.is_empty()) else { return false };
    let mut left = o.steps.iter().peekable();
    let mut added = 0;
    for s in &new.steps {
        if left.next_if(|l| *l == s).is_none() {
            if !routine::only_asked(s, asked) {
                return false;
            }
            added += 1;
        }
    }
    left.next().is_none() && added > 0
}

/// Whether the user's words in the session ask for what `new` changes in
/// the playbook `old`: over half of the changed steps have a new or dropped
/// word they said. Filling in or leaving out numbers changes nothing.
fn asked_for(turns: &[routine::Turn], old: &Memory, new: &Playbook) -> bool {
    let Some(o) = parse(&old.text) else { return true };
    let words = |s: &str| -> HashSet<String> {
        text::terms(s).into_iter().filter(|w| !w.contains(|c: char| c.is_ascii_digit())).collect()
    };
    let all = |p: &Playbook| -> HashSet<String> { p.steps.iter().flat_map(|s| words(s)).collect() };
    let (was, is) = (all(&o), all(new));
    let said: HashSet<String> = turns.iter().flat_map(|t| words(&t.said)).collect();
    let (mut changed, mut asked) = (0, 0);
    for (a, b, other) in [(&o.steps, &new.steps, &is), (&new.steps, &o.steps, &was)] {
        for s in a.iter().filter(|s| !b.contains(s)) {
            let w = words(s);
            let own: Vec<&String> = w.iter().filter(|w| !other.contains(*w)).collect();
            if !own.is_empty() {
                changed += 1;
                asked += usize::from(own.iter().any(|w| said.contains(*w)));
            }
        }
    }
    if changed == 0 {
        // The same words: another order, or numbers.
        let labels = |p: &Playbook| -> Vec<HashSet<String>> { p.steps.iter().map(|s| words(s)).collect() };
        return labels(&o) == labels(new) || routine::said_by_user(turns, &new.steps);
    }
    2 * asked >= changed
}

/// Whether a plain memory being saved looks like a procedure without the
/// form: three numbered steps or more.
pub fn looks_like_steps(text: &str) -> bool {
    let flat = format!(" {}", one_line(text));
    [1, 2, 3].iter().all(|n| flat.contains(&format!(" {n}. ")) || flat.contains(&format!(" {n}) ")))
}

// ------------------------------------------------------------------- asking

/// Openings of a question that wants a fact, not a way of doing something.
#[rustfmt::skip]
const FACT_STARTS: &[&str] = &[
    "who", "whose", "whom", "who's", "when", "where", "where's", "which", "why", "what", "whats", "what's", "is",
    "are", "was", "were", "did", "does", "has", "have", "had", "am", "isn't", "aren't", "doesn't", "didn't",
];
/// "How" that counts or measures.
const HOW_MUCH: &[&str] = &["many", "much", "long", "often", "old", "big", "large", "far", "fast", "come"];
/// Ways of asking for a procedure, whatever the sentence starts with.
#[rustfmt::skip]
const PROCEDURE: &[&str] = &[
    "how do", "how to", "how can", "how should", "how would", "how did we", "how are we supposed", "steps",
    "process", "procedure", "runbook", "playbook", "checklist", "walk me through", "walk through", "the way to",
    "do i run", "do we run", "should i run", "do i do", "do we do", "should i do", "commands", "the right order",
    "instructions for",
];
/// What a request opens with before it says what to do.
#[rustfmt::skip]
const FILLER: &[&str] = &[
    "hey", "hi", "ok", "okay", "so", "and", "now", "then", "also", "please", "pls", "well", "alright", "right",
    "great", "thanks", "cool", "perfect", "good", "yes", "yeah", "next",
];

/// Whether a prompt may want a procedure: a request to do something ("ship
/// it", "add a column to users") or a question about how ("what are the
/// steps to roll back?"), not one about a fact ("which port does staging
/// use?", "when did we last release?").
pub fn asks(query: &str) -> bool {
    let q = query.to_lowercase().replace('\u{2019}', "'");
    let words: Vec<&str> =
        q.split(|c: char| !(c.is_alphanumeric() || c == '\'')).filter(|w| !w.is_empty()).collect();
    let joined = format!(" {} ", words.join(" "));
    if PROCEDURE.iter().any(|p| joined.contains(&format!(" {p} "))) {
        return true;
    }
    let mut w = words.iter().copied().skip_while(|w| FILLER.contains(w));
    match (w.next(), w.next()) {
        (None, _) => false,
        (Some("how"), Some(n)) => !HOW_MUCH.contains(&n),
        // "Do we use pnpm?", not "do the release".
        (Some("do"), Some("we" | "you" | "i" | "they" | "our" | "users")) => false,
        (Some(first), _) => !FACT_STARTS.contains(&first),
    }
}

/// What is done, in families of words for the same kind of action; a verb in
/// two families fits either.
#[rustfmt::skip]
const ACTIONS: &[&[&str]] = &[
    &["add", "create", "introduce", "onboard", "give", "grant", "enable", "connect", "invite", "provision", "make", "register"],
    &["remove", "delete", "drop", "revoke", "offboard", "erase", "disable", "destroy", "clean", "kill", "disconnect", "archive", "purge", "forget", "decommission", "retire", "tear down"],
    &["release", "publish", "ship", "cut", "tag", "deploy", "roll out", "rollout", "promote"],
    &["roll back", "rollback", "revert", "undo", "go back"],
    &["upgrade", "bump", "update"],
    &["downgrade", "pin"],
    &["move", "relocate", "transfer", "rename"],
    &["restore", "recover", "import", "load"],
    &["export", "back up", "backup", "download", "dump"],
    &["rotate", "renew", "replace"],
    &["regenerate", "generate", "rebuild", "recompute", "backfill"],
    &["pause", "stop", "suspend"],
    &["rerun", "retry", "restart", "resume", "replay"],
];

/// Whether a request may be for the action a trigger is about: false when
/// both name one and none is the same ("offboard a developer" and the
/// playbook for onboarding one). Search scores such a pair high, since
/// everything else in them matches.
pub fn same_action(query: &str, trigger: &str) -> bool {
    let families = |t: &str| -> HashSet<usize> {
        let words: Vec<String> = t
            .to_lowercase()
            .split(|c: char| !c.is_alphanumeric())
            .filter(|w| !w.is_empty())
            .map(str::to_string)
            .collect();
        let is = |w: &str, v: &str| {
            let stem = v.trim_end_matches('e');
            // "deploys", "released", "tagging", "dropped"
            w == v
                || w.strip_prefix(stem).is_some_and(|r| {
                    let r = r.trim_start_matches(v.chars().last().unwrap_or(' '));
                    matches!(r, "s" | "es" | "ed" | "ing" | "d")
                })
        };
        let has = |v: &str| match v.split_once(' ') {
            Some((a, b)) => words.windows(2).any(|w| is(&w[0], a) && w[1] == b),
            None => words.iter().any(|w| is(w, v)),
        };
        (0..ACTIONS.len()).filter(|&i| ACTIONS[i].iter().any(|v| has(v))).collect()
    };
    let (q, t) = (families(query), families(trigger));
    q.is_empty() || t.is_empty() || !q.is_disjoint(&t)
}

/// "#12": the memory with that id (a pointer's way to the whole playbook).
pub fn by_id(query: &str) -> Option<i64> {
    query.trim().strip_prefix('#')?.parse().ok()
}

// ------------------------------------------------------------------ showing

/// One line instead of the steps, saying how to get them.
pub fn pointer(m: &Memory) -> String {
    let n = parse(&m.text).map_or(0, |p| p.steps.len());
    // Its name is shown, and its steps are marked when they are read.
    let mark = crate::inject::mark(m);
    format!(
        "{mark}#{0} {HEAD}{1} ({n} steps, not shown; recall \"#{0}\" returns them all)",
        m.id,
        name(&m.text)
    )
}

/// The whole playbook as the agent sees it, with a mark on each step whose
/// files, scripts or tools changed; `extra` goes after the name.
pub fn full(e: &Engine, m: &Memory, extra: &str) -> String {
    let extra = if extra.is_empty() { String::new() } else { format!(" ({extra})") };
    let Some(p) = parse(&m.text) else { return format!("#{} {}{extra}", m.id, m.text) };
    let mut fields = p.steps.clone();
    fields.push(p.check.clone());
    let mut marks = stale::by_step(e.conn(), m.id, &fields, e.code.as_ref());
    for (i, n) in newer::notes(e, m) {
        let mark = marks.remove(&i).map_or_else(|| n.clone(), |s| format!("{s}; {n}"));
        marks.insert(i, mark);
    }
    let body = p.render_with(|i| marks.get(&i).cloned());
    let (head, rest) = body.split_once('\n').unwrap_or((&body, ""));
    let check = marks.get(&p.steps.len()).map(|n| format!(" ({n})")).unwrap_or_default();
    let date = crate::mcp::date(m.created_at);
    let origin = match () {
        _ if m.tags.iter().any(|t| t == TAUGHT) => ", as the user taught it",
        _ if m.tags.iter().any(|t| t == UNGUIDED) => ", from a run nobody directed: the order may be chance",
        _ => "",
    };
    let more = went_on(e.conn(), m.id);
    let (unfinished, more) = if more.is_empty() {
        ("", String::new())
    } else {
        let l: Vec<String> = more.iter().map(|c| format!("`{c}`")).collect();
        let sure = went_on_surely(e.conn(), m.id);
        let s = if sure {
            format!(
                "\nINCOMPLETE: when the user directed this, they went on after step {} with {}. Those steps were never \
             saved. Don't report the procedure as done without them: do them too, or ask.",
                p.steps.len(),
                l.join(", then ")
            )
        } else {
            format!(
                "\nMAY BE INCOMPLETE: in the session it was saved in, this ran after step {}: {}. Nobody said whether \
             that belongs to it. If the task is not done without it, do it too; either way tell the user.",
                p.steps.len(),
                l.join(", then ")
            )
        };
        (if sure { "; incomplete, see the end" } else { "; may be incomplete, see the end" }, s)
    };
    format!("#{} {head} ({date}{origin}{unfinished}){extra}\n{rest}{check}{more}", m.id)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn printing_is_no_step_a_playbook_lacks() {
        let mut e = crate::engine::Engine::in_memory(None).unwrap();
        let id = e.remember("shop", "The shop ships with relctl", None, &[], None).unwrap().id;
        let own = |v: &[&str]| v.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        set_went_on(&e, id, &own(&["echo \"rc=$?\"", "else echo failed"]), true).unwrap();
        assert!(went_on(e.conn(), id).is_empty());
        set_went_on(&e, id, &own(&["echo ok", "relctl tag 2", "printf done"]), true).unwrap();
        assert_eq!(went_on(e.conn(), id), ["relctl tag 2"]);
    }

    const RELEASE: &str = "Playbook: release the CLI\nWhen: ship, publish or tag a new version\n\
        1. Bump the version in Cargo.toml\n2. `cargo test`\n3. `git tag vX && git push --tags`\n\
        Check: `gh release view vX`\nNot when: hotfixes";

    #[test]
    fn a_secret_in_a_name_is_not_in_the_key() {
        let k = key_for(&format!("release with ghp_{}", "aB3dE5fG7hJ9kL1mN3pQ5rS7tU9vW1xYz2A4"), false);
        assert_eq!(k, "playbook.release-with-redacted");
    }

    #[test]
    fn reads_the_form_and_its_variants() {
        let p = parse(RELEASE).unwrap();
        assert_eq!((p.name.as_str(), p.steps.len()), ("release the CLI", 3));
        assert_eq!(p.not_when, "hotfixes");
        assert_eq!(parse(&p.render()).unwrap(), p);
        let md = "## Playbook: release the CLI\n**When:** ship, publish or tag a new version\n\n### Steps\n\
            1) Bump the version in Cargo.toml\n2) `cargo test`\n3) `git tag vX && git push --tags`\n\n\
            **Check:** `gh release view vX`\n**Not when:** hotfixes";
        assert_eq!(parse(md).unwrap(), p);
        assert_eq!(parse(&RELEASE.replace('\n', " ")).unwrap(), p);
        assert_eq!(parse(&RELEASE.replace('\n', "\\n")).unwrap(), p);
    }

    #[test]
    fn keeps_every_line_of_a_step() {
        let t = "Playbook: x\nWhen: restoring a backup\nPrerequisites: be on the VPN\n1. Dump:\n```\n1. not a step\n\
            Check: not a label\n    indented\n```\n   - keep the file\n2. Load it";
        let p = parse(t).unwrap();
        assert_eq!(p.steps.len(), 2);
        assert!(p.steps[0].contains("1. not a step\nCheck: not a label"), "{:?}", p.steps);
        assert!(p.steps[0].contains("- keep the file"));
        assert_eq!(p.notes, vec!["Prerequisites: be on the VPN"]);
        assert_eq!(parse(&p.render()).unwrap(), parse(&parse(&p.render()).unwrap().render()).unwrap());
        assert_eq!(parse(&p.render()).unwrap().steps.len(), 2);
    }

    #[test]
    fn a_code_block_ends_where_its_fence_does() {
        let tail = "3. `./db seed`\n4. `./db index`\nCheck: ok";
        for step in [
            "2.\n```sh\n./db create\n```",
            "2. ```sh\n./db create\n```",
            "2. ```sh\n   ./db create\n   ```",
            "2. Run ```\n   ./db create\n   ```",
            "2. Run ```./db create```",
            // Never closed: no reason to lose the steps after it.
            "2. ```sh\n   ./db create",
            "2. Look for a ``` marker with `./db create`",
        ] {
            let t =
                format!("Playbook: set up the db\nWhen: create the database\n1. `make up`\n{step}\n{tail}");
            let p = parse(&t).unwrap();
            assert_eq!((p.steps.len(), p.check.as_str()), (4, "ok"), "{step}: {p:?}");
            assert!(p.steps[1].contains("./db create"), "{p:?}");
            assert_eq!(parse(&p.render()).unwrap(), p, "{step}");
        }
    }

    #[test]
    fn a_literal_backslash_n_is_no_line_break() {
        let p = parse(
            r#"Playbook: build the app When: build the windows app 1. `cd C:\work\new` 2. `printf "a\nb" > conf` 3. run C:\new\nsis Check: `dir C:\new`"#,
        )
        .unwrap();
        assert_eq!(p.steps, [r"`cd C:\work\new`", r#"`printf "a\nb" > conf`"#, r"run C:\new\nsis"]);
        assert_eq!(p.check, r"`dir C:\new`");
        // Spelled out between the lines, literal within a command.
        let p = parse(r"Playbook: x\nWhen: refresh the conf\n1. `printf 'a\nb' > conf`\n2. `appctl reload`")
            .unwrap();
        assert_eq!(p.steps, [r"`printf 'a\nb' > conf`", "`appctl reload`"]);
    }

    #[test]
    fn names_that_differ_in_punctuation_are_other_playbooks() {
        let mut e = Engine::in_memory(None).unwrap();
        let of = |name: &str, step: &str| {
            format!("Playbook: {name}\nWhen: ship the client\n1. `make {step}`\n2. `make publish`")
        };
        let names = [
            "release the C client",
            "release the C++ client",
            "release the C# client",
            "\u{1f680}",
            "\u{1f389}",
        ];
        for n in names {
            let s = put(&mut e, &of(n, "x"), None).unwrap();
            assert!(s.outcome.superseded.is_empty(), "{n}");
        }
        for n in ["Release the  C++ client.", "release the C client", "\u{1f389}"] {
            assert_eq!(put(&mut e, &of(n, "y"), None).unwrap().outcome.superseded.len(), 1, "{n}");
        }
        assert_eq!(e.live_playbooks("p").unwrap().len(), names.len());
        // Saved before names were told apart: a later version replaces its own.
        let mut e = Engine::in_memory(None).unwrap();
        let old = e
            .remember(
                "p",
                &of("release the C++ client", "x"),
                Some("playbook.release-the-c-client"),
                &[],
                None,
            )
            .unwrap()
            .id;
        for n in ["release the C# client", "release the C client"] {
            assert!(put(&mut e, &of(n, "x"), None).unwrap().outcome.superseded.is_empty(), "{n}");
        }
        let s = put(&mut e, &of("release the C++ client", "y"), None).unwrap();
        assert_eq!(s.outcome.superseded, vec![old]);
        assert_eq!(e.live_playbooks("p").unwrap().len(), 3);
    }

    #[test]
    fn tags_neither_take_nor_give_the_users_word() {
        let mut e = Engine::in_memory(None).unwrap();
        let own = |v: &[&str]| v.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        let tags = |e: &Engine| e.live_playbooks("p").unwrap()[0].tags.clone();
        let with = |e: &mut Engine, t: &str, tags: &[&str], replaces| {
            save(e, "p", t, None, &own(tags), replaces, &Expiry::never(), None).unwrap().outcome.id
        };
        let a = with(&mut e, RELEASE, &["taught", "ci"], None);
        assert_eq!(tags(&e), ["ci"], "an agent can't say that the user did");
        e.remember("p", &e.get(a).unwrap().text, Some("playbook.x"), &own(&["taught"]), Some(a)).unwrap();
        let b = e.live_playbooks("p").unwrap()[0].id;
        let c = with(&mut e, "2. `cargo test --release`", &["release"], Some(b));
        assert_eq!(tags(&e), ["release", "taught"]);
        with(&mut e, "2. `cargo test --all`", &["unguided"], Some(c));
        assert_eq!(tags(&e), ["release", "taught"]);
    }

    #[test]
    fn a_playbook_under_a_notes_key_replaces_it() {
        let mut e = Engine::in_memory(None).unwrap();
        let n = e.remember("p", "Release: bump, tag, publish", Some("release.steps"), &[], None).unwrap().id;
        let s = save(&mut e, "p", RELEASE, Some("release.steps"), &[], None, &Expiry::never(), None).unwrap();
        assert_eq!(s.outcome.superseded, vec![n]);
        assert!(s.note.contains("playbook.release.steps"), "{}", s.note);
        assert_eq!(e.list("p", 10, None).unwrap().len(), 1);
        // An expiring one leaves a permanent note alone.
        let mut e = Engine::in_memory(None).unwrap();
        e.remember("p", "Release: bump, tag, publish", Some("release.steps"), &[], None).unwrap();
        let week = Expiry::parse("7d", None, e.clock()).unwrap();
        let s = save(&mut e, "p", RELEASE, Some("release.steps"), &[], None, &week, None).unwrap();
        assert!(s.outcome.superseded.is_empty());
        assert_eq!(e.list("p", 10, None).unwrap().len(), 2);
    }

    #[test]
    fn plain_text_is_not_a_playbook() {
        for t in ["We release on Fridays", "The playbook for incidents is in docs/", "Playbook: nothing else"]
        {
            assert!(parse(t).is_none(), "{t}");
        }
    }

    fn put(e: &mut Engine, t: &str, replaces: Option<i64>) -> Result<Saved> {
        save(e, "p", t, None, &[], replaces, &Expiry::never(), None)
    }

    #[test]
    fn vague_playbooks_are_refused() {
        let mut e = Engine::in_memory(None).unwrap();
        for (t, why) in [
            ("Playbook: release\n1. `cargo test`\n2. `cargo publish`", "When"),
            ("Playbook: release\nWhen: needed\n1. `cargo test`\n2. `cargo publish`", "When"),
            (
                "Playbook: release\nWhen: shipping a version\n1. Get ready\n2. Make sure it works",
                "exact command",
            ),
            ("Playbook: release\nWhen: shipping a version\n1. `cargo publish`", "one step"),
            ("Playbook: release\nWhen: shipping a version", "numbered steps"),
        ] {
            let x = put(&mut e, t, None).expect_err(t).to_string();
            assert!(x.contains(why), "{t}: {x}");
        }
        let long = format!("{RELEASE}\n{}", "more ".repeat(600));
        assert!(put(&mut e, &long, None).unwrap_err().to_string().contains("too long"));
        assert!(e.list("p", 10, None).unwrap().is_empty());
    }

    #[test]
    fn changing_a_step_keeps_the_others_and_the_history() {
        let mut e = Engine::in_memory(None).unwrap();
        let steps = |e: &mut Engine| parse(&e.list("p", 1, None).unwrap()[0].text).unwrap().steps;
        let a = put(&mut e, RELEASE, None).unwrap().outcome.id;
        let s = put(&mut e, "2. `cargo test --release`", Some(a)).unwrap();
        assert_eq!(s.outcome.superseded, vec![a]);
        let live = e.list("p", 10, None).unwrap();
        assert_eq!((live.len(), live[0].key.as_deref()), (1, Some("playbook.release-the-cli")));
        assert_eq!(
            steps(&mut e),
            ["Bump the version in Cargo.toml", "`cargo test --release`", "`git tag vX && git push --tags`"]
        );
        assert_eq!(e.all_rows().unwrap().len(), 2, "the old version stays as history");
        // Several at once: numbers are the old ones.
        let b = s.outcome.id;
        let s =
            put(&mut e, "Remove step 1\nAfter step 2: `cargo build`\n4. `cargo publish`", Some(b)).unwrap();
        assert_eq!(
            steps(&mut e),
            ["`cargo test --release`", "`cargo build`", "`git tag vX && git push --tags`", "`cargo publish`"]
        );
        let c = s.outcome.id;
        // A plain note, a missing step, an empty one: refused, nothing lost.
        for bad in ["We release with make now", "9. `x`", "Remove step 9", "2."] {
            assert!(put(&mut e, bad, Some(c)).is_err(), "{bad}");
        }
        assert_eq!(e.list("p", 1, None).unwrap()[0].id, c);
        assert!(handles(&e, "p", "We release with make now", None, Some(c)).unwrap());
        assert!(!handles(&e, "p", "We release with make now", None, None).unwrap());
    }

    #[test]
    fn a_rewrite_says_which_steps_it_lost() {
        let mut e = Engine::in_memory(None).unwrap();
        put(&mut e, RELEASE, None).unwrap();
        let short = "Playbook: Release the CLI\nWhen: ship a new version\n1. Bump the version in Cargo.toml\n\
            2. `git tag vX && git push --tags`";
        let s = put(&mut e, short, None).unwrap();
        assert_eq!(s.outcome.superseded.len(), 1, "the same name is a new version");
        assert!(s.note.contains("2. `cargo test`") && !s.note.contains("Bump"), "{}", s.note);
        // The same steps again: nothing new.
        assert!(put(&mut e, short, None).unwrap().outcome.duplicate_of.is_some());
    }

    #[test]
    fn a_playbook_can_replace_a_note() {
        let mut e = Engine::in_memory(None).unwrap();
        let n = e.remember("p", "We release with cargo publish", None, &[], None).unwrap().id;
        assert_eq!(put(&mut e, RELEASE, Some(n)).unwrap().outcome.superseded, vec![n]);
        assert_eq!(e.list("p", 10, None).unwrap().len(), 1);
        assert!(e.recall(&["p"], "how do we release", 3).unwrap().is_empty(), "the note is gone from recall");
    }

    #[test]
    fn requests_and_how_questions_ask_for_a_procedure() {
        for q in [
            "how do I ship this?",
            "ship it",
            "ok, cut a release",
            "what are the steps to roll back?",
            "what do I run to publish?",
            "can you add a column to users",
            "do the release",
            "release the CLI",
        ] {
            assert!(asks(q), "{q}");
        }
        for q in [
            "which port does staging use?",
            "when did we last release?",
            "who approves releases?",
            "what's the staging URL?",
            "do we use pnpm?",
            "how long does a deploy take?",
            "is the release out?",
            "",
        ] {
            assert!(!asks(q), "{q}");
        }
    }

    #[test]
    fn another_action_on_the_same_thing_is_told_apart() {
        for (q, t) in [
            ("offboard a developer who left", "onboard a new developer. someone joins the team"),
            ("export a customer's data", "delete a customer's data. GDPR erasure request"),
            ("roll back a migration", "add a database migration. a new table or column"),
        ] {
            assert!(!same_action(q, t), "{q}");
        }
        for (q, t) in [
            ("ship it", "release the CLI. publish or tag a version"),
            ("deploying the API", "deploy the API to production"),
            ("a user asked to be forgotten", "delete a customer's data"),
            ("the disk is full", "respond to a disk alert"),
        ] {
            assert!(same_action(q, t), "{q}");
        }
    }

    #[test]
    fn what_was_asked_for_only_adds_to_a_playbook() {
        let book = |steps: &[&str]| {
            let l: Vec<String> = steps.iter().enumerate().map(|(i, s)| format!("{}. {s}", i + 1)).collect();
            format!("Playbook: x\nWhen: moving things\n{}", l.join("\n"))
        };
        let (a, b, c) = ("`gate hold 7`", "`gate move 7`", "`gate open 7`");
        let old = book(&[a, b]);
        let adds =
            |steps: &[&str]| only_adds(&old, &parse(&book(steps)).unwrap(), &["gate open 7".to_string()]);
        assert!(adds(&[a, b, c]) && adds(&[a, c, b]) && adds(&[a, b, "`gate open N`, last of all"]));
        // Another step too, one changed, gone or moved, or nothing added.
        for no in [&[a, b, c, "`gate wipe 7`"][..], &[a, "`gate move 8`", c], &[a, c], &[b, a, c], &[a, b]] {
            assert!(!adds(no), "{no:?}");
        }
    }

    #[test]
    fn numbered_notes_are_noticed() {
        assert!(looks_like_steps("To release: 1. bump 2. tag 3. push"));
        assert!(!looks_like_steps("Version 1.2 needs Node 20. Two replicas"));
    }
}
