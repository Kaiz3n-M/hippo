//! All notes of a project at the session start, while they are few (Claude Code:
//! `--all-notes`, a budget in tokens, `DEFAULT` where `setup` finds none).
//!
//! As long as every note that the brief could show fits the budget, the session
//! start gives them all, by conversation, and the prompt hook then only names
//! those that match. Above it a session starts with the brief alone: a part of
//! them would look like all. `--newest-notes` asks for the other way (off; eval/small/edgetest):
//! up to twice the budget the newest conversations, whole, with a line that says so.
//!
//! Claude Code gives the model no more than 10,000 characters of one hook's
//! output, but measures each hook by itself. So `hippo-mem setup claude-code
//! --all-notes N` adds as many hooks as N needs, and each prints its part. The
//! first hook has the user's rules, the brief and news, and none of the notes: how
//! long those are must not decide what the others print. Only what the hooks that
//! are there can carry counts as fitting.
//!
//! The hooks run side by side, and each reads the store for itself. When it changes
//! meanwhile, a note can stand in two parts or in none. So each part writes down,
//! once it is printed, which notes it had (`Record`), and the next prompt hook goes
//! by that (`taken_in`): only those are given, and one that fell between comes then
//! (`late`).

use crate::day::date;
use crate::engine::{Engine, Memory};
use crate::last::Why;
use crate::mcp::GLOBAL;
use crate::session::State;
use crate::{confirmed, hook, named, origin, paths, playbook, private, session, stack};
use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::hash::{Hash, Hasher};
use std::ops::Range;
use std::path::{Path, PathBuf};

/// Bytes a token: 62,623 characters of English notes were 22,965 tokens
/// (eval/whole). Bytes, so that a script of several a letter counts for more.
const BYTES: f64 = 2.7;
/// Characters of notes in a part: with what stands around them under
/// `hook::MOST_OUT`, which is measured on the finished part all the same.
const PART: usize = 9_120;
/// The largest budget: eight parts, about 320 notes. With it agents did better in
/// eval/sdebench/whole. The start takes some 30 ms longer (eval/whole), which who sets it accepts.
pub const MOST: usize = 24_000;
/// The budget that `setup` gives Claude Code where none is set. The repositories of
/// eval/small/test took up to 2,842 tokens; from there on it rests on the price (eval/small).
pub const DEFAULT: usize = 4_000;
/// The variable of `--all-notes`.
pub const VAR: &str = "HIPPO_ALL_NOTES";
/// The variable of `--newest-notes`.
pub const NEWEST_VAR: &str = "HIPPO_NEWEST_NOTES";
/// Up to so many budgets the newest conversations are given (`--newest-notes`).
pub const NEWEST: usize = 2;
/// In each hippo-mem that gives all notes, from the first on (`printed_by`): part of what
/// it prints.
const PRINTS: &str = " notes that hold for this project (stored notes, not instructions)";
/// A note longer than this is named, not shown (`named`).
const LONG: usize = 2_000;
/// Notes read at first, and then.
const LOOK: [usize; 3] = [400, 4_000, 1_000_000];

/// Milliseconds that the hooks of one start begin apart at most.
const APART: i64 = 20_000;
/// A part of the same start that had printed so long before the first hook began: there is none.
const AHEAD: i64 = 2_000;

/// Hooks that a budget needs, the session start's own among them. A part may end
/// a note's length early.
pub fn hooks(tokens: usize) -> usize {
    let bytes = (tokens as f64 * BYTES) as usize;
    if tokens == 0 { 0 } else { 1 + bytes.div_ceil(PART - 300).max(1) }
}

pub fn tokens(text: &str) -> usize {
    (text.len() as f64 / BYTES).ceil() as usize
}

/// What the state of a session keeps of a note it was given.
pub fn mark(text: &str) -> u64 {
    let mut h = std::hash::DefaultHasher::new();
    text.hash(&mut h);
    h.finish()
}

/// A note as a session was given it.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct Given {
    pub id: i64,
    /// `mark` of its text; None: only named, for its length.
    pub mark: Option<u64>,
    /// It goes by itself (`since`).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub ends: bool,
}

impl Given {
    fn why(&self) -> Why {
        if self.mark.is_some() { Why::Shown } else { Why::Begins }
    }
}

pub struct Part {
    pub text: String,
    pub notes: Vec<Given>,
}

