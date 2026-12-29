//! What model mode spent: calls, tokens, errors and time, per day and per
//! stage, in `<home>/llm-usage.json`. `hippo-mem stats` prints it; the daily cap
//! is checked against it. Processes that call at the same moment may each
//! read the file before the other writes it, so the cap can be passed by a
//! call or two; it bounds cost, it is not an exact meter.

use super::Stage;
use super::provider::Reply;
use anyhow::{Result, bail};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::Path;
use std::sync::Mutex;

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Tally {
    pub calls: u64,
    pub errors: u64,
    /// Answered from the benchmark cache (HIPPO_LLM_CACHE): no call made.
    #[serde(default)]
    pub cached: u64,
    pub tokens_in: u64,
    pub tokens_out: u64,
    pub usd: f64,
    pub secs: f64,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Usage {
    /// The day `today` counts, the user's own (`day`).
    pub day: String,
    pub today: Tally,
    pub total: Tally,
    pub by_stage: BTreeMap<String, Tally>,
}

const FILE: &str = "llm-usage.json";

/// One process at a time reads and writes the file.
static LOCK: Mutex<()> = Mutex::new(());

fn today() -> String {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0);
    crate::mcp::date(now)
}

pub fn load(home: &Path) -> Usage {
    let mut u: Usage = std::fs::read_to_string(home.join(FILE))
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default();
    let d = today();
    if u.day != d {
        u.day = d;
        u.today = Tally::default();
    }
    u
}

fn save(home: &Path, u: &Usage) {
    let tmp = home.join(format!("{FILE}.{}", std::process::id()));
    if crate::private::create_dir_all(home).is_ok()
        && crate::private::write(&tmp, &serde_json::to_string_pretty(u).unwrap_or_default()).is_ok()
    {
        let _ = std::fs::rename(&tmp, home.join(FILE));
    }
}

/// Refuse a call once today's reached `max`.
pub fn reserve(home: Option<&Path>, max: u32) -> Result<()> {
    let Some(home) = home else { return Ok(()) };
    let _g = LOCK.lock().unwrap_or_else(|p| p.into_inner());
    let u = load(home);
    if u.today.calls >= u64::from(max) {
        bail!(
            "model mode: the daily cap of {max} calls is reached (HIPPO_LLM_MAX_CALLS); answering as in CPU mode"
        );
    }
    Ok(())
}

pub fn record(
    home: Option<&Path>,
    stage: Stage,
    r: std::result::Result<&Reply, &anyhow::Error>,
    secs: f64,
    cached: bool,
) {
    let Some(home) = home else { return };
    let _g = LOCK.lock().unwrap_or_else(|p| p.into_inner());
    let mut u = load(home);
    let add = |t: &mut Tally| {
        if cached {
            t.cached += 1;
            return;
        }
        t.calls += 1;
        t.secs += secs;
        match r {
            Ok(r) => {
                t.tokens_in += r.tokens_in;
                t.tokens_out += r.tokens_out;
                t.usd += r.usd;
            }
            Err(_) => t.errors += 1,
        }
    };
    add(&mut u.today);
    add(&mut u.total);
    add(u.by_stage.entry(stage.name().to_string()).or_default());
    save(home, &u);
}

/// Lines for `hippo-mem stats`; None when model mode never ran.
pub fn summary(home: &Path) -> Option<String> {
    if !home.join(FILE).exists() {
        return None;
    }
    let u = load(home);
    let line = |name: &str, t: &Tally| {
        let mean = if t.calls > 0 { t.secs / t.calls as f64 } else { 0.0 };
        let usd = if t.usd > 0.0 { format!(", ${:.3} as reported", t.usd) } else { String::new() };
        format!(
            "{name}: {} calls ({} failed), {} tokens in, {} out, {mean:.1} s per call{usd}",
            t.calls, t.errors, t.tokens_in, t.tokens_out
        )
    };
    let mut out =
        vec![line(&format!("model calls today ({})", u.day), &u.today), line("model calls in all", &u.total)];
    for (s, t) in &u.by_stage {
        out.push(line(&format!("  {s}"), t));
    }
    Some(out.join("\n"))
}
