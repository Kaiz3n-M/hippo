//! `hippo-mem lint`: the notes files agents read, checked where they are.
//!
//! Only two things are said of a line, each only of a file git tracks and of a
//! line that is committed:
//!
//! - it names a file or folder that was there in the commit that wrote the
//!   line, and that is now neither on disk, tracked nor ignored;
//! - it runs a script that the manifest of the notes file's own folder had
//!   then, and that no manifest of the repository has now.
//!
//! A line that speaks of a removal, a change or a ban is left alone. Beside
//! that, a `MEMORY.md` longer than Claude Code loads is said.
//!
//! Nothing is written. git is asked only what compares trees and reads
//! objects, with hooks off, so nothing the repository's settings name is
//! started. What could not be checked is said.

use crate::{import, project, secrets, shell, stale};
use serde_json::{Value, json};
use std::cell::Cell;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

/// What Claude Code loads of `MEMORY.md` (code.claude.com/docs/en/memory).
const LOADED_LINES: usize = 200;
const LOADED_BYTES: usize = 25 * 1024;
/// Larger files, and longer ones, are not read through for names.
const MAX_BYTES: u64 = 1 << 20;
const MAX_LINES: usize = 5000;
/// Most manifests of one kind compared, and most of git's output taken.
const MAX_MANIFESTS: usize = 500;
/// Most notes files checked, and most of a kind named as not checked.
const MAX_NOTES: usize = 2000;
const NAMED: usize = 20;
const MAX_OUT: u64 = 200 << 20;
/// What all calls of git may take together, lint's own work not counted.
const BUDGET: Duration = Duration::from_secs(20);

/// Words that make a line, or the item it is part of, speak of a removal, a
/// change or a ban.
#[rustfmt::skip]
const ABOUT_CHANGE: &[&str] = &[
    "archived", "avoid", "ban", "banned", "became", "become", "can't", "cannot", "deleted", "delete",
    "deletes", "deleting", "deprecated", "disappeared", "doesn't", "don't", "dont", "drop", "dropped", "drops", "forbid",
    "forbidden", "former", "formerly", "gone", "instead", "isn't", "aren't", "legacy", "longer", "merged",
    "migrate", "migrated", "move", "moved", "moves", "never", "no", "nor", "not", "now", "obsolete", "old",
    "older", "previous", "previously", "prohibit", "prohibited", "remove", "removed", "removes", "removing",
    "rename", "renamed", "renames", "replace", "replaced", "replaces", "retire", "retired", "split",
    "stopped", "superseded", "switched", "was", "were", "without", "won't",
];
/// The same for a heading, over everything under it.
#[rustfmt::skip]
const ABOUT_CHANGE_HEADING: &[&str] = &[
    "archive", "archived", "changelog", "changes", "deleted", "deprecated", "don't", "dont", "don'ts", "donts",
    "former", "gone", "history", "legacy", "moved", "never", "obsolete", "old", "previous", "removed",
    "renamed", "migration",
];
/// What says a command is meant for another folder than the notes file's own.
const ELSEWHERE: &[&str] = &[
    "cd ",
    "pushd ",
    "--workspace",
    "--filter",
    "--prefix",
    "--cwd",
    "--dir",
    " -C",
    " -w",
    " -f ",
    "--if-present",
];

/// In an HTML comment, which markdown does not show: say nothing of this line,
/// or, alone on a line, of the next line or fenced block.
const IGNORE: &str = "hippo-lint-ignore";

/// What to do about one line.
#[derive(Debug)]
pub struct Warning {
    pub file: String,
    pub line: usize,
    pub what: Vec<Finding>,
}

/// One name in a line that no longer holds.
#[derive(Debug)]
pub struct Finding {
    /// `file`, `folder` or `script`.
    pub kind: &'static str,
    pub name: String,
    /// For a script: `npm`, `make` ..., and the manifest that had it.
    pub runner: Option<String>,
    pub manifest: Option<String>,
    pub renamed_to: Option<String>,
    /// The commit that removed it, and where it is not known, why. Looked for
    /// only for `--json`.
    pub commit: Option<String>,
    pub commit_unknown: Option<&'static str>,
    pub message: String,
}

/// A `MEMORY.md` that is not loaded whole.
#[derive(Debug)]
pub struct Long {
    pub file: String,
    pub lines: usize,
    pub bytes: usize,
    pub first_not_loaded: usize,
    pub message: String,
}

/// Something that was not checked.
#[derive(Debug)]
pub struct Skip {
    pub why: String,
    /// Lines that should have been checked were not; else it is outside what
    /// is checked at all.
    pub failed: bool,
}

#[derive(Debug, Default)]
pub struct Report {
    pub warnings: Vec<Warning>,
    pub long: Vec<Long>,
    /// Notes files whose lines were checked.
    pub checked: usize,
    /// `MEMORY.md` files whose length was checked.
    pub memories: usize,
    /// What could not be checked, and why.
    pub skipped: Vec<Skip>,
}

impl Report {
    fn failed(&mut self, why: impl Into<String>) {
        self.skipped.push(Skip { why: why.into(), failed: true });
    }

    fn left_out(&mut self, why: impl Into<String>) {
        self.skipped.push(Skip { why: why.into(), failed: false });
    }

    /// One entry for each of `names`, up to a number, and one for the rest.
    fn each(&mut self, failed: bool, names: &[String], why: impl Fn(&str) -> String) {
        for name in names.iter().take(NAMED) {
            self.skipped.push(Skip { why: why(&shell::seen(name)), failed });
        }
        if names.len() > NAMED {
            let rest = why(&format!("{} more like it", names.len() - NAMED));
            self.skipped.push(Skip { why: rest, failed });
        }
    }

    /// Whether every line that should have been checked was.
    pub fn complete(&self) -> bool {
        !self.skipped.iter().any(|s| s.failed)
    }

    /// The exit status of `--check`: 1 if there are lines to look at, else 2 if
    /// some could not be checked, else 0. `MEMORY.md` is the user's own, not
    /// the repository's, and changes nothing here.
    pub fn status(&self) -> i32 {
        match (self.warnings.is_empty(), self.complete()) {
            (false, _) => 1,
            (true, false) => 2,
            (true, true) => 0,
        }
    }
}

/// A notes file that git tracks.
struct Notes {
    /// Relative to the root, with `/`.
    rel: String,
    /// The folder it speaks for: its own, or the root for a rules folder.
    folder: String,
    lines: Vec<String>,
}

/// Check the notes of the project that `dir` is in. `claude` is Claude Code's
/// config folder, `home` the user's.
/// With `commits`, the commit that removed a script is looked for too.
pub fn check(dir: &Path, claude: &Path, home: &Path, commits: bool) -> Report {
    let real = |p: &Path| dunce::canonicalize(p).unwrap_or_else(|_| p.to_path_buf());
    let dir = real(dir);
    let repo = project::root_of(&dir).map(Path::to_path_buf);
    let root = repo.clone().unwrap_or_else(|| dir.clone());
    let mut report = Report::default();
    // A `.git` file that does not lead back here must lead nowhere.
    let dirs = repo.as_deref().and_then(project::git_dirs).filter(|d| leads_back(&root, &d.0));
    let mut roots = vec![root.clone()];
    if let Some((own, common)) = &dirs
        && own != common
        && common.file_name().is_some_and(|n| n == ".git")
    {
        roots.extend(common.parent().map(Path::to_path_buf));
    }
    for r in &roots {
        memory(&import::memory_index(claude, r), home, &mut report);
    }
    match (&repo, dirs) {
        (None, _) => report.failed("not in a git repository"),
        (Some(_), None) => report.failed("`.git` does not lead to a repository of this folder"),
        (Some(_), Some((own, common))) => {
            // A commit hook is given the index that is being committed: this
            // work tree's, or git's own temporary one beside it.
            let index =
                std::env::var_os("GIT_INDEX_FILE").and_then(|i| dunce::canonicalize(i).ok()).filter(|i| {
                    let name = i.file_name().and_then(|n| n.to_str()).unwrap_or_default();
                    i.parent() == Some(real(&own).as_path())
                        && (name == "index"
                            || name == "index.lock"
                            || name.starts_with("next-index-") && name.ends_with(".lock"))
                });
            let git = Git { root: root.clone(), common, index, spent: Cell::new(Duration::ZERO) };
            if let Err(why) = outdated(&git, commits, &mut report) {
                report.checked = 0;
                report.warnings.clear();
                report.failed(why);
            }
        }
    }
    report
}

