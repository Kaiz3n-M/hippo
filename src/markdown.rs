//! `hippo-mem export --format markdown` and `--format skills`.
//!
//! The Markdown is for reading; each memory also carries its export record in
//! a comment, so `hippo-mem import` gets back the same keys, tags and dates and
//! adds nothing twice. The text between the two comments is what is imported,
//! so an edit there counts.

use crate::engine::Engine;
use crate::{playbook, transfer};
use anyhow::{Context, Result, bail};
use serde_json::Value;
use std::collections::BTreeMap;
use std::io::Read;
use std::path::{Path, PathBuf};

/// How an export in Markdown begins.
pub const HEAD: &str = "<!-- hippo-mem export 1 -->";
const OPEN: &str = "<!-- hippo:memory ";
const CLOSE: &str = "<!-- /hippo -->";

/// A record as a comment: no ">" in it, which could end the comment.
fn comment(v: &Value) -> String {
    format!("{OPEN}{} -->", crate::visible::escaped(&v.to_string()).replace('>', "\\u003e"))
}

fn kind(v: &Value) -> (u8, &'static str) {
    let key = v["key"].as_str();
    let text = v["text"].as_str().unwrap_or_default();
    if playbook::is(key, text) {
        (2, "Playbooks")
    } else if key.is_some() {
        (0, "Facts")
    } else {
        (1, "Notes")
    }
}

fn entry(v: &Value) -> String {
    let mut record = v.clone();
    let text = v["text"].as_str().unwrap_or_default().to_string();
    let title = v["key"].as_str().map(|k| format!("### {}\n\n", k.replace(['\n', '\r'], " ")));
    // A text that would end its own block, or lose an edge, stays in the record.
    let inside = text.contains(CLOSE) || text.contains('\r') || text.trim() != text;
    if !inside && let Some(o) = record.as_object_mut() {
        o.remove("text");
    }
    let shown = if inside { "(kept in the comment above)".to_string() } else { text };
    format!("{}{}\n{shown}\n{CLOSE}\n\n", title.unwrap_or_default(), comment(&record))
}

/// The export of `only` (or everything) as one file per project.
pub fn export(engine: &mut Engine, only: Option<&str>) -> Result<(BTreeMap<String, String>, usize)> {
    let mut lines = Vec::new();
    let n = transfer::export(engine, only, false, &mut lines)?;
    let mut by: BTreeMap<String, BTreeMap<(u8, &str), Vec<Value>>> = BTreeMap::new();
    for line in String::from_utf8(lines)?.lines() {
        let v: Value = serde_json::from_str(line)?;
        let ns = v["namespace"].as_str().unwrap_or("default").to_string();
        by.entry(ns).or_default().entry(kind(&v)).or_default().push(v);
    }
    let files = by
        .into_iter()
        .map(|(ns, kinds)| {
            let mut out = format!("## {}\n\n", crate::visible::text(&ns).replace('\n', " "));
            for ((_, title), all) in kinds {
                out.push_str(&format!("**{title}**\n\n"));
                all.iter().for_each(|v| out.push_str(&entry(v)));
            }
            (ns, out)
        })
        .collect();
    Ok((files, n))
}

/// A file name for a project or playbook name: nothing that leaves the folder.
fn slug(name: &str) -> String {
    let s: String = name
        .chars()
        .map(|c| if c.is_alphanumeric() || matches!(c, '-' | '_') { c.to_ascii_lowercase() } else { '-' })
        .collect();
    let s: Vec<&str> = s.split('-').filter(|p| !p.is_empty()).collect();
    let s: String = s.join("-").chars().take(64).collect();
    if s.is_empty() { "unnamed".into() } else { s }
}

/// FNV-1a: tells whether a file is as hippo left it.
fn sum(s: &str) -> u64 {
    s.bytes().fold(0xcbf2_9ce4_8422_2325, |h, b| (h ^ u64::from(b)).wrapping_mul(0x100_0000_01b3))
}

const BY: &str = "<!-- written by hippo-mem export ";

/// `body` with the line by which hippo knows its own file again.
fn signed(body: &str) -> String {
    format!("{body}{BY}{:016x} -->\n", sum(body))
}

/// Whether `file` is one hippo wrote and nobody has changed.
fn ours(file: &Path) -> bool {
    let Ok(s) = std::fs::read_to_string(file) else { return false };
    let Some(at) = s.rfind(BY) else { return false };
    s == signed(&s[..at])
}

