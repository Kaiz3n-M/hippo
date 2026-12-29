//! `hippo stack-eval eval/manifests`: category questions about small
//! repositories (manifests only), with and without facts from manifests.
//!
//! Each repository of `questions.json` has a folder of manifests, memories
//! the user saved (some contradicting a manifest) and questions: `answer`
//! (one of `expect` must be in the top 3), `conflict` (the user's memory
//! must be the top 1, and no manifest fact may outrank it), `near_miss` (on
//! a stack topic the repository does not show: silence expected) and
//! `off_topic` (silence expected).
//!
//! Modes: `off` (memories only), `stored` (facts kept as memories, as
//! shipped) and `virtual` (facts kept apart and consulted only when the
//! memories give nothing).

use super::{detect, refresh};
use crate::engine::{Engine, Hit};
use crate::hook;
use anyhow::{Context, Result};
use serde::Deserialize;
use std::path::Path;

#[derive(Deserialize)]
struct File {
    repos: Vec<Repo>,
}

#[derive(Deserialize)]
struct Repo {
    name: String,
    #[serde(default)]
    memories: Vec<Mem>,
    questions: Vec<Question>,
}

#[derive(Deserialize)]
struct Mem {
    text: String,
    #[serde(default)]
    global: bool,
}

#[derive(Deserialize)]
struct Question {
    q: String,
    kind: String,
    #[serde(default)]
    expect: Vec<String>,
}

#[derive(Clone, Copy, PartialEq)]
enum Mode {
    Off,
    Stored,
    Virtual,
}

#[derive(Default, Clone)]
struct Tally {
    n: usize,
    ok: usize,
}

impl Tally {
    fn add(&mut self, ok: bool) {
        self.n += 1;
        self.ok += ok as usize;
    }
    fn show(&self) -> String {
        if self.n == 0 {
            return "-".into();
        }
        format!("{}/{} ({:.0}%)", self.ok, self.n, 100.0 * self.ok as f64 / self.n as f64)
    }
}

const KINDS: &[&str] = &["answer", "conflict", "near_miss", "off_topic"];

fn has(h: &Hit, expect: &[String]) -> bool {
    let t = h.memory.text.to_lowercase();
    expect.iter().any(|e| t.contains(&e.to_lowercase()))
}

pub fn run(dir: &Path, questions: &str, make: &dyn Fn() -> Result<Engine>, failures: bool) -> Result<()> {
    let spec: File = serde_json::from_str(
        &std::fs::read_to_string(dir.join(questions)).with_context(|| format!("reading {questions}"))?,
    )?;
    let modes = [(Mode::Off, "off"), (Mode::Stored, "stored (shipped)"), (Mode::Virtual, "virtual fallback")];
    let mut tallies: Vec<Vec<Tally>> = vec![vec![Tally::default(); KINDS.len()]; modes.len()];
    let mut top1: Vec<Tally> = vec![Tally::default(); modes.len()];
    let mut briefs: Vec<(String, usize, usize, usize)> = Vec::new();
    let mut nfacts = 0;
    for repo in &spec.repos {
        let root = dir.join(&repo.name);
        let ns = repo.name.as_str();
        let nss = [ns, crate::mcp::GLOBAL];
        for (mi, (mode, _)) in modes.iter().enumerate() {
            let mut e = make()?;
            for m in &repo.memories {
                e.remember(if m.global { crate::mcp::GLOBAL } else { ns }, &m.text, None, &[], None)?;
            }
            let brief_before = hook::session_start(&mut e, ns, None, false, false)?.len();
            let mut facts_engine = None;
            match mode {
                Mode::Off => {}
                Mode::Stored => {
                    let r = refresh(&mut e, ns, &root, true)?;
                    nfacts += r.facts.iter().filter(|(_, k)| k.is_none()).count();
                    let brief = hook::session_start(&mut e, ns, None, false, false)?;
                    let line = super::line(&e, ns).map_or(0, |l| l.len());
                    briefs.push((repo.name.clone(), brief_before, brief.len(), line));
                    if failures {
                        for (f, kept) in &r.facts {
                            println!(
                                "  {}: {}{}",
                                repo.name,
                                f.text,
                                if kept.is_some() { " (kept out)" } else { "" }
                            );
                        }
                    }
                }
                Mode::Virtual => {
                    let mut fe = make()?;
                    let was = std::mem::replace(&mut fe.source, super::SOURCE);
                    for f in detect(&root) {
                        fe.remember(ns, &f.text, Some(&f.key), &[], None)?;
                    }
                    fe.source = was;
                    facts_engine = Some(fe);
                }
            }
            for q in &repo.questions {
                let mut hits = e.recall(&nss, &q.q, 3)?;
                if hits.is_empty()
                    && let Some(fe) = facts_engine.as_mut()
                {
                    hits = fe.recall(&nss, &q.q, 3)?;
                }
                let ki = KINDS.iter().position(|k| *k == q.kind).context("unknown kind")?;
                let ok = match q.kind.as_str() {
                    "answer" => hits.iter().take(3).any(|h| has(h, &q.expect)),
                    "conflict" => {
                        let first = hits.first().is_some_and(|h| has(h, &q.expect));
                        top1[mi].add(first);
                        hits.iter().take(3).any(|h| has(h, &q.expect))
                    }
                    _ => hits.is_empty(),
                };
                tallies[mi][ki].add(ok);
                if failures && !ok && *mode != Mode::Off {
                    let got: Vec<String> =
                        hits.iter().map(|h| format!("{:.1} {}", h.score, h.memory.text)).collect();
                    println!("FAIL [{}] {} {} ({}) -> {:?}", modes[mi].1, repo.name, q.q, q.kind, got);
                }
            }
        }
    }
    let n: usize = spec.repos.iter().map(|r| r.questions.len()).sum();
    println!("{} repositories, {n} questions, {nfacts} facts stored\n", spec.repos.len());
    println!(
        "| mode | answer@3 | conflict: answer@3 | conflict: user first | near-miss silence | off-topic silence |"
    );
    println!("|---|---|---|---|---|---|");
    for (mi, (_, name)) in modes.iter().enumerate() {
        let t = &tallies[mi];
        println!(
            "| {name} | {} | {} | {} | {} | {} |",
            t[0].show(),
            t[1].show(),
            top1[mi].show(),
            t[2].show(),
            t[3].show()
        );
    }
    println!("\n| repository | brief before (chars) | brief with facts | Stack line |");
    println!("|---|---:|---:|---:|");
    for (name, a, b, l) in briefs {
        println!("| {name} | {a} | {b} | {l} |");
    }
    Ok(())
}