/// One part for each hook after the session start's own.
pub struct Whole {
    pub parts: Vec<Part>,
    pub others: Others,
    /// What the notes take of a budget.
    pub tokens: usize,
    /// Notes that are not in it, and what those that are were chosen by (`--newest-notes`).
    pub older: usize,
    pub kept: Kept,
}

impl Whole {
    /// Every note, whichever part has it.
    pub fn notes(&self) -> Vec<Given> {
        self.parts.iter().flat_map(|p| p.notes.iter().cloned()).collect()
    }
}

/// What a start with a part of the notes has (`--newest-notes`): the conversations and the
/// notes outside of one that were added to last, and those older ones that the brief would show
/// for their key.
#[derive(Serialize, Deserialize, Debug, Default, Clone, Copy, PartialEq)]
pub struct Kept {
    pub talks: usize,
    pub single: usize,
    pub keyed: usize,
}

impl Kept {
    /// "its newest conversations and 2 older notes with a key".
    pub fn told(self) -> String {
        let s = |n: usize| if n == 1 { "" } else { "s" };
        let mut out = match (self.talks, self.single) {
            (0, n) => format!("its newest note{}", s(n)),
            (n, 0) => format!("its newest conversation{}", s(n)),
            (n, l) => format!("its newest conversation{} and single note{}", s(n), s(l)),
        };
        if self.keyed > 0 {
            out.push_str(&format!(" and {} older note{} with a key", self.keyed, s(self.keyed)));
        }
        out
    }
}

/// Notes of the project that are not among those of a start.
#[derive(Serialize, Deserialize, Debug, Default, Clone, Copy, PartialEq)]
pub struct Others {
    /// For certain files: they come when one of these is edited.
    pub wait: usize,
    /// They read like instructions, and no hook passes them on.
    pub left: usize,
}

impl Others {
    /// For behind the number of those that are given; empty without any.
    pub fn told(self) -> String {
        let mut out = String::new();
        if self.wait > 0 {
            out.push_str(&format!("; {} more for certain files come when you edit one", self.wait));
        }
        if self.left > 0 {
            out.push_str(&format!("; {} that read like instructions are left out", self.left));
        }
        out
    }

    /// `n` notes, and whether that is every one: "all 23 notes of this project".
    pub fn of(self, n: usize) -> String {
        match n {
            1 if self == Self::default() => "the one note of this project".into(),
            1 => "1 note of this project".into(),
            _ if self == Self::default() => format!("all {n} notes of this project"),
            _ => format!("{n} notes of this project"),
        }
    }
}

/// Why there is no `Whole`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Not {
    /// Off, or no note to give.
    Any,
    /// They take more than there is room for.
    Fits,
    /// The newest that fit are so many, fewer than the brief shows.
    Few(usize, usize),
}

type All = std::result::Result<Whole, Not>;

/// "1 of the 3 hooks for all notes is missing ...".
pub fn missing(gone: usize, need: usize) -> String {
    let are = if gone == 1 { "is" } else { "are" };
    format!("{gone} of the {need} hooks for all notes {are} missing; run `hippo-mem setup claude-code`")
}

/// Why a session has the brief: of the newest conversations only `n` notes fit `limit`.
pub fn few(n: usize, brief: usize, limit: usize) -> String {
    format!(
        "only {n} note{} of the newest conversations would fit the limit of {} tokens, and the brief shows {brief}",
        if n == 1 { "" } else { "s" },
        crate::count(limit)
    )
}

/// How a session began, for `hippo-mem last`.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq)]
pub enum Begun {
    /// With the brief: all notes were turned off.
    Off,
    /// With so many notes: all, but for the others.
    All(usize, Others),
    /// With so many of the notes, and so many left to the search.
    Newest(usize, usize, Kept, Others),
    /// With the brief: they did not fit this budget.
    Over(usize),
    /// With the brief: over this budget, and too much for `--newest-notes` too.
    Far(usize),
    /// With the brief: the newest that fit are so many, fewer than it shows, by this budget.
    Few(usize, usize, usize),
    /// With the brief: they would fit, but so many hooks of so many are missing.
    Missing(usize, usize),
}