/// Write `body` to `file` unless something else is there. Links are not followed.
fn put(file: &Path, body: &str) -> Result<bool> {
    let there = std::fs::symlink_metadata(file);
    if let Ok(m) = &there
        && !(m.is_file() && ours(file))
    {
        return Ok(false);
    }
    std::fs::write(file, signed(body)).with_context(|| format!("writing {}", file.display()))?;
    Ok(true)
}

fn folder(dir: &Path) -> Result<()> {
    std::fs::create_dir_all(dir).with_context(|| format!("making {}", dir.display()))
}

fn said(written: usize, kept: &[PathBuf], what: &str) -> String {
    let mut out = format!("wrote {written} {what}");
    for f in kept {
        out.push_str(&format!(
            "\nleft as it is, hippo-mem did not write it or it was changed since: {}",
            f.display()
        ));
    }
    out
}

/// One stream, or a file per project in `to`.
pub fn write(engine: &mut Engine, only: Option<&str>, to: Option<&Path>) -> Result<(String, String)> {
    let (files, n) = export(engine, only)?;
    let Some(dir) = to else {
        let all: String = files.values().map(String::as_str).collect();
        return Ok((format!("{HEAD}\n# hippo-mem memories\n\n{all}"), format!("exported {n} memories")));
    };
    folder(dir)?;
    let (mut written, mut kept, mut used) = (0, Vec::new(), Vec::<String>::new());
    for (ns, body) in files {
        let mut name = slug(&ns);
        while used.contains(&name) {
            name.push('_');
        }
        used.push(name.clone());
        let file = dir.join(format!("{name}.md"));
        if put(&file, &format!("{HEAD}\n# hippo-mem memories\n\n{body}"))? {
            written += 1;
        } else {
            kept.push(file);
        }
    }
    Ok((String::new(), format!("exported {n} memories: {}", said(written, &kept, "files"))))
}

/// Each playbook as `<to>/<name>/SKILL.md`.
pub fn skills(engine: &mut Engine, only: Option<&str>, to: &Path) -> Result<String> {
    let mut lines = Vec::new();
    transfer::export(engine, only, false, &mut lines)?;
    folder(to)?;
    let (mut written, mut kept, mut used) = (0, Vec::new(), Vec::<String>::new());
    for line in String::from_utf8(lines)?.lines() {
        let v: Value = serde_json::from_str(line)?;
        let text = v["text"].as_str().unwrap_or_default();
        if !playbook::is(v["key"].as_str(), text) {
            continue;
        }
        let Some(p) = playbook::parse(text) else { continue };
        let mut name = slug(&p.name);
        // Two projects may have one name for different steps.
        if used.contains(&name) {
            name = slug(&format!("{name}-{}", v["namespace"].as_str().unwrap_or_default()));
        }
        while used.contains(&name) {
            name.push('_');
        }
        used.push(name.clone());
        let when =
            if p.when.is_empty() { p.name.clone() } else { format!("{}. Use when {}", p.name, p.when) };
        let body = format!(
            "---\nname: {name}\ndescription: {}\n---\n\n# {}\n\n{}\n",
            Value::from(when),
            p.name,
            text.split_once('\n').map_or("", |x| x.1)
        );
        let dir = to.join(&name);
        if std::fs::symlink_metadata(&dir).is_ok_and(|m| !m.is_dir()) {
            kept.push(dir);
            continue;
        }
        folder(&dir)?;
        let file = dir.join("SKILL.md");
        if put(&file, &body)? {
            written += 1;
        } else {
            kept.push(file);
        }
    }
    if written == 0 && kept.is_empty() {
        return Ok("no playbooks to write".into());
    }
    Ok(said(written, &kept, "skills"))
}

/// The export records of a Markdown export, as JSON Lines.
pub fn lines(s: &str) -> Result<String> {
    let mut out = String::new();
    let mut rest = s.lines();
    while let Some(line) = rest.next() {
        let Some(json) = line.trim().strip_prefix(OPEN).and_then(|l| l.strip_suffix(" -->")) else {
            continue;
        };
        let mut v: Value = serde_json::from_str(json).context("a hippo-mem comment that is not JSON")?;
        let mut text = Vec::new();
        let mut closed = false;
        for l in rest.by_ref() {
            if l.trim() == CLOSE {
                closed = true;
                break;
            }
            text.push(l);
        }
        if !closed {
            bail!("a memory without its end ({CLOSE})");
        }
        if v.get("text").is_none() {
            v["text"] = Value::from(text.join("\n"));
        }
        out.push_str(&format!("{v}\n"));
    }
    Ok(out)
}

