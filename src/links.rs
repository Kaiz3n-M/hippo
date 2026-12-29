//! How memories connect, for the map and the history in `hippo-mem ui`.
//!
//! Only facts the store or the text can show make a link: a memory another
//! one replaced (`superseded_by`), a fact a model drew out of a longer memory
//! (`model_derived`), keys of one family (`deploy.target`, `deploy.region`),
//! and names two texts share (a file, a tool or service, a command, a code
//! identifier). Similarity between texts is a guess, so it is not one.
//! Everything here reads; nothing is written.

use crate::engine::{Engine, Memory};
use crate::{asked, glossary, secrets, stale, tidy};
use anyhow::Result;
use rusqlite::Connection;
use std::collections::{HashMap, HashSet};

/// Something a memory names.
#[derive(Clone, Debug, PartialEq)]
pub struct Name {
    /// "file", "tool", "command" or "code".
    pub kind: &'static str,
    /// What two memories must share, one spelling per thing.
    pub id: String,
    /// As the text writes it.
    pub label: String,
}

/// Spellings of one tool the glossary lists apart.
const SAME: &[(&str, &str)] = &[
    ("postgresql", "postgres"),
    ("nodejs", "node"),
    ("k8s", "kubernetes"),
    ("golang", "go"),
    ("tailwindcss", "tailwind"),
    ("mongo", "mongodb"),
    ("vs code", "vscode"),
];

/// What `text` names. Give it the masked text: a name is shown as it is.
pub fn names(text: &str) -> Vec<Name> {
    let m = stale::mentions(text);
    let mut out: Vec<Name> = Vec::new();
    let mut add = |kind, id: String, label: String| {
        if !out.iter().any(|n| n.kind == kind && n.id == id) {
            out.push(Name { kind, id, label });
        }
    };
    for p in m.paths {
        add("file", p.clone(), p);
    }
    for (runner, name) in m.commands {
        let c = format!("{runner} {name}");
        add("command", c.clone(), c);
    }
    let tools = glossary::tools_in(text);
    for &(_, tool, counts) in &tools {
        // "GitHub Actions" is not also about GitHub.
        let part = tools.iter().any(|(_, t, _)| t.len() > tool.len() && t.split(' ').any(|w| w == tool));
        if counts && !part {
            let id = match SAME.iter().find(|(a, _)| *a == tool) {
                Some((_, b)) => b.to_string(),
                None => tool.chars().filter(|c| c.is_alphanumeric() || matches!(c, '+' | '#')).collect(),
            };
            add("tool", id, glossary::as_written(text, tool).to_string());
        }
    }
    for s in m.symbols {
        add("code", s.clone(), s);
    }
    out
}

/// The family of a key: its first part, without the project's own name
/// ("shop.deploy.target" in "shop" is of the "deploy" family).
pub fn family<'a>(key: &'a str, ns: &str) -> Option<&'a str> {
    let rest = key.split_once('.').filter(|(first, _)| *first == ns).map_or(key, |(_, rest)| rest);
    rest.split('.').next().filter(|f| !f.is_empty())
}

/// A memory another one replaced, and which.
pub struct Old {
    pub ns: String,
    pub memory: Memory,
    pub by: i64,
    /// Merged away by `hippo-mem tidy`, rather than replaced by a new value.
    pub merged: bool,
}

/// The replaced memories of `nss` whose newest version is in `live`.
pub fn replaced(conn: &Connection, nss: &[&str], live: &HashSet<i64>) -> Result<Vec<Old>> {
    let mut s = conn.prepare_cached(
        "SELECT id, text, key, tags, created_at, superseded_by FROM memories
         WHERE namespace = ?1 AND superseded_by IS NOT NULL ORDER BY id",
    )?;
    let mut all: Vec<Old> = Vec::new();
    for ns in nss {
        let rows = s.query_map([ns], |r| {
            let mut tags: Vec<String> =
                r.get::<_, String>(3)?.split(',').filter(|t| !t.is_empty()).map(str::to_string).collect();
            let n = tags.len();
            tags.retain(|t| t != tidy::TAG);
            Ok(Old {
                ns: ns.to_string(),
                merged: tags.len() < n,
                memory: Memory {
                    id: r.get(0)?,
                    text: r.get(1)?,
                    key: r.get(2)?,
                    tags,
                    created_at: r.get(4)?,
                },
                by: r.get(5)?,
            })
        })?;
        for r in rows {
            all.push(r?);
        }
    }
    let by: HashMap<i64, i64> = all.iter().map(|o| (o.memory.id, o.by)).collect();
    // An expired or another project's memory is not shown, nor is its past.
    all.retain(|o| {
        let mut at = o.by;
        for _ in 0..=by.len() {
            match by.get(&at) {
                Some(next) => at = *next,
                None => break,
            }
        }
        live.contains(&at)
    });
    Ok(all)
}

/// The memory each fact drawn out by a model came from (`hippo-mem consolidate`).
pub fn derived(conn: &Connection) -> Result<HashMap<i64, i64>> {
    let has = conn
        .prepare_cached("SELECT 1 FROM sqlite_master WHERE type = 'table' AND name = 'model_derived'")?
        .exists([])?;
    if !has {
        return Ok(HashMap::new());
    }
    let mut s = conn.prepare_cached("SELECT id, source_id FROM model_derived")?;
    let v = s.query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?.collect::<rusqlite::Result<_>>()?;
    Ok(v)
}

