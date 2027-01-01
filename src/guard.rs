//! Guards: the mistake a memory is about, in a form that can be seen in a
//! tool call. "Run migrations with DB_ROLE=migrator" is found when somebody
//! asks about migrations; it is needed when the agent, asked to fix a 500, is
//! about to run `alembic upgrade head`. So the agent that saves such a lesson
//! also says what the mistake looks like (`avoid` in `remember`), and the
//! `pre-tool` hook stops the first call of a session that looks like it, with
//! the memory as the reason. The same call goes through when made again.
//!
//! Matching is plain text on the call's own words: no model, no search.

use crate::engine::Engine;
use crate::{inject, secrets, stale};
use anyhow::{Result, bail};
use regex::Regex;
use rusqlite::{Connection, OptionalExtension, params};
use std::sync::OnceLock;

/// What the mistake looks like in a tool call. The agent writes it as one
/// line (`parse`): "alembic upgrade unless DB_ROLE=migrator", "edit: CHANGELOG.md".
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Guard {
    /// The program and subcommand that go wrong.
    pub command: Option<String>,
    /// Or, for edits, the file that must not be edited, or code that must not be
    /// written.
    pub edit: Option<String>,
    /// Exact text that every right call has and the wrong ones lack.
    pub unless: Option<String>,
}

impl std::fmt::Display for Guard {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match (&self.command, &self.edit) {
            (Some(c), _) => write!(f, "{c}")?,
            (_, e) => write!(f, "edit: {}", e.as_deref().unwrap_or_default())?,
        }
        self.unless.iter().try_for_each(|u| write!(f, " unless {u}"))
    }
}

/// The guard in `line`, or why it can't be one.
pub fn parse(line: &str) -> Result<Guard> {
    let line = line.split_whitespace().collect::<Vec<_>>().join(" ");
    let bare = |s: &str| {
        let s = s.trim();
        let s = s.strip_prefix("$ ").unwrap_or(s);
        // Quotes around all of it, not those that belong to the code.
        let inner = ['`', '"', '\''].iter().find_map(|&q| s.strip_prefix(q)?.strip_suffix(q));
        inner.filter(|i| !i.contains(['`', '"'])).unwrap_or(s).to_string()
    };
    // As agents also write it: "uv sync without --all-extras", "pip install (without -c x)".
    let line = match line.split_once(" (without ") {
        Some((w, u)) => format!("{w} unless {}", u.strip_suffix(')').unwrap_or(u)),
        None => line.replacen(" without ", " unless ", 1),
    };
    let (what, unless) = match line.rsplit_once(" unless ") {
        Some((w, u)) => (w, Some(bare(u)).filter(|u| !u.is_empty())),
        None => (line.as_str(), None),
    };
    let edit = what.strip_prefix("edit:").or_else(|| what.strip_prefix("edit "));
    let what = bare(edit.or_else(|| what.strip_prefix("command:")).unwrap_or(what));
    // "println! in src/cmd": the file or folder comes first.
    let within = what.rsplit_once(" in ").filter(|(_, p)| !p.contains(' ') && is_path(p));
    let (what, edit) = match within {
        Some((code, path)) => (format!("{path} {}", bare(code)), Some("")),
        None => (what, edit),
    };
    let what = Some(what).filter(|w| !w.is_empty());
    clean(match edit {
        Some(_) => Guard { edit: what, unless, ..Guard::default() },
        None => Guard { command: what, unless, ..Guard::default() },
    })
}

/// A path as an edit names it: `src/a.ts`, `app/routers/*.py`, not code.
fn is_path(w: &str) -> bool {
    w.contains('/') && !w.contains(|c: char| "()<>{}=;'\"`".contains(c))
}

/// `a/b/c.py`, a file in a folder.
fn is_file(w: &str) -> bool {
    let Some((dir, name)) = w.rsplit_once('/') else { return false };
    let ext = name.rsplit_once('.').map_or("", |(_, e)| e);
    is_path(w)
        && !matches!(dir, "" | ".")
        && !ext.is_empty()
        && ext.bytes().all(|b| b.is_ascii_alphanumeric())
}

/// A name of its own, not a word: `connectedDebugAndroidTest`, `println!`.
fn is_name(w: &str) -> bool {
    w.len() > 5
        && !w.starts_with('-')
        && !is_env(w)
        && (w.ends_with('!') || w.bytes().skip(1).any(|b| b.is_ascii_uppercase()))
}

/// What tells the call that worked from the one that did not: a variable, a
/// flag or another program in front.
pub fn told_apart(wrong: &str, right: &str) -> Option<String> {
    let all = |l: &str| -> Vec<String> { commands(l).iter().flat_map(|c| words(c)).collect() };
    let (had, now) = (all(wrong), all(right));
    let new = |w: &&String| !had.contains(w) && !wrong.contains(w.as_str());
    let i = now.iter().position(|w| new(&w) && (is_env(w) || w.starts_with('-') && w.len() > 1));
    if let Some(i) = i {
        let number = |n: &&String| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit());
        return Some(match now.get(i + 1).filter(number) {
            Some(n) => format!("{} {n}", now[i]),
            None => now[i].clone(),
        });
    }
    now.first().filter(new).filter(|w| script(w)).cloned()
}