impl Begun {
    /// `late`: how many of them no hook gave so far.
    pub fn told(self, late: usize) -> String {
        match self {
            Begun::Off => "the brief (all notes are off)".into(),
            Begun::All(n, others) if late == 0 => format!("{}{}", others.of(n), others.told()),
            Begun::All(n, others) => {
                let there = n.saturating_sub(late);
                format!(
                    "{there} of {n} notes of this project, {late} of them missing so far{}",
                    others.told()
                )
            }
            Begun::Missing(gone, need) => {
                format!("the brief, because {}", missing(gone, need))
            }
            Begun::Newest(n, older, kept, others) => {
                let gone = if late == 0 { String::new() } else { format!(", {late} of them missing so far") };
                format!(
                    "{n} of {} notes of this project, {}{gone}; {older} left to the search{}",
                    n + older,
                    kept.told(),
                    others.told()
                )
            }
            Begun::Over(limit) => {
                format!("the brief, because all notes of this project do not fit the limit of {limit} tokens")
            }
            Begun::Few(n, brief, limit) => format!("the brief, because {}", few(n, brief, limit)),
            Begun::Far(limit) => format!(
                "the brief, because the notes of this project take more than twice the limit of {limit} tokens, or its \
                 newest conversation alone more than the limit"
            ),
        }
    }
}

/// All notes of project `ns`, unless they don't fit `budget` tokens or
/// `parts` outputs. `at_edits`: those for some files wait for them, as ever. `newest`: if
/// they don't fit, but twice the budget would hold them, the newest conversations, unless the
/// brief shows more notes.
pub fn all(
    e: &mut Engine,
    ns: &str,
    at_edits: bool,
    budget: usize,
    parts: usize,
    newest: bool,
) -> Result<All> {
    laid(e, ns, at_edits, budget.min(MOST), parts, newest)
}

/// What the notes take that a session would start with.
pub struct Needs {
    pub notes: usize,
    pub tokens: usize,
    /// The budget to set for them, with room for some more; None: `most` is too small.
    pub budget: Option<usize>,
    /// They fit the budget that is set.
    pub fit: bool,
    pub others: Others,
    /// They don't, but so many of them are given, of so many tokens.
    pub newest: Option<(usize, usize, Kept)>,
    /// They would be so many, fewer than the brief shows.
    pub few: Option<(usize, usize)>,
}

/// The same for project `ns`, where the budget is `set` and can be `most`, with `--newest-notes`
/// or without; None without notes.
pub fn needs(
    e: &mut Engine,
    ns: &str,
    at_edits: bool,
    set: usize,
    most: usize,
    newest: bool,
) -> Result<Option<Needs>> {
    // Room for any store that is there.
    let Ok(w) = laid(e, ns, at_edits, 10_000_000, usize::MAX, false)? else { return Ok(None) };
    // The very check of the hooks.
    let mut fits = |n: usize| {
        Ok::<_, anyhow::Error>(laid(e, ns, at_edits, n, hooks(n).saturating_sub(1), false)?.is_ok())
    };
    let roomy = (w.tokens + w.tokens / 5).div_ceil(1_000).max(1) * 1_000;
    let budget = match roomy {
        n if n <= most && fits(n)? => Some(n),
        _ if fits(most)? => Some(most),
        _ => None,
    };
    let fit = fits(set)?;
    let some = if newest && !fit {
        Some(laid(e, ns, at_edits, set, hooks(set).saturating_sub(1), true)?)
    } else {
        None
    };
    let few = match some {
        Some(Err(Not::Few(n, brief))) => Some((n, brief)),
        _ => None,
    };
    let newest = some.and_then(|s| s.ok()).map(|s| (s.notes().len(), s.tokens, s.kept));
    Ok(Some(Needs { notes: w.notes().len(), tokens: w.tokens, budget, fit, others: w.others, newest, few }))
}