/// Whether the git directory of a linked work tree names this folder's `.git`.
fn leads_back(root: &Path, own: &Path) -> bool {
    match std::fs::read_to_string(own.join("gitdir")) {
        Err(_) => true,
        Ok(back) => {
            let real = |p: PathBuf| dunce::canonicalize(p).ok();
            real(own.join(back.trim())).is_some_and(|b| Some(b) == real(root.join(".git")))
        }
    }
}

/// The length of one `MEMORY.md`, whatever its size.
fn memory(path: &Path, home: &Path, report: &mut Report) {
    let Ok(file) = std::fs::File::open(path) else { return };
    let mut read = std::io::BufReader::new(file.take(64 << 20));
    let (mut lines, mut bytes, mut first) = (0, 0, None);
    let mut line = Vec::new();
    loop {
        line.clear();
        match std::io::BufRead::read_until(&mut read, b'\n', &mut line) {
            Ok(0) => break,
            Ok(n) => {
                lines += 1;
                bytes += n;
                if first.is_none() && (lines > LOADED_LINES || bytes > LOADED_BYTES) {
                    first = Some(lines);
                }
            }
            Err(e) => {
                report.left_out(format!("MEMORY.md could not be read: {e}"));
                return;
            }
        }
    }
    report.memories += 1;
    let Some(first) = first else { return };
    let shown = match path.strip_prefix(home) {
        Ok(rest) => format!("~/{}", rest.to_string_lossy().replace('\\', "/")),
        Err(_) => path.display().to_string(),
    };
    let message = format!(
        "{shown}: {lines} lines, {:.1} KB; Claude Code loads the first {LOADED_LINES} lines or 25 KB, so nothing \
         from line {first} on is read at the start: keep one line per entry and move detail into topic files",
        bytes as f64 / 1024.0
    );
    report.long.push(Long { file: shown, lines, bytes, first_not_loaded: first, message });
}

/// git, reading only.
struct Git {
    root: PathBuf,
    /// The git directory the work trees share.
    common: PathBuf,
    /// The index a commit hook was given, inside this repository's own.
    index: Option<PathBuf>,
    /// Time spent waiting for git so far.
    spent: Cell<Duration>,
}

impl Git {
    /// What `git args` prints, given `input`; Err says why nothing can be told.
    /// `one` allows the exit status 1 that means "none".
    fn run(&self, args: &[&str], input: String, one: bool) -> Result<Vec<u8>, &'static str> {
        let left = BUDGET.saturating_sub(self.spent.get());
        if left.is_zero() {
            return Err("git took too long");
        }
        let mut c = Command::new("git");
        c.arg("-C").arg(&self.root);
        // Nothing the repository's settings name is started, and no lock taken.
        for set in [
            "core.fsmonitor=false",
            "core.untrackedCache=false",
            "core.hooksPath=/dev/null",
            "core.quotepath=off",
            "log.showSignature=false",
        ] {
            c.args(["-c", set]);
        }
        c.args(["--no-pager", "--no-optional-locks", "--no-replace-objects"]).args(args);
        for var in ["GIT_DIR", "GIT_WORK_TREE", "GIT_INDEX_FILE", "GIT_COMMON_DIR", "GIT_EXTERNAL_DIFF"] {
            c.env_remove(var);
        }
        if let Some(index) = &self.index {
            c.env("GIT_INDEX_FILE", index);
        }
        c.envs([("GIT_NO_LAZY_FETCH", "1"), ("GIT_OPTIONAL_LOCKS", "0"), ("GIT_TERMINAL_PROMPT", "0")]);
        let started = Instant::now();
        let mut child = c
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|_| "git could not be run (is it installed?)")?;
        let (Some(out), Some(mut to)) = (child.stdout.take(), child.stdin.take()) else {
            return Err("git could not be run");
        };
        std::thread::spawn(move || to.write_all(input.as_bytes()));
        let (send, got) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let mut s = Vec::new();
            let ok = out.take(MAX_OUT).read_to_end(&mut s).is_ok() && (s.len() as u64) < MAX_OUT;
            let _ = send.send(ok.then_some(s));
        });
        let printed = got.recv_timeout(left).ok();
        if printed.is_none() {
            let _ = child.kill();
        }
        let status = child.wait().ok().and_then(|s| s.code());
        self.spent.set(self.spent.get() + started.elapsed());
        match (printed, status) {
            (None, _) => Err("git took too long"),
            (Some(Some(s)), Some(0)) => Ok(s),
            (Some(Some(s)), Some(1)) if one => Ok(s),
            _ => Err("git can't read this repository"),
        }
    }

    fn text(&self, args: &[&str]) -> Result<String, &'static str> {
        self.run(args, String::new(), false).map(|o| String::from_utf8_lossy(&o).into_owned())
    }

    /// The text of each "<commit>:<path>" that is a file, in order, by
    /// `git cat-file --batch`; None where there is none.
    fn blobs(&self, names: &[String]) -> Result<Vec<Option<String>>, &'static str> {
        if names.is_empty() {
            return Ok(Vec::new());
        }
        let input = names.iter().map(|n| format!("{n}\n")).collect();
        let out = self.run(&["cat-file", "--batch"], input, false)?;
        let mut rest = &out[..];
        let mut one = || {
            // "<id> <type> <size>", the content; or "<name> missing".
            let end = rest.iter().position(|b| *b == b'\n')?;
            let head = String::from_utf8_lossy(&rest[..end]).into_owned();
            rest = &rest[end + 1..];
            let mut w = head.rsplit(' ');
            let (size, kind) = (w.next().and_then(|n| n.parse::<usize>().ok()), w.next());
            let Some(size) = size else { return Some(None) };
            let body = rest.get(..size)?;
            rest = rest.get(size + 1..)?;
            Some((kind == Some("blob")).then(|| String::from_utf8_lossy(body).into_owned()))
        };
        Ok(names.iter().map_while(|_| one()).collect())
    }
}

/// What git has now.
struct Tracked {
    files: BTreeSet<String>,
    /// Submodules.
    links: Vec<String>,
}

impl Tracked {
    fn read(git: &Git) -> Result<Tracked, &'static str> {
        let out = git.text(&["ls-files", "-z", "--stage"])?;
        let (mut files, mut links) = (BTreeSet::new(), Vec::new());
        for entry in out.split('\0') {
            let Some((head, path)) = entry.split_once('\t') else { continue };
            if head.starts_with("160000") {
                links.push(path.to_string());
            }
            files.insert(path.to_string());
        }
        Ok(Tracked { files, links })
    }

    /// A file of this name, or a folder with files.
    fn has(&self, p: &str) -> bool {
        let under = format!("{p}/");
        self.files.contains(p)
            || self.files.range(under.clone()..).next().is_some_and(|f| f.starts_with(&under))
    }

    /// Whether `p` may still be meant by something here: it is tracked, lies
    /// in a submodule, or a tracked file or folder further down ends with it.
    fn may_mean(&self, p: &str) -> bool {
        let tail = format!("/{p}");
        let inner = format!("/{p}/");
        self.has(p)
            || self.links.iter().any(|l| p.strip_prefix(l.as_str()).is_some_and(|r| r.starts_with('/')))
            || self.files.iter().any(|f| f.ends_with(&tail) || f.contains(&inner))
    }
}

fn join(folder: &str, p: &str) -> String {
    if folder.is_empty() { p.to_string() } else { format!("{folder}/{p}") }
}

fn rel_str(p: &Path) -> String {
    p.components().map(|c| c.as_os_str().to_string_lossy()).collect::<Vec<_>>().join("/")
}

// ------------------------------------------------------------- the lines

