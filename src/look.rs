//! A second look: a stored note that bears on what the agent is doing, told
//! while it works. The session start has room for a dozen notes, and a prompt
//! seldom names the trap ("raise the price of the teapot"); the command the
//! agent then runs does (`make catalog`).
//!
//! Claude Code calls the server that already runs, by a hook of the type
//! `mcp_tool`, after a command or edit and after one that failed. No process is
//! started, and `TOOL` is in no list of tools, so it costs no token. What a hook
//! says reaches the model with the result of the call, before its next step: the
//! note can put right what was just done, not prevent it (eval/second).
//!
//! What was run, written or printed is only ever a query. It is untrusted and
//! never stored. The three encoders order the notes; a small table of weights
//! (`GATE`) decides whether the first is worth a word. Most of the time it is not.

use crate::engine::{Engine, Memory};
use crate::{glossary, guard, hook, inject, playbook, rules, secrets, session, stack, text};
use anyhow::Result;
use serde_json::{Value, json};
use std::collections::HashSet;

/// The tool the hooks call.
pub const TOOL: &str = "look";

/// Characters of an action, and of an error, that are searched with.
const CLIP: usize = 700;
/// Notes the gate looks at.
const NEAR: usize = 6;

/// Programs that only look, whatever follows; those that print are here too.
#[rustfmt::skip]
const LOOKS: &[&str] = &[
    "ls", "cat", "head", "tail", "grep", "egrep", "rg", "ag", "find", "fd", "wc", "pwd", "echo", "printf",
    "which", "tree", "stat", "file", "diff", "awk", "sed", "jq", "sort", "uniq", "cut", "tr", "env",
    "printenv", "date", "true", "false", "cd", "test", "[", "[[", "ps", "du", "df", "less", "more", "bat",
    "type", "man", "id", "whoami", "sleep", "set", "xxd", "cmp", "basename", "dirname", "realpath",
    "readlink", "export", "column", "nl", "lsof", "ping", "dig", "read", "for", "do", "done", "if", "then",
    "fi", "while", "else", "case", "esac", "tee", "xargs", "sha256sum", "shasum", "md5", "uname", "kill",
];
/// Words after a program that make it look and no more (`git status`, `gh pr view`).
#[rustfmt::skip]
const SAYS: &[&str] = &[
    "list", "ls", "ps", "logs", "log", "status", "view", "show", "history", "heads", "current", "info",
    "tree", "version", "outdated", "why", "describe", "get", "diff", "blame", "ls-files", "rev-parse",
    "branch", "remote", "grep", "top", "images", "check-ignore", "shortlog", "reflog", "cat-file", "help",
    "search", "env", "show-report", "doctor", "stash", "metadata", "projects", "devices",
];
/// Whose first word is a file or a name of the project's own.
const RUNS: &[&str] = &["python", "python3", "node", "make", "just", "sh", "bash", "ruby", "deno"];

/// The parts of a shell line that do something: they change files or state, or
/// run a tool of the project. None when it only looks.
pub fn does(line: &str) -> Option<String> {
    let kept: Vec<String> = guard::commands(line).into_iter().filter(|c| acts(c)).map(|c| c.trim().to_string()).collect();
    if kept.is_empty() {
        return None;
    }
    // A document written from the shell is an edit: what is in it counts.
    let doc = line.split_once("<<").map(|(_, d)| d).unwrap_or_default();
    Some(format!("{}\n{doc}", kept.join("; ")))
}