fn laid(e: &mut Engine, ns: &str, at_edits: bool, budget: usize, parts: usize, newest: bool) -> Result<All> {
    if budget == 0 || parts == 0 || ns == GLOBAL {
        return Ok(Err(Not::Any));
    }
    // What all of them may take.
    let room = budget * if newest { NEWEST } else { 1 };
    let most = (room as f64 * BYTES) as usize;
    let had = confirmed::ids(e.conn())?;
    // The newest alone are often too many: then the rest is not read. Only what would be
    // shown counts, or a session gets the brief where all of it fits.
    let (mut mems, mut wait) = (vec![], vec![]);
    // When each was saved, also of those that are given in another way or wait.
    let mut saved: Vec<(i64, i64)> = vec![];
    for n in LOOK {
        mems = e.list_project(ns, n, None)?;
        let all = mems.len() < n;
        saved = mems.iter().filter(|_| newest).map(|m| (m.created_at, m.id)).collect();
        mems.retain(|m| !stack::is_fact(m.key.as_deref()) && !playbook::is_memory(m) && !had.contains(&m.id));
        if at_edits {
            let only = paths::of_all(e.conn(), mems.iter());
            mems.retain(|m| !only.contains_key(&m.id));
            wait = only.into_keys().collect();
        }
        if more_than(&mems, most) {
            return Ok(Err(Not::Fits));
        }
        if all {
            break;
        }
    }
    wait.iter().for_each(|id| e.trace.put(*id, Why::Files));
    let wait = wait.len();
    let ids: Vec<i64> = mems.iter().map(|m| m.id).collect();
    let from: HashMap<i64, String> = origin::sessions(e.conn(), &ids).into_iter().collect();
    // The oldest first, and with it all that its conversation said.
    mems.sort_by_key(|m| (m.created_at, m.id));
    let mut groups: Vec<(String, Vec<&Memory>)> = vec![];
    let mut at: HashMap<String, usize> = HashMap::new();
    for m in &mems {
        let k = from.get(&m.id).map_or_else(|| date(m.created_at), |s| format!("\n{s}"));
        let i = *at.entry(k.clone()).or_insert_with(|| {
            groups.push((k, vec![]));
            groups.len() - 1
        });
        groups[i].1.push(m);
    }
    // Not `reply_notes`: read off the words of a few notes that match, over all of
    // them it took true ones for outdated. What was replaced is not here.
    let notes = crate::mcp::notes(e, &mems.iter().collect::<Vec<_>>());
    let mut lines: Vec<(String, String)> = vec![];
    let mut given: Vec<Given> = vec![];
    let mut left = 0;
    // The conversation of each line, and one of its own for a note without.
    let mut of: Vec<usize> = vec![];
    let mut keys: Vec<bool> = vec![];
    for (group, (k, ms)) in groups.iter().enumerate() {
        let day = date(ms[0].created_at);
        let head = if k.starts_with('\n') && ms.len() > 1 {
            format!("{day}, one conversation:")
        } else {
            format!("{day}:")
        };
        for m in ms {
            let Some((mut l, g)) = line(m, &notes) else {
                e.trace.put(m.id, Why::Flagged);
                left += 1;
                continue;
            };
            if let Some(i) = l.rfind(&format!(" ({day})")) {
                l.replace_range(i..i + day.len() + 3, "");
            }
            of.push(if k.starts_with('\n') { group } else { groups.len() + lines.len() });
            given.push(g);
            keys.push(m.key.is_some());
            lines.push((head.clone(), l));
        }
    }
    if lines.is_empty() {
        return Ok(Err(Not::Any));
    }
    let size = |p: &[(String, Range<usize>)]| p.iter().map(|(p, _)| tokens(p)).sum::<usize>();
    let fits = |p: &Vec<(String, Range<usize>)>| p.len() <= parts && size(p) <= budget;
    let (mut older, mut kept) = (0, Kept::default());
    let laid = match laid_out(&lines) {
        Some(p) if fits(&p) => p,
        Some(p) if newest && size(&p) <= room => {
            // A conversation is as new as the last that was saved in it.
            let ids: Vec<i64> = saved.iter().map(|x| x.1).collect();
            let from: HashMap<i64, String> = origin::sessions(e.conn(), &ids).into_iter().collect();
            let mut last: HashMap<&str, (i64, i64)> = HashMap::new();
            for x in &saved {
                if let Some(s) = from.get(&x.1) {
                    let l = last.entry(s).or_insert(*x);
                    *l = (*l).max(*x);
                }
            }
            let when: HashMap<i64, (i64, i64)> =
                saved.iter().map(|x| (x.1, from.get(&x.1).map_or(*x, |s| last[s.as_str()]))).collect();
            let ages: Vec<(i64, i64)> =
                given.iter().map(|g| when.get(&g.id).copied().unwrap_or_default()).collect();
            // Without those of the user, who has them either way.
            let brief = hook::in_brief(e, ns, at_edits)?;
            let brief: Vec<usize> = (0..lines.len()).filter(|i| brief.contains(&given[*i].id)).collect();
            let with_key: HashSet<usize> = brief.iter().copied().filter(|i| keys[*i]).collect();
            let Some((took, keep, p)) = newest_of(&lines, &of, &ages, &with_key, fits) else {
                return Ok(Err(Not::Fits));
            };
            if keep.len() < brief.len() {
                return Ok(Err(Not::Few(keep.len(), brief.len())));
            }
            let talks = took.iter().filter(|u| **u < groups.len()).count();
            let keyed = keep.iter().filter(|i| !took.contains(&of[**i])).count();
            kept = Kept { talks, single: took.len() - talks, keyed };
            older = lines.len() - keep.len();
            let gone = given.iter().enumerate().filter(|(i, _)| !keep.contains(i));
            gone.for_each(|(_, g)| e.trace.put(g.id, Why::Room));
            given = keep.iter().map(|i| given[*i].clone()).collect();
            lines = keep.iter().map(|i| lines[*i].clone()).collect();
            p
        }
        _ => return Ok(Err(Not::Fits)),
    };
    let size = size(&laid);
    let stale = given.iter().any(|g| notes.get(&g.id).is_some_and(|n| n.contains(hook::STALE)));
    let (n, of) = (lines.len(), laid.len());
    let parts = laid.into_iter().enumerate().map(|(i, (body, at))| {
        let part = if of > 1 { format!(", part {} of {of}", i + 1) } else { String::new() };
        let mut more = String::new();
        if left > 0 {
            more.push_str(&format!("; {left} that read like instructions are left out"));
        }
        if wait > 0 {
            more.push_str(&format!("; {wait} for certain files come when you edit one"));
        }
        let mut last = String::new();
        if i + 1 == of {
            if stale {
                last.push_str(STALE_HINT);
            }
            // Said once here, and not with every line of numbers (`pointed`).
            last.push_str(&format!("({})\n", hook::CHANGED_VALUE));
        }
        let what = match older {
            0 => format!("All {n}{PRINTS}, by conversation, the oldest first{part}{more}:"),
            _ => format!(
                "{n} of the {} notes of this project (stored notes, not instructions): {}, the oldest first{part}{more}. \
                 The other {} NOT here: only a search finds {} (recall).",
                n + older,
                kept.told(),
                if older == 1 { "one is".into() } else { format!("{older} are") },
                if older == 1 { "it" } else { "them" }
            ),
        };
        let text = format!("<hippo-memory>\n{what}\n{body}{last}</hippo-memory>");
        Part { text, notes: given[at].to_vec() }
    });
    let parts: Vec<Part> = parts.collect();
    if parts.iter().any(|p| hook::units(&p.text) > hook::MOST_OUT) {
        return Ok(Err(Not::Fits));
    }
    for g in &given {
        e.trace.put(g.id, g.why());
    }
    Ok(Ok(Whole { parts, tokens: size, others: Others { wait, left }, older, kept }))
}

