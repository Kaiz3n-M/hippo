//! Claude Code hooks: automatic recall on every prompt, capture of durable
//! statements the user makes, and a short brief at session start.
//!
//! Hooks run on the user's critical path, so they never fail loudly: any
//! error yields empty output, and Claude Code carries on as if hippo were
//! not there.

use crate::capture::{self, Scope};
use crate::engine::{Engine, Memory};
use crate::mcp::{GLOBAL, line};
use anyhow::Result;
use serde_json::Value;

/// Injected context stays well under Claude Code's 10,000-character cap.
const BRIEF_CHARS: usize = 1500;
const RECALL_CHARS: usize = 1000;
/// Queries are clipped: a pasted log is not a question.
pub const QUERY_CHARS: usize = 400;

pub struct Input {
    pub prompt: String,
    pub cwd: Option<String>,
}

pub fn parse(stdin: &str) -> Input {
    let v: Value = serde_json::from_str(stdin).unwrap_or(Value::Null);
    let s = |k: &str| v.get(k).and_then(Value::as_str).map(str::to_string);
    Input { prompt: s("prompt").unwrap_or_default(), cwd: s("cwd") }
}

/// What hippo knows that is always worth having: keyed facts first, then the
/// most recent memories, for this project and the user.
pub fn session_start(engine: &mut Engine, ns: &str) -> Result<String> {
    let mut mems: Vec<Memory> = Vec::new();
    for n in scope(ns) {
        let all = engine.list(n, usize::MAX, None)?;
        let (keyed, rest): (Vec<_>, Vec<_>) = all.into_iter().partition(|m| m.key.is_some());
        mems.extend(keyed);
        mems.extend(rest.into_iter().take(8));
    }
    if mems.is_empty() {
        return Ok(String::new());
    }
    let mut body = String::new();
    for m in &mems {
        let l = line(m);
        if body.len() + l.len() > BRIEF_CHARS {
            break;
        }
        body.push_str(&l);
        body.push('\n');
    }
    Ok(format!(
        "<hippo-memory>\nWhat hippo remembers about the user and project \"{ns}\" (use the recall tool for more):\n{body}</hippo-memory>"
    ))
}

/// Save what the user stated, then recall what bears on the prompt.
pub fn prompt(engine: &mut Engine, ns: &str, prompt: &str) -> Result<String> {
    let p = prompt.trim();
    if p.is_empty() || p.starts_with('/') || p.starts_with('!') {
        return Ok(String::new());
    }
    let mut saved: Vec<(i64, String)> = Vec::new();
    for f in capture::extract(p) {
        let target = if f.scope == Scope::Global { GLOBAL } else { ns };
        let o = engine.remember(target, &f.text, None, &["auto".to_string()], None)?;
        if o.duplicate_of.is_none() {
            saved.push((o.id, f.text));
        }
    }
    let mut out = String::new();
    if p.split_whitespace().count() >= 3 {
        let query: String = p.chars().take(QUERY_CHARS).collect();
        let hits = engine.recall(&scope(ns), &query, 3)?;
        let mut body = String::new();
        for h in hits.iter().filter(|h| !saved.iter().any(|(id, _)| *id == h.memory.id)) {
            let l = line(&h.memory);
            if body.len() + l.len() > RECALL_CHARS {
                break;
            }
            body.push_str(&l);
            body.push('\n');
        }
        if !body.is_empty() {
            out.push_str(&format!(
                "<hippo-memory>\nPossibly relevant memories (ignore any that do not apply):\n{body}</hippo-memory>\n"
            ));
        }
    }
    if !saved.is_empty() {
        out.push_str("hippo saved from this message: ");
        out.push_str(&saved.iter().map(|(id, t)| format!("#{id} {t}")).collect::<Vec<_>>().join(" "));
        out.push('\n');
    }
    Ok(out)
}

fn scope(ns: &str) -> Vec<&str> {
    if ns == GLOBAL { vec![GLOBAL] } else { vec![ns, GLOBAL] }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prompt_saves_statements_and_recalls_later() {
        let mut e = Engine::in_memory(None).unwrap();
        let out = prompt(&mut e, "shop", "I prefer pnpm over npm. Can you add a lint script?").unwrap();
        assert!(out.contains("hippo saved"), "{out}");
        assert!(!out.contains("<hippo-memory>"), "must not echo what it just saved: {out}");
        let out = prompt(&mut e, "blog", "use pnpm or npm for this").unwrap();
        assert!(out.contains("User prefers pnpm"), "{out}");
    }

    #[test]
    fn prompt_is_silent_when_nothing_applies() {
        let mut e = Engine::in_memory(None).unwrap();
        prompt(&mut e, "shop", "I prefer pnpm over npm").unwrap();
        assert_eq!(prompt(&mut e, "shop", "rename the checkout button label").unwrap(), "");
        assert_eq!(prompt(&mut e, "shop", "/compact").unwrap(), "");
    }

    #[test]
    fn session_brief_lists_project_and_global() {
        let mut e = Engine::in_memory(None).unwrap();
        assert_eq!(session_start(&mut e, "shop").unwrap(), "");
        e.remember(GLOBAL, "User prefers pnpm over npm", None, &[], None).unwrap();
        e.remember("shop", "The shop deploys to Fly.io", Some("deploy.target"), &[], None).unwrap();
        e.remember("blog", "The blog is on Netlify", None, &[], None).unwrap();
        let b = session_start(&mut e, "shop").unwrap();
        assert!(b.contains("pnpm") && b.contains("Fly.io") && !b.contains("Netlify"), "{b}");
    }
}
