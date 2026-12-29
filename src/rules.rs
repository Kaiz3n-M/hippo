//! Rules: the memories an agent has to keep to in every task they touch
//! ("Commits are signed off").
//!
//! In a store of some size an agent rarely sees them, as a brief has room for
//! a dozen memories (eval/rules). So the user goes through what reads like a
//! rule once, with `hippo-mem rules`, and those they confirm reach every session
//! as theirs (`confirmed`). This module finds what may be one.
//!
//! How much a memory reads like a rule is judged by a small table of weights
//! for its words and for the form of its sentence, and by the memory's stored
//! vector (`rules.tsv`, made by eval/rules/fit.py): no model runs for it. On
//! the notes of a writer it was not made from it is less sure, so it only
//! proposes. The user's agent should read them all first (`review`).

use crate::brief;
use crate::confirmed;
use crate::embed;
use crate::engine::{Engine, Memory, source};
use crate::hook;
use crate::mcp::GLOBAL;
use crate::{pairs, paths, playbook, review, secrets, stack};
use anyhow::Result;
use rayon::prelude::*;
use std::collections::{HashMap, HashSet};
use std::sync::LazyLock;

/// The tag of a memory marked as a rule, and of one marked as none.
pub const TAG: &str = "rule";
pub const NOT: &str = "no-rule";

/// An unmarked memory with a higher score than this is among those that "all"
/// takes: of the plain facts of eval/rules 3% are, of the rules half.
const SURE: f32 = 1.2;
/// And one over this is shown as doubtful.
const LIKE_ONE: f32 = -1.3;
/// Lines in both lists, and the least that the doubtful ones get of them.
const LINES: usize = 80;
const FEWEST: usize = 15;
/// Unmarked memories looked at, newest first.
const READ: usize = 2000;
/// Characters in one page of the reply to `ALL`.
const PAGE: usize = 12_000;
/// What to `recall` for every rule.
pub const ALL: &str = "all rules";

/// How sure it is that a memory is a rule: the greater, the surer.
#[derive(Clone, Copy, PartialEq, PartialOrd, Debug)]
pub enum Is {
    /// It reads like one, this much.
    Like(f32),
    /// Marked by whoever saved it, or named in an agent's review.
    Marked,
    /// The user said it, or had to put it right.
    Said,
}

struct Weights {
    words: HashMap<(&'static str, &'static str), (f32, f32)>,
    forms: HashMap<&'static str, (f32, f32)>,
    vector: Vec<f32>,
    base: (f32, f32),
}

static WEIGHTS: LazyLock<Weights> = LazyLock::new(|| {
    let mut w = Weights { words: HashMap::new(), forms: HashMap::new(), vector: vec![], base: (0.0, 0.0) };
    let num = |s: &str| s.parse().unwrap_or(0.0);
    for l in include_str!("rules.tsv").lines().filter(|l| !l.starts_with('#')) {
        if let Some(v) = l.strip_prefix('=') {
            w.vector = v.split(' ').map(num).collect();
        } else if let [t, a, b] = l.split('\t').collect::<Vec<_>>()[..] {
            if t.is_empty() {
                w.base = (num(a), num(b));
            } else if t.starts_with('~') {
                w.forms.insert(t, (num(a), num(b)));
            } else {
                let k = t.split_once('_').or(t.strip_prefix('^').map(|t| ("^", t))).unwrap_or(("", t));
                w.words.insert(k, (num(a), num(b)));
            }
        }
    }
    w
});

/// The model whose vectors the weights are for (its tag may go on).
const MODEL: &str = "minishlab/potion-base-8M";

/// Words (`("", w)`), pairs of neighbours and the first word (`("^", w)`),
/// each once; in a fixed order, or the sum of their weights would differ in
/// its last digits.
fn tokens(lower: &str) -> Vec<(&str, &str)> {
    let words: Vec<&str> =
        lower.split(|c: char| !(c.is_ascii_lowercase() || c == '\'')).filter(|w| !w.is_empty()).collect();
    let mut out: Vec<(&str, &str)> = words.iter().map(|w| ("", *w)).collect();
    out.extend(words.windows(2).map(|w| (w[0], w[1])));
    out.extend(words.first().map(|w| ("^", *w)));
    out.sort_unstable();
    out.dedup();
    out
}