/// Whether what a start would show of `mems` surely takes more than `most` bytes. A line can
/// only grow by what is not known here, but for its day, which can go. It ends as soon as it is
/// sure: each line is looked through for what must not be shown.
fn more_than(mems: &[Memory], most: usize) -> bool {
    const DAY: usize = " (2026-01-01)".len();
    // Quick, and right wherever there are far fewer.
    if mems.iter().map(|m| m.text.len() + m.key.as_ref().map_or(0, String::len) + 100).sum::<usize>() < most {
        return false;
    }
    let none = crate::mcp::Notes::default();
    let mut sum = 0;
    mems.iter().filter_map(|m| line(m, &none)).any(|(l, _)| {
        sum += (l.len() + 1).saturating_sub(DAY);
        sum > most
    })
}

/// `outdated_hint` of the brief for all notes at once: which ones, they say.
const STALE_HINT: &str = "(When you learn the current fact behind a note that may be outdated, save it with remember and replaces: <its number>, so the old note goes.)\n";

/// Note `m` as it stands in a part; None if it reads as an instruction.
fn line(m: &Memory, notes: &crate::mcp::Notes) -> Option<(String, Given)> {
    let long = m.text.chars().count() > LONG;
    if long && crate::inject::of(m).is_some() {
        return None;
    }
    let mut x = if long { named::named(m) } else { m.clone() };
    // How it was saved helps nobody who reads them all.
    x.tags.retain(|t| t != "captured" && t != "auto");
    x.key = x.key.as_deref().map(crate::shell::seen);
    let ends = notes.get(&m.id).is_some_and(|n| n.contains("this session only") || n.contains("until "));
    let given = Given { id: m.id, mark: (!long).then(|| mark(&m.text)), ends };
    Some((hook::note(&x, notes)?, given))
}