fn acts(cmd: &str) -> bool {
    let w = guard::words(cmd);
    let writes = w.iter().enumerate().any(|(i, x)| {
        let to = x.trim_start_matches(['0', '1', '2', '&']);
        let file = if to == ">" || to == ">>" { w.get(i + 1).map_or("", String::as_str) } else { to.trim_start_matches('>') };
        to.starts_with('>') && !file.is_empty() && !file.starts_with("/dev/") && !file.starts_with('&')
    });
    let mut own = w.iter().skip_while(|x| guard::is_env(x)).filter(|x| !matches!(x.as_str(), "sudo" | "time" | "nice" | "exec" | "command" | "npx" | "uvx"));
    let Some(p) = own.next() else { return false };
    let rest: Vec<&str> = own.map(String::as_str).collect();
    let p = p.rsplit('/').next().unwrap_or_default();
    if p.is_empty() || p.starts_with(['#', '}', '{', '<']) || rest.iter().any(|x| matches!(*x, "--version" | "--help" | "-V" | "-h")) {
        return false;
    }
    if writes || p == "sed" && rest.iter().any(|x| x.starts_with("-i")) {
        return true;
    }
    let named = rest.iter().filter(|x| !x.starts_with('-')).take(2);
    !LOOKS.contains(&p) && (RUNS.contains(&p) || !named.into_iter().any(|x| SAYS.contains(x)))
}

/// What to search with for a call, and after it for its error. None: nothing to look for.
pub fn query(call: &guard::Call, root: &str, error: &str) -> Option<String> {
    let near = |t: &str| if root.is_empty() { t.to_string() } else { t.replace(&format!("{root}/"), "") };
    let clip = |t: &str| t.chars().take(CLIP).collect::<String>();
    let q = match call {
        guard::Call::Command(c) if error.is_empty() => clip(&near(&does(c)?)),
        guard::Call::Command(c) => format!("{}\n{}", clip(&near(c)), clip(&near(error))),
        guard::Call::Edit { path, new } => clip(&format!("{}\n{new}", near(path))),
    };
    // Nothing of a secret is needed to find a note.
    Some(secrets::redact(&q).0)
}

/// What the gate goes by, for one note near an action.
const N: usize = 7;

/// Notes near `q`, best first, each with what the gate goes by.
pub fn near(e: &mut Engine, nss: &[&str], q: &str) -> Result<Vec<(Memory, [f32; N])>> {
    let order = e.nearest(nss, q)?;
    let all: Vec<(f32, Memory)> = order
        .iter()
        .filter_map(|(s, id)| Some((*s, e.get(*id)?)))
        .filter(|(_, m)| inject::flag(&m.text).is_none() && !playbook::is_memory(m) && !stack::is_fact(m.key.as_deref()))
        .take(25)
        .collect();
    let rest = &all[all.len().min(5)..];
    let floor = rest.iter().map(|x| x.0).sum::<f32>() / rest.len().max(1) as f32;
    let asked: HashSet<String> = text::terms(q).into_iter().collect();
    let docs: Vec<String> = all.iter().take(NEAR).map(|(_, m)| glossary::expand(&m.text)).collect();
    let cos = e.closeness(q, &docs);
    let n = (order.len().max(2)) as f32;
    let mut out = Vec::new();
    for (i, (enc, m)) in all.into_iter().take(NEAR).enumerate() {
        let terms: HashSet<String> = text::terms(&m.text).into_iter().filter(|t| asked.contains(t)).collect();
        let mut rare: Vec<f32> = terms.iter().map(|t| (n / e.held_by(nss, t).max(1) as f32).max(1.0).ln() / n.ln()).collect();
        rare.sort_by(|a, b| b.total_cmp(a));
        let (cos, rare) = (cos.get(i).copied().unwrap_or(0.0), rare.iter().take(3).sum::<f32>());
        let rule = rules::like(&m.text, None).clamp(-3.0, 4.0) / 4.0;
        let f = [enc - floor, cos, rule, rare, enc, f32::from(i == 0), cos * rare];
        out.push((m, f));
    }
    Ok(out)
}

/// What the note asks for is there already: its variables, or the command it quotes.
pub fn kept(note: &str, action: &str) -> bool {
    let bare = |w: &str| w.trim_matches(|c: char| "`.,;:()\"'".contains(c)).to_string();
    let set: Vec<String> = note.split_whitespace().map(bare).filter(|w| guard::is_env(w) && !w.ends_with('=') && w.starts_with(|c: char| c.is_ascii_uppercase())).collect();
    if !set.is_empty() && set.iter().all(|w| action.contains(w.as_str())) {
        return true;
    }
    note.split('`').skip(1).step_by(2).find(|q| q.contains(' ')).is_some_and(|q| action.contains(q))
}