/// `make catalog unless SHOP_PROFILE=web`, from two commands of a session, the
/// earlier one without what the later one has, and a note that names it. The
/// command itself may be named in what the user `said` in between.
pub fn from_pair(before: &str, after: &str, text: &str, said: &str) -> Option<Guard> {
    let plain = |c: &str| -> Vec<String> { words(c).into_iter().filter(|w| !w.contains('>')).collect() };
    let within = |text: &str, w: &str| {
        let part = |c: Option<char>| c.is_some_and(|c| c.is_alphanumeric() || c == '_' || c == '-');
        text.match_indices(w)
            .any(|(i, _)| !part(text[..i].chars().next_back()) && !part(text[i + w.len()..].chars().next()))
    };
    let names = |w: &str| within(text, w);
    let spoken_of = |w: &str| names(w) || within(said, w);
    commands(before).iter().find_map(|a| {
        let (had, args) = (plain(a), core(&plain(a).join(" ")));
        let args: Vec<String> = args.into_iter().filter(|w| !w.starts_with('-')).collect();
        let first = args.first().filter(|p| !READERS.contains(&p.as_str()) && spoken_of(p))?;
        commands(after).iter().find_map(|b| {
            let (now, then) = (plain(b), core(&plain(b).join(" ")));
            // `make test` says nothing of `make catalog`; another file or part does.
            let sub = args.get(1).filter(|w| !script(first) && !script(w));
            let same = |w: &String| then.contains(w);
            if then.first() != Some(first)
                || !sub.is_none_or(same)
                || !args.iter().skip(1).all(|w| same(w) || !names(w))
            {
                return None;
            }
            let unless = now.iter().filter(|w| !had.contains(w)).find_map(|w| {
                if is_env(w) {
                    let key = w.split('=').next()?;
                    return names(w).then(|| w.clone()).or_else(|| names(key).then(|| format!("{key}=")));
                }
                (w.starts_with('-') && w.len() > 2 && names(w)).then(|| w.clone())
            })?;
            // As much of the call as the note speaks of, or its subcommand.
            let spoken: Vec<&str> = args
                .iter()
                .enumerate()
                .filter(|(i, w)| *i == 0 || spoken_of(w))
                .map(|(_, w)| w.as_str())
                .collect();
            let two: Vec<&str> = args.iter().take(2).map(String::as_str).collect();
            [spoken, two].into_iter().find_map(|c| {
                let (command, unless) = (Some(c.join(" ")), Some(unless.clone()));
                clean(Guard { command, unless, edit: None }).ok()
            })
        })
    })
}

impl Guard {
    /// The one file in a folder that it is about: `pytest tests/a/test_b.py`.
    pub fn one_file(&self) -> Option<&str> {
        match (&self.command, &self.edit) {
            (Some(c), _) => c.split_whitespace().skip(1).find(|w| is_file(w)),
            (_, e) => e.as_deref()?.split_whitespace().next().filter(|w| is_file(w)),
        }
    }

    /// The same words as code in an edit, for a command that no call has.
    pub fn as_edit(&self) -> Option<Guard> {
        let edit = Some(self.command.clone()?);
        clean(Guard { edit, unless: self.unless.clone(), command: None }).ok()
    }

    /// Without the details that the note does not speak of: what is in the
    /// call but not in the rule was that one call's.
    pub fn wider(&self, text: &str) -> Option<Guard> {
        let mut g = self.clone();
        let spoken = |w: &str| text.contains(w);
        if let Some(f) = self.one_file().map(str::to_string) {
            let (dir, name) = f.rsplit_once('/')?;
            if spoken(name.rsplit_once('.').map_or(name, |(stem, _)| stem)) {
                return None;
            }
            let rest = |s: &str| s.split_whitespace().filter(|w| *w != f).collect::<Vec<_>>().join(" ");
            if let Some(c) = &self.command {
                g.command = Some(rest(c));
            } else if let Some(e) = &self.edit {
                let code = rest(e);
                if code.is_empty() && !spoken(dir) {
                    return None;
                }
                g.edit = Some(if code.is_empty() { dir.to_string() } else { code });
            }
        } else {
            let of = |e: &str| -> Option<String> {
                // `raise HTTPException(status_code=422`: another number next time.
                if let Some((head, args)) = e.split_once('(') {
                    let name = head.rsplit(|c: char| !c.is_alphanumeric() && c != '_').next()?;
                    let one = args.bytes().any(|b| b.is_ascii_digit()) && !spoken(args.trim_end_matches(')'));
                    return (one && name.len() > 3 && spoken(name)).then(|| format!("{head}("));
                }
                // `process.env.QUOTE_TTL`
                let (head, last) = e.rsplit_once('.').filter(|_| !e.contains([' ', '/']))?;
                (head.contains('.') && !spoken(last) && spoken(head)).then(|| head.to_string())
            };
            g.edit = Some(of(self.edit.as_deref()?)?);
        }
        clean(g).ok()
    }
}

/// Whether hippo stops known mistakes without being told to
/// (HIPPO_STOP_MISTAKES).
pub const ON_BY_DEFAULT: bool = false;