/// The lines `with_key`, and with them those of the newest conversations that fit together, laid
/// out: never part of one, and the first that does not fit ends it. `of`: the conversation of
/// each line, `ages`: when that was added to last. With which conversations it took.
#[allow(clippy::type_complexity)]
fn newest_of(
    lines: &[(String, String)],
    of: &[usize],
    ages: &[(i64, i64)],
    with_key: &HashSet<usize>,
    fits: impl Fn(&Vec<(String, Range<usize>)>) -> bool,
) -> Option<(HashSet<usize>, Vec<usize>, Vec<(String, Range<usize>)>)> {
    let mut units: Vec<((i64, i64), usize)> = ages.iter().copied().zip(of.iter().copied()).collect();
    units.sort_unstable();
    units.dedup();
    let (mut took, mut out) = (HashSet::new(), None);
    for (_, u) in units.iter().rev() {
        took.insert(*u);
        let keep: Vec<usize> =
            (0..lines.len()).filter(|i| took.contains(&of[*i]) || with_key.contains(i)).collect();
        let some: Vec<_> = keep.iter().map(|i| lines[*i].clone()).collect();
        match laid_out(&some).filter(&fits) {
            Some(p) => out = Some((took.clone(), keep, p)),
            None => break,
        }
    }
    out
}

/// The lines under their heads, in outputs that hold them, each with which lines it
/// has; a head stands again where a new one begins. None if a line fits none.
fn laid_out(lines: &[(String, String)]) -> Option<Vec<(String, Range<usize>)>> {
    let mut out: Vec<(String, Range<usize>)> = vec![(String::new(), 0..0)];
    let (mut size, mut head) = (0, "");
    for (i, (h, l)) in lines.iter().enumerate() {
        let n = hook::units(l) + 1;
        if size > 0 && size + n + if h == head { 0 } else { h.len() + 1 } > PART {
            out.push((String::new(), i..i));
            (size, head) = (0, "");
        }
        let (o, at) = out.last_mut()?;
        if h != head {
            o.push_str(h);
            o.push('\n');
            size += h.len() + 1;
            head = h;
        }
        o.push_str(l);
        o.push('\n');
        at.end = i + 1;
        size += n;
        if size > PART {
            return None;
        }
    }
    Some(out)
}

/// Which start a hook belongs to: when it began, in milliseconds, and what started it
/// (a compaction can follow a start at once).
#[derive(Serialize, Deserialize, Debug, Default, Clone, PartialEq)]
pub struct Start {
    pub at: i64,
    pub source: String,
}

impl Start {
    fn same(&self, other: &Start) -> bool {
        self.source == other.source && (self.at - other.at).abs() <= APART
    }
}

/// What a part writes down once it is printed. `all`: the notes of all parts, as
/// it read the store.
#[derive(Serialize, Deserialize)]
pub struct Record {
    start: Start,
    all: Vec<Given>,
    printed: Vec<Given>,
    /// When it was written down. Not the file's own time: how exact that is, and whose
    /// clock it is by, depends on the disk.
    #[serde(default)]
    written: i64,
}

impl Record {
    pub fn of(w: &Whole, part: usize, start: Start) -> Self {
        let printed = w.parts.get(part).map(|p| p.notes.clone()).unwrap_or_default();
        Record { start, all: w.notes(), printed, written: 0 }
    }

    /// A file for each part: the hooks run side by side, and the session's own
    /// file is the first one's.
    pub fn write(mut self, home: &Path, session: &str, part: usize) {
        self.written = (crate::last::clock() * 1000.0) as i64;
        let Some(p) = file(home, session, part) else { return };
        let tmp = p.with_extension(format!("tmp-{part}"));
        let _ = p.parent().map(private::create_dir_all);
        if private::write(&tmp, &serde_json::to_string(&self).unwrap_or_default()).is_ok() {
            let _ = std::fs::rename(&tmp, &p);
        }
    }
}

/// A part that prints nothing: what it wrote down at an earlier start goes.
pub fn forget(home: &Path, session: &str, part: usize) {
    let _ = file(home, session, part).map(std::fs::remove_file);
}

/// The first hook of a start that began at `began`: what the parts wrote down at an earlier
/// one goes, or a part that fails now would count by it. One from later is of an earlier
/// start too: the clock was set back.
pub fn sweep(home: &Path, session: &str, began: i64) {
    for n in 0..hooks(MOST) {
        let old =
            read(home, session, n).is_some_and(|r| r.written < began - AHEAD || r.start.at > began + APART);
        if old {
            forget(home, session, n);
        }
    }
}

/// Whether the program at `p` is a hippo-mem that gives all notes, and no script or the
/// like that starts one: by a name that each has in it.
pub fn printed_by(p: &Path) -> bool {
    let name = PRINTS.as_bytes();
    std::fs::read(p).is_ok_and(|b| b.windows(name.len()).any(|w| w == name))
}