/// The words of `text` outside file names and identifiers, lower case.
fn words(text: &str) -> impl Iterator<Item = String> + '_ {
    text.split(|c: char| c.is_whitespace() || c == '`')
        .map(|w| w.trim_end_matches(['.', ',', ':', ';', ')', '!', '?']))
        .filter(|w| !w.contains(['/', '_', '.']))
        .flat_map(|w| w.split(|c: char| !(c.is_alphabetic() || c == '\'' || c == '\u{2019}')))
        .filter(|w| !w.is_empty())
        .map(|w| w.replace('\u{2019}', "'").trim_matches('\'').to_lowercase())
}

fn item(l: &str) -> bool {
    let l = l.trim_start();
    let numbered = l.trim_start_matches(|c: char| c.is_ascii_digit());
    l.starts_with("- ")
        || l.starts_with("* ")
        || l.starts_with("+ ")
        || numbered.len() < l.len() && numbered.starts_with(". ")
}

/// What a line is to the fenced blocks.
#[derive(Clone, Copy, PartialEq)]
enum Fence {
    Text,
    Open,
    Inside,
    Close,
}

/// Fences of three or more backticks or tildes. A block is closed by as many of
/// the same, or more, with nothing after; backticks with a backtick after them
/// are a code span.
fn fences(lines: &[String]) -> Vec<Fence> {
    let mut open: Option<(char, usize)> = None;
    lines
        .iter()
        .map(|l| {
            let mut t = l.trim_start();
            if open.is_none() && item(t) {
                t = t.split_once(' ').map_or(t, |(_, rest)| rest.trim_start());
            }
            let c = t.chars().next().filter(|c| matches!(c, '`' | '~'));
            let run = c.map_or(0, |c| t.chars().take_while(|x| *x == c).count());
            match open {
                Some((of, n)) if c == Some(of) && run >= n && t[run..].trim().is_empty() => {
                    open = None;
                    Fence::Close
                }
                Some(_) => Fence::Inside,
                None if run >= 3 && (c == Some('~') || !t[run..].contains('`')) => {
                    open = c.map(|c| (c, run));
                    Fence::Open
                }
                None => Fence::Text,
            }
        })
        .collect()
}

fn edge(l: &str, fence: Fence) -> bool {
    let l = l.trim();
    l.is_empty() || l.starts_with('#') || l.starts_with('|') || matches!(fence, Fence::Open | Fence::Close)
}

/// The items, paragraphs and fenced blocks, as ranges of lines.
fn blocks(lines: &[String], fences: &[Fence]) -> Vec<std::ops::Range<usize>> {
    let mut out: Vec<std::ops::Range<usize>> = Vec::new();
    for (i, line) in lines.iter().enumerate() {
        match out.last_mut() {
            Some(b) if !(item(line) || edge(line, fences[i]) || edge(&lines[i - 1], fences[i - 1])) => {
                b.end = i + 1
            }
            _ => out.push(i..i + 1),
        }
    }
    out
}

/// Whether the line itself speaks of a removal, a change or a ban.
fn speaks(line: &str, code: &str) -> bool {
    // The name of a command is not speech: `make migrate` changes nothing here.
    let run = code.split('#').next().unwrap_or_default();
    let said = stale::mentions(run).commands.iter().fold(line.to_string(), |l, (runner, name)| {
        l.replace(&format!("{runner} run {name}"), "").replace(&format!("{runner} {name}"), "")
    });
    ["->", "=>", "\u{2192}"].iter().any(|a| said.contains(a))
        || said.to_lowercase().contains("used to ")
        || words(&said).any(|w| ABOUT_CHANGE.contains(&w.as_str()))
}