/// Which of `ids` say what a wrong command looks like. The hook brings those
/// up when it counts, so they leave the brief to the others. Not those about
/// edits: wrong code has too many forms to be sure of it.
pub fn on_commands(conn: &Connection, ids: &[i64]) -> Result<Vec<i64>> {
    let mut out = Vec::new();
    for &id in ids {
        if of(conn, id)?.is_some_and(|l| parse(&l).is_ok_and(|g| g.command.is_some())) {
            out.push(id);
        }
    }
    Ok(out)
}

/// How the reason for a stopped call begins.
pub const STOPPED: &str = "hippo stopped this once";
const MAX_CHARS: usize = 100;
/// A guard on one of these alone would stop ordinary work.
#[rustfmt::skip]
const TOO_WIDE: &[&str] = &[
    "git", "gh", "npm", "pnpm", "yarn", "bun", "npx", "cargo", "go", "python", "python3", "node", "pip", "uv", "make",
    "just", "docker", "kubectl", "terraform", "helm", "bash", "sh", "cd", "ls", "cat", "grep", "rg", "find", "echo",
    "rm", "cp", "mv", "sed", "curl", "ssh", "sudo", "gradle", "gradlew", "mvn", "adb", "psql", "aws", "gcloud",
];
/// Programs that only read: naming a file or a command to them is no mistake.
const READERS: &[&str] = &[
    "cat", "less", "head", "tail", "grep", "egrep", "rg", "ag", "ls", "find", "fd", "wc", "stat", "diff",
    "echo", "printf", "man", "which", "type", "bat", "tree",
];
/// Beginnings of a description where exact text belongs.
const PROSE: &[&str] =
    &["in ", "inside ", "when ", "if ", "a ", "an ", "the ", "any ", "only ", "unless ", "using "];
/// Package managers that run a tool or script named after them.
const RUNNERS: &[&str] = &["npm", "pnpm", "yarn", "bun"];
/// How far into a command the wrong one may start (`uv run`, `pnpm exec`).
const LEAD: usize = 4;

/// Folders that hold most of a project.
#[rustfmt::skip]
const WHOLE: &[&str] = &[
    "src", "lib", "app", "apps", "packages", "crates", "cmd", "internal", "pkg", "test", "tests", "spec", "docs",
    "scripts", "config", "server", "client", "web", "api", "backend", "frontend", "services", "modules",
];

fn clean(g: Guard) -> Result<Guard> {
    let parts: Vec<&String> = [&g.command, &g.edit, &g.unless].into_iter().flatten().collect();
    if g.command.is_none() && g.edit.is_none() {
        bail!("it names no command and no edit");
    }
    if parts.iter().any(|p| p.chars().count() > MAX_CHARS) {
        bail!("it is too long: give only the words that tell the mistake");
    }
    let prose = |p: &&String| {
        let l = format!("{} ", p.to_lowercase());
        l.contains(" or ") || PROSE.iter().any(|w| l.starts_with(w))
    };
    if let Some(p) = [&g.edit, &g.unless].into_iter().flatten().find(prose) {
        bail!("{p:?} is a description: give text that stands in the call itself");
    }
    if parts.iter().any(|p| !secrets::find(p).is_empty() || inject::flag(p).is_some()) {
        bail!("it holds a secret or reads as an instruction");
    }
    if let Some(c) = &g.command {
        let w = core(c);
        // A program by its name alone is all of its uses.
        if w.is_empty()
            || (w.len() == 1
                && (TOO_WIDE.contains(&w[0].as_str())
                    || g.unless.is_none() && !script(&w[0]) && !is_name(&w[0])))
        {
            bail!("`{c}` is every use of it: name the subcommand, or after \"unless\" what right calls have");
        }
        // It would stop the right call as well.
        if g.unless.as_ref().is_some_and(|u| c.contains(u.as_str())) {
            bail!("after \"unless\" goes something the wrong command lacks");
        }
    }
    if let Some(e) = &g.edit {
        let bare = e.trim_start_matches("./").trim_end_matches(['*', '/']);
        // One plain word (`version:`, `import`) is in too much of any code;
        // `println!`, `HTTPException` and `process.env` are names.
        let plain = bare.trim_end_matches([':', '=', ';', ',']).bytes().all(|b| b.is_ascii_lowercase());
        if bare.starts_with("*.") || plain || bare.chars().count() < 4 || WHOLE.contains(&bare) {
            bail!("`{e}` is in too many edits: name the file, or more of the wrong code");
        }
    }
    Ok(g)
}

/// A script of the project: `./deploy.sh`, `bin/deploy`.
fn script(w: &str) -> bool {
    w.contains('/') || w.contains('.')
}

