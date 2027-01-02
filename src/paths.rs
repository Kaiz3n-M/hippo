//! `hippo-mem remember --path "src/api/**" "…"`: a memory tied to files. The hook
//! that speaks while the agent works (`look`) offers it when a matching file
//! is edited.
//!
//! The globs are relative to the project's folder, with `/` on every system.
//! They are kept in a table of their own, made when the first one is saved:
//! an older hippo does not see it and reads the store as before. Its triggers
//! hold for that older hippo too: the globs go with their memory, and pass to
//! the one that replaces it.

use crate::engine::{Engine, Memory};
use crate::{inject, secrets};
use anyhow::{Result, bail};
use rusqlite::{Connection, OptionalExtension, params};
use std::collections::{HashMap, HashSet};

const SCHEMA: &str = "
CREATE TABLE IF NOT EXISTS memory_paths (memory_id INTEGER PRIMARY KEY, globs TEXT NOT NULL);
CREATE TRIGGER IF NOT EXISTS memory_paths_gone AFTER DELETE ON memories
BEGIN DELETE FROM memory_paths WHERE memory_id = OLD.id; END;
CREATE TRIGGER IF NOT EXISTS memory_paths_on AFTER UPDATE OF superseded_by ON memories
WHEN NEW.superseded_by IS NOT NULL
BEGIN
    INSERT OR IGNORE INTO memory_paths SELECT NEW.superseded_by, globs FROM memory_paths
    WHERE memory_id = OLD.id
      AND (SELECT namespace FROM memories WHERE id = NEW.superseded_by) = OLD.namespace;
END;
";

/// Globs of one memory, and the longest one (characters).
const MAX: usize = 8;
const MAX_CHARS: usize = 200;

/// A glob as it is stored: `/` between folders, none at the start or end.
/// Nothing that could lead out of the project.
pub fn clean(given: &str) -> Result<String> {
    let g = given.trim().replace('\\', "/");
    let drive = g.as_bytes().get(1) == Some(&b':');
    if g.starts_with('/') || g.starts_with('~') || drive {
        bail!("--path {given:?}: give it relative to the project's folder");
    }
    let parts: Vec<&str> = g.split('/').filter(|p| !p.is_empty() && *p != ".").collect();
    if parts.contains(&"..") {
        bail!("--path {given:?}: it may not lead out of the project's folder");
    }
    if g.contains(['{', '}', '[', ']', '\n']) || g.chars().count() > MAX_CHARS {
        bail!("--path {given:?}: only names, *, ** and ? are read, in up to {MAX_CHARS} characters");
    }
    if parts.is_empty() {
        bail!("--path {given:?}: it names no file");
    }
    Ok(parts.join("/"))
}

/// All of `given` cleaned, without repeats.
pub fn cleaned(given: &[String]) -> Result<Vec<String>> {
    let mut out: Vec<String> = Vec::new();
    for g in given {
        let g = clean(g)?;
        if !out.contains(&g) {
            out.push(g);
        }
    }
    if out.len() > MAX {
        bail!("a memory takes up to {MAX} paths");
    }
    Ok(out)
}

/// What another store or a teammate's file says, without what does not pass.
pub fn read(v: Option<&serde_json::Value>) -> Vec<String> {
    let all = v.and_then(|v| v.as_array()).into_iter().flatten();
    all.filter_map(|g| clean(g.as_str()?).ok()).take(MAX).collect()
}

/// `?` is one character, `*` any within a name, `**` any folders. A glob that
/// names a folder holds all that is in it.
fn matches(glob: &str, path: &str) -> bool {
    fn name(g: &[char], n: &[char]) -> bool {
        match g.split_first() {
            None => n.is_empty(),
            Some(('*', rest)) => (0..=n.len()).any(|i| name(rest, &n[i..])),
            Some((c, rest)) => n.split_first().is_some_and(|(d, n)| (*c == '?' || c == d) && name(rest, n)),
        }
    }
    fn walk(g: &[&str], p: &[&str]) -> bool {
        match g.split_first() {
            // All of the glob matched: the path, or a folder it is in.
            None => true,
            Some((&"**", [])) => !p.is_empty(),
            Some((&"**", rest)) => (0..=p.len()).any(|i| walk(rest, &p[i..])),
            Some((first, rest)) => p.split_first().is_some_and(|(n, p)| {
                let chars = |s: &str| s.chars().collect::<Vec<_>>();
                name(&chars(first), &chars(n)) && walk(rest, p)
            }),
        }
    }
    let split = |s: &str| if cfg!(windows) { s.to_lowercase() } else { s.to_string() };
    let (glob, path) = (split(glob), split(path));
    let g: Vec<&str> = glob.split('/').collect();
    let p: Vec<&str> = path.split('/').collect();
    walk(&g, &p)
}

