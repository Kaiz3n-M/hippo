//! `hippo-mem lint`: the notes files agents read, checked where they are.
//!
//! A line of `CLAUDE.md`, `AGENTS.md`, a rules folder or Claude Code's memory
//! is checked like a memory that names code (see `stale`), with the commit
//! that wrote the line as the moment it was saved: only what held then and
//! does not hold now is said. An example path, a placeholder, another
//! repository's file or "we removed x" never held, so it is not. A file git
//! does not track is taken as written at its last change. Nothing is written,
//! imported or changed, and of a file only the names in a line are printed.

use crate::stale::{self, Probe, Prov, Ref};
use crate::{import, secrets, shell, versions};
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::path::{Path, PathBuf};

/// What Claude Code loads of `MEMORY.md` (code.claude.com/docs/en/memory).
const LOADED_LINES: usize = 200;
const LOADED_BYTES: usize = 25 * 1024;
/// Larger files and longer ones are not read through for names.
const MAX_BYTES: u64 = 1 << 20;
const MAX_LINES: usize = 5000;
/// Where code is not searched for identifiers: the notes would find themselves.
const NOTES: &[&str] = &[":(exclude)*.md", ":(exclude)*.mdc", ":(exclude,glob)**/.cursorrules"];

/// What to do about one line.
#[derive(Debug, PartialEq)]
pub struct Warning {
    pub file: String,
    pub line: usize,
    pub what: Vec<String>,
}

#[derive(Debug, Default)]
pub struct Report {
    pub warnings: Vec<Warning>,
    /// A `MEMORY.md` that is not loaded whole: what to say of it.
    pub long: Vec<String>,
    pub files: usize,
    /// No repository: lines can't be checked.
    pub no_repo: bool,
}

struct Notes {
    path: PathBuf,
    shown: String,
    /// The folder paths in it may also be read from, relative to the root.
    folder: String,
    lines: Vec<String>,
}

/// Check the notes of the project that `dir` is in. `claude` is Claude Code's
/// config folder, `home` the user's.
pub fn check(dir: &Path, claude: &Path, home: &Path) -> Report {
    let real = |p: &Path| dunce::canonicalize(p).unwrap_or_else(|_| p.to_path_buf());
    let dir = real(dir);
    let repo = crate::project::root_of(&dir).map(Path::to_path_buf);
    let root = repo.clone().unwrap_or_else(|| dir.clone());
    let (own, memory) = import::project_notes(&root, claude);
    let mut report = Report { no_repo: repo.is_none(), ..Default::default() };
    let shown = |p: &Path| match (p.strip_prefix(&root), p.strip_prefix(home)) {
        (Ok(rest), _) => rest.to_string_lossy().replace('\\', "/"),
        (_, Ok(rest)) => format!("~/{}", rest.to_string_lossy().replace('\\', "/")),
        _ => p.display().to_string(),
    };
    let mut seen = HashSet::new();
    let mut files = Vec::new();
    for (path, in_memory) in own.iter().map(|p| (p, false)).chain(memory.iter().map(|p| (p, true))) {
        // CLAUDE.md is often a link to AGENTS.md.
        let path = real(path);
        if !seen.insert(path.clone()) || std::fs::metadata(&path).map_or(true, |m| m.len() > MAX_BYTES) {
            continue;
        }
        let Ok(bytes) = std::fs::read(&path) else { continue };
        let text = String::from_utf8_lossy(&bytes);
        report.files += 1;
        if in_memory && path.file_name().is_some_and(|n| n == "MEMORY.md") {
            report.long.extend(too_long(&shown(&path), &text));
        }
        let inside = path.strip_prefix(&root).ok().and_then(Path::parent);
        files.push(Notes {
            shown: shown(&path),
            folder: inside.map(stale::rel_str).unwrap_or_default(),
            lines: text.lines().take(MAX_LINES).map(str::to_string).collect(),
            path,
        });
    }
    if repo.is_some() {
        report.warnings = outdated(&root, &files);
    }
    report
}

/// The first line of `MEMORY.md` that is not loaded whole.
fn too_long(shown: &str, text: &str) -> Option<String> {
    let lines = text.split_inclusive('\n').count();
    let mut bytes = 0;
    let first = text.split_inclusive('\n').enumerate().find_map(|(i, l)| {
        bytes += l.len();
        (i >= LOADED_LINES || bytes > LOADED_BYTES).then_some(i + 1)
    })?;
    Some(format!(
        "{shown}: {lines} lines, {:.1} KB; Claude Code loads the first {LOADED_LINES} lines or 25 KB, so nothing \
         from line {first} on is read at the start: keep one line per entry and move detail into topic files",
        text.len() as f64 / 1024.0
    ))
}