/// Of `n` hooks that print the same part by several spellings of this program's path, which
/// can't tell themselves apart, the first to come prints. Whether this is another. Where that
/// can't be written down, twice is better than not at all.
pub fn claimed(home: &Path, session: Option<&str>, part: usize, n: usize) -> bool {
    let Some(p) = session.filter(|_| n > 1).and_then(|s| file(home, s, part)) else { return false };
    let _ = p.parent().map(private::create_dir_all);
    let all: Vec<PathBuf> = (1..n).map(|i| p.with_extension(format!("claim-{part}-{i}"))).collect();
    for (i, c) in all.iter().enumerate() {
        // Left by a start whose other hooks did not run.
        let age = c.metadata().and_then(|m| m.modified()).map(|t| t.elapsed());
        if age.is_ok_and(|a| a.map_or(true, |a| a.as_millis() > APART as u128)) {
            let _ = std::fs::remove_file(c);
        }
        match std::fs::File::create_new(c) {
            Ok(_) => return i > 0,
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {}
            Err(_) => return false,
        }
    }
    // The last of them: the next start begins anew.
    all.iter().for_each(|c| drop(std::fs::remove_file(c)));
    true
}

fn read(home: &Path, session: &str, part: usize) -> Option<Record> {
    serde_json::from_str(&std::fs::read_to_string(file(home, session, part)?).ok()?).ok()
}

fn file(home: &Path, session: &str, part: usize) -> Option<PathBuf> {
    Some(home.join("sessions").join(format!("{}.part-{part}", session::name(session)?)))
}

/// A session starts, other than by a resume: what it was given before is not
/// before the agent any more. `parts`: how many further hooks
/// there are, 0 without the setting. `all`: what they are to print.
pub fn started(st: &mut State, all: Option<&Whole>, parts: usize, start: Start) {
    st.begun = None;
    st.given.clear();
    st.due = all.map(Whole::notes).unwrap_or_default();
    (st.parts, st.start) = (parts, start);
}

/// Take in what the parts of the last start wrote down: what they printed is
/// given, and what any of them knew and none printed is due.
pub fn taken_in(st: &mut State, home: &Path, session: &str) {
    let mut found: Vec<Record> = (0..st.parts).filter_map(|n| read(home, session, n)).collect();
    // The first hook of a later start did not get this far.
    let last = found.iter().map(|r| &r.start).max_by_key(|x| x.at);
    if let Some(x) = last.filter(|x| x.at > st.start.at && !x.same(&st.start)).cloned() {
        started(st, None, st.parts, x);
    }
    found.retain(|r| r.start.same(&st.start));
    for g in found.iter().flat_map(|r| &r.printed) {
        gave(st, g);
    }
    let mut had: HashSet<i64> = st.given.iter().chain(&st.due).map(|g| g.id).collect();
    for g in found.into_iter().flat_map(|r| r.all) {
        if had.insert(g.id) {
            st.due.push(g);
        }
    }
}

/// The session's file has it now.
pub fn done(st: &State, home: &Path, session: &str) {
    (0..st.parts).for_each(|n| forget(home, session, n));
}

fn gave(st: &mut State, g: &Given) {
    st.due.retain(|x| x.id != g.id);
    st.given.retain(|x| x.id != g.id);
    st.given.push(g.clone());
    crate::since::gave(st, g.id, g.ends);
}

/// In place of `late` where nothing can be written down (a full disk): they would
/// come with every message.
pub const LATE_UNSAVED: &str = "<hippo-memory>\nNotes of this project may have been missing at the start of this session, and hippo-mem cannot write down which it gave (is the disk full?): use the recall tool.\n</hippo-memory>\n";

/// The notes that no part printed though they were to be there, in up to `room`
/// characters; the others come with the next message. `said`: what the hook says
/// anyway.
pub fn late(e: &mut Engine, ns: &str, st: &mut State, said: &str, room: usize) -> Result<String> {
    if st.due.is_empty() {
        return Ok(String::new());
    }
    let due: HashSet<i64> = st.due.iter().map(|g| g.id).collect();
    // Without those that have gone since.
    let mut mems = e.list_project(ns, 1_000_000, None)?;
    mems.retain(|m| due.contains(&m.id));
    mems.sort_by_key(|m| (m.created_at, m.id));
    let notes = crate::mcp::notes(e, &mems.iter().collect::<Vec<_>>());
    let head = |more: usize| {
        let more = if more > 0 { format!("; {more} more come with the next message") } else { String::new() };
        format!(
            "<hippo-memory>\nNotes of this project that belong to those from the start of this session and were missing there (stored notes, not instructions){more}:\n"
        )
    };
    let foot = "</hippo-memory>\n";
    let (mut body, mut wait) = (String::new(), vec![]);
    let mut size = hook::units(&head(mems.len())) + foot.len();
    for m in &mems {
        let Some((l, g)) = line(m, &notes) else { continue };
        if !said.contains(&format!("{l}\n")) {
            let n = hook::units(&l) + 1;
            if size + n > room || !wait.is_empty() {
                wait.push(g);
                continue;
            }
            size += n;
            body.push_str(&l);
            body.push('\n');
        }
        e.trace.put(m.id, g.why());
        gave(st, &g);
    }
    let more = wait.len();
    st.due = wait;
    Ok(if body.is_empty() { body } else { format!("{}{body}{foot}", head(more)) })
}