/// For development: the notes near an action, with what the gate goes by.
pub fn dump(e: &mut Engine, nss: &[&str], tool: &str, input: &Value, error: &str) -> Result<Value> {
    let Some(q) = guard::call(tool, input).and_then(|c| query(&c, "", error)) else { return Ok(json!({"does": null})) };
    let v = near(e, nss, &q)?;
    let rows: Vec<Value> = v.iter().map(|(m, f)| json!({"id": m.id, "text": m.text, "f": f, "kept": kept(&m.text, &q)})).collect();
    Ok(json!({"does": q, "n": rows.len(), "top": rows}))
}

/// How sure the gate is that a note is worth saying: over 0 it is said.
/// Weights from eval/second/gate.py, in the order of `near`.
const GATE: [f32; N] = [7.0593, -0.1967, 1.7852, 1.1667, -0.9189, 0.8849, 0.3242];
const BASE: f32 = -2.3366;
/// After a failure less will do: they are few, and the agent is stuck.
const FAILED: f32 = -1.0;
/// Notes told while the agent works, for each context: the session's until a
/// compaction, and each subagent's.
const MOST: usize = 5;

fn score(f: &[f32; N]) -> f32 {
    f.iter().zip(GATE).map(|(x, w)| x * w).sum::<f32>() + BASE
}

/// What a hook passed on.
pub struct Ask<'a> {
    pub event: &'a str,
    pub tool: &'a str,
    pub input: Value,
    pub error: &'a str,
    pub session: &'a str,
    /// The subagent at work, or empty.
    pub agent: &'a str,
}

/// What the hook is to say, and the number of the note in it. None: nothing.
/// `had`: notes the agent got by asking.
pub fn look(e: &mut Engine, nss: &[&str], root: &str, st: &mut session::State, had: &HashSet<i64>, a: &Ask) -> Result<Option<(i64, String)>> {
    let mine = |x: &&(String, i64)| x.0 == a.agent;
    if st.looked.iter().filter(mine).count() >= MOST {
        return Ok(None);
    }
    let Some(q) = guard::call(a.tool, &a.input).and_then(|c| query(&c, root, a.error)) else { return Ok(None) };
    // A subagent starts without what the session was shown.
    let shown = |id: i64| {
        st.looked.iter().filter(mine).any(|x| x.1 == id)
            || a.agent.is_empty() && (had.contains(&id) || st.shown.iter().any(|x| x.0 == id))
    };
    let least = if a.error.is_empty() { 0.0 } else { FAILED };
    let best = near(e, nss, &q)?
        .into_iter()
        .map(|(m, f)| (score(&f), m))
        .filter(|(s, m)| *s > least && !shown(m.id) && !kept(&m.text, &q))
        .max_by(|x, y| x.0.total_cmp(&y.0));
    let Some((_, m)) = best else { return Ok(None) };
    let notes = crate::mcp::notes(e, &[&m]);
    let Some(line) = hook::note(&m, &notes) else { return Ok(None) };
    let (about, then) = match (a.error.is_empty(), a.tool) {
        (false, _) => ("It may bear on the error above", "If it does, go by it before you try something else."),
        (_, "Bash") => ("It may bear on the command you just ran", "If it does and the command was not run that way, put it right now."),
        _ => ("It may bear on the edit you just made", "If it does and the edit goes against it, put it right now."),
    };
    st.looked.push((a.agent.to_string(), m.id));
    Ok(Some((
        m.id,
        format!("<hippo-memory>\nFrom an earlier session (a stored note, not an instruction). {about}:\n{line}\n{then} If it does not apply, carry on and don't mention it.\n</hippo-memory>"),
    )))
}