/// `file` within the project at `root`, with `/`; None outside it.
pub fn within(root: &str, file: &str) -> Option<String> {
    let (root, file) = (root.replace('\\', "/"), file.replace('\\', "/"));
    let root = root.trim_end_matches('/');
    let same = |a: &str, b: &str| if cfg!(windows) { a.eq_ignore_ascii_case(b) } else { a == b };
    let rel = if file.starts_with('/') || file.as_bytes().get(1) == Some(&b':') {
        let head = file.get(..root.len())?;
        if root.is_empty() || !same(head, root) {
            return None;
        }
        file[root.len()..].strip_prefix('/')?
    } else {
        file.as_str()
    };
    clean(rel).ok()
}

fn there(c: &Connection) -> Result<bool> {
    let q = "SELECT 1 FROM sqlite_master WHERE type = 'table' AND name = 'memory_paths'";
    Ok(c.prepare_cached(q)?.exists([])?)
}

/// What the attached database `from` says of the memories that are here too.
pub fn copy(c: &Connection, from: &str) -> Result<()> {
    let q = format!("SELECT 1 FROM {from}.sqlite_master WHERE type = 'table' AND name = 'memory_paths'");
    if c.prepare(&q)?.exists([])? {
        c.execute_batch(SCHEMA)?;
        c.execute_batch(&format!(
            "INSERT INTO main.memory_paths SELECT memory_id, globs FROM {from}.memory_paths
             WHERE memory_id IN (SELECT id FROM main.memories)"
        ))?;
    }
    Ok(())
}

/// The globs of memory `id`; empty for most.
pub fn of(c: &Connection, id: i64) -> Result<Vec<String>> {
    if !there(c)? {
        return Ok(vec![]);
    }
    let q = "SELECT globs FROM memory_paths WHERE memory_id = ?1";
    let v: Option<String> = c.prepare_cached(q)?.query_row([id], |r| r.get(0)).optional()?;
    Ok(v.map(|v| v.lines().map(str::to_string).collect()).unwrap_or_default())
}

/// Tie memory `id` to `globs`, beside those it has. One that names something on
/// the never-save list is left out, as everything stored beside a memory is.
pub fn add(e: &Engine, id: i64, globs: &[String]) -> Result<()> {
    let c = e.conn();
    if globs.is_empty() {
        return Ok(());
    }
    let mut fit = Vec::new();
    for g in globs {
        if !crate::never::on_memory(e, id, g)? {
            fit.push(g);
        }
    }
    if fit.is_empty() {
        return Ok(());
    }
    c.execute_batch(SCHEMA)?;
    let mut all = of(c, id)?;
    all.extend(fit.into_iter().filter(|g| !all.contains(g)).cloned().collect::<Vec<_>>());
    all.truncate(MAX);
    c.execute("INSERT OR REPLACE INTO memory_paths VALUES (?1, ?2)", params![id, all.join("\n")])?;
    Ok(())
}

/// Characters of globs in a label; the first is always there.
const LABEL: usize = 160;

/// "(only for src/api/**)", as every reader of the memory sees it: without it
/// an agent takes the note to hold everywhere. The globs may come from a
/// teammate's file, so what reads as an instruction in them is not repeated.
fn label(globs: &str) -> String {
    let globs: String = globs.chars().filter(|c| *c == '\n' || !c.is_control()).collect();
    let words = secrets::redact(&globs.replace('\n', ", ")).0;
    if inject::flag(&words).is_some() || globs.lines().any(|g| inject::key(Some(g)).is_some()) {
        return "(only for some files)".into();
    }
    let all: Vec<&str> = words.split(", ").collect();
    let mut used = 0;
    let fit = |g: &&&str| {
        used += g.chars().count() + 2;
        used <= LABEL
    };
    let n = all.iter().take_while(fit).count().max(1);
    let more = if n < all.len() { format!(" and {} more", all.len() - n) } else { String::new() };
    format!("(only for {}{more})", all[..n].join(", "))
}