/// In the form of a sentence these words stay as they are.
#[rustfmt::skip]
const KEEP: &[&str] = &[
    "a", "add", "added", "adds", "after", "again", "agent", "agent's", "all", "already", "also", "always",
    "an", "and", "another", "any", "anything", "are", "as", "ask", "asked", "asks", "at", "avoid", "away",
    "back", "be", "because", "been", "before", "begin", "begins", "being", "between", "both", "but", "by",
    "can", "cannot", "carries", "carry", "change", "changed", "changes", "come", "comes", "developer",
    "developer's", "did", "do", "does", "doesn't", "don't", "each", "end", "ends", "even", "every",
    "everything", "first", "follow", "follows", "for", "from", "get", "gets", "go", "goes", "got", "had",
    "has", "have", "having", "he", "her", "here", "his", "how", "i", "if", "in", "instead", "into", "is", "it",
    "its", "just", "keep", "keeps", "kept", "last", "least", "leave", "leaves", "left", "less", "let", "like",
    "likes", "live", "lives", "made", "make", "makes", "may", "me", "might", "more", "most", "must", "my",
    "need", "needs", "never", "new", "no", "none", "nor", "not", "nothing", "now", "of", "off", "on", "once",
    "one", "only", "onto", "or", "other", "out", "over", "own", "per", "please", "prefer", "prefers", "put",
    "ran", "rather", "run", "runs", "said", "same", "say", "says", "shall", "she", "should", "since", "so",
    "some", "start", "starts", "stay", "stays", "still", "take", "takes", "tell", "than", "that", "the",
    "their", "them", "then", "there", "these", "they", "this", "those", "to", "two", "under", "unless",
    "until", "up", "use", "used", "user", "user's", "uses", "want", "wanted", "wants", "was", "we", "went",
    "were", "what", "whatever", "when", "whenever", "where", "wherever", "which", "while", "who", "whoever",
    "will", "with", "without", "would", "write", "writes", "written", "yet", "you", "your",
];

/// What a word is in the form of its sentence: itself, or only its kind.
fn kind(w: &str, first: bool) -> Option<String> {
    if w.starts_with('`') {
        return Some("P".into());
    }
    if matches!(w, "," | ";" | ":") {
        return Some(w.into());
    }
    let w = w.trim_matches(['.', '"', '\'']);
    let low = w.to_lowercase();
    if low.is_empty() || KEEP.binary_search(&low.as_str()).is_ok() {
        return Some(low).filter(|l| !l.is_empty());
    }
    let b = w.as_bytes();
    let camel = b.windows(2).any(|p| p[0].is_ascii_lowercase() && p[1].is_ascii_uppercase());
    let of = if b.iter().any(u8::is_ascii_digit) {
        "N"
    } else if w.contains(['/', '_', '\\', '*', '<', '>', '@', '#', '$', '%', '&', '=', '+', '.']) || camel {
        "P"
    } else if b[0].is_ascii_uppercase() && !first {
        "C"
    } else {
        let ends = [("ing", "ING"), ("ed", "ED"), ("ly", "LY"), ("ss", "W"), ("s", "S")];
        ends.iter().find(|e| low.ends_with(e.0)).map_or("W", |e| e.1)
    };
    Some(of.into())
}