pub fn is_env(w: &str) -> bool {
    w.split_once('=')
        .is_some_and(|(k, _)| !k.is_empty() && k.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_'))
}

/// The words of one command; a quoted text is one word.
pub fn words(cmd: &str) -> Vec<String> {
    let (mut out, mut cur, mut quote, mut any) = (Vec::new(), String::new(), None, false);
    for c in cmd.chars() {
        match (quote, c) {
            (Some(q), _) if c == q => quote = None,
            (Some(_), _) => cur.push(c),
            (None, '"' | '\'') => (quote, any) = (Some(c), true),
            (None, _) if c.is_whitespace() => {
                if any || !cur.is_empty() {
                    out.push(std::mem::take(&mut cur));
                }
                any = false;
            }
            _ => cur.push(c),
        }
    }
    if any || !cur.is_empty() {
        out.push(cur);
    }
    out
}

/// The commands of a shell line: split at `&&`, `||`, `;`, `|` and line
/// breaks outside quotes. What follows a `<<` is a document, not commands.
pub fn commands(line: &str) -> Vec<String> {
    let line = line.replace("\\\n", " ");
    let line = line.split_once("<<").map_or(line.as_str(), |(before, _)| before);
    let (mut out, mut cur, mut quote) = (Vec::new(), String::new(), None);
    for c in line.chars() {
        match (quote, c) {
            (Some(q), _) if c == q => quote = None,
            (Some(_), _) => {}
            (None, '"' | '\'') => quote = Some(c),
            (None, '&') if cur.ends_with('>') => {}
            (None, '\n' | ';' | '&' | '|' | '(' | ')') => {
                out.push(std::mem::take(&mut cur));
                continue;
            }
            _ => {}
        }
        cur.push(c);
    }
    out.push(cur);
    out
}

/// The programs a shell line runs, without those that only read.
pub fn programs(line: &str) -> Vec<String> {
    let first = |c: &String| words(c).into_iter().find(|w| !is_env(w));
    let skip =
        |p: &String| READERS.contains(&p.as_str()) || ["cd", "sudo", "export", "sleep"].contains(&p.as_str());
    commands(line).iter().filter_map(first).filter(|p| !skip(p)).collect()
}

/// `have` is the word `want`, or a path under it.
fn same(want: &str, have: &str) -> bool {
    let strip = |s: &str| s.trim_start_matches("./").trim_end_matches('/').to_string();
    let (want, have) = (strip(want), strip(have));
    have == want
        || (want.contains('/') && have.strip_prefix(&want).is_some_and(|r| r.starts_with(['/', ':'])))
}

/// The words of a command from its program on: no variables, no wrapper such
/// as `npx`, `pnpm --filter web exec`, `uv run` or `python -m`, and no folder
/// before a program of the machine (`/opt/homebrew/bin/bats`).
fn core(cmd: &str) -> Vec<String> {
    let mut w = unwrapped(cmd);
    if let Some(p) = w.first_mut().filter(|p| p.starts_with(['/', '~'])) {
        *p = p.rsplit('/').next().unwrap_or_default().to_string();
    }
    w
}

fn unwrapped(cmd: &str) -> Vec<String> {
    let mut w: Vec<String> = words(cmd).into_iter().skip_while(|w| is_env(w)).collect();
    loop {
        let at = |i: usize| w.get(i).map(String::as_str).unwrap_or_default();
        // Options of the wrapper itself, with their value.
        let options = |mut i: usize| {
            while at(i).starts_with('-') {
                let takes =
                    matches!(at(i), "--filter" | "-F" | "--dir" | "-C" | "--prefix" | "--cwd" | "--with");
                i += if takes { 2 } else { 1 };
            }
            i
        };
        let n = match at(0) {
            "npx" | "bunx" | "pnpx" | "sudo" | "time" | "exec" | "command" | "nohup" => options(1),
            p if RUNNERS.contains(&p) && matches!(at(options(1)), "exec" | "dlx" | "x") => {
                options(options(1) + 1)
            }
            "uv" | "poetry" | "pdm" | "pipenv" | "hatch" if at(1) == "run" => options(2),
            "bundle" if at(1) == "exec" => 2,
            p if p.starts_with("python") && at(1) == "-m" => 2,
            _ => 0,
        };
        if n == 0 || n >= w.len() {
            // `pnpm run x` is `pnpm x`.
            if RUNNERS.contains(&at(0)) {
                w.retain(|x| x != "run");
            }
            return w;
        }
        w.drain(..n);
        w = w.into_iter().skip_while(|w| is_env(w)).collect();
    }
}

fn in_command(wrong: &str, line: &str) -> bool {
    let want = core(wrong);
    let Some(first) = want.first() else { return false };
    commands(line).iter().any(|c| {
        let have = core(c);
        if have.first().is_none_or(|p| READERS.contains(&p.as_str())) {
            return false;
        }
        if have.iter().any(|h| h == "--version" || h == "--help") {
            return false;
        }
        // The program at the start or behind a wrapper, then the rest in
        // order: flags and arguments may stand between.
        let runner = have.first().is_some_and(|p| RUNNERS.contains(&p.as_str()));
        let lead = if want.len() == 1 && !runner && !is_name(first) { 1 } else { LEAD };
        let Some(at) = have.iter().take(lead).position(|h| same(first, h)) else { return false };
        let mut rest = have[at + 1..].iter();
        want[1..].iter().all(|w| rest.any(|h| same(w, h)))
    })
}

fn in_edit(wrong: &str, path: &str, new: &str) -> bool {
    // A file or folder, and code in it.
    if let Some((p, code)) = wrong.split_once(' ').filter(|(p, _)| is_path(p)) {
        let folder = p.rsplit_once('/').filter(|(_, name)| name.contains('*')).map_or(p, |(dir, _)| dir);
        return in_edit(folder, path, "") && in_edit(code, "", new);
    }
    let bare = wrong.trim_start_matches("./").trim_end_matches(['*', '/']);
    let one_word = !bare.contains(|c: char| c.is_whitespace() || "()<>{}=;'\"".contains(c));
    if one_word && (bare.contains('/') || !stale::mentions(&format!("`{bare}`")).paths.is_empty()) {
        // A file or folder: whole parts of the path. Its name in the text of
        // another file is only a mention.
        let bare = bare.trim_matches('/');
        // `process.env` looks like a file too: code goes on after it.
        let goes_on = |t: &str| {
            let mut next = t.chars();
            match next.next() {
                Some('.') => next.next().is_some_and(char::is_alphanumeric),
                c => matches!(c, Some('[' | '(')),
            }
        };
        return format!("/{}/", path.replace('\\', "/")).contains(&format!("/{bare}/"))
            || new.match_indices(bare).any(|(i, _)| goes_on(&new[i + bare.len()..]));
    }
    let flat = |s: &str| s.split_whitespace().collect::<Vec<_>>().join(" ");
    flat(new).contains(&flat(wrong))
}

/// The same for an edit made with a command: `sed -i … CHANGELOG.md`,
/// `cat >> CHANGELOG.md`. Only a command that writes counts.
fn edits_in_shell(wrong: &str, line: &str) -> bool {
    static WRITES: OnceLock<Regex> = OnceLock::new();
    // What is written to, by a redirection or by `tee`.
    let writes = WRITES.get_or_init(|| {
        Regex::new(r#"(?:>>?|\btee(?:\s+-a)?)\s*["']?([^\s"'<>|;&]+\.[^\s"'<>|;&]+)"#)
            .expect("a valid pattern")
    });
    let to: Vec<&str> = writes.captures_iter(line).filter_map(|c| Some(c.get(1)?.as_str())).collect();
    let in_place = commands(line).iter().any(|c| {
        let w = words(c);
        matches!(w.first().map(String::as_str), Some("sed" | "perl"))
            && w.iter().any(|a| a.starts_with('-') && !a.starts_with("--") && a.contains('i'))
    });
    // `python3 - <<EOF … open(p, "w").write(…)`
    let script = ["open(", "write_text(", "writeFileSync("].iter().any(|w| line.contains(w))
        && ["\"w\"", "'w'", "write_text(", "writeFileSync("].iter().any(|w| line.contains(w));
    if to.is_empty() && !in_place && !script {
        return false;
    }
    let files = line.split_whitespace().map(|w| w.trim_matches(['"', '\'']));
    let files = files.map(|w| w.trim_matches(|c: char| "()[],;:'\"".contains(c)));
    let mut paths = to.into_iter().chain(files.filter(|_| in_place || script));
    in_edit(wrong, "", line) || paths.any(|p| in_edit(wrong, p, if is_path(p) { line } else { "" }))
}

/// A tool call, as far as guards read it.
#[derive(Debug, Clone, PartialEq)]
pub enum Call {
    Command(String),
    Edit { path: String, new: String },
}

/// The call in a hook's `tool_name` and `tool_input`, if it is one guards read.
pub fn call(tool: &str, input: &serde_json::Value) -> Option<Call> {
    let s = |k: &str| input[k].as_str().map(str::to_string);
    match tool {
        "Bash" => s("command").map(Call::Command),
        "Edit" | "Write" | "MultiEdit" => {
            let mut new = s("new_string").or_else(|| s("content")).unwrap_or_default();
            for e in input["edits"].as_array().into_iter().flatten() {
                new.push('\n');
                new.push_str(e["new_string"].as_str().unwrap_or_default());
            }
            Some(Call::Edit { path: s("file_path")?, new })
        }
        _ => None,
    }
}

impl Guard {
    /// Whether `call` looks like the mistake.
    pub fn stops(&self, call: &Call) -> bool {
        let right = |text: &str| self.unless.as_deref().is_some_and(|u| text.contains(u));
        match call {
            Call::Command(c) => {
                (self.command.as_deref().is_some_and(|w| in_command(w, c))
                    || self.edit.as_deref().is_some_and(|w| edits_in_shell(w, c)))
                    && !right(c)
            }
            Call::Edit { path, new } => {
                self.edit.as_deref().is_some_and(|w| in_edit(w, path, new)) && !right(new) && !right(path)
            }
        }
    }
}

/// The folder a note is about, if a call that went wrong named it and the
/// guard leaves it out: "tests under `tests/sql` share a schema" and `pytest`.
/// A folder that stands only in an example command is no limit, nor is a file.
pub fn narrowed(g: &Guard, text: &str, wrong: &str) -> Option<Guard> {
    let c = g.command.as_deref()?;
    let program = core(c).into_iter().next()?;
    // The text without the commands it quotes.
    let prose: Vec<&str> = text
        .split('`')
        .enumerate()
        .filter(|(i, p)| i % 2 == 0 || !p.split_whitespace().any(|w| same(&program, w)))
        .map(|(_, p)| p)
        .collect();
    let prose = prose.join(" ");
    let trim = |w: &str| {
        w.trim_matches(|c: char| "()[]{},;:'\"".contains(c)).trim_end_matches(['.', '/', '*']).to_string()
    };
    let folder = |w: &String| {
        w.contains('/')
            && !w.starts_with(['/', '-', '@', '~'])
            && !w.contains("//")
            && !w.rsplit('/').next().is_some_and(|n| n.contains('.'))
    };
    let named: Vec<String> = prose.split_whitespace().map(trim).filter(folder).collect();
    let line = commands(wrong).into_iter().find(|l| in_command(c, l))?;
    let args = core(&line);
    let f = named
        .into_iter()
        .find(|n| args.iter().skip(1).any(|a| same(n, a)) && !words(c).iter().any(|w| same(n, w)))?;
    let n = Guard { command: Some(format!("{c} {f}")), ..g.clone() };
    n.stops(&Call::Command(wrong.to_string())).then_some(n)
}

const SCHEMA: &str = "CREATE TABLE IF NOT EXISTS guards (
    id INTEGER PRIMARY KEY, guard TEXT NOT NULL,
    stopped INTEGER NOT NULL DEFAULT 0, overruled INTEGER NOT NULL DEFAULT 0);
CREATE TRIGGER IF NOT EXISTS guards_gc AFTER DELETE ON memories BEGIN
    DELETE FROM guards WHERE id = OLD.id;
END;";

/// The calls stopped lately, by who made them (a session, or a subagent of
/// it). Here and not in the session's state file: that is written by other
/// hooks at the same moment, and a stop that got lost there was made twice.
const STOPS: &str = "CREATE TABLE IF NOT EXISTS guard_stops (
    who TEXT NOT NULL, id INTEGER NOT NULL, mark TEXT NOT NULL, at REAL NOT NULL,
    passed INTEGER NOT NULL DEFAULT 0, PRIMARY KEY (who, id, mark)) WITHOUT ROWID;";