/// The line with what its code spans hold blanked, byte for byte: a `<!--`
/// there opens no comment.
fn outside_code(line: &str) -> String {
    let mut out = line.as_bytes().to_vec();
    let run = |from: usize| line.as_bytes()[from..].iter().take_while(|b| **b == b'`').count();
    let mut i = 0;
    while i < out.len() {
        let n = run(i);
        if n == 0 {
            i += 1;
            continue;
        }
        // Closed by as many backticks; else they are only backticks.
        let mut end = i + n;
        while end < out.len() && run(end) != n {
            end += run(end).max(1);
        }
        if end < out.len() {
            out[i + n..end].fill(b'x');
            i = end + n;
        } else {
            i += n;
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// The lines without what opens and closes their HTML comments, whose `-->` is
/// no arrow from one name to another.
fn uncommented(lines: &[String], fences: &[Fence]) -> Vec<String> {
    let mut open = false;
    lines
        .iter()
        .zip(fences)
        .map(|(line, fence)| {
            if matches!(fence, Fence::Open | Fence::Close) {
                open = false;
            }
            // In a block `-->` is an arrow unless the line opens a comment.
            if *fence == Fence::Inside && !line.contains("<!--") {
                return line.clone();
            }
            let seen = match fence {
                Fence::Inside => line.clone(),
                _ => outside_code(line),
            };
            let (mut from, mut out) = (0, String::new());
            loop {
                // Inside a comment backticks mean nothing.
                let (of, mark) = if open { (line, "-->") } else { (&seen, "<!--") };
                let Some(a) = of[from..].find(mark) else { break };
                out.push_str(&line[from..from + a]);
                out.push(' ');
                from += a + mark.len();
                open = !open;
            }
            out.push_str(&line[from..]);
            // A whole comment quoted in backticks: its `-->` is no arrow either.
            if let Some(a) = out.find("<!--") {
                let rest = out.split_off(a).replace("-->", " ");
                out.push_str(&rest);
            }
            out
        })
        .collect()
}

/// For each line, whether it speaks of a removal, a change or a ban: itself,
/// the rest of its item or paragraph, the line that leads into its list, or a
/// heading above it. A `#` line in a fenced block is a comment of that block,
/// not a heading of the text. One pass over the lines.
fn about_change(
    lines: &[String],
    code: &[String],
    fences: &[Fence],
    blocks: &[std::ops::Range<usize>],
) -> Vec<bool> {
    let speaks: Vec<bool> = uncommented(lines, fences).iter().zip(code).map(|(l, c)| speaks(l, c)).collect();
    let mut out = vec![false; lines.len()];
    // The last line that may lead into a list.
    let mut lead = None;
    for b in blocks {
        let mut said = speaks[b.clone()].contains(&true);
        if item(&lines[b.start]) {
            said |= lead.is_some_and(|j: usize| lines[j].trim_end().ends_with(':') && speaks[j]);
        }
        for j in b.clone() {
            out[j] = said;
            if !(lines[j].trim().is_empty() || item(&lines[j]) || lines[j].starts_with(' ')) {
                lead = Some(j);
            }
        }
    }
    // The headings a line is under, by depth, and whether one of them so far
    // speaks of a change; the same for the comments of a fenced block.
    let mut headings: Vec<(usize, bool)> = Vec::new();
    let mut comments: Vec<(usize, bool)> = Vec::new();
    for ((l, fence), out) in lines.iter().zip(fences).zip(&mut out) {
        if matches!(fence, Fence::Open | Fence::Close) {
            comments.clear();
        }
        let depth = l.chars().take_while(|c| *c == '#').count();
        if depth > 0 && l[depth..].starts_with(' ') {
            let stack = if *fence == Fence::Inside { &mut comments } else { &mut headings };
            while stack.last().is_some_and(|h| h.0 >= depth) {
                stack.pop();
            }
            let under = stack.last().is_some_and(|h| h.1);
            stack.push((depth, under || words(l).any(|w| ABOUT_CHANGE_HEADING.contains(&w.as_str()))));
        }
        *out |= headings.last().is_some_and(|h| h.1) || comments.last().is_some_and(|h| h.1);
    }
    out
}

/// What of each line is set as code: backtick spans, fenced and `$` lines.
/// A script is only looked for there: "just run it" is no command.
fn code(lines: &[String], fences: &[Fence]) -> Vec<String> {
    lines
        .iter()
        .zip(fences)
        .map(|(l, fence)| match fence {
            Fence::Open | Fence::Close => String::new(),
            Fence::Inside => l.clone(),
            Fence::Text if l.trim_start().starts_with("$ ") => l.clone(),
            Fence::Text => l.split('`').skip(1).step_by(2).collect::<Vec<_>>().join(" ` "),
        })
        .collect()
}

/// The line without a comment that says to ignore it, if it has one.
fn unmarked(line: &str) -> Option<String> {
    let mut from = 0;
    let seen = outside_code(line);
    while let Some(a) = seen[from..].find("<!--").map(|a| a + from) {
        let end = line[a + 4..].find("-->").map(|b| a + 4 + b)?;
        // The word, alone or before a reason: a typo of it silences nothing.
        let said = line[a + 4..end].trim().strip_prefix(IGNORE);
        if said.is_some_and(|r| r.is_empty() || r.starts_with(':') || r.starts_with(char::is_whitespace)) {
            return Some(format!("{}{}", &line[..a], &line[end + 3..]));
        }
        from = end + 3;
    }
    None
}

/// A notes file as it is read: without the comments that silence, and without
/// the lines that hold nothing else, so that they change nothing around them.
struct View {
    lines: Vec<String>,
    /// Where each stands in the file.
    at: Vec<usize>,
    /// Whether nothing is to be said of it.
    quiet: Vec<bool>,
}

fn view(text: &[String]) -> View {
    let mut v = View { lines: Vec::new(), at: Vec::new(), quiet: Vec::new() };
    // For each line kept: has the comment, and follows a line that is only it.
    let mut marks: Vec<(bool, bool)> = Vec::new();
    let mut after = false;
    for (i, line) in text.iter().enumerate() {
        let (line, marked) = match unmarked(line) {
            Some(rest) => (rest, true),
            None => (line.clone(), false),
        };
        // In a fenced block the comment may stand behind a `#`.
        if marked && matches!(line.trim(), "" | "#" | "//") {
            after = true;
            continue;
        }
        marks.push((marked, after));
        after = false;
        v.lines.push(line);
        v.at.push(i);
    }
    let fences = fences(&v.lines);
    let delimiter = |l: &String| {
        l.contains('|') && l.contains('-') && l.chars().all(|c| matches!(c, '|' | '-' | ':' | ' '))
    };
    let (mut next, mut block, mut table) = (false, false, false);
    for (i, line) in v.lines.iter().enumerate() {
        let (marked, after) = marks[i];
        next |= after;
        // Blank lines may stand between the comment and what it is for.
        if next && line.trim().is_empty() {
            v.quiet.push(false);
            continue;
        }
        block |= fences[i] == Fence::Open && (next || marked);
        table &= line.contains('|');
        table |= next && (line.trim_start().starts_with('|') || v.lines.get(i + 1).is_some_and(delimiter));
        v.quiet.push(marked || next || block || table);
        block &= fences[i] != Fence::Close;
        next = false;
    }
    v
}

// ------------------------------------------------------------- manifests

fn manifest_names(runner: &str) -> &'static [&'static str] {
    match runner {
        "make" => &["GNUmakefile", "makefile", "Makefile"],
        "just" => &["justfile", "Justfile", ".justfile"],
        _ => &["package.json"],
    }
}

/// The scripts a manifest defines; None if it can't be told from this file
/// alone (not valid, or it takes others in).
fn scripts(file: &str, text: &str) -> Option<HashSet<String>> {
    let name = file.rsplit('/').next().unwrap_or(file).to_lowercase();
    if name == "package.json" {
        let v: serde_json::Value = serde_json::from_str(text).ok()?;
        let of = v.get("scripts").and_then(|x| x.as_object());
        return Some(of.into_iter().flat_map(|o| o.keys().cloned()).collect());
    }
    let just = name.ends_with("justfile");
    let mut out = HashSet::new();
    for line in text.lines() {
        let first = line.split_whitespace().next().unwrap_or("");
        // Conditions and a rule for everything else, too, say nothing certain.
        if ["include", "-include", "sinclude", "import", "import?", "mod", "mod?"].contains(&first)
            || !just && ["ifdef", "ifndef", "ifeq", "ifneq", "define"].contains(&first)
            || !just && first.starts_with(".DEFAULT:")
            || line.contains('%') && !line.starts_with([' ', '\t', '#'])
        {
            return None;
        }
        // `make` takes a rule that is set in by spaces.
        if line.starts_with(['\t', '#']) || just && line.starts_with(' ') {
            continue;
        }
        // `alias build := compile` makes `just build` work.
        let mut w = line.split_whitespace();
        if just && w.next() == Some("alias") {
            out.extend(w.next().map(|a| a.split(':').next().unwrap_or(a).to_string()));
            continue;
        }
        let Some((head, rest)) = line.split_once(':') else {
            // A list of targets that goes on in the next line.
            if !just && line.trim_end().ends_with('\\') && !line.contains('=') {
                return None;
            }
            continue;
        };
        if rest.starts_with('=') {
            continue;
        }
        let head = head.trim_start_matches('@');
        if just {
            out.extend(head.split_whitespace().next().map(str::to_string));
        } else if !head.contains('=') {
            // `$(TOOLS):` may be any name.
            if head.contains('$') {
                return None;
            }
            out.extend(head.split_whitespace().map(str::to_string));
        }
    }
    Some(out)
}

/// Whether `code` runs `name` as `<runner> run <name>`.
fn with_run(code: &str, runner: &str, name: &str) -> bool {
    let words: Vec<&str> = code
        .split(|c: char| c.is_whitespace() || c == '`')
        .map(|w| {
            w.trim_matches(|c: char| matches!(c, '"' | '\'' | '(' | ')' | ',' | ';' | '!' | '?' | '.' | ':'))
        })
        .filter(|w| !w.is_empty())
        .collect();
    words.windows(3).enumerate().any(|(i, w)| {
        // Short flags may stand between `run` and the name.
        w[0] == runner && w[1] == "run" && words[i + 2..].iter().find(|x| !x.starts_with('-')) == Some(&name)
    })
}

/// The names the dependencies of these `package.json` files may put a binary
/// under: `yarn` and `bun` run those where there is no script of the name.
fn binaries(root: &Path, manifests: &BTreeSet<String>) -> HashSet<String> {
    let mut out = HashSet::new();
    for f in manifests.iter().filter(|f| f.rsplit('/').next() == Some("package.json")) {
        let Ok(text) = std::fs::read_to_string(root.join(f)) else { continue };
        let Ok(v) = serde_json::from_str::<serde_json::Value>(&text) else { continue };
        for key in ["dependencies", "devDependencies", "peerDependencies", "optionalDependencies"] {
            for dep in v.get(key).and_then(|x| x.as_object()).into_iter().flat_map(|o| o.keys()) {
                out.insert(dep.rsplit('/').next().unwrap_or(dep).to_string());
                // Packages whose binary has another name.
                let other: &[&str] = match dep.as_str() {
                    "typescript" => &["tsc", "tsserver"],
                    "@angular/cli" => &["ng"],
                    "@nestjs/cli" => &["nest"],
                    "@vue/cli-service" => &["vue-cli-service"],
                    "@storybook/cli" | "storybook" => &["sb", "storybook"],
                    "@playwright/test" => &["playwright"],
                    "@tauri-apps/cli" => &["tauri"],
                    _ => &[],
                };
                out.extend(other.iter().map(|o| o.to_string()));
            }
        }
    }
    out
}

/// Whether a folder on the way to `p` is a link.
fn through_link(root: &Path, p: &str) -> bool {
    let mut at = root.to_path_buf();
    p.split('/').any(|part| {
        at.push(part);
        at.symlink_metadata().is_ok_and(|m| m.file_type().is_symlink())
    })
}

// ------------------------------------------------------------- history

/// A name in a line that does not hold now.
struct Suspect {
    file: usize,
    line: usize,
    what: Named,
}

enum Named {
    /// A file or folder, as it may be read from the root.
    Path(Vec<String>),
    Script {
        runner: String,
        name: String,
        manifests: Vec<String>,
    },
}

/// Whether the link at `path` names something inside the project.
fn leads_inside(root: &Path, path: &Path) -> bool {
    let Ok(to) = std::fs::read_link(path) else { return true };
    let mut at = if to.is_absolute() { PathBuf::new() } else { path.parent().unwrap_or(root).to_path_buf() };
    for part in to.components() {
        match part {
            std::path::Component::ParentDir => drop(at.pop()),
            std::path::Component::CurDir => {}
            p => at.push(p),
        }
    }
    at.starts_with(root)
}

/// The notes files git tracks, and what about the others. A commit hook's are
/// read from the index it was given: what is committed, not what is on disk.
fn read_notes(git: &Git, tracked: &Tracked, report: &mut Report) -> Result<Vec<Notes>, &'static str> {
    let root = &git.root;
    let mut seen = HashSet::new();
    let (mut untracked, mut outside) = (0, 0);
    let (mut missing, mut beyond, mut found) = (Vec::new(), Vec::new(), Vec::new());
    for path in import::lint_files(root, tracked.files.iter().map(String::as_str)) {
        let named = path.strip_prefix(root).map(rel_str).unwrap_or_default();
        let Ok(real) = dunce::canonicalize(&path) else {
            // Not there: left out of a sparse checkout, deleted, or a link to nothing.
            if tracked.files.contains(&named) {
                match leads_inside(root, &path) {
                    true => missing.push(named),
                    false => outside += 1,
                }
            }
            continue;
        };
        // A link out of the project is not the project's to read.
        let Ok(rel) = real.strip_prefix(root).map(rel_str) else {
            outside += 1;
            continue;
        };
        // CLAUDE.md is often a link to AGENTS.md.
        if !seen.insert(real.clone()) {
            continue;
        }
        if !tracked.files.contains(&rel) {
            untracked += 1;
        } else if rel.contains(['\n', '\r']) {
            // git is asked about names line by line.
            report.failed(format!("{}: a line break in its name, so it was not checked", shell::seen(&rel)));
        } else if found.len() == MAX_NOTES {
            beyond.push(named);
        } else {
            found.push((named, rel, real));
        }
    }
    let indexed = match git.index {
        Some(_) => git.blobs(&found.iter().map(|f| format!(":{}", f.1)).collect::<Vec<_>>())?,
        None => Vec::new(),
    };
    let mut out = Vec::new();
    for (i, (named, rel, real)) in found.into_iter().enumerate() {
        let shown = shell::seen(&named);
        let big = || format!("{shown} is over 1 MB: its lines were not checked");
        let text = match indexed.get(i) {
            Some(Some(text)) => text.clone(),
            Some(None) => {
                report.failed(format!("{shown} could not be read"));
                continue;
            }
            None if std::fs::metadata(&real).is_ok_and(|m| m.len() > MAX_BYTES) => {
                report.failed(big());
                continue;
            }
            None => match std::fs::read(&real) {
                Ok(bytes) => String::from_utf8_lossy(&bytes).into_owned(),
                Err(_) => {
                    report.failed(format!("{shown} could not be read"));
                    continue;
                }
            },
        };
        if text.len() as u64 > MAX_BYTES {
            report.failed(big());
            continue;
        }
        if text.lines().nth(MAX_LINES).is_some() {
            report.failed(format!("{shown}: only the first {MAX_LINES} lines were checked"));
        }
        let parent = rel.rsplit_once('/').map_or("", |(d, _)| d);
        let settings = parent.split('/').any(|d| [".claude", ".cursor", ".github"].contains(&d));
        out.push(Notes {
            folder: if settings { String::new() } else { parent.to_string() },
            lines: text.lines().take(MAX_LINES).map(str::to_string).collect(),
            rel,
        });
    }
    report.each(true, &missing, |f| format!("{f}: not on disk, so its lines were not checked"));
    report.each(true, &beyond, |f| format!("{f}: beyond the first {MAX_NOTES} notes files, not checked"));
    if untracked > 0 {
        report.left_out(format!(
            "{untracked} notes file(s) git does not track: when their lines were written can't be told, so they \
             were not checked"
        ));
    }
    if outside > 0 {
        report.left_out(format!("{outside} notes file(s) are links out of the project and were not read"));
    }
    report.each(false, &tracked.links, |l| {
        format!("submodule {l}: notes inside it are not checked from here; run lint in it")
    });
    report.checked = out.len();
    Ok(out)
}

/// The names in the notes that do not hold now.
fn suspects(git: &Git, notes: &[Notes], tracked: &Tracked) -> Result<Vec<Suspect>, &'static str> {
    let root = &git.root;
    let there = |p: &str| root.join(p).symlink_metadata().is_ok();
    // Every manifest of each kind as it is now: a script that any of them has
    // may be the one meant.
    let mut have: HashMap<&str, Option<HashSet<String>>> = HashMap::new();
    let mut paths: Vec<Suspect> = Vec::new();
    let mut out = Vec::new();
    let mut bins: Option<HashSet<String>> = None;
    // A name asked about once is not looked for again.
    let mut meant: HashMap<String, bool> = HashMap::new();
    for (file, n) in notes.iter().enumerate() {
        let v = view(&n.lines);
        let fences = fences(&v.lines);
        let code = code(&v.lines, &fences);
        let blocks = blocks(&v.lines, &fences);
        let silent = about_change(&v.lines, &code, &fences, &blocks);
        let mut elsewhere = vec![false; v.lines.len()];
        for b in &blocks {
            if code[b.clone()].iter().any(|l| ELSEWHERE.iter().any(|e| l.contains(e))) {
                elsewhere[b.clone()].fill(true);
            }
        }
        for (i, line) in v.lines.iter().enumerate() {
            if silent[i] || v.quiet[i] {
                continue;
            }
            let at = v.at[i];
            let m = stale::mentions(line);
            let commands = stale::mentions(&code[i]).commands;
            // A name with a space is reported only if git had a file of it.
            for p in m.paths.iter().chain(&m.spaced) {
                let mut read = vec![p.clone()];
                if !n.folder.is_empty() {
                    read.push(join(&n.folder, p));
                }
                let mut gone = |p: &String| {
                    !*meant
                        .entry(p.clone())
                        .or_insert_with(|| there(p) || tracked.may_mean(p) || through_link(root, p))
                };
                if read.iter().all(&mut gone) {
                    paths.push(Suspect { file, line: at, what: Named::Path(read) });
                }
            }
            if elsewhere[i] {
                continue;
            }
            for (runner, name) in commands {
                // Without `run` these have commands of their own and run the
                // dependencies' binaries; of npm's only `test` needs a script.
                let js = matches!(runner.as_str(), "npm" | "pnpm" | "yarn" | "bun");
                let run = js && with_run(&code[i], &runner, &name);
                if js && !run && !(runner == "npm" && name == "test") {
                    continue;
                }
                if run && runner != "npm" {
                    let bin = join(&n.folder, &format!("node_modules/.bin/{name}"));
                    if there(&bin)
                        || there(&format!("node_modules/.bin/{name}"))
                        || bins.get_or_insert_with(|| binaries(root, &tracked.files)).contains(&name)
                    {
                        continue;
                    }
                }
                let names = manifest_names(&runner);
                let manifests: Vec<String> = names
                    .iter()
                    .map(|m| join(&n.folder, m))
                    .filter(|m| tracked.files.contains(m) && there(m))
                    .collect();
                if manifests.is_empty() {
                    continue;
                }
                let kind = names[names.len() - 1];
                // Too many are told of in `outdated`.
                let all = have.entry(kind).or_insert_with(|| {
                    let of: Vec<&String> = tracked
                        .files
                        .iter()
                        .filter(|f| names.contains(&f.rsplit('/').next().unwrap_or(f)))
                        .collect();
                    if of.len() > MAX_MANIFESTS {
                        return None;
                    }
                    let mut all = HashSet::new();
                    for f in of {
                        // One that is not on disk can't be ruled out.
                        all.extend(scripts(f, &std::fs::read_to_string(root.join(f)).ok()?)?);
                    }
                    Some(all)
                });
                if all.as_ref().is_some_and(|a| !a.contains(&name)) {
                    out.push(Suspect { file, line: at, what: Named::Script { runner, name, manifests } });
                }
            }
        }
    }
    // Ignored files come and go: `.env`, build output, generated files.
    if !paths.is_empty() {
        let ask: BTreeSet<String> = paths
            .iter()
            .flat_map(|s| match &s.what {
                Named::Path(read) => read.iter().flat_map(|p| [p.clone(), format!("{p}/")]).collect(),
                Named::Script { .. } => Vec::new(),
            })
            .collect();
        let input = ask.iter().map(|p| format!("{p}\0")).collect();
        let ignored = git.run(&["check-ignore", "-z", "--stdin"], input, true)?;
        let ignored: HashSet<&str> = std::str::from_utf8(&ignored).unwrap_or_default().split('\0').collect();
        paths.retain(|s| match &s.what {
            Named::Path(read) => !read
                .iter()
                .any(|p| ignored.contains(p.as_str()) || ignored.contains(format!("{p}/").as_str())),
            Named::Script { .. } => true,
        });
    }
    out.extend(paths);
    Ok(out)
}