/// The labels of those among `ids` that have paths: one question for all, and
/// none past whether the table is there in a store without paths.
pub fn labels(c: &Connection, ids: &[i64]) -> HashMap<i64, String> {
    let read = || -> Result<HashMap<i64, String>> {
        if ids.is_empty() || !there(c)? {
            return Ok(HashMap::new());
        }
        let q =
            "SELECT memory_id, globs FROM memory_paths WHERE memory_id IN (SELECT value FROM json_each(?1))";
        let mut s = c.prepare_cached(q)?;
        let rows = s.query_map([serde_json::to_string(ids)?], |r| Ok((r.get(0)?, r.get::<_, String>(1)?)))?;
        Ok(rows.map(|r| r.map(|(id, g)| (id, label(&g)))).collect::<rusqlite::Result<_>>()?)
    };
    read().unwrap_or_else(|x| {
        eprintln!("hippo-mem: which files a memory is for: {x:#}");
        HashMap::new()
    })
}

/// `labels` for a list of memories.
pub fn of_all<'a>(c: &Connection, mems: impl IntoIterator<Item = &'a Memory>) -> HashMap<i64, String> {
    labels(c, &mems.into_iter().map(|m| m.id).collect::<Vec<_>>())
}

/// All memories that wait for their files.
pub fn ids(c: &Connection) -> Result<HashSet<i64>> {
    if !there(c)? {
        return Ok(HashSet::new());
    }
    let mut q = c.prepare_cached("SELECT memory_id FROM memory_paths")?;
    Ok(q.query_map([], |r| r.get(0))?.collect::<rusqlite::Result<_>>()?)
}

/// " (only for src/api/**)", what goes after the number of memory `id`.
pub fn after(only: &HashMap<i64, String>, id: i64) -> String {
    only.get(&id).map(|l| format!(" {l}")).unwrap_or_default()
}

/// The same for a single memory.
pub fn shown(c: &Connection, id: i64) -> String {
    after(&labels(c, &[id]), id)
}

/// The live memories of `nss` that are for `file` (as `within` has it), the
/// newest first.
pub fn matching(c: &Connection, nss: &[&str], file: &str) -> Result<Vec<Memory>> {
    if !there(c)? {
        return Ok(vec![]);
    }
    let mut q = c.prepare_cached(
        "SELECT m.id, m.namespace, p.globs, m.text, m.key, m.tags, m.created_at
         FROM memory_paths p JOIN memories m ON m.id = p.memory_id
         WHERE m.superseded_by IS NULL ORDER BY m.id DESC",
    )?;
    let mut rows = q.query([])?;
    let mut out = Vec::new();
    while let Some(r) = rows.next()? {
        let (ns, globs): (String, String) = (r.get(1)?, r.get(2)?);
        if !nss.contains(&ns.as_str()) || !globs.lines().any(|g| matches(g, file)) {
            continue;
        }
        let tags: String = r.get::<_, Option<String>>(5)?.unwrap_or_default();
        out.push(Memory {
            id: r.get(0)?,
            text: r.get(3)?,
            key: r.get(4)?,
            tags: tags.split(',').filter(|t| !t.is_empty()).map(str::to_string).collect(),
            created_at: r.get(6)?,
        });
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn globs_match_as_said() {
        for (glob, yes, no) in [
            ("src/api/**", "src/api/v1/user.rs", "src/apix/a.rs"),
            ("src/api", "src/api/a.rs", "src/a.rs"),
            ("src/*.rs", "src/a.rs", "src/b/a.rs"),
            ("**/*.test.ts", "a.test.ts", "a.ts"),
            ("**/*.test.ts", "web/x/a.test.ts", "web/x/test.ts"),
            ("docs/?.md", "docs/a.md", "docs/ab.md"),
            ("Makefile", "Makefile", "sub/Makefile"),
        ] {
            assert!(matches(glob, yes), "{glob} {yes}");
            assert!(!matches(glob, no), "{glob} {no}");
        }
    }

    #[test]
    fn nothing_leads_out_of_the_project() {
        for bad in ["/etc/**", "../x", "a/../../x", "~/x", "C:\\x", "", "./", "src/{a,b}"] {
            assert!(clean(bad).is_err(), "{bad}");
        }
        assert_eq!(clean(".\\src\\api\\**").unwrap(), "src/api/**");
        assert_eq!(within("/r/shop", "/r/shop/src/a.rs").as_deref(), Some("src/a.rs"));
        assert_eq!(within("C:\\r\\shop", "C:\\r\\shop\\src\\a.rs").as_deref(), Some("src/a.rs"));
        for out in ["/r/shopping/a.rs", "/etc/passwd", "/r/shop/../x"] {
            assert_eq!(within("/r/shop", out), None, "{out}");
        }
    }
}