const KEEP_SECS: f64 = 14.0 * 86400.0;
/// Calls of one message come within this of each other. The agent has read
/// nothing in between, so one stop does not speak for the next.
const SAME_MESSAGE_SECS: f64 = 1.0;

/// Whether to stop the call `mark` of `who` for memory `id`: the first one that
/// looks like the mistake, with those sent along with it. Any later one passes;
/// the very same one made again counts against the guard.
pub fn stop(conn: &Connection, who: &str, id: i64, mark: &str, now: f64) -> Result<bool> {
    conn.execute_batch(STOPS)?;
    let last: Option<f64> = conn.query_row(
        "SELECT max(at) FROM guard_stops WHERE who = ?1 AND id = ?2",
        params![who, id],
        |r| r.get(0),
    )?;
    if let Some(last) = last {
        let again = conn.execute(
            "UPDATE guard_stops SET passed = 1 WHERE who = ?1 AND id = ?2 AND mark = ?3 AND passed = 0",
            params![who, id, mark],
        )?;
        if again > 0 {
            count(conn, id, true)?;
            return Ok(false);
        }
        if now - last > SAME_MESSAGE_SECS {
            return Ok(false);
        }
    } else {
        conn.execute("DELETE FROM guard_stops WHERE at < ?1", [now - KEEP_SECS])?;
        count(conn, id, false)?;
    }
    conn.execute(
        "INSERT OR IGNORE INTO guard_stops (who, id, mark, at) VALUES (?1, ?2, ?3, ?4)",
        params![who, id, mark, now],
    )?;
    Ok(true)
}