/// The commit that wrote each line of `file`, None for a line that is not in
/// the last commit. `blame` reads the committed file only, so no filter of the
/// repository runs; a changed file's lines are found by their text.
fn written(git: &Git, file: &Notes) -> Result<Vec<Option<String>>, &'static str> {
    // `--no-ignore-revs-file` empties the list that `blame.ignoreRevsFile`
    // fills: a file named in the user's settings need not be in this repository.
    let args = ["blame", "--no-ignore-revs-file", "--line-porcelain", "--no-textconv", "HEAD", "--"];
    let out = git.text(&[&args[..], &[file.rel.as_str()]].concat())?;
    let mut commit = "";
    let mut then: Vec<(&str, &str)> = Vec::new();
    for l in out.lines() {
        if let Some(text) = l.strip_prefix('\t') {
            then.push((commit, text.trim_end_matches('\r')));
        } else if let Some(sha) = l.split(' ').next()
            && sha.len() >= 40
            && sha.bytes().all(|b| b.is_ascii_hexdigit())
        {
            commit = sha;
        }
    }
    let same = then.len() >= file.lines.len() && file.lines.iter().zip(&then).all(|(a, (_, b))| a == b);
    let mut by_text: HashMap<&str, Option<&str>> = HashMap::new();
    if !same {
        // A line that stands twice can't be told apart.
        for (c, text) in &then {
            by_text.entry(text).and_modify(|x| *x = None).or_insert(Some(c));
        }
    }
    Ok(file
        .lines
        .iter()
        .enumerate()
        .map(|(i, l)| {
            let c = if same { then.get(i).map(|t| t.0) } else { by_text.get(l.as_str()).copied().flatten() };
            c.map(str::to_string)
        })
        .collect())
}