/// A line with something in it that does not hold now.
struct Suspect<'a> {
    file: usize,
    line: usize,
    text: &'a str,
    paths: Vec<String>,
    commands: Vec<(String, String)>,
    tools: Vec<&'static str>,
    symbols: Vec<String>,
    version: bool,
}

fn join(folder: &str, p: &str) -> String {
    if folder.is_empty() { p.to_string() } else { format!("{folder}/{p}") }
}

/// The lines with a name that does not hold now: nothing else needs history.
fn suspects<'a>(root: &Path, files: &'a [Notes], now: &mut Probe) -> Vec<Suspect<'a>> {
    let all: Vec<(usize, usize, &str, stale::Mentions)> = files
        .iter()
        .enumerate()
        .flat_map(|(i, f)| {
            f.lines.iter().enumerate().map(move |(n, l)| (i, n, l.as_str(), stale::mentions(l)))
        })
        .collect();
    let symbols: BTreeSet<&String> = all.iter().flat_map(|a| &a.3.symbols).collect();
    let words: Vec<&String> = symbols.into_iter().collect();
    let there = stale::grep_words(root, &words, None, NOTES);
    let texts: Vec<&str> = all.iter().map(|a| a.2).collect();
    let versions = versions::unmet(root, &texts);
    let mut out = Vec::new();
    for ((file, line, text, m), version) in all.into_iter().zip(versions) {
        let folder = &files[file].folder;
        let paths: Vec<String> = m
            .paths
            .into_iter()
            .filter(|p| {
                !now.exists(p) && !now.exists(&join(folder, p)) && (p.contains('/') || !now.has_name(p))
            })
            .collect();
        let commands: Vec<(String, String)> = m
            .commands
            .into_iter()
            .filter(|(r, n)| {
                let at = stale::script_file(now, r, Path::new(folder));
                !at.is_some_and(|f| now.scripts(&f).is_some_and(|s| s.contains(n)))
            })
            .collect();
        let tools: Vec<&str> = m.tools.into_iter().filter(|t| now.replaced_by(t).is_some()).collect();
        let symbols: Vec<String> =
            m.symbols.into_iter().filter(|s| there.as_ref().is_some_and(|t| !t.contains(s))).collect();
        if version || !(paths.is_empty() && commands.is_empty() && tools.is_empty() && symbols.is_empty()) {
            out.push(Suspect { file, line: line + 1, text, paths, commands, tools, symbols, version });
        }
    }
    out
}

/// The commit that wrote each line of a tracked file, None for a line not yet
/// committed; for a file git does not have, the last commit before its last
/// change.
fn written(root: &Path, file: &Notes) -> impl Fn(usize) -> Option<String> {
    let rel = file.path.strip_prefix(root).ok().map(stale::rel_str);
    let blame = rel.and_then(|r| stale::git(root, &["blame", "--porcelain", "--no-textconv", "--", &r]));
    let lines: Option<HashMap<usize, String>> = blame.map(|b| {
        b.lines()
            .filter_map(|l| {
                // "<commit> <line then> <line now> [count]"
                let mut w = l.split(' ');
                let sha = w.next().filter(|s| s.len() >= 40 && s.bytes().all(|b| b.is_ascii_hexdigit()))?;
                Some((w.nth(1)?.parse().ok()?, sha.to_string()))
            })
            .collect()
    });
    let before = lines.is_none().then(|| {
        let at = std::fs::metadata(&file.path).and_then(|m| m.modified()).ok()?;
        let secs = at.duration_since(std::time::UNIX_EPOCH).ok()?.as_secs();
        let out = stale::git(root, &["rev-list", "-1", &format!("--before=@{secs}"), "HEAD"])?;
        Some(out.trim().to_string()).filter(|s| !s.is_empty())
    });
    let before = before.flatten();
    move |line| match &lines {
        Some(l) => l.get(&line).filter(|s| s.bytes().any(|b| b != b'0')).cloned(),
        None => before.clone(),
    }
}