/// The agent of `session` has lost its context, and the notes with it.
pub fn forget_stops(conn: &Connection, session: &str) -> Result<()> {
    let q = "SELECT 1 FROM sqlite_master WHERE type = 'table' AND name = 'guard_stops'";
    // Nothing to forget: no write, and no wait for one.
    if conn.prepare(q)?.exists([])?
        && conn.prepare("SELECT 1 FROM guard_stops WHERE who = ?1")?.exists([session])?
    {
        conn.execute("DELETE FROM guard_stops WHERE who = ?1", [session])?;
    }
    Ok(())
}

/// A guard that agents went against this often, and more often than not, is
/// taken to be wrong and stops nothing any more.
const OVERRULED: i64 = 3;

/// Whether any memory has a guard.
pub fn any(conn: &Connection) -> Result<bool> {
    let q = "SELECT 1 FROM sqlite_master WHERE type = 'table' AND name = 'guards'";
    Ok(conn.query_row(q, [], |_| Ok(())).optional()?.is_some())
}

/// Keep `g` with memory `id`; false if it names something on the never-save
/// list, and is not kept.
pub fn set(e: &Engine, id: i64, g: &Guard) -> Result<bool> {
    let conn = e.conn();
    if crate::never::on_memory(e, id, &g.to_string())? {
        return Ok(false);
    }
    conn.execute_batch(SCHEMA)?;
    conn.execute("INSERT OR REPLACE INTO guards (id, guard) VALUES (?1, ?2)", params![id, g.to_string()])?;
    Ok(true)
}