/// For each path, the newest commit that removed it, and what that commit
/// renamed and touched. One walk of the history for all of them.
struct Removals {
    of: HashMap<String, String>,
    /// By commit: (status, old path, new path).
    changes: HashMap<String, Vec<(char, String, String)>>,
}

impl Removals {
    fn read(git: &Git, paths: &BTreeSet<&str>) -> Result<Removals, &'static str> {
        let mut of = HashMap::new();
        if paths.is_empty() {
            return Ok(Removals { of, changes: HashMap::new() });
        }
        let log = git.text(&[
            "log",
            "--no-show-signature",
            "--no-renames",
            "--diff-filter=D",
            "--name-only",
            "--format=%x01%H",
            "HEAD",
        ])?;
        let mut commit = "";
        for l in log.lines() {
            if let Some(c) = l.strip_prefix('\u{1}') {
                commit = c;
                continue;
            }
            // The file itself, or a folder it was in.
            let mut p = l;
            loop {
                if paths.contains(p) {
                    of.entry(p.to_string()).or_insert_with(|| commit.to_string());
                }
                let Some((up, _)) = p.rsplit_once('/') else { break };
                p = up;
            }
        }
        let commits: BTreeSet<&String> = of.values().collect();
        let input = commits.iter().map(|c| format!("{c}\n")).collect();
        let args = ["diff-tree", "--stdin", "-r", "--root", "-M", "--name-status", "--no-ext-diff"];
        let out = git.run(&args, input, false)?;
        let mut changes: HashMap<String, Vec<(char, String, String)>> = HashMap::new();
        let mut commit = String::new();
        for l in String::from_utf8_lossy(&out).lines() {
            let mut f = l.split('\t');
            let (first, old, new) = (f.next().unwrap_or(""), f.next(), f.next());
            match old {
                None => commit = first.to_string(),
                Some(old) => {
                    let how = first.chars().next().unwrap_or(' ');
                    let new = new.unwrap_or(old).to_string();
                    changes.entry(commit.clone()).or_default().push((how, old.to_string(), new));
                }
            }
        }
        Ok(Removals { of, changes })
    }

    /// Whether the commit that removed `path` also changed the notes file:
    /// whoever did it had the line before them and left it.
    fn seen(&self, path: &str, notes: &str) -> bool {
        let changes = self.of.get(path).and_then(|c| self.changes.get(c));
        changes.is_some_and(|c| c.iter().any(|(_, old, new)| old == notes || new == notes))
    }

    /// Where `path`, a file or a folder, was moved to.
    fn renamed(&self, path: &str) -> Option<String> {
        let changes = self.of.get(path).and_then(|c| self.changes.get(c))?;
        let mut moved = changes.iter().filter(|c| c.0 == 'R');
        if let Some((_, _, new)) = moved.clone().find(|c| c.1 == path) {
            return Some(new.clone());
        }
        // A folder: every file under it went to one place.
        let under = format!("{path}/");
        let mut to = moved.by_ref().filter_map(|(_, old, new)| Some((old.strip_prefix(&under)?, new)));
        let (rest, new) = to.next()?;
        let dest = new.strip_suffix(rest)?.strip_suffix('/')?;
        to.all(|(rest, new)| new.strip_suffix(rest).and_then(|d| d.strip_suffix('/')) == Some(dest))
            .then(|| dest.to_string())
    }
}

const NOT_COMMITTED: &str = "the removal is not committed yet";
const NOT_ONE: &str = "no commit of its own is sure to have removed it: a merge did, or it came back since";
const NOT_READ: &str = "git took too long or could not read the history";

/// HEAD's commits, each before its parents.
struct History {
    commits: Vec<(String, Vec<String>)>,
    at: HashMap<String, usize>,
    after: HashMap<usize, HashSet<usize>>,
}

impl History {
    fn read(git: &Git) -> Option<History> {
        let list = git.text(&["rev-list", "--topo-order", "--parents", "HEAD"]).ok()?;
        let commits: Vec<(String, Vec<String>)> = list
            .lines()
            .filter_map(|l| {
                let mut w = l.split(' ').map(str::to_string);
                Some((w.next()?, w.collect()))
            })
            .collect();
        let at = commits.iter().enumerate().map(|(i, c)| (c.0.clone(), i)).collect();
        Some(History { commits, at, after: HashMap::new() })
    }

    fn merge(&self, commit: &str) -> bool {
        self.at.get(commit).is_some_and(|&i| self.commits[i].1.len() > 1)
    }

    /// Whether `later` came after `commit`: has it among its ancestors.
    fn after(&mut self, later: &str, commit: &str) -> bool {
        let (Some(&l), Some(&c)) = (self.at.get(later), self.at.get(commit)) else { return false };
        let (commits, at) = (&self.commits, &self.at);
        let after = self.after.entry(c).or_insert_with(|| {
            let mut after = HashSet::new();
            for i in (0..c).rev() {
                if commits[i].1.iter().any(|p| at.get(p).is_some_and(|p| *p == c || after.contains(p))) {
                    after.insert(i);
                }
            }
            after
        });
        after.contains(&l)
    }
}