fn is_export(s: &str) -> bool {
    s.trim_start_matches('\u{feff}').starts_with(HEAD)
}

/// Whether the file at `path` is one that `export --format markdown` wrote.
pub fn is_export_file(path: &Path) -> bool {
    let mut start = Vec::new();
    let file = std::fs::File::open(path);
    // Twice as long in UTF-16.
    file.is_ok_and(|f| f.take(2 * HEAD.len() as u64 + 3).read_to_end(&mut start).is_ok()) && {
        start.truncate(start.len() & !1);
        match crate::import::text_of(&start) {
            Some(t) => is_export(&t),
            None => is_export(&String::from_utf8_lossy(&start)),
        }
    }
}

/// The records of the Markdown exports at `path`, a file or a folder; None
/// where there is none. With whether a folder has other notes beside them.
pub fn read(path: &Path, all: bool) -> Result<Option<(String, bool)>> {
    let (files, others) = if path.is_dir() {
        crate::import::exports(path, all)?
    } else if is_export_file(path) {
        (vec![path.to_path_buf()], false)
    } else {
        return Ok(None);
    };
    let mut out = String::new();
    for f in &files {
        let s = crate::import::read_text(f)?;
        out.push_str(&lines(&s).with_context(|| f.display().to_string())?);
    }
    Ok((!files.is_empty()).then_some((out, others)))
}

#[cfg(test)]
mod tests {
    use super::*;

    const BOOK: &str =
        "Playbook: Ship the shop\nWhen: a release is asked for\n1. Run `make test`\n2. Run `make ship`";

    fn store() -> Engine {
        let mut e = Engine::in_memory(None).unwrap();
        e.remember(
            "shop",
            "The shop deploys to Fly.io -> main",
            Some("deploy.target"),
            &["ops".into()],
            None,
        )
        .unwrap();
        e.remember("shop", "A note\n\n## with a heading\nand <!-- /hippo --> in it", None, &[], None)
            .unwrap();
        e.remember("global", "User prefers pnpm", None, &[], None).unwrap();
        e.remember("shop", BOOK, Some("playbook.ship-the-shop"), &[], None).unwrap();
        e
    }

    fn all(e: &mut Engine) -> String {
        let mut b = Vec::new();
        transfer::export(e, None, false, &mut b).unwrap();
        String::from_utf8(b).unwrap()
    }

    #[test]
    fn markdown_goes_back_in_with_keys_and_without_doubles() {
        let mut a = store();
        let (md, _) = write(&mut a, None, None).unwrap();
        let mut b = Engine::in_memory(None).unwrap();
        let back = lines(&md).unwrap();
        let r = transfer::import(&mut b, back.as_bytes(), None, false).unwrap();
        assert_eq!((r.saved, r.duplicates), (4, 0), "{md}");
        let sorted = |s: String| {
            // Where it came from is "import" now.
            let mut v: Vec<String> =
                s.lines().map(|l| l.split(",\"source\"").next().unwrap().to_string()).collect();
            v.sort();
            v
        };
        assert_eq!(sorted(all(&mut a)), sorted(all(&mut b)));
        for e in [&mut a, &mut b] {
            let r = transfer::import(e, back.as_bytes(), None, false).unwrap();
            assert_eq!((r.saved, r.duplicates), (0, 4));
        }
    }

    #[test]
    fn a_file_hippo_did_not_write_is_left() {
        let dir = std::env::temp_dir().join(format!("hippo-skills-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let mut e = store();
        let file = dir.join("ship-the-shop").join("SKILL.md");
        assert_eq!(skills(&mut e, None, &dir).unwrap(), "wrote 1 skills");
        assert!(std::fs::read_to_string(&file).unwrap().contains("name: ship-the-shop\n"));
        // Its own, unchanged: written again.
        assert_eq!(skills(&mut e, None, &dir).unwrap(), "wrote 1 skills");
        std::fs::write(&file, "mine").unwrap();
        assert!(skills(&mut e, None, &dir).unwrap().contains("left as it is"));
        assert_eq!(std::fs::read_to_string(&file).unwrap(), "mine");
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