/// Of `paths` (with the notes file each is named in), those whose removal or
/// rename also changed that file: whoever did it saw the line and left it, as
/// in "x.rs was dropped". One call of git for all of them.
fn seen_when_removed<'a>(
    root: &Path,
    since: &str,
    paths: &[(String, &'a Path)],
) -> HashSet<(String, &'a Path)> {
    let range = format!("{since}..HEAD");
    let rel: Vec<Option<String>> =
        paths.iter().map(|(_, n)| n.strip_prefix(root).ok().map(stale::rel_str)).collect();
    let mut log = vec!["-c", "core.quotepath=off", "log", "--full-history", "--format=%x01", "--no-renames"];
    log.extend(["--name-status", &range, "--"]);
    log.extend(paths.iter().map(|(p, _)| p.as_str()));
    log.extend(rel.iter().flatten().map(String::as_str));
    let Some(out) = stale::git(root, &log) else { return HashSet::new() };
    // The newest commit first: a path's first removal is the one that counts.
    let commits: Vec<Vec<(&str, &str)>> =
        out.split('\u{1}').map(|c| c.lines().filter_map(|l| l.split_once('\t')).collect()).collect();
    let seen = |p: &str, notes: &str| {
        let under = format!("{p}/");
        let removed = |(how, f): &(&str, &str)| *how == "D" && (*f == p || f.starts_with(&under));
        commits.iter().find(|c| c.iter().any(removed)).is_some_and(|c| c.iter().any(|(_, f)| *f == notes))
    };
    paths
        .iter()
        .zip(&rel)
        .filter(|((p, _), n)| n.as_deref().is_some_and(|n| seen(p, n)))
        .map(|(x, _)| x.clone())
        .collect()
}

fn outdated(root: &Path, files: &[Notes]) -> Vec<Warning> {
    let mut now = Probe::new(root);
    let suspects = suspects(root, files, &mut now);
    let mut blamed = HashMap::new();
    let mut by_commit: BTreeMap<String, Vec<usize>> = BTreeMap::new();
    for (i, s) in suspects.iter().enumerate() {
        let of = blamed.entry(s.file).or_insert_with(|| written(root, &files[s.file]));
        if let Some(c) = of(s.line) {
            by_commit.entry(c).or_default().push(i);
        }
    }
    let claims: Vec<(i64, String, String)> = by_commit
        .iter()
        .flat_map(|(c, at)| at.iter().map(move |&i| (c, i)))
        .filter(|(_, i)| suspects[*i].version)
        .map(|(c, i)| (i as i64, c.clone(), suspects[i].text.to_string()))
        .collect();
    let mut moved = versions::since_written(root, &claims);
    let mut found: BTreeMap<usize, Vec<String>> = BTreeMap::new();
    for (commit, at) in &by_commit {
        let in_tree = |i: &usize| {
            let s = &suspects[*i];
            !(s.paths.is_empty() && s.commands.is_empty() && s.tools.is_empty())
        };
        // Listing a commit's files is only needed for names of files and commands.
        let then = if at.iter().any(in_tree) { Probe::at(root, commit) } else { None };
        let mut then = then.unwrap_or_else(|| Probe::new(Path::new("")));
        let named: BTreeSet<&String> = at.iter().flat_map(|&i| &suspects[i].symbols).collect();
        let words: Vec<&String> = named.into_iter().collect();
        let had = stale::grep_words(root, &words, Some(commit), NOTES).unwrap_or_default();
        let mut renames = None;
        // Files that are gone: (line, path, what to say).
        let mut gone_files: Vec<(usize, String, String)> = Vec::new();
        for &i in at {
            let s = &suspects[i];
            let file = &files[s.file];
            let mut what = Vec::new();
            let quick = |r: Ref, now: &mut Probe| {
                let p = Prov {
                    id: 0,
                    ns: String::new(),
                    text: String::new(),
                    root: root.to_path_buf(),
                    commit: None,
                    refs: vec![r],
                    gone: Vec::new(),
                };
                stale::quick(&p, now).pop().map(|r| r.text)
            };
            for p in &s.paths {
                let inside = join(&file.folder, p);
                let held = [p, &inside].into_iter().find(|p| then.exists(p)).cloned();
                let (path, r) = match held {
                    Some(h) => (h.clone(), Ref::File(h)),
                    None => match then.only(p).filter(|_| !p.contains('/')) {
                        Some(h) => (h.clone(), Ref::Name { name: p.clone(), path: h }),
                        None => continue,
                    },
                };
                gone_files.extend(quick(r, &mut now).map(|gone| (i, path, gone)));
            }
            for (runner, name) in &s.commands {
                let Some(f) = stale::script_file(&mut then, runner, Path::new(&file.folder)) else {
                    continue;
                };
                if then.scripts(&f).is_some_and(|all| all.contains(name)) {
                    let r = Ref::Script { runner: runner.clone(), file: f, name: name.clone() };
                    what.extend(
                        quick(r, &mut now).map(|t| format!("{t}: name what replaced it, or remove the line")),
                    );
                }
            }
            for t in &s.tools {
                if then.present(t) {
                    let r = Ref::Tool(t.to_string());
                    what.extend(quick(r, &mut now).map(|t| format!("{t}: change the line to match")));
                }
            }
            for sym in s.symbols.iter().filter(|s| had.contains(*s)) {
                what.push(format!("`{sym}` no longer appears in the code: correct the line or remove it"));
            }
            what.extend(moved.remove(&(i as i64)).unwrap_or_default());
            found.entry(i).or_default().extend(what);
        }
        if gone_files.is_empty() {
            continue;
        }
        let paths: Vec<(String, &Path)> =
            gone_files.iter().map(|(i, p, _)| (p.clone(), files[suspects[*i].file].path.as_path())).collect();
        let seen = seen_when_removed(root, commit, &paths);
        for ((i, path, gone), key) in gone_files.into_iter().zip(paths) {
            if seen.contains(&key) {
                continue;
            }
            let map = renames.get_or_insert_with(|| stale::renames(root, commit));
            found.entry(i).or_default().push(match stale::renamed_to(map, &path).filter(|n| now.exists(n)) {
                Some(new) => format!("{path} was renamed to {new}: update the path"),
                None => format!("{gone}: correct the line or remove it"),
            });
        }
    }
    found
        .into_iter()
        .filter(|(_, what)| !what.is_empty())
        .map(|(i, what)| Warning {
            file: files[suspects[i].file].shown.clone(),
            line: suspects[i].line,
            what,
        })
        .collect()
}

/// The report as printed.
pub fn describe(r: &Report) -> String {
    let safe = |s: &str| shell::seen(&secrets::redact(s).0);
    let mut out = String::new();
    for w in &r.warnings {
        out.push_str(&format!("{}:{}: {}\n", safe(&w.file), w.line, safe(&w.what.join("; "))));
    }
    for l in &r.long {
        out.push_str(&format!("{}\n", safe(l)));
    }
    let files = if r.files == 1 { "1 file".to_string() } else { format!("{} files", r.files) };
    if r.files == 0 {
        out.push_str("no notes files found for this project\n");
    } else if r.warnings.is_empty() && r.long.is_empty() {
        out.push_str(&format!("{files} checked, nothing to say. Nothing was changed.\n"));
    } else {
        let lines = match r.warnings.len() {
            1 => "1 line".to_string(),
            n => format!("{n} lines"),
        };
        out.push_str(&format!("{lines} to look at, {files} checked. Nothing was changed.\n"));
    }
    if r.no_repo {
        out.push_str("not in a git repository: only the length of MEMORY.md was checked\n");
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The measurement of `eval/files`: `HIPPO_FILES` is the cases file that
    /// `eval/files/cases.py` wrote, `HIPPO_HALF` is `dev` or `held`. Prints
    /// every warning, with its label where the set has one.
    #[test]
    #[ignore]
    fn replay_files() {
        let cases = std::fs::read_to_string(std::env::var("HIPPO_FILES").unwrap()).unwrap();
        let cases: serde_json::Value = serde_json::from_str(&cases).unwrap();
        let half = std::env::var("HIPPO_HALF").unwrap();
        for case in cases.as_array().unwrap().iter().filter(|c| c["half"] == half.as_str()) {
            let root = dunce::canonicalize(case["repo"].as_str().unwrap()).unwrap();
            let files: Vec<Notes> = case["files"]
                .as_array()
                .unwrap()
                .iter()
                // The refactor of a case may take a notes file with it.
                .filter(|f| root.join(f.as_str().unwrap()).is_file())
                .map(|f| {
                    let shown = f.as_str().unwrap().to_string();
                    let path = root.join(&shown);
                    let lines = std::fs::read_to_string(&path).unwrap().lines().map(str::to_string).collect();
                    let folder = stale::rel_str(Path::new(&shown).parent().unwrap());
                    Notes { path, shown, folder, lines }
                })
                .collect();
            let start = std::time::Instant::now();
            let warnings = outdated(&root, &files);
            let set = case["set"].as_str().unwrap();
            let name = root.file_name().unwrap().to_string_lossy();
            println!("T\t{set}\t{name}\t{} files\t{:?}", files.len(), start.elapsed());
            for w in warnings {
                let text = &files.iter().find(|f| f.shown == w.file).unwrap().lines[w.line - 1];
                let label = case["labels"][format!("{}:{}", w.file, w.line)].as_bool();
                println!(
                    "W\t{set}\t{name}\t{}:{}\t{label:?}\t{}\t{text}",
                    w.file,
                    w.line,
                    w.what.join(" ;; ")
                );
            }
        }
    }
}