/// Whether each name is a file or a folder.
fn exist(git: &Git, names: &[String]) -> Option<Vec<bool>> {
    let input = names.iter().map(|n| format!("{n}\n")).collect();
    let out = git.run(&["cat-file", "--batch-check=%(objecttype)"], input, false).ok()?;
    Some(String::from_utf8_lossy(&out).lines().map(|t| t == "blob" || t == "tree").collect())
}

/// The commits that removed the files and folders: one walk for all of them.
/// A removal that a merge made itself is no commit's own.
fn removing_paths(git: &Git, history: &mut History, found: &mut [&mut Finding]) -> Option<()> {
    let wanted: HashSet<String> =
        found.iter().filter(|f| f.kind != "script").map(|f| f.name.clone()).collect();
    if wanted.is_empty() {
        return Some(());
    }
    let log = git.text(&[
        "log",
        "--no-show-signature",
        "--topo-order",
        "-m",
        "--no-renames",
        "--diff-filter=AD",
        "--name-status",
        "--format=%x01%H",
        "HEAD",
    ]);
    let log = log.ok()?;
    // For each: the newest commit that deleted there, and those that added.
    let (mut removed, mut added) = (HashMap::new(), HashMap::<&str, Vec<&str>>::new());
    let mut commit = "";
    for l in log.lines() {
        if let Some(c) = l.strip_prefix('\u{1}') {
            commit = c;
            continue;
        }
        let Some((how, mut p)) = l.split_once('\t') else { continue };
        loop {
            if let Some(p) = wanted.get(p) {
                if how == "A" {
                    added.entry(p.as_str()).or_default().push(commit);
                } else if !history.merge(commit) {
                    removed.entry(p.as_str()).or_insert(commit);
                }
            }
            let Some((up, _)) = p.rsplit_once('/') else { break };
            p = up;
        }
    }
    let names: Vec<String> = wanted
        .iter()
        .flat_map(|p| {
            let c = removed.get(p.as_str()).copied().unwrap_or("HEAD");
            [format!("HEAD:{p}"), format!("{c}:{p}"), format!("{c}^:{p}")]
        })
        .collect();
    let here = exist(git, &names)?;
    let mut said: HashMap<&str, Result<&str, &'static str>> = HashMap::new();
    for (p, here) in wanted.iter().zip(here.chunks(3)) {
        let commit = removed.get(p.as_str()).copied().filter(|c| {
            here[1..] == [false, true]
                && !added.get(p.as_str()).is_some_and(|a| a.iter().any(|a| history.after(a, c)))
        });
        said.insert(p, if here[0] { Err(NOT_COMMITTED) } else { commit.ok_or(NOT_ONE) });
    }
    for f in found.iter_mut().filter(|f| f.kind != "script") {
        match said.get(f.name.as_str()) {
            Some(Ok(c)) => f.commit = Some(c.to_string()),
            Some(Err(why)) => f.commit_unknown = Some(why),
            None => {}
        }
    }
    Some(())
}

/// The commits that removed the scripts: each manifest's history read once.
fn removing_scripts(git: &Git, history: &mut History, found: &mut [&mut Finding]) -> Option<()> {
    let manifests: BTreeSet<String> = found.iter().filter_map(|f| f.manifest.clone()).collect();
    for m in manifests {
        let args = ["log", "--no-show-signature", "--full-history", "--format=%H", "HEAD", "--", &m];
        let log = git.text(&args).ok()?;
        let mut log: Vec<&str> = log.lines().collect();
        log.sort_by_key(|c| history.at.get(*c).copied().unwrap_or(usize::MAX));
        let mut names = vec![format!("HEAD:{m}")];
        names.extend(log.iter().flat_map(|c| [format!("{c}:{m}"), format!("{c}^:{m}")]));
        let read: Vec<HashSet<String>> = git
            .blobs(&names)
            .ok()?
            .into_iter()
            .map(|t| t.and_then(|t| scripts(&m, &t)).unwrap_or_default())
            .collect();
        let (head, read) = read.split_first()?;
        for f in found.iter_mut().filter(|f| f.manifest.as_deref() == Some(m.as_str())) {
            if head.contains(&f.name) {
                f.commit_unknown = Some(NOT_COMMITTED);
                continue;
            }
            let pairs: Vec<(bool, bool)> =
                read.chunks(2).map(|c| (c[0].contains(&f.name), c[1].contains(&f.name))).collect();
            let removed = log
                .iter()
                .zip(&pairs)
                .find(|(c, (now, before))| !now && *before && !history.merge(c))
                .map(|(c, _)| *c)
                .filter(|c| !log.iter().zip(&pairs).any(|(l, (now, _))| *now && history.after(l, c)));
            match removed {
                Some(c) => f.commit = Some(c.to_string()),
                None => f.commit_unknown = Some(NOT_ONE),
            }
        }
    }
    Some(())
}

/// Give each finding the commit that removed its name, or why it is not known.
fn commits_of(git: &Git, warnings: &mut [Warning]) {
    let mut found: Vec<&mut Finding> = warnings.iter_mut().flat_map(|w| &mut w.what).collect();
    if found.is_empty() {
        return;
    }
    if let Some(mut history) = History::read(git) {
        // A failure leaves the rest without one, and they say so below.
        let _ = removing_paths(git, &mut history, &mut found)
            .and_then(|()| removing_scripts(git, &mut history, &mut found));
    }
    for f in found.into_iter().filter(|f| f.commit.is_none() && f.commit_unknown.is_none()) {
        f.commit_unknown = Some(NOT_READ);
    }
}

