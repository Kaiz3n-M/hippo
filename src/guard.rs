//! Guards: the mistake a memory is about, in a form that can be seen in a
//! tool call. "Run migrations with DB_ROLE=migrator" is found when somebody
//! asks about migrations; it is needed when the agent, asked to fix a 500, is
//! about to run `alembic upgrade head`. So the agent that saves such a lesson
//! also says what the mistake looks like (`avoid` in `remember`), and the
//! `pre-tool` hook stops the first call of a session that looks like it, with
//! the memory as the reason. The same call goes through when made again.
//!
//! Matching is plain text on the call's own words: no model, no search.

use crate::{inject, secrets, stale};
use anyhow::{Result, bail};
use regex::Regex;
use rusqlite::{Connection, OptionalExtension, params};
use serde::{Deserialize, Serialize};
use std::sync::OnceLock;

/// What the mistake looks like in a tool call.
#[derive(Serialize, Deserialize, schemars::JsonSchema, Clone, Debug, Default, PartialEq)]
pub struct Guard {
    /// The program and subcommand that go wrong: "alembic upgrade", "playwright test".
    /// No wrapper (npx, pnpm exec, uv run), package, file or folder of this one case,
    /// unless the mistake is only about that one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub command: Option<String>,
    /// Or, for edits, the file that must not be edited, or the piece of code that
    /// must not be written: "CHANGELOG.md", "raise HTTPException", "process.env".
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub edit: Option<String>,
    /// Exact text (one, no description) that every right call has and the wrong ones
    /// lack: "DB_ROLE=migrator".
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unless: Option<String>,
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

/// The guard as it is stored, or why it can't be one.
pub fn clean(g: &Guard) -> Result<Guard> {
    let tidy = |s: &Option<String>| {
        s.as_deref().map(|s| s.split_whitespace().collect::<Vec<_>>().join(" ")).filter(|s| !s.is_empty())
    };
    let g = Guard {
        command: tidy(&g.command).map(|c| c.trim_start_matches("$ ").trim_matches('`').to_string()),
        edit: tidy(&g.edit).map(|c| c.trim_matches('`').to_string()),
        unless: tidy(&g.unless).map(|c| c.trim_matches('`').to_string()),
    };
    let parts: Vec<&String> = [&g.command, &g.edit, &g.unless].into_iter().flatten().collect();
    if g.command.is_none() && g.edit.is_none() {
        bail!("it names neither a command nor an edit");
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
        if w.is_empty() || (w.len() == 1 && TOO_WIDE.contains(&w[0].as_str())) {
            bail!("`{c}` is in too many commands: name the subcommand too");
        }
        // It would stop the right call as well.
        if g.unless.as_ref().is_some_and(|u| c.contains(u.as_str())) {
            bail!("`unless` must be something the wrong command lacks");
        }
    }
    if g.edit.as_ref().is_some_and(|e| e.chars().count() < 4) {
        bail!("`edit` is too short to tell the mistake");
    }
    Ok(g)
}

fn is_env(w: &str) -> bool {
    w.split_once('=')
        .is_some_and(|(k, _)| !k.is_empty() && k.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_'))
}

/// The words of one command; a quoted text is one word.
fn words(cmd: &str) -> Vec<String> {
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
fn commands(line: &str) -> Vec<String> {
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
/// as `npx`, `pnpm --filter web exec`, `uv run` or `python -m`.
fn core(cmd: &str) -> Vec<String> {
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
        let lead = if want.len() == 1 && !runner { 1 } else { LEAD };
        let Some(at) = have.iter().take(lead).position(|h| same(first, h)) else { return false };
        let mut rest = have[at + 1..].iter();
        want[1..].iter().all(|w| rest.any(|h| same(w, h)))
    })
}

fn in_edit(wrong: &str, path: &str, new: &str) -> bool {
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
    if to.is_empty() && !in_place {
        return false;
    }
    let files = line.split_whitespace().map(|w| w.trim_matches(['"', '\'']));
    let mut paths = to.into_iter().chain(files.filter(|_| in_place));
    in_edit(wrong, "", line) || paths.any(|p| in_edit(wrong, p, ""))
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

const SCHEMA: &str = "CREATE TABLE IF NOT EXISTS guards (id INTEGER PRIMARY KEY, guard TEXT NOT NULL);
CREATE TRIGGER IF NOT EXISTS guards_gc AFTER DELETE ON memories BEGIN
    DELETE FROM guards WHERE id = OLD.id;
END;";

/// Keep `g` (already `clean`) with memory `id`.
pub fn set(conn: &Connection, id: i64, g: &Guard) -> Result<()> {
    conn.execute_batch(SCHEMA)?;
    conn.execute(
        "INSERT OR REPLACE INTO guards (id, guard) VALUES (?1, ?2)",
        params![id, serde_json::to_string(g)?],
    )?;
    Ok(())
}

/// The live memories of `nss` with a guard, newest first: id, text, guard.
/// Expiring ones are left out.
pub fn live(conn: &Connection, nss: &[&str]) -> Result<Vec<(i64, String, Guard)>> {
    let there = conn
        .query_row("SELECT 1 FROM sqlite_master WHERE type = 'table' AND name = 'guards'", [], |_| Ok(()))
        .optional()?;
    let mut out = Vec::new();
    if there.is_none() {
        return Ok(out);
    }
    let mut q = conn.prepare(
        "SELECT m.id, m.text, g.guard FROM guards g JOIN memories m ON m.id = g.id
         WHERE m.namespace = ?1 AND m.superseded_by IS NULL AND m.expires_at IS NULL ORDER BY m.id DESC",
    )?;
    for ns in nss {
        let rows = q.query_map([ns], |r| Ok((r.get(0)?, r.get(1)?, r.get::<_, String>(2)?)))?;
        for r in rows {
            let (id, text, g) = r?;
            if let Ok(g) = serde_json::from_str(&g) {
                out.push((id, text, g));
            }
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn g(command: &str, edit: &str, unless: &str) -> Guard {
        let o = |s: &str| (!s.is_empty()).then(|| s.to_string());
        Guard { command: o(command), edit: o(edit), unless: o(unless) }
    }
    fn cmd(s: &str) -> Call {
        Call::Command(s.into())
    }

    #[test]
    fn a_wrong_command_is_seen_in_its_many_forms() {
        let m = clean(&g("alembic upgrade head", "", "DB_ROLE=migrator")).unwrap();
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
        let p = clean(&g("pnpm --filter web exec playwright test", "", "FLAGS=fixture")).unwrap();
        for c in
            ["cd apps/web && pnpm exec playwright test a.ts", "npx playwright test", "pnpm playwright test"]
        {
            assert!(p.stops(&cmd(c)), "{c}");
        }
        assert!(!p.stops(&cmd("npx playwright show-report")));
        assert!(clean(&g("pytest", "", "APP_ENV=test")).unwrap().stops(&cmd("uv run python -m pytest -q")));
        let h = clean(&g("pytest tests/holds", "", "-n 0")).unwrap();
        assert!(h.stops(&cmd("pytest tests/holds/test_expiry.py -q")));
        assert!(!h.stops(&cmd("pytest tests/holdsale")) && !h.stops(&cmd("pytest tests/holds -n 0")));
    }

    #[test]
    fn a_wrong_edit_is_a_file_or_a_piece_of_code() {
        let e = |p: &str, n: &str| Call::Edit { path: p.into(), new: n.into() };
        let f = clean(&g("", "CHANGELOG.md", "")).unwrap();
        assert!(f.stops(&e("/r/CHANGELOG.md", "- x")));
        assert!(f.stops(&cmd("sed -i '' 's/a/b/' CHANGELOG.md")) && f.stops(&cmd("echo x >> CHANGELOG.md")));
        assert!(
            !f.stops(&cmd("git add CHANGELOG.md")) && !f.stops(&cmd("git diff CHANGELOG.md > /tmp/x.txt"))
        );
        assert!(!f.stops(&e("/r/README.md", "see CHANGELOG.md")) && !f.stops(&cmd("cat CHANGELOG.md")));
        let d = clean(&g("", "src/gen/", "")).unwrap();
        assert!(d.stops(&e("/r/src/gen/a.ts", "x")) && !d.stops(&e("/r/src/general.ts", "x")));
        let c = clean(&g("", "raise HTTPException", "")).unwrap();
        assert!(c.stops(&e("/r/a.py", "if x:\n    raise  HTTPException(409)")));
        assert!(!c.stops(&e("/r/a.py", "raise SlotInPast()")));
        assert!(clean(&g("", "process.env", "")).unwrap().stops(&e("/r/a.ts", "const x = process.env.PORT")));
    }

    #[test]
    fn what_would_stop_ordinary_work_is_refused() {
        for bad in [
            g("", "", "x"),
            g("git", "", ""),
            g("pytest", "", "in tests/api"),
            g("uv sync --all-extras", "", "--all-extras"),
            g("", "a", ""),
        ] {
            assert!(clean(&bad).is_err(), "{bad:?}");
        }
        assert!(clean(&g("docker compose", "", "--env-file")).is_ok());
    }
}
