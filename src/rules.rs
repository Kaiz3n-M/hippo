//! Rules: the memories an agent has to keep to in every task they touch
//! ("Commits are signed off").
//!
//! In a store of some size an agent rarely sees them, as a brief has room for
//! a dozen memories (eval/rules). So the user goes through what reads like a
//! rule once, with `hippo rules`, and those they confirm reach every session
//! as theirs (`confirmed`). This module finds what may be one.
//!
//! How much a memory reads like a rule is judged by a small table of word
//! weights and the memory's stored vector (`rules.tsv`, made by
//! eval/rules/fit.py): no model runs for it. On the notes of a writer it was
//! not made from it is less sure, so it only proposes.

use crate::brief;
use crate::confirmed;
use crate::embed;
use crate::engine::{Engine, Memory, source};
use crate::hook;
use crate::mcp::GLOBAL;
use crate::{playbook, secrets, stack};
use anyhow::Result;
use std::collections::{HashMap, HashSet};
use std::sync::LazyLock;

/// The tag of a memory marked as a rule, and of one marked as none.
pub const TAG: &str = "rule";
pub const NOT: &str = "no-rule";

/// An unmarked memory with a higher score than this is among those that "all"
/// takes: of the plain facts of eval/rules 3% are, of the rules half.
const SURE: f32 = 1.5;
/// And one over this is shown as doubtful.
const LIKE_ONE: f32 = -0.5;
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
    /// Marked by whoever saved it.
    Marked,
    /// The user said it, or had to put it right.
    Said,
}

struct Weights {
    words: HashMap<(&'static str, &'static str), (f32, f32)>,
    vector: Vec<f32>,
    base: (f32, f32),
}