/// The lines of the tracked notes that no longer hold.
fn outdated(git: &Git, commits: bool, report: &mut Report) -> Result<(), &'static str> {
    let tracked = Tracked::read(git)?;
    let notes = read_notes(git, &tracked, report)?;
    // No notes: nothing to check, whatever else the repository is.
    if notes.is_empty() && report.complete() {
        return Ok(());
    }
    // A clone that is cut short or fetched in part does not say when a line
    // was written.
    if git.text(&["rev-parse", "--is-shallow-repository"])?.trim() == "true" {
        return Err("a shallow clone has no whole history");
    }
    let partial = r"^(extensions\.partialclone|remote\..*\.promisor)$";
    if !git.run(&["config", "--get-regexp", partial], String::new(), true)?.is_empty() {
        return Err("a partial clone has not all of its history here");
    }
    if git.run(&["rev-parse", "--verify", "-q", "HEAD"], String::new(), true)?.is_empty() {
        // A branch that has a ref and no commit is broken, not new.
        let branch = git.run(&["symbolic-ref", "-q", "HEAD"], String::new(), true)?;
        let branch = String::from_utf8_lossy(&branch);
        let branch = branch.trim();
        if branch.is_empty() || git.common.join(branch).symlink_metadata().is_ok() {
            return Err("the current branch can't be read: its ref is broken");
        }
        // A first commit, or a new branch without history: no line has a date.
        report.checked = 0;
        report.left_out("there is no commit yet");
        return Ok(());
    }
    let manifests: Vec<String> = tracked
        .files
        .iter()
        .filter(|f| f.rsplit('/').next().is_some_and(is_manifest) && !git.root.join(f).exists())
        .cloned()
        .collect();
    report.each(true, &manifests, |f| format!("{f}: not on disk, so commands that use it were not checked"));
    for kind in ["npm", "make", "just"].map(manifest_names) {
        let n = tracked.files.iter().filter(|f| kind.contains(&f.rsplit('/').next().unwrap_or(f))).count();
        if n > MAX_MANIFESTS {
            let name = kind[kind.len() - 1];
            report.failed(format!("{n} files {name}: commands that use them were not checked"));
        }
    }
    let suspects = suspects(git, &notes, &tracked)?;
    if suspects.is_empty() {
        return Ok(());
    }
    let mut blamed: HashMap<usize, Vec<Option<String>>> = HashMap::new();
    for s in &suspects {
        if blamed.contains_key(&s.file) {
            continue;
        }
        let file = &notes[s.file];
        // In the index, not in a commit yet: nothing says when it was written.
        let at = format!("HEAD:{}", file.rel);
        let lines = match git.run(&["rev-parse", "--verify", "-q", &at], String::new(), true)?.is_empty() {
            true => vec![None; file.lines.len()],
            false => written(git, file)?,
        };
        blamed.insert(s.file, lines);
    }
    let new: BTreeSet<(usize, usize)> = suspects
        .iter()
        .filter(|s| blamed[&s.file].get(s.line).is_none_or(Option::is_none))
        .map(|s| (s.file, s.line))
        .collect();
    if !new.is_empty() {
        report.left_out(format!("{} line(s) not committed yet", new.len()));
    }
    let commit = |s: &Suspect| blamed[&s.file].get(s.line).cloned().flatten();
    // What each name was in the commit that wrote its line, asked all at once.
    let mut ask: BTreeSet<String> = BTreeSet::new();
    for s in &suspects {
        let Some(c) = commit(s) else { continue };
        let of = match &s.what {
            Named::Path(read) => read,
            Named::Script { manifests, .. } => manifests,
        };
        ask.extend(of.iter().map(|p| format!("{c}:{p}")));
        // Whether the removal is committed at all.
        if let Named::Path(read) = &s.what {
            ask.extend(read.iter().map(|p| format!("HEAD:{p}")));
        }
    }
    let ask: Vec<String> = ask.into_iter().collect();
    // Folders answer with their listing, which is not used: only that there is one.
    let input = ask.iter().map(|n| format!("{n}\n")).collect();
    let checked = git.run(&["cat-file", "--batch-check=%(objecttype)"], input, false)?;
    let checked = String::from_utf8_lossy(&checked);
    let there: HashMap<&str, &str> = ask
        .iter()
        .zip(checked.lines())
        .filter(|(_, t)| *t == "blob" || *t == "tree")
        .map(|(n, t)| (n.as_str(), t))
        .collect();
    let manifests: Vec<String> = ask
        .iter()
        .filter(|n| there.contains_key(n.as_str()) && n.rsplit([':', '/']).next().is_some_and(is_manifest))
        .cloned()
        .collect();
    let then: HashMap<&str, HashSet<String>> = manifests
        .iter()
        .zip(git.blobs(&manifests)?)
        .filter_map(|(n, t)| Some((n.as_str(), scripts(n.rsplit(':').next()?, &t?)?)))
        .collect();

    // The path each line's name was then.
    let held: Vec<Option<&String>> = suspects
        .iter()
        .map(|s| match (&s.what, commit(s)) {
            (Named::Path(read), Some(c)) => {
                read.iter().find(|p| there.contains_key(format!("{c}:{p}").as_str()))
            }
            _ => None,
        })
        .collect();
    let gone: BTreeSet<&str> = held.iter().flatten().map(|p| p.as_str()).collect();
    let removals = Removals::read(git, &gone)?;

    let mut found: BTreeMap<(usize, usize), Vec<Finding>> = BTreeMap::new();
    for (s, held) in suspects.iter().zip(held.iter().copied()) {
        let what = match &s.what {
            Named::Path(_) => {
                let (Some(p), Some(c)) = (held, commit(s)) else { continue };
                // Still in the last commit: the removal is not committed, and
                // an older one of the same name says nothing about it.
                let committed = !there.contains_key(format!("HEAD:{p}").as_str());
                if committed && removals.seen(p, &notes[s.file].rel) {
                    continue;
                }
                let renamed_to = removals.renamed(p).filter(|n| committed && tracked.has(n));
                let message = match &renamed_to {
                    Some(new) => format!("{p} was renamed to {new}: update the path"),
                    None => format!("{p} no longer exists: correct the line or remove it"),
                };
                Finding {
                    kind: match there.get(format!("{c}:{p}").as_str()) {
                        Some(&"tree") => "folder",
                        _ => "file",
                    },
                    name: p.clone(),
                    runner: None,
                    manifest: None,
                    renamed_to,
                    commit: None,
                    commit_unknown: None,
                    message,
                }
            }
            Named::Script { runner, name, manifests } => {
                let Some(c) = commit(s) else { continue };
                let had =
                    |m: &&String| then.get(format!("{c}:{m}").as_str()).is_some_and(|t| t.contains(name));
                let Some(m) = manifests.iter().find(had) else { continue };
                let what = match runner.as_str() {
                    "make" => "target",
                    "just" => "recipe",
                    _ => "script",
                };
                Finding {
                    kind: "script",
                    name: name.clone(),
                    runner: Some(runner.clone()),
                    manifest: Some(m.clone()),
                    renamed_to: None,
                    commit: None,
                    commit_unknown: None,
                    message: format!(
                        "{what} \"{name}\" ({runner}) is no longer in {m}: name what replaced it, or remove the line"
                    ),
                }
            }
        };
        let of = found.entry((s.file, s.line)).or_default();
        if !of.iter().any(|f| f.message == what.message) {
            of.push(what);
        }
    }
    report.warnings = found
        .into_iter()
        .map(|((file, line), what)| Warning { file: notes[file].rel.clone(), line: line + 1, what })
        .collect();
    if commits {
        commits_of(git, &mut report.warnings);
    }
    Ok(())
}

fn is_manifest(name: &str) -> bool {
    ["package.json", "GNUmakefile", "makefile", "Makefile", "justfile", "Justfile", ".justfile"]
        .contains(&name)
}

/// The report as printed.
pub fn describe(r: &Report) -> String {
    let safe = |s: &str| shell::seen(&secrets::redact(s).0);
    let mut out = String::new();
    for w in &r.warnings {
        let what: Vec<&str> = w.what.iter().map(|f| f.message.as_str()).collect();
        out.push_str(&format!("{}:{}: {}\n", safe(&w.file), w.line, safe(&what.join("; "))));
    }
    for l in &r.long {
        out.push_str(&format!("{}\n", safe(&l.message)));
    }
    let count = |n: usize, one: &str| if n == 1 { format!("1 {one}") } else { format!("{n} {one}s") };
    if r.checked == 0 && r.memories == 0 && r.skipped.is_empty() {
        out.push_str("no notes files found for this project\n");
        return out;
    }
    let lines = match r.warnings.len() {
        0 if r.checked == 0 => "no lines were checked".to_string(),
        0 => format!("no line to look at in {}", count(r.checked, "notes file")),
        n => format!("{} to look at in {} checked", count(n, "line"), count(r.checked, "notes file")),
    };
    let memory = match (r.long.len(), r.memories) {
        (0, 0) => "",
        (0, _) => "; MEMORY.md is loaded whole",
        _ => "; MEMORY.md is too long to be loaded whole",
    };
    out.push_str(&format!("{lines}{memory}. Nothing was changed.\n"));
    for s in &r.skipped {
        out.push_str(&format!("not checked: {}\n", safe(&s.why)));
    }
    out
}

/// The report as `--json` gives it: one entry per name, secrets masked.
pub fn json(r: &Report) -> Value {
    let safe = |s: &str| secrets::redact(s).0;
    let some = |s: &Option<String>| s.as_deref().map(safe);
    let findings: Vec<Value> = r
        .warnings
        .iter()
        .flat_map(|w| w.what.iter().map(move |f| (w, f)))
        .map(|(w, f)| {
            json!({
                "file": safe(&w.file),
                "line": w.line,
                "kind": f.kind,
                "name": safe(&f.name),
                "runner": f.runner,
                "manifest": some(&f.manifest),
                "renamed_to": some(&f.renamed_to),
                "commit": f.commit,
                "commit_unknown": f.commit_unknown,
                "message": safe(&f.message),
            })
        })
        .collect();
    let memory: Vec<Value> = r
        .long
        .iter()
        .map(|l| {
            json!({"file": safe(&l.file), "lines": l.lines, "bytes": l.bytes,
                   "first_line_not_loaded": l.first_not_loaded, "message": safe(&l.message)})
        })
        .collect();
    let not_checked: Vec<Value> =
        r.skipped.iter().map(|s| json!({"reason": safe(&s.why), "failed": s.failed})).collect();
    json!({
        "findings": findings,
        "memory": memory,
        "files_checked": r.checked,
        "complete": r.complete(),
        "not_checked": not_checked,
    })
}
