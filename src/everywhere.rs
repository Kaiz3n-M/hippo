//! `hippo-mem recall --all-projects`: one search over every project's memories and
//! the user's own, each result with its project's name. Only asked for, on the
//! command line: no hook and no tool does this by itself.
//!
//! What recall leaves out anywhere stays out (replaced, expired). Pausing a
//! project stops saving there, not recall, so its memories are found too.

use crate::engine::Engine;
use crate::{json, mcp};
use anyhow::Result;

pub fn recall(e: &mut Engine, query: &str, k: usize, scores: bool, json: bool) -> Result<()> {
    // The view and the code checks are this folder's: they say nothing of others.
    e.view = None;
    e.code = None;
    let names: Vec<String> = e.stats()?.into_iter().filter(|s| s.1 > 0).map(|s| s.0).collect();
    let nss: Vec<&str> = names.iter().map(String::as_str).collect();
    let hits = if nss.is_empty() { vec![] } else { e.recall(&nss, query, k)? };
    if hits.is_empty() && !json {
        println!("no memory");
        return Ok(());
    }
    let notes = mcp::reply_notes(e, &hits.iter().map(|h| &h.memory).collect::<Vec<_>>());
    if json {
        let mut all = Vec::new();
        for h in &hits {
            let mut v = json::memory(e, &h.memory, &notes)?;
            v["score"] = json!(h.score);
            all.push(v);
        }
        json::print("recall", json!({"query": query, "project": null, "memories": all, "playbooks": null}));
        return Ok(());
    }
    let mut of = e.conn().prepare("SELECT namespace FROM memories WHERE id = ?1")?;
    for h in &hits {
        let ns: String = of.query_row([h.memory.id], |r| r.get(0))?;
        let score = if scores { format!("{:.3}  ", h.score) } else { String::new() };
        println!("{score}[{ns}] {}", mcp::line_noted(&h.memory, &notes));
    }
    Ok(())
}