static WEIGHTS: LazyLock<Weights> = LazyLock::new(|| {
    let mut w = Weights { words: HashMap::new(), vector: vec![], base: (0.0, 0.0) };
    let num = |s: &str| s.parse().unwrap_or(0.0);
    for l in include_str!("rules.tsv").lines().filter(|l| !l.starts_with('#')) {
        if let Some(v) = l.strip_prefix('=') {
            w.vector = v.split(' ').map(num).collect();
        } else if let [t, a, b] = l.split('\t').collect::<Vec<_>>()[..] {
            if t.is_empty() {
                w.base = (num(a), num(b));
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

/// How much `text` reads like a rule, with its stored vector if it has one.
pub fn like(text: &str, vector: Option<&[f32]>) -> f32 {
    let w = &*WEIGHTS;
    let lower = text.to_lowercase().replace('\u{2019}', "'");
    let t = tokens(&lower);
    if t.is_empty() {
        return f32::NEG_INFINITY;
    }
    let vector = vector.filter(|v| v.len() == w.vector.len());
    let of = |k: &(&str, &str)| w.words.get(k).map(|x| if vector.is_some() { x.0 } else { x.1 });
    let s = t.iter().filter_map(of).sum::<f32>() / (t.len() as f32).sqrt();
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

/// Whether `r` is a rule, and how surely.
fn is(r: &Row) -> Option<Is> {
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
    if mark == Some(true) {
        return Some(Is::Marked);
    }
    let v = r.vector.as_ref().filter(|(m, _)| m.starts_with(MODEL)).map(|(_, v)| v.as_slice());
    Some(like(&r.m.text, v)).filter(|s| *s > LIKE_ONE).map(Is::Like)
}

/// Every rule that holds for work in `ns`, the surest first and of those as
/// sure the newest: the project's and the user's.
pub fn of(engine: &Engine, ns: &str) -> Result<Vec<(Is, Memory)>> {
    let mut names = engine.own_names(ns);
    if ns != GLOBAL {
        names.push(GLOBAL.into());
    }
    let mut out = Vec::new();
    for n in &names {
        out.extend(engine.rule_rows(n, READ)?.into_iter().filter_map(|r| Some((is(&r)?, r.m))));
    }
    out.sort_by(|(a, x), (b, y)| b.partial_cmp(a).unwrap_or(std::cmp::Ordering::Equal).then(y.id.cmp(&x.id)));
    Ok(out)
}

/// `#12 <text>`, as hooks may show it: on one line, secrets masked.
fn line(m: &Memory) -> String {
    let bare = Memory { key: None, tags: vec![], ..m.clone() };
    let l = crate::mcp::line(&bare);
    // Without the date: the numbers give the order.
    let l = l.rfind(" (").map_or(l.as_str(), |i| &l[..i]).split_whitespace().collect::<Vec<_>>().join(" ");
    let l = if secrets::find(&l).is_empty() { l } else { secrets::redact(&l).0 };
    hook::fenced(&l).into_owned()
}

/// The line of the brief that says how many memories the user has not looked
/// at yet and that read surely like rules. None when there are none, when the
/// user does not want it (`hippo rules --hint off`) or paused saving.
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
            "({n} of the notes may be rules of the user's: they confirm them with `hippo rules`, and turn this line off \
             with `hippo rules --hint off`.)"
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
    let last: i64 = engine.conn().query_row("SELECT ifnull(max(id), 0) FROM memories", [], |r| r.get(0))?;
    set_meta(engine, &seen(ns), last)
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
}

/// What a person can confirm and has not yet, the surest first; with `all`
/// every other memory too.
pub fn parts(engine: &mut Engine, ns: &str, all: bool) -> Result<Vec<Part>> {
    let done = confirmed::ids(engine.conn())?;
    let (sure, may): (Vec<_>, Vec<_>) =
        of(engine, ns)?.into_iter().filter(|r| !done.contains(&r.1.id)).partition(|r| r.0 > Is::Like(SURE));
    let mems = |v: Vec<(Is, Memory)>| v.into_iter().map(|r| r.1).collect();
    let mut out = vec![
        Part { title: "These read like rules", mems: mems(sure), sure: true },
        Part { title: "Doubtful: some of these are rules, many are not", mems: mems(may), sure: false },
    ];
    if all {
        out.push(Part { title: "Other memories", mems: others(engine, ns)?, sure: false });
    }
    out.retain(|p| !p.mems.is_empty());
    Ok(out)
}

/// One part as a list.
pub fn list(title: &str, mems: &[Memory]) -> String {
    let mut s = format!("{title} ({}):\n", mems.len());
    mems.iter().for_each(|m| s.push_str(&format!("  {}\n", line(m))));
    s
}

fn others(engine: &mut Engine, ns: &str) -> Result<Vec<Memory>> {
    let mut ids: HashSet<i64> = of(engine, ns)?.iter().map(|r| r.1.id).collect();
    ids.extend(confirmed::ids(engine.conn())?);
    let mut rest = Vec::new();
    for n in engine.scope(ns) {
        rest.extend(engine.list(&n, usize::MAX, None)?);
    }
    rest.retain(|m| !ids.contains(&m.id) && !stack::is_fact(m.key.as_deref()) && !playbook::is_memory(m));
    Ok(rest)
}

/// `hippo rules` where nobody can answer: what is confirmed and what may be a
/// rule.
pub fn listed(engine: &mut Engine, ns: &str, all: bool) -> Result<String> {
    let done = confirmed::of(engine, ns)?;
    let mut out = if done.is_empty() { String::new() } else { list("Rules you confirmed", &done) };
    parts(engine, ns, all)?.iter().for_each(|p| out.push_str(&list(p.title, &p.mems)));
    if out.is_empty() {
        return Ok("no rules stored for this project\n".into());
    }
    out.push_str(
        "Confirmed ones reach every session as your own instructions. Confirm: run `hippo rules` in a terminal. No rule: \
         hippo rules --remove 31 (it stays stored).",
    );
    out.push_str(if all { "\n" } else { " hippo rules --all shows the other memories too.\n" });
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
                2.33,
            ),
            ("Ask the user before adding a dependency to any project.", 0.19),
            ("Whatever a parcelkit customer can notice gets a line under Unreleased in CHANGELOG.md.", 1.49),
        ] {
            assert!((like(text, None) - s).abs() < 0.02, "{text}: {} for {s}", like(text, None));
        }
        assert!(like("The depot was painted blue by Osvaldo", None) < LIKE_ONE);
        assert_eq!(like("42 %", None), f32::NEG_INFINITY);
    }
}