/// One to three neighbours in the sentence with its subject matter left out:
/// "~^_S_are_ED" is how "Commits are signed" begins. Each once, in order.
fn forms(text: &str) -> Vec<String> {
    static PIECE: LazyLock<regex::Regex> = LazyLock::new(|| {
        regex::Regex::new(r##"`[^`]*`|[A-Za-z0-9_./\\*<>@#$%&=+\-'"]+|[,;:]"##).expect("a pattern")
    });
    let mut s = vec!["^".to_string()];
    for (i, w) in PIECE.find_iter(text).enumerate() {
        if let Some(k) = kind(w.as_str(), i == 0)
            && !(matches!(k.as_str(), "W" | "S" | "P" | "N" | "C") && s.last() == Some(&k))
        {
            s.push(k);
        }
    }
    s.push("$".into());
    let mut out: Vec<String> =
        (1..=3).flat_map(|n| s.windows(n).map(|w| format!("~{}", w.join("_")))).collect();
    out.sort_unstable();
    out.dedup();
    out
}

/// How much `text` reads like a rule, with its stored vector if it has one.
pub fn like(text: &str, vector: Option<&[f32]>) -> f32 {
    let w = &*WEIGHTS;
    let text = text.replace('\u{2019}', "'");
    let lower = text.to_lowercase();
    let t = tokens(&lower);
    if t.is_empty() {
        return f32::NEG_INFINITY;
    }
    let vector = vector.filter(|v| v.len() == w.vector.len());
    let side = |x: &(f32, f32)| if vector.is_some() { x.0 } else { x.1 };
    let f = forms(&text);
    let s = t.iter().filter_map(|k| w.words.get(k)).map(side).sum::<f32>() / (t.len() as f32).sqrt()
        + f.iter().filter_map(|k| w.forms.get(k.as_str())).map(side).sum::<f32>() / (f.len() as f32).sqrt();
    match vector {
        Some(v) => {
            let n = embed::dot(v, v).sqrt().max(1e-9);
            s + embed::dot(v, &w.vector) / n + w.base.0
        }
        None => s + w.base.1,
    }
}

/// A live memory that may be a rule.
pub struct Row {
    pub m: Memory,
    pub source: Option<String>,
    pub vector: Option<(String, Vec<f32>)>,
}

/// Whether `r` is a rule, and how surely; `read`: what an agent said of it.
fn is(r: &Row, read: Option<&review::Said>) -> Option<Is> {
    let mark = r.m.tags.iter().find_map(|t| marks(t));
    if mark == Some(false) || stack::is_fact(r.m.key.as_deref()) || playbook::is_memory(&r.m) {
        return None;
    }
    if r.source.as_deref() == Some(source::CORRECTED) {
        return Some(Is::Said);
    }
    // "I prefer tabs", "always use tabs"; not "I moved to Turin".
    let said = r.source.as_deref() == Some(source::CAPTURE) && brief::standing(&r.m.text) > 0.0;
    if said {
        return Some(Is::Said);
    }
    if mark == Some(true) || read.is_some_and(|s| s.rule) {
        return Some(Is::Marked);
    }
    let v = r.vector.as_ref().filter(|(m, _)| m.starts_with(MODEL)).map(|(_, v)| v.as_slice());
    // What an agent read and did not call a rule is doubtful at best.
    let most = if read.is_some() { SURE } else { f32::INFINITY };
    Some(like(&r.m.text, v).min(most)).filter(|s| *s > LIKE_ONE).map(Is::Like)
}

fn rows(engine: &Engine, ns: &str) -> Result<Vec<(Is, Row)>> {
    let mut names = engine.own_names(ns);
    if ns != GLOBAL {
        names.push(GLOBAL.into());
    }
    let read = review::all(engine.conn())?;
    let mut out = Vec::new();
    for n in &names {
        let v = engine.rule_rows(n, READ)?;
        // This runs at a session's start: a large store is shared out.
        let judge = |r: &Row| is(r, read.get(&r.m.id));
        let judged: Vec<Option<Is>> = v.par_iter().with_min_len(100).map(judge).collect();
        out.extend(judged.into_iter().zip(v).filter_map(|(is, r)| Some((is?, r))));
    }
    out.sort_by(|(a, x), (b, y)| {
        b.partial_cmp(a).unwrap_or(std::cmp::Ordering::Equal).then(y.m.id.cmp(&x.m.id))
    });
    Ok(out)
}

/// Every rule that holds for work in `ns`, the surest first and of those as
/// sure the newest: the project's and the user's.
pub fn of(engine: &Engine, ns: &str) -> Result<Vec<(Is, Memory)>> {
    Ok(rows(engine, ns)?.into_iter().map(|(is, r)| (is, r.m)).collect())
}

/// Those of `ids` that surely read like rules, whatever an agent said of them.
pub fn sure(engine: &Engine, ns: &str, ids: &[i64]) -> Result<Vec<i64>> {
    let mut out = Vec::new();
    for n in engine.own_names(ns).iter().map(String::as_str).chain((ns != GLOBAL).then_some(GLOBAL)) {
        let v = engine.rule_rows(n, READ)?;
        out.extend(v.iter().filter(|r| is(r, None) > Some(Is::Like(SURE))).map(|r| r.m.id));
    }
    out.retain(|id| ids.contains(id));
    Ok(out)
}

/// `#12 <text>`, as hooks may show it: on one line, secrets masked.
pub fn line(m: &Memory, only: &HashMap<i64, String>) -> String {
    let bare = Memory { key: None, tags: vec![], ..m.clone() };
    let l = crate::mcp::line_only(&bare, only);
    // Without the date: the numbers give the order.
    let l = l.rfind(" (").map_or(l.as_str(), |i| &l[..i]).split_whitespace().collect::<Vec<_>>().join(" ");
    let l = if secrets::find(&l).is_empty() { l } else { secrets::redact(&l).0 };
    hook::fenced(&l).into_owned()
}

/// The line of the brief that says how many memories the user has not looked
/// at yet and that read surely like rules. None when there are none, when the
/// user does not want it (`hippo-mem rules --hint off`) or paused saving.
pub fn waiting(engine: &Engine, ns: &str) -> Result<Option<String>> {
    if engine.paused || meta(engine, HINT)? == Some(0) {
        return Ok(None);
    }
    let seen = meta(engine, &seen(ns))?.unwrap_or(0);
    let done = confirmed::ids(engine.conn())?;
    let n = of(engine, ns)?
        .iter()
        .filter(|(is, m)| *is > Is::Like(SURE) && m.id > seen && !done.contains(&m.id))
        .count();
    Ok((n > 0).then(|| {
        format!(
            "({n} of the notes may be rules of the user's. When they ask to go through their rules: `hippo-mem rules --review`, to its last step. They confirm with `hippo-mem rules` in a terminal, and turn this line off with `hippo-mem rules --hint off`.)"
        )
    }))
}

const HINT: &str = "rules_hint";

fn seen(ns: &str) -> String {
    format!("rules_seen {ns}")
}

fn meta(engine: &Engine, k: &str) -> Result<Option<i64>> {
    use rusqlite::OptionalExtension;
    Ok(engine
        .conn()
        .prepare_cached("SELECT v FROM hippo_meta WHERE k = ?1")?
        .query_row([k], |r| r.get(0))
        .optional()?)
}

fn set_meta(engine: &Engine, k: &str, v: i64) -> Result<()> {
    engine.conn().execute("INSERT OR REPLACE INTO hippo_meta VALUES (?1, ?2)", rusqlite::params![k, v])?;
    Ok(())
}

pub fn hint(engine: &Engine, on: bool) -> Result<()> {
    set_meta(engine, HINT, on.into())
}

/// The user went through what is there now: only what comes later is counted.
pub fn looked(engine: &Engine, ns: &str) -> Result<()> {
    set_meta(engine, &seen(ns), last(engine)?)
}

fn last(engine: &Engine) -> Result<i64> {
    Ok(engine.conn().query_row("SELECT ifnull(max(id), 0) FROM memories", [], |r| r.get(0))?)
}

/// The reply to `ALL` ("all rules", "all rules 2" for the second page).
pub fn asked(engine: &Engine, ns: &str, query: &str) -> Result<Option<String>> {
    let q = query.trim().trim_matches(['"', '.', '?', '!']).to_lowercase();
    let Some(page) = q.strip_prefix(ALL).map(|p| p.trim().trim_start_matches("page").trim()) else {
        return Ok(None);
    };
    let page: usize = match page {
        "" => 1,
        p => match p.parse() {
            Ok(n) if n > 0 => n,
            _ => return Ok(None),
        },
    };
    let done = confirmed::of(engine, ns)?;
    let mut all = of(engine, ns)?;
    all.retain(|(_, m)| !done.iter().any(|d| d.id == m.id));
    let mems: Vec<&Memory> = done.iter().chain(all.iter().map(|(_, m)| m)).collect();
    let notes = crate::mcp::notes(engine, &mems);
    let mut pages = vec![String::new()];
    for m in mems {
        let l = crate::mcp::shown_noted(m, &notes);
        if pages.last().is_some_and(|p| !p.is_empty() && p.len() + l.len() > PAGE) {
            pages.push(String::new());
        }
        let p = pages.last_mut().expect("one is there");
        p.push_str(&l);
        p.push('\n');
    }
    let n = pages.len();
    let Some(mut out) = pages.into_iter().nth(page - 1).filter(|p| !p.is_empty()) else {
        return Ok(Some(if page > 1 { "no more rules" } else { "no rules stored" }.into()));
    };
    if page < n {
        out.push_str(&format!("(page {page} of {n}: recall \"{ALL} {}\")", page + 1));
    }
    Ok(Some(out.trim_end().to_string()))
}

/// What a tag says: this is a rule, this is none, or nothing of that.
pub fn marks(tag: &str) -> Option<bool> {
    match tag.trim_start_matches('#').to_lowercase().as_str() {
        TAG => Some(true),
        NOT => Some(false),
        _ => None,
    }
}

/// The tags of a memory once it is marked as a rule (`yes`) or as none.
pub fn marked(tags: &[String], yes: bool) -> Vec<String> {
    let mut t: Vec<String> = tags.iter().filter(|t| marks(t).is_none()).cloned().collect();
    t.push(if yes { TAG } else { NOT }.into());
    t
}

/// Memories to choose from, under a title.
pub struct Part {
    pub title: &'static str,
    pub mems: Vec<Memory>,
    /// Whether "all" may take them, unread.
    pub sure: bool,
    /// Those that may be outdated, each with the newer one that differs from
    /// it. One of the two may be confirmed, and then is not among `mems`.
    pub older: HashMap<i64, i64>,
    /// Those that came after an agent's review.
    pub fresh: HashSet<i64>,
}

impl Part {
    /// What "all" stands for: all but those that may be outdated. One that is
    /// itself said to have taken the place of another is in it all the same.
    /// Left out, it would take the older one with it, and nothing of the two
    /// would hold; so `confirmed::ask` puts it beside the one that is newer.
    pub fn every(&self) -> Vec<i64> {
        let last = |id: &i64| !self.older.contains_key(id) || self.older.values().any(|new| new == id);
        self.mems.iter().map(|m| m.id).filter(|id| self.sure && last(id)).collect()
    }
}

/// Which of `rows` a newer one may have taken the place of: as they read, or
/// as the user's agent said (`review`). Of two confirmed ones the user has
/// already said that both hold.
fn older(engine: &Engine, rows: &[(Is, Row)], done: &HashSet<i64>) -> Result<HashMap<i64, i64>> {
    let notes: Vec<pairs::Note> = rows
        .iter()
        .map(|(_, r)| pairs::Note {
            id: r.m.id,
            at: r.m.created_at,
            text: &r.m.text,
            vector: r.vector.as_ref().map(|v| v.1.as_slice()),
        })
        .collect();
    let mut out = pairs::older(&notes);
    // An agent that read them all sees better what cannot both hold.
    let read = review::all(engine.conn())?;
    out.retain(|a, b| !(read.contains_key(a) && read.contains_key(b)));
    let there: HashSet<i64> = notes.iter().map(|n| n.id).collect();
    // Where the newer one is no rule any more, what took its place counts.
    let newer = |old: &i64| {
        let mut at = read.get(old)?.newer?;
        for _ in 0..64 {
            if there.contains(&at) {
                return Some(at);
            }
            at = read.get(&at)?.newer?;
        }
        None
    };
    out.extend(read.keys().filter(|a| there.contains(a)).filter_map(|a| Some((*a, newer(a)?))));
    out.retain(|a, b| !(done.contains(a) && done.contains(b)));
    Ok(out)
}

/// What a person can confirm and has not yet, the surest first and beside each
/// what it differs from; with `all` every other memory too.
pub fn parts(engine: &mut Engine, ns: &str, all: bool) -> Result<Vec<Part>> {
    let done = confirmed::ids(engine.conn())?;
    let mut rows = rows(engine, ns)?;
    // The least sure ones give way where the lists get long.
    let sure = rows.iter().filter(|(is, r)| *is > Is::Like(SURE) && !done.contains(&r.m.id)).count();
    let (mut left, mut cut) = (LINES.saturating_sub(sure).max(FEWEST), HashSet::new());
    rows.retain(|(is, r)| {
        if *is > Is::Like(SURE) || done.contains(&r.m.id) {
            return true;
        }
        let stays = left > 0;
        left = left.saturating_sub(1);
        if !stays {
            cut.insert(r.m.id);
        }
        stays
    });
    let older = older(engine, &rows, &done)?;
    let mut near: HashMap<i64, Vec<i64>> = HashMap::new();
    for (a, b) in older.iter().filter(|(a, b)| !done.contains(a) && !done.contains(b)) {
        near.entry(*a).or_default().push(*b);
        near.entry(*b).or_default().push(*a);
    }
    let order: Vec<(bool, i64)> = rows
        .iter()
        .filter(|(_, r)| !done.contains(&r.m.id))
        .map(|(is, r)| (*is > Is::Like(SURE), r.m.id))
        .collect();
    let mut by: HashMap<i64, Memory> = rows.into_iter().map(|(_, r)| (r.m.id, r.m)).collect();
    let (mut first, mut second) = (Vec::new(), Vec::new());
    for (sure, id) in order {
        // Taken with one before it, or: it and all that it leads to.
        let (mut group, mut todo) = (Vec::new(), vec![id]);
        while let Some(id) = todo.pop() {
            if let Some(m) = by.remove(&id) {
                group.push(m);
                todo.extend(near.get(&id).into_iter().flatten());
            }
        }
        group.sort_by_key(|m| std::cmp::Reverse((m.created_at, m.id)));
        if sure { first.extend(group) } else { second.extend(group) }
    }
    let (n, mut fresh) = review::fresh(engine, ns)?;
    if fresh.len() == n {
        fresh.clear(); // no review yet: said once, above the lists
    }
    let part = |title, mems: Vec<Memory>, sure| {
        let here = |id: &i64| mems.iter().any(|m| m.id == *id);
        let older = older.iter().filter(|(a, b)| here(a) || here(b)).map(|(a, b)| (*a, *b)).collect();
        Part { title, mems, sure, older, fresh: fresh.clone() }
    };
    let mut out = vec![
        part("These read like rules", first, true),
        part("Doubtful: some of these are rules, many are not", second, false),
    ];
    if all {
        out.push(part("Other memories", others(engine, ns, &cut)?, false));
    }
    out.retain(|p| !p.mems.is_empty());
    Ok(out)
}

/// Of all that the user is going to see in the lists and what they confirmed:
/// each with the one most like it, the older first and the most alike on top.
/// Two that cannot both hold are easily overlooked among hundreds, and are
/// nearly always such a pair (eval/rules, round 7).
pub fn neighbours(engine: &mut Engine, ns: &str) -> Result<Vec<(Memory, Memory)>> {
    let mut v = confirmed::of(engine, ns)?;
    parts(engine, ns, false)?.into_iter().for_each(|p| v.extend(p.mems));
    v.sort_by_key(|m| (m.created_at, m.id));
    let mut vector: HashMap<i64, Vec<f32>> =
        rows(engine, ns)?.into_iter().filter_map(|(_, r)| Some((r.m.id, r.vector?.1))).collect();
    for v in vector.values_mut() {
        let n = embed::dot(v, v).sqrt().max(1e-9);
        v.iter_mut().for_each(|x| *x /= n);
    }
    let words: Vec<HashSet<String>> = v.iter().map(|m| words(&m.text)).collect();
    let like = |a: usize, b: usize| match (vector.get(&v[a].id), vector.get(&v[b].id)) {
        (Some(x), Some(y)) if x.len() == y.len() => embed::dot(x, y),
        // Without vectors: the share of words they have in common.
        _ => {
            let both = words[a].intersection(&words[b]).count() as f32;
            both / (words[a].len() + words[b].len()).max(1) as f32
        }
    };
    let mut out: Vec<(f32, usize, usize)> = Vec::new();
    for a in 0..v.len() {
        let near =
            (0..v.len()).filter(|b| *b != a).map(|b| (like(a, b), b)).max_by(|x, y| x.0.total_cmp(&y.0));
        out.extend(near.map(|(s, b)| (s, a.min(b), a.max(b))));
    }
    out.sort_by(|x, y| y.0.total_cmp(&x.0).then((x.1, x.2).cmp(&(y.1, y.2))));
    out.dedup_by_key(|x| (x.1, x.2));
    Ok(out.into_iter().map(|(_, a, b)| (v[a].clone(), v[b].clone())).collect())
}

fn words(text: &str) -> HashSet<String> {
    let w = text.split(|c: char| !c.is_alphanumeric()).filter(|w| w.len() > 3);
    w.map(str::to_lowercase).collect()
}

/// One part as a list.
pub fn list(
    title: &str,
    mems: &[Memory],
    only: &HashMap<i64, String>,
    older: &HashMap<i64, i64>,
    fresh: &HashSet<i64>,
) -> String {
    let mut s = format!("{title} ({}):\n", mems.len());
    for m in mems {
        s.push_str(&format!("  {}", line(m, only)));
        let new = older.get(&m.id).map(|new| format!("; maybe outdated: #{new} is newer and differs"));
        let old = older.iter().filter(|(_, new)| **new == m.id).map(|(old, _)| old).max();
        let old = old.map(|old| format!("; differs from #{old}"));
        if new.is_some() || old.is_some() {
            let date = crate::mcp::date(m.created_at);
            s.push_str(&format!(" ({date}{}{})", old.unwrap_or_default(), new.unwrap_or_default()));
        }
        if fresh.contains(&m.id) {
            s.push_str(" (not reviewed yet)");
        }
        s.push('\n');
    }
    s
}

/// Memories that are not offered, those in `cut` with them.
fn others(engine: &mut Engine, ns: &str, cut: &HashSet<i64>) -> Result<Vec<Memory>> {
    let mut ids: HashSet<i64> =
        of(engine, ns)?.iter().map(|r| r.1.id).filter(|id| !cut.contains(id)).collect();
    ids.extend(confirmed::ids(engine.conn())?);
    let mut rest = notes(engine, ns)?;
    rest.retain(|m| !ids.contains(&m.id));
    Ok(rest)
}

/// Every note of `ns` and of the user that could be a rule.
pub fn notes(engine: &mut Engine, ns: &str) -> Result<Vec<Memory>> {
    let mut v = Vec::new();
    for n in engine.scope(ns) {
        v.extend(engine.list(&n, usize::MAX, None)?);
    }
    v.retain(|m| !stack::is_fact(m.key.as_deref()) && !playbook::is_memory(m));
    Ok(v)
}

/// `hippo-mem rules` where nobody can answer: what is confirmed and what may be a
/// rule.
pub fn listed(engine: &mut Engine, ns: &str, all: bool) -> Result<String> {
    let done = confirmed::of(engine, ns)?;
    let mut out = if done.is_empty() {
        String::new()
    } else {
        list(
            "Rules you confirmed",
            &done,
            &paths::of_all(engine.conn(), &done),
            &HashMap::new(),
            &HashSet::new(),
        )
    };
    out.push_str(&review::status(engine, ns)?);
    let parts = parts(engine, ns, all)?;
    parts.iter().for_each(|p| {
        out.push_str(&list(p.title, &p.mems, &paths::of_all(engine.conn(), &p.mems), &p.older, &p.fresh))
    });
    if out.is_empty() {
        return Ok("no rules stored for this project\n".into());
    }
    // A number that is in the list above, so the line can be typed as it is.
    let listed = done.iter().chain(parts.iter().flat_map(|p| p.mems.iter())).next();
    let id = listed.map_or_else(|| "<number>".to_string(), |m| m.id.to_string());
    out.push_str(&format!(
        "Confirmed ones reach every session as your own instructions. Only the user confirms, with `hippo-mem rules` in a terminal of their own. No rule: \
         hippo-mem rules --remove {id} (it stays stored).",
    ));
    out.push_str(if all { "\n" } else { " hippo-mem rules --all shows the other memories too.\n" });
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_rule_reads_like_one_and_a_fact_does_not() {
        // Without vectors, as fit.py scores them (its check.json).
        for (text, s) in [
            (
                "Run the parcelkit tests with `make check`, never with npm test or node --test: they need its fixed clock.",
                3.69,
            ),
            ("Ask the user before adding a dependency to any project.", 2.0),
            ("Whatever a parcelkit customer can notice gets a line under Unreleased in CHANGELOG.md.", 2.55),
        ] {
            assert!((like(text, None) - s).abs() < 0.02, "{text}: {} for {s}", like(text, None));
        }
        assert!(like("The depot was painted blue by Osvaldo", None) < LIKE_ONE);
        assert_eq!(like("42 %", None), f32::NEG_INFINITY);
    }
}