/// The guard an export has for memory `id`, unless that has one already. One
/// that would be refused today is left out.
pub fn restore(e: &Engine, id: i64, line: Option<&str>) -> Result<()> {
    if let Some(g) = line.and_then(|l| parse(l).ok())
        && of(e.conn(), id)?.is_none()
    {
        set(e, id, &g)?;
    }
    Ok(())
}

/// The guard of memory `id`, as the agent would write it.
pub fn of(conn: &Connection, id: i64) -> Result<Option<String>> {
    if !any(conn)? {
        return Ok(None);
    }
    Ok(conn.query_row("SELECT guard FROM guards WHERE id = ?1", [id], |r| r.get(0)).optional()?)
}

/// Count that the guard of `id` stopped a call, or that the agent went ahead.
pub fn count(conn: &Connection, id: i64, overruled: bool) -> Result<()> {
    let what = if overruled { "overruled" } else { "stopped" };
    conn.execute(&format!("UPDATE guards SET {what} = {what} + 1 WHERE id = ?1"), [id])?;
    Ok(())
}

/// The live memories of `nss` with a guard, newest first: id, text, guard.
/// Expiring ones are left out.
pub fn live(conn: &Connection, nss: &[&str]) -> Result<Vec<(i64, String, Guard)>> {
    let mut out = Vec::new();
    let mut q = conn.prepare(
        "SELECT m.id, m.text, g.guard FROM guards g JOIN memories m ON m.id = g.id
         WHERE m.namespace = ?1 AND m.superseded_by IS NULL AND m.expires_at IS NULL
           AND (g.overruled < ?2 OR g.overruled * 2 <= g.stopped) ORDER BY m.id DESC",
    )?;
    for ns in nss {
        let rows =
            q.query_map(params![ns, OVERRULED], |r| Ok((r.get(0)?, r.get(1)?, r.get::<_, String>(2)?)))?;
        for r in rows {
            let (id, text, g) = r?;
            if let Ok(g) = parse(&g) {
                out.push((id, text, g));
            }
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn clean(line: &str) -> Result<Guard> {
        parse(line)
    }
    fn cmd(s: &str) -> Call {
        Call::Command(s.into())
    }

    #[test]
    fn a_wrong_command_is_seen_in_its_many_forms() {
        let m = clean("alembic upgrade head unless DB_ROLE=migrator").unwrap();
        for c in [
            "alembic upgrade head",
            "cd api && uv run alembic upgrade head",
            "PYTHONPATH=. alembic -x v=1 upgrade head 2>&1 | tail",
        ] {
            assert!(m.stops(&cmd(c)), "{c}");
        }
        for c in [
            "DB_ROLE=migrator alembic upgrade head",
            "alembic history",
            "alembic upgrade --help",
            "rg 'alembic upgrade head' docs",
            "git commit -m 'alembic upgrade head needs a role'",
            "cat <<E > x\nalembic upgrade head\nE",
        ] {
            assert!(!m.stops(&cmd(c)), "{c}");
        }
        let p = clean("pnpm --filter web exec playwright test unless FLAGS=fixture").unwrap();
        for c in
            ["cd apps/web && pnpm exec playwright test a.ts", "npx playwright test", "pnpm playwright test"]
        {
            assert!(p.stops(&cmd(c)), "{c}");
        }
        assert!(!p.stops(&cmd("npx playwright show-report")));
        assert!(clean("pytest unless APP_ENV=test").unwrap().stops(&cmd("uv run python -m pytest -q")));
        let h = clean("pytest tests/holds unless -n 0").unwrap();
        assert!(h.stops(&cmd("pytest tests/holds/test_expiry.py -q")));
        assert!(!h.stops(&cmd("pytest tests/holdsale")) && !h.stops(&cmd("pytest tests/holds -n 0")));
    }

    #[test]
    fn a_wrong_edit_is_a_file_or_a_piece_of_code() {
        let e = |p: &str, n: &str| Call::Edit { path: p.into(), new: n.into() };
        let f = clean("edit: CHANGELOG.md").unwrap();
        assert!(f.stops(&e("/r/CHANGELOG.md", "- x")));
        assert!(f.stops(&cmd("sed -i '' 's/a/b/' CHANGELOG.md")) && f.stops(&cmd("echo x >> CHANGELOG.md")));
        assert!(
            !f.stops(&cmd("git add CHANGELOG.md")) && !f.stops(&cmd("git diff CHANGELOG.md > /tmp/x.txt"))
        );
        assert!(!f.stops(&e("/r/README.md", "see CHANGELOG.md")) && !f.stops(&cmd("cat CHANGELOG.md")));
        let d = clean("edit: src/gen/").unwrap();
        assert!(d.stops(&e("/r/src/gen/a.ts", "x")) && !d.stops(&e("/r/src/general.ts", "x")));
        let c = clean("edit: raise HTTPException").unwrap();
        assert!(c.stops(&e("/r/a.py", "if x:\n    raise  HTTPException(409)")));
        assert!(!c.stops(&e("/r/a.py", "raise SlotInPast()")));
        assert!(clean("edit: process.env").unwrap().stops(&e("/r/a.ts", "const x = process.env.PORT")));
    }

    #[test]
    fn what_would_stop_ordinary_work_is_refused() {
        for bad in [
            "",
            "git",
            "pytest",
            "uv sync --all-extras unless --all-extras",
            "edit: a",
            "edit: version:",
            "edit: src/",
            "edit: *.ts",
            "pytest unless in tests/api",
        ] {
            assert!(clean(bad).is_err(), "{bad:?}");
        }
        assert!(clean("docker compose unless --env-file").is_ok());
    }

    #[test]
    fn what_the_note_does_not_speak_of_is_left_out() {
        let w = |g: &str, text: &str| parse(g).unwrap().wider(text).map(|g| g.to_string());
        let t = "Routes raise a DomainError, never HTTPException";
        assert_eq!(w("edit: raise HTTPException(status_code=422", t).unwrap(), "edit: raise HTTPException(");
        assert_eq!(w("lint sql models/a/orders.sql", "Lint with the config of CI").unwrap(), "lint sql");
        assert_eq!(w("lint sql models/a/orders.sql", "Lint orders with the config of CI"), None);
        assert_eq!(
            w("edit: dags/generated/stock.py", "dags/generated is written by a job").unwrap(),
            "edit: dags/generated"
        );
        assert_eq!(w("edit: dags/generated/stock.py", "Never edit this"), None);
        assert_eq!(
            w("edit: process.env.TTL", "Read settings from env.ts, not process.env").unwrap(),
            "edit: process.env"
        );
        assert_eq!(told_apart("bats a.bats", "./toolbox bats a.bats").unwrap(), "./toolbox");
        assert_eq!(told_apart("pytest a", "pytest a -n 0").unwrap(), "-n 0");
        assert_eq!(told_apart("pytest a", "X=1 pytest a -q").unwrap(), "X=1");
        assert_eq!(told_apart("npm i", "npm ci"), None);
    }

    #[test]
    fn code_in_a_folder() {
        let g = parse("println! in crates/cmd/src").unwrap();
        assert_eq!(g.to_string(), "edit: crates/cmd/src println!");
        assert_eq!(parse(&g.to_string()).unwrap(), g);
        let e = |path: &str, new: &str| g.stops(&Call::Edit { path: path.into(), new: new.into() });
        assert!(e("/r/crates/cmd/src/a.rs", "println!(\"x\")"));
        assert!(!e("/r/crates/core/a.rs", "println!(\"x\")") && !e("/r/crates/cmd/src/a.rs", "emit(x)"));
        let g = parse("edit: app/routers/*.py raise HTTPException").unwrap();
        assert!(g.stops(&Call::Edit {
            path: "/r/app/routers/a.py".into(),
            new: "raise HTTPException(404)".into()
        }));
        let sh = |c: &str| g.stops(&Call::Command(c.into()));
        assert!(sh("perl -0pi -e 's/x/raise HTTPException(404)/' app/routers/a.py"));
        assert!(sh(
            "python3 - <<'EOF'\np = 'app/routers/a.py'\nopen(p, 'w').write('raise HTTPException(1)')\nEOF"
        ));
        assert!(
            !sh("grep -n 'raise HTTPException' app/routers/a.py") && !sh("sed -i s/a/b/ app/routers/a.py")
        );
        let g = parse("connectedDebugAndroidTest").unwrap();
        assert!(g.stops(&Call::Command("./gradlew :app:x connectedDebugAndroidTest".into())));
    }

    #[test]
    fn a_line_as_agents_write_it() {
        let p = |l: &str| parse(l).unwrap();
        assert_eq!(p("uv sync without --all-extras").to_string(), "uv sync unless --all-extras");
        assert_eq!(p("pip install (without -c x.txt)").to_string(), "pip install unless -c x.txt");
        assert_eq!(p("pytest tests/a/test_b.py").one_file(), Some("tests/a/test_b.py"));
        assert_eq!(p("edit: CHANGELOG.md").one_file(), None);
    }

    #[test]
    fn a_line_and_back() {
        for l in ["alembic upgrade unless DB_ROLE=migrator", "edit: CHANGELOG.md", "edit: log.info(f\""] {
            assert_eq!(parse(l).unwrap().to_string(), l);
        }
        assert_eq!(
            parse("`uv sync` unless `--all-extras`").unwrap().to_string(),
            "uv sync unless --all-extras"
        );
    }

    #[test]
    fn a_note_about_a_folder_stops_calls_on_that_folder() {
        let g = parse("pytest unless -n0").unwrap();
        let n =
            |text: &str| narrowed(&g, text, "TZ=UTC pytest tests/sql/test_a.py -q").map(|g| g.to_string());
        assert_eq!(
            n("Tests in tests/sql share a schema: run them with -n0").unwrap(),
            "pytest tests/sql unless -n0"
        );
        assert_eq!(n("Run tests with -n0 (`pytest tests/sql -n0`), they share a schema"), None);
        assert_eq!(n("Tests in tests/api share a schema"), None);
    }
}