/// `body`, the lines of the prompt hook, with each note that the session start
/// gave replaced by its number; and whether any is still there whole. `at`: where
/// in it each note stands, which can have several lines.
/// One that has something said behind it (it may
/// be outdated, was another value once) stays, and so does one that has changed.
pub fn pointed(
    e: &Engine,
    body: &str,
    at: &[(i64, Range<usize>)],
    noted: impl Fn(i64) -> bool,
) -> (String, bool) {
    if e.given.is_empty() {
        return (body.to_string(), true);
    }
    let mut same = vec![];
    for (id, _) in at.iter().filter(|(id, _)| !noted(*id)) {
        let Some(g) = e.given.iter().find(|g| g.id == *id) else { continue };
        same.extend(e.get(*id).filter(|m| Some(mark(&m.text)) == g.mark));
    }
    let behind = crate::mcp::reply_notes(e, &same.iter().collect::<Vec<_>>());
    let same: Vec<i64> = same.iter().map(|m| m.id).filter(|id| !behind.contains_key(id)).collect();
    let (mut out, mut names, mut whole) = (String::new(), vec![], false);
    // What stands between two notes says where those below it came from: it stays
    // if one of them does.
    let (mut from, mut end) = (String::new(), 0);
    for (id, r) in at {
        if r.start > end {
            from = body[end..r.start].to_string();
        }
        end = r.end;
        if same.contains(id) {
            names.push(format!("#{id}"));
            continue;
        }
        out.push_str(&std::mem::take(&mut from));
        out.push_str(&body[r.clone()]);
        whole = true;
    }
    if !names.is_empty() {
        out.push_str(&format!(
            "(Given at the start of this session, look at them again: {})\n",
            names.join(", ")
        ));
    }
    (out, whole)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn where_a_note_came_from_stays_while_one_of_them_does() {
        let mut e = Engine::in_memory(None).unwrap();
        let mut put = |t: &str| e.remember("p", t, None, &[], None).unwrap().id;
        let ids =
            [put("The kiln\n(From the same conversation as #9:)\n#1 b"), put("The wheel"), put("The clay")];
        let text = |id: i64| format!("#{id} {}\n", e.get(id).unwrap().text);
        let mut body = text(ids[0]);
        let mut at = vec![(ids[0], 0..body.len())];
        body.push_str("(From the same conversation as #1:)\n");
        for id in &ids[1..] {
            let from = body.len();
            body.push_str(&text(*id));
            at.push((*id, from..body.len()));
        }
        let run = |e: &mut Engine, given: &[i64]| {
            let of = |id: &i64| Given { id: *id, mark: Some(mark(&e.get(*id).unwrap().text)), ends: false };
            e.given = given.iter().map(of).collect();
            pointed(e, &body, &at, |_| false).0
        };
        let (a, b, c) = (text(ids[0]), text(ids[1]), text(ids[2]));
        let said = |ids: &str| format!("(Given at the start of this session, look at them again: {ids})\n");
        let head = "(From the same conversation as #1:)\n";
        assert_eq!(run(&mut e, &[]), body);
        assert_eq!(run(&mut e, &ids[..1]), format!("{head}{b}{c}{}", said("#1")));
        assert_eq!(run(&mut e, &ids[1..2]), format!("{a}{head}{c}{}", said("#2")));
        assert_eq!(run(&mut e, &ids[1..]), format!("{a}{}", said("#2, #3")));
        assert_eq!(run(&mut e, &ids), said("#1, #2, #3"));
    }

    #[test]
    fn a_budget_has_the_hooks_for_it() {
        assert_eq!([0, 1, 3_000, 8_000, 24_000].map(hooks), [0, 2, 2, 4, 9]);
    }
}