/// Questions about kinds of tool, by the start of the glossary's category.
const ASK: &[(&str, &str)] = &[
    ("a JavaScript package manager", "Which package manager do we use?"),
    ("a hosting platform", "Where do we deploy?"),
    ("a relational SQL database", "Which database do we use?"),
    ("a testing framework", "Which test runner do we use?"),
    ("a CI service", "What runs our CI?"),
    ("a payments provider", "Who handles payments?"),
    ("an error tracking service", "Where do errors show up?"),
    ("a cache", "What do we cache with?"),
];

/// Last parts of keys that say nothing by themselves ("What is our main?").
const VAGUE: &[&str] =
    &["main", "default", "primary", "info", "notes", "note", "misc", "general", "new", "old", "target"];

/// Up to `n` questions that `ns` answers, made from its keys and the tools
/// its memories name. Each was asked: one that hippo stays silent on is left out.
pub fn examples(e: &mut Engine, ns: &str, scope: &[&str], personal: bool, n: usize) -> Result<Vec<String>> {
    let mems = e.list(ns, 200, None)?;
    let mut qs: Vec<(i64, String)> = Vec::new();
    let mut add = |id: i64, q: String| {
        if !qs.iter().any(|(_, x)| *x == q) {
            qs.push((id, q));
        }
    };
    for m in &mems {
        let c = secrets::redact_memory(&m.text, m.key.as_deref(), &m.tags);
        for (k, _, counts) in glossary::tools_in(&c.text) {
            let cat = glossary::category(k);
            if let Some((_, q)) = ASK.iter().find(|(p, _)| counts && !personal && cat.starts_with(p)) {
                add(m.id, q.to_string());
            }
        }
        if let Some(how) = c.text.lines().next().and_then(|l| l.strip_prefix("Playbook: ")) {
            add(m.id, format!("How do we {how}?"));
            continue;
        }
        let last = c.key.as_deref().and_then(|k| k.rsplit('.').next());
        let says = |w: &&str| {
            w.len() > 2
                && !w.ends_with('s')
                && !w.starts_with(|c: char| c.is_ascii_digit())
                && !VAGUE.contains(w)
        };
        if let Some(what) = last.filter(says) {
            let what = what.replace(['-', '_'], " ");
            add(m.id, format!("What is {} {what}?", if personal { "my" } else { "our" }));
        }
    }
    // What everyone can follow comes first, a question made from a key last.
    qs.sort_by_key(|(_, q)| match q.as_str() {
        q if ASK.iter().any(|(_, a)| *a == q) => 0,
        q if q.starts_with("How") => 1,
        _ => 2,
    });
    let mut out = Vec::new();
    let mut used: HashSet<i64> = HashSet::new();
    for (id, q) in qs.into_iter().take(24) {
        if out.len() == n {
            break;
        }
        // One question per memory, and only if that memory answers it.
        if !used.contains(&id) && e.recall(scope, &q, 5)?.first().is_some_and(|h| h.memory.id == id) {
            used.insert(id);
            out.push(q);
        }
    }
    Ok(out)
}

/// The attribute word of a question ("vet" of "who is Miso's vet?").
pub fn asked_word(q: &str) -> Option<String> {
    asked::asked(q).map(|a| a.word)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_are_what_the_text_says() {
        let n = names("Deploy with scripts/ship.sh to Fly.io; PostgreSQL needs `REDIS_URL`");
        let has = |kind: &str, id: &str| n.iter().any(|x| x.kind == kind && x.id == id);
        assert!(has("file", "scripts/ship.sh") && has("tool", "flyio") && has("tool", "postgres"), "{n:?}");
        assert!(has("code", "REDIS_URL"), "{n:?}");
        assert_eq!(n.iter().find(|x| x.id == "postgres").unwrap().label, "PostgreSQL");
        assert_eq!(
            names("CI runs on GitHub Actions").iter().map(|n| &*n.id).collect::<Vec<_>>(),
            ["githubactions"]
        );
        assert!(names("User likes hiking in the rain").is_empty());
    }

    #[test]
    fn a_key_family_leaves_out_the_project() {
        assert_eq!(family("deploy.target", "shop"), Some("deploy"));
        assert_eq!(family("shop.deploy.target", "shop"), Some("deploy"));
        assert_eq!(family("shop", "shop"), Some("shop"));
        assert_eq!(family("", "shop"), None);
    }

    #[test]
    fn the_past_of_a_memory_follows_it() {
        let mut e = Engine::in_memory(None).unwrap();
        for t in ["We deploy to Heroku", "We deploy to Fly.io", "We deploy to Railway"] {
            e.remember("p", t, Some("deploy.target"), &[], None).unwrap();
        }
        let live = e.list("p", 9, None).unwrap()[0].id;
        let old = replaced(e.conn(), &["p"], &HashSet::from([live])).unwrap();
        assert_eq!(old.iter().map(|o| o.by).collect::<Vec<_>>(), [old[1].memory.id, live]);
        assert!(replaced(e.conn(), &["p"], &HashSet::new()).unwrap().is_empty());
        assert!(derived(e.conn()).unwrap().is_empty());
    }
}
