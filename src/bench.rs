//! `hippo bench`: replay a labelled dataset through the engine and report
//! retrieval quality, abstention, latency and reply size.
//!
//! Queries are split in two by position: even = dev, odd = test. `--sweep`
//! picks parameters on dev only and reports both, so the headline numbers
//! are never measured on the data used to tune them.

use crate::engine::{
    Candidate, Engine, Expiry, GATE_N, NewMemory, Params, Scorer, TimeHints, abstains, first_stage,
    gate_features, ranked_with, score_as, threshold_for,
};
use crate::mcp::{line, render_hits};
use crate::text::approx_tokens;
use anyhow::{Context, Result};
use serde::Deserialize;
use std::collections::HashMap;
use std::time::Instant;

#[derive(Deserialize)]
struct Dataset {
    name: String,
    memories: Vec<DMemory>,
    queries: Vec<DQuery>,
}

#[derive(Deserialize)]
struct DMemory {
    id: String,
    text: String,
    key: Option<String>,
    namespace: String,
    /// Unix seconds, when the dataset has real dates (LongMemEval).
    #[serde(default)]
    created_at: Option<i64>,
}

#[derive(Deserialize)]
struct DQuery {
    #[serde(default)]
    id: Option<String>,
    q: String,
    namespace: String,
    expected: Vec<String>,
    kind: String,
    /// The question's own date, for relative time.
    #[serde(default)]
    now: Option<i64>,
}

struct Prepared {
    q: String,
    kind: String,
    expected: Vec<i64>,
    cands: Vec<Candidate>,
    hints: TimeHints,
}

#[derive(Default, Clone, Copy)]
struct Tally {
    n: u32,
    hit1: u32,
    hit3: u32,
    abstained: u32,
}

/// Scorers to compare. `Semantic` is a baseline only: sentence cosine alone.
#[derive(Clone, Copy, PartialEq)]
enum Mode {
    Engine(Scorer),
    Semantic,
    Bm25,
}

impl Mode {
    fn name(self) -> &'static str {
        match self {
            Mode::Engine(Scorer::Rerank) => "hippo: hybrid + cross-encoder rerank",
            Mode::Engine(Scorer::Hybrid) => "hippo: hybrid (embeddings + word alignment)",
            Mode::Engine(Scorer::Lexical) => "baseline: keywords only (BM25 coverage)",
            Mode::Semantic => "baseline: sentence embeddings only",
            Mode::Bm25 => "baseline: BM25 ranking",
        }
    }

    fn score(self, p: &Params, c: &Candidate) -> f32 {
        match self {
            Mode::Engine(s) => score_as(p, s, c),
            Mode::Semantic => c.cos,
            Mode::Bm25 => c.bm25,
        }
    }
}

fn ranked<'a>(q: &'a Prepared, mode: Mode, p: &Params) -> Vec<(f32, &'a Candidate)> {
    if let Mode::Engine(scorer) = mode {
        return ranked_with(p, scorer, &q.hints, &q.cands);
    }
    let mut s: Vec<(f32, &Candidate)> = q.cands.iter().map(|c| (mode.score(p, c), c)).collect();
    // Past the reranked top, candidates share -inf: keep them in first-stage order.
    s.sort_by(|a, b| b.0.total_cmp(&a.0).then(first_stage(p, b.1).total_cmp(&first_stage(p, a.1))));
    s
}

/// Whether the mode stays silent on a ranked list: the score threshold, and
/// for the reranked scorer also the name check (see `engine::abstains`).
fn silent(mode: Mode, p: &Params, s: &[(f32, &Candidate)], tau: f32) -> bool {
    match mode {
        Mode::Engine(sc) => abstains(&Params { tau, tau_rr: tau, tau_lex: tau, ..*p }, sc, s),
        _ => s.first().is_none_or(|t| t.0 < tau),
    }
}

fn evaluate(qs: &[&Prepared], mode: Mode, p: &Params, tau: f32) -> HashMap<String, Tally> {
    let mut out: HashMap<String, Tally> = HashMap::new();
    for q in qs {
        let s = ranked(q, mode, p);
        let abstain = silent(mode, p, &s, tau);
        let t = out.entry(q.kind.clone()).or_default();
        t.n += 1;
        if abstain {
            t.abstained += 1;
        } else if !q.expected.is_empty() {
            t.hit1 += u32::from(q.expected.contains(&s[0].1.id));
            t.hit3 += u32::from(s.iter().take(3).any(|(_, c)| q.expected.contains(&c.id)));
        }
    }
    out
}

fn is_unanswerable(kind: &str) -> bool {
    kind == "unknown" || kind == "offtopic"
}

/// Headline rates: answerable questions with the answer in the top 3,
/// near-miss unknowns abstained, off-topic questions abstained.
fn rates(t: &HashMap<String, Tally>) -> (f32, f32, f32) {
    let (mut ans, mut hit) = (0u32, 0u32);
    for (k, v) in t {
        if !is_unanswerable(k) {
            ans += v.n;
            hit += v.hit3;
        }
    }
    let r = |k: &str| t.get(k).map_or(0.0, |v| v.abstained as f32 / v.n.max(1) as f32);
    (hit as f32 / ans.max(1) as f32, r("unknown"), r("offtopic"))
}

/// Tuning objective: recall on answerable questions, provided at least 90%
/// of off-topic queries come back empty. Near-miss abstention breaks ties.
fn objective(t: &HashMap<String, Tally>) -> f32 {
    let (hit, unknown, offtopic) = rates(t);
    if offtopic < 0.9 { -1.0 + offtopic } else { hit + 0.01 * unknown }
}

fn range(lo: f32, hi: f32, step: f32) -> Vec<f32> {
    let n = ((hi - lo) / step).round() as i32;
    (0..=n).map(|i| lo + i as f32 * step).collect()
}

/// Best (params, threshold) on `dev` for this mode.
fn sweep(dev: &[&Prepared], mode: Mode, base: Params) -> (Params, f32) {
    let mut grid: Vec<Params> = vec![base];
    let taus = match mode {
        Mode::Engine(Scorer::Hybrid) => {
            grid = range(0.0, 1.2, 0.1)
                .into_iter()
                .flat_map(|beta| {
                    range(0.0, 1.2, 0.1).into_iter().map(move |gamma| Params { beta, gamma, ..base })
                })
                .collect();
            range(0.0, 3.0, 0.02)
        }
        Mode::Engine(Scorer::Rerank) => {
            grid = range(0.0, 8.0, 0.5).into_iter().map(|lambda| Params { lambda, ..base }).collect();
            range(-12.0, 20.0, 0.1)
        }
        _ => range(0.0, 1.5, 0.01),
    };
    let mut best = (base, 0.0, -1.0f32);
    for p in &grid {
        for &tau in &taus {
            let acc = objective(&evaluate(dev, mode, p, tau));
            if acc > best.2 {
                best = (*p, tau, acc);
            }
        }
    }
    (best.0, best.1)
}

fn pct(a: u32, b: u32) -> String {
    if b == 0 { "–".into() } else { format!("{:.0}%", 100.0 * a as f32 / b as f32) }
}

fn report(title: &str, t: &HashMap<String, Tally>) {
    let (hit, unknown, offtopic) = rates(t);
    println!(
        "\n{title}\nanswered {:.0}% · off-topic abstained {:.0}% · near-miss abstained {:.0}%",
        100.0 * hit,
        100.0 * offtopic,
        100.0 * unknown
    );
    println!("| kind | n | hit@1 | hit@3 | abstained |");
    println!("|---|---:|---:|---:|---:|");
    let order = ["lexical", "paraphrase", "zero_overlap", "update", "namespace", "unknown", "offtopic"];
    let mut kinds: Vec<&String> = t.keys().collect();
    kinds.sort_by_key(|k| order.iter().position(|o| o == k).unwrap_or(99));
    for k in kinds {
        let v = t[k];
        if is_unanswerable(k) {
            println!("| {k} | {} | – | – | **{}** (correct) |", v.n, pct(v.abstained, v.n));
        } else {
            println!(
                "| {k} | {} | {} | **{}** | {} (wrong) |",
                v.n,
                pct(v.hit1, v.n),
                pct(v.hit3, v.n),
                pct(v.abstained, v.n)
            );
        }
    }
}

/// Every query the mode gets wrong, with the top candidates it saw.
fn failures(qs: &[&Prepared], mode: Mode, p: &Params, tau: f32, texts: &HashMap<i64, String>) {
    println!("\n## failures: {}", mode.name());
    let text = |id: &i64| texts.get(id).map(String::as_str).unwrap_or("?");
    for q in qs {
        let s = ranked(q, mode, p);
        let abstain = silent(mode, p, &s, tau);
        let ok = if q.expected.is_empty() {
            abstain
        } else {
            !abstain && s.iter().take(3).any(|(_, c)| q.expected.contains(&c.id))
        };
        if ok {
            continue;
        }
        println!("\n[{}] {}{}", q.kind, q.q, if abstain { "  → abstained" } else { "" });
        for e in &q.expected {
            println!("   want #{e} {}", text(e));
        }
        for (sc, c) in s.iter().take(3) {
            let rr = c.rr.map(|r| format!(" rr {r:.2}")).unwrap_or_default();
            let weakest_name = c.named.iter().copied().fold(1.0, f32::min);
            let rr = if weakest_name < 1.0 { format!("{rr} name {weakest_name:.2}") } else { rr };
            println!(
                "   {sc:.2} (cos {:.2} soft {:.2} weak {:.2}{rr}) #{} {}",
                c.cos,
                c.soft,
                c.weakest,
                c.id,
                text(&c.id)
            );
        }
    }
}

/// Logistic-regression answerability gate. Fit on `dev` (label: the top 3
/// contains an answer, vs anything else), threshold chosen on dev with the
/// usual objective, then reported on `test`.
fn fit_gate(dev: &[&Prepared], test: &[&Prepared], mode: Mode, p: &Params) {
    let feats = |q: &Prepared| gate_features(&ranked(q, mode, p));
    let label = |q: &Prepared| {
        let r = ranked(q, mode, p);
        !q.expected.is_empty() && r.iter().take(3).any(|(_, c)| q.expected.contains(&c.id))
    };
    let x: Vec<[f32; GATE_N]> = dev.iter().map(|q| feats(q)).collect();
    let y: Vec<f32> = dev.iter().map(|q| f32::from(u8::from(label(q)))).collect();
    let mut mean = [0.0f32; GATE_N];
    let mut sd = [0.0f32; GATE_N];
    for j in 0..GATE_N {
        mean[j] = x.iter().map(|r| r[j]).sum::<f32>() / x.len() as f32;
        sd[j] = (x.iter().map(|r| (r[j] - mean[j]).powi(2)).sum::<f32>() / x.len() as f32).sqrt().max(1e-6);
    }
    let z = |r: &[f32; GATE_N]| -> [f32; GATE_N] { std::array::from_fn(|j| (r[j] - mean[j]) / sd[j]) };
    let xs: Vec<[f32; GATE_N]> = x.iter().map(z).collect();
    let (mut w, mut b) = ([0.0f32; GATE_N], 0.0f32);
    let sigmoid = |v: f32| 1.0 / (1.0 + (-v).exp());
    for _ in 0..3000 {
        let mut gw = [0.0f32; GATE_N];
        let mut gb = 0.0;
        for (r, &t) in xs.iter().zip(&y) {
            let e = sigmoid(b + (0..GATE_N).map(|j| w[j] * r[j]).sum::<f32>()) - t;
            for j in 0..GATE_N {
                gw[j] += e * r[j];
            }
            gb += e;
        }
        let n = xs.len() as f32;
        for j in 0..GATE_N {
            w[j] -= 0.1 * (gw[j] / n + 0.01 * w[j]);
        }
        b -= 0.1 * gb / n;
    }
    let prob = |q: &Prepared| {
        let r = z(&feats(q));
        sigmoid(b + (0..GATE_N).map(|j| w[j] * r[j]).sum::<f32>())
    };
    // Re-use evaluate() by gating per query: an abstaining query gets no candidates.
    let gated = |qs: &[&Prepared], t: f32| -> HashMap<String, Tally> {
        let kept: Vec<Prepared> = qs
            .iter()
            .map(|q| Prepared {
                q: q.q.clone(),
                kind: q.kind.clone(),
                expected: q.expected.clone(),
                cands: if prob(q) >= t { q.cands.clone() } else { vec![] },
                hints: q.hints.clone(),
            })
            .collect();
        let refs: Vec<&Prepared> = kept.iter().collect();
        evaluate(&refs, mode, p, f32::NEG_INFINITY)
    };
    let mut best = (0.5, -2.0);
    for i in 0..=200 {
        let t = i as f32 / 200.0;
        let o = objective(&gated(dev, t));
        if o > best.1 {
            best = (t, o);
        }
    }
    let (hit, unk, off) = rates(&gated(test, best.0));
    println!(
        "\nlearned gate (fit on dev, t {:.3}) on test: answered {:.0}% · off-topic abstained {:.0}% · near-miss abstained {:.0}%",
        best.0,
        100.0 * hit,
        100.0 * off,
        100.0 * unk
    );
    println!("  weights {w:?} bias {b:.3}\n  mean {mean:?}\n  sd {sd:?}");
}

/// How abstention on unknown questions trades against answering known ones,
/// on held-out queries, as the threshold rises.
fn tradeoff(qs: &[&Prepared], mode: Mode, p: &Params) {
    let mut tops: Vec<f32> = qs.iter().filter_map(|q| ranked(q, mode, p).first().map(|x| x.0)).collect();
    tops.sort_by(f32::total_cmp);
    println!(
        "\nthreshold trade-off (test half): threshold → off-topic abstained / near-miss unknown abstained / answerable hit@3"
    );
    for i in (0..=10).map(|i| i * (tops.len() - 1) / 10) {
        let tau = tops[i];
        let t = evaluate(qs, mode, p, tau);
        let (mut ans, mut hit) = (0, 0);
        for (k, v) in &t {
            if !is_unanswerable(k) {
                ans += v.n;
                hit += v.hit3;
            }
        }
        let u = t.get("unknown").copied().unwrap_or_default();
        let o = t.get("offtopic").copied().unwrap_or_default();
        println!(
            "  {tau:>7.2} → {:>4} / {:>4} / {:>4}",
            pct(o.abstained, o.n),
            pct(u.abstained, u.n),
            pct(hit, ans)
        );
    }
}

/// Skipping the cross-encoder when the first stage is already low: per
/// cut-off, the share of queries that skip it, answerable hit@3, and
/// off-topic silence. The cut-off is picked on dev (largest one that loses
/// no dev answer) and reported on test.
fn early_exit(dev: &[&Prepared], test: &[&Prepared], p: &Params, tau: f32) {
    let outcome = |qs: &[&Prepared], skip: f32| {
        let (mut skipped, mut ans, mut hit, mut off, mut off_quiet) = (0u32, 0u32, 0u32, 0u32, 0u32);
        for q in qs {
            let top_fs = q.cands.iter().map(|c| first_stage(p, c)).fold(f32::NEG_INFINITY, f32::max);
            let early = top_fs < skip;
            skipped += u32::from(early);
            let s = ranked(q, Mode::Engine(Scorer::Rerank), p);
            let silent = early || silent(Mode::Engine(Scorer::Rerank), p, &s, tau);
            if q.kind == "offtopic" {
                off += 1;
                off_quiet += u32::from(silent);
            } else if !is_unanswerable(&q.kind) {
                ans += 1;
                hit += u32::from(!silent && s.iter().take(3).any(|(_, c)| q.expected.contains(&c.id)));
            }
        }
        (skipped, qs.len() as u32, hit, ans, off_quiet, off)
    };
    let base = outcome(dev, f32::NEG_INFINITY).2;
    let mut tops: Vec<f32> = dev
        .iter()
        .map(|q| q.cands.iter().map(|c| first_stage(p, c)).fold(f32::NEG_INFINITY, f32::max))
        .filter(|x| x.is_finite())
        .collect();
    tops.sort_by(f32::total_cmp);
    let safe = tops.iter().copied().take_while(|&t| outcome(dev, t + 1e-4).2 == base).last();
    println!(
        "\nskip the reranker when the first stage tops out below a cut-off (cut-off picked on dev, shown on test):"
    );
    println!("  cut-off   skipped   answerable hit@3   off-topic silent");
    let mut cuts = vec![f32::NEG_INFINITY, 0.5, 1.0, 1.5, 2.0];
    if let Some(c) = safe {
        cuts.push(c + 1e-4);
    }
    cuts.sort_by(f32::total_cmp);
    for c in cuts {
        let (sk, n, hit, ans, oq, o) = outcome(test, c);
        let mark = if Some(c) == safe.map(|x| x + 1e-4) { "  <- safe on dev" } else { "" };
        println!("  {c:>7.2}   {:>7}   {:>16}   {:>16}{mark}", pct(sk, n), pct(hit, ans), pct(oq, o));
    }
}

/// Ranking quality with no abstention, as in the LongMemEval paper's code:
/// recall_any@k (some gold memory in the top k), recall_all@k (every gold
/// memory in the top k) and NDCG@k with binary relevance.
fn retrieval(qs: &[&Prepared], modes: &[Mode], p: &Params) {
    let qs: Vec<&&Prepared> = qs.iter().filter(|q| !q.expected.is_empty()).collect();
    println!("\n## ranking only (no abstention), {} answerable queries", qs.len());
    println!("| scorer | any@1 | any@5 | any@10 | all@5 | all@10 | ndcg@10 |");
    println!("|---|---:|---:|---:|---:|---:|---:|");
    for &mode in modes {
        let (mut a1, mut a5, mut a10, mut l5, mut l10, mut nd) = (0.0, 0.0, 0.0, 0.0, 0.0, 0.0);
        for q in &qs {
            let r: Vec<i64> = ranked(q, mode, p).iter().map(|(_, c)| c.id).collect();
            let any = |k: usize| f64::from(u8::from(r.iter().take(k).any(|id| q.expected.contains(id))));
            let all = |k: usize| {
                let top: Vec<&i64> = r.iter().take(k).collect();
                f64::from(u8::from(q.expected.iter().all(|e| top.contains(&e))))
            };
            a1 += any(1);
            a5 += any(5);
            a10 += any(10);
            l5 += all(5);
            l10 += all(10);
            let dcg: f64 = r
                .iter()
                .take(10)
                .enumerate()
                .filter(|(_, id)| q.expected.contains(id))
                .map(|(i, _)| 1.0 / (i as f64 + 2.0).log2())
                .sum();
            let idcg: f64 = (0..q.expected.len().min(10)).map(|i| 1.0 / (i as f64 + 2.0).log2()).sum();
            nd += dcg / idcg;
        }
        let n = qs.len().max(1) as f64;
        println!(
            "| {} | {:.3} | {:.3} | {:.3} | {:.3} | {:.3} | {:.3} |",
            mode.name(),
            a1 / n,
            a5 / n,
            a10 / n,
            l5 / n,
            l10 / n,
            nd / n
        );
    }
}

/// Per-kind ranking for one scorer: any@k, all@10, and the fraction of a
/// question's gold memories found in the top k (another common reading of
/// "recall@k" when a question has several evidence turns).
fn retrieval_by_kind(qs: &[&Prepared], mode: Mode, p: &Params) {
    let qs: Vec<&&Prepared> = qs.iter().filter(|q| !q.expected.is_empty()).collect();
    let mut kinds: Vec<&str> = qs.iter().map(|q| q.kind.as_str()).collect();
    kinds.sort_unstable();
    kinds.dedup();
    println!("\n## ranking by kind ({}, no abstention)", mode.name());
    println!("| kind | n | any@5 | any@10 | any@25 | all@10 | frac@5 | frac@10 | frac@25 |");
    println!("|---|---:|---:|---:|---:|---:|---:|---:|---:|");
    let mut rows: Vec<(String, Vec<&&Prepared>)> = kinds
        .iter()
        .map(|k| (k.to_string(), qs.iter().filter(|q| q.kind == *k).copied().collect()))
        .collect();
    rows.push(("**all**".to_string(), qs.clone()));
    for (kind, group) in rows {
        let mut sums = [0.0f64; 7];
        for q in &group {
            let r: Vec<i64> = ranked(q, mode, p).iter().map(|(_, c)| c.id).collect();
            let found = |k: usize| r.iter().take(k).filter(|id| q.expected.contains(id)).count() as f64;
            let n_exp = q.expected.len() as f64;
            let any = |k: usize| f64::from(u8::from(found(k) > 0.0));
            let vals = [
                any(5),
                any(10),
                any(25),
                f64::from(u8::from(found(10) >= n_exp)),
                found(5) / n_exp,
                found(10) / n_exp,
                found(25) / n_exp,
            ];
            for (s, v) in sums.iter_mut().zip(vals) {
                *s += v;
            }
        }
        let n = group.len().max(1) as f64;
        let cells: Vec<String> = sums.iter().map(|s| format!("{:.3}", s / n)).collect();
        println!("| {kind} | {} | {} |", group.len(), cells.join(" | "));
    }
}

fn percentile(v: &mut [f64], p: f64) -> f64 {
    v.sort_by(f64::total_cmp);
    v[((v.len() as f64 - 1.0) * p).round() as usize]
}

/// What the agent searches: the project and the user's global memory.
fn scope(ns: &str) -> Vec<&str> {
    if ns == crate::mcp::GLOBAL { vec![ns] } else { vec![ns, crate::mcp::GLOBAL] }
}

/// Read time as the server does: relative to the question's own date when
/// the dataset has one (`now`), else to the clock, which is also when an
/// undated dataset's memories were saved.
fn set_clock(engine: &mut Engine, time: bool, now: Option<i64>) {
    engine.params.time_aware = time;
    engine.params.clock = now;
}

/// `time`: read time in questions, as the server does (`--no-time` turns it
/// off, to measure what it adds).
pub fn run(
    path: &str,
    mut engine: Engine,
    do_sweep: bool,
    show_failures: bool,
    time: bool,
    dump_to: Option<&str>,
) -> Result<()> {
    let data: Dataset =
        serde_json::from_str(&std::fs::read_to_string(path).with_context(|| format!("reading {path}"))?)?;

    let t0 = Instant::now();
    let mut ids: HashMap<String, i64> = HashMap::new();
    let mut texts: HashMap<i64, String> = HashMap::new();
    for chunk in data.memories.chunks(512) {
        let news: Vec<NewMemory> = chunk
            .iter()
            .map(|m| NewMemory {
                ns: &m.namespace,
                text: &m.text,
                key: m.key.as_deref(),
                tags: &[],
                replaces: None,
                created_at: m.created_at,
                expiry: Expiry::never(),
            })
            .collect();
        for (m, o) in chunk.iter().zip(engine.remember_many(&news)?) {
            ids.insert(m.id.clone(), o.id);
            texts.insert(o.id, m.text.clone());
        }
    }
    let ingest = t0.elapsed();
    if let Some(out) = dump_to {
        return dump(&mut engine, &data, &ids, out);
    }

    let mut prepared = Vec::new();
    let mut lat = Vec::new();
    for q in &data.queries {
        set_clock(&mut engine, time, q.now);
        let t = Instant::now();
        let (cands, hints) = engine.search(&scope(&q.namespace), &q.q)?;
        lat.push(t.elapsed().as_secs_f64() * 1e3);
        let expected = q.expected.iter().filter_map(|e| ids.get(e).copied()).collect();
        prepared.push(Prepared { q: q.q.clone(), kind: q.kind.clone(), expected, cands, hints });
    }
    let all: Vec<&Prepared> = prepared.iter().collect();
    let dev: Vec<&Prepared> = prepared.iter().step_by(2).collect();
    let test: Vec<&Prepared> = prepared.iter().skip(1).step_by(2).collect();

    println!("# hippo bench: {}", data.name);
    println!(
        "{} memories, {} queries · embeddings: {} · reranker: {}",
        data.memories.len(),
        data.queries.len(),
        engine.model_id().unwrap_or("none"),
        engine.reranker_id().unwrap_or("none")
    );
    println!(
        "ingest {:.2} ms/memory · recall p50 {:.2} ms, p95 {:.2} ms (CPU)",
        ingest.as_secs_f64() * 1e3 / data.memories.len().max(1) as f64,
        percentile(&mut lat.clone(), 0.5),
        percentile(&mut lat, 0.95)
    );

    // Where answers get lost: is the right memory among the first stage's top k?
    let answerable: Vec<&Prepared> = prepared.iter().filter(|q| !q.expected.is_empty()).collect();
    let p0 = engine.params;
    let mut line_s = String::from("first-stage recall@k (answerable):");
    for k in [1, 3, 5, 10, 20, 50] {
        let hit = answerable
            .iter()
            .filter(|q| {
                let mut c: Vec<&Candidate> = q.cands.iter().collect();
                c.sort_by(|a, b| first_stage(&p0, b).total_cmp(&first_stage(&p0, a)));
                c.iter().take(k).any(|x| q.expected.contains(&x.id))
            })
            .count();
        line_s.push_str(&format!(" @{k} {:.0}%", 100.0 * hit as f32 / answerable.len().max(1) as f32));
    }
    println!("{line_s}");

    let scorer = engine.scorer();
    let mut rank_modes = vec![Mode::Engine(scorer)];
    if scorer == Scorer::Rerank {
        rank_modes.push(Mode::Engine(Scorer::Hybrid));
    }
    if scorer != Scorer::Lexical {
        rank_modes.push(Mode::Semantic);
    }
    rank_modes.push(Mode::Bm25);
    retrieval(&all, &rank_modes, &engine.params);
    retrieval_by_kind(&all, Mode::Engine(scorer), &engine.params);

    let mut modes = vec![Mode::Engine(scorer)];
    if do_sweep {
        if scorer == Scorer::Rerank {
            modes.push(Mode::Engine(Scorer::Hybrid));
        }
        if scorer != Scorer::Lexical {
            modes.push(Mode::Semantic);
            modes.push(Mode::Engine(Scorer::Lexical));
        }
    }
    let defaults = engine.params;
    for mode in modes {
        let (p, tau) = if do_sweep {
            sweep(&dev, mode, defaults)
        } else {
            let Mode::Engine(s) = mode else { unreachable!() };
            (defaults, threshold_for(&defaults, s))
        };
        let label = match mode {
            Mode::Engine(Scorer::Hybrid) => {
                format!("## {}  (beta {:.1}, gamma {:.1}, tau {:.2})", mode.name(), p.beta, p.gamma, tau)
            }
            Mode::Engine(Scorer::Rerank) => {
                format!("## {}  (lambda {:.2}, tau {:.1}, top {})", mode.name(), p.lambda, tau, p.rerank_n)
            }
            _ => format!("## {}  (tau {:.2})", mode.name(), tau),
        };
        if do_sweep {
            report(&format!("{label} — dev (tuned on)"), &evaluate(&dev, mode, &p, tau));
            report(&format!("{label} — test (held out)"), &evaluate(&test, mode, &p, tau));
        } else {
            report(&label, &evaluate(&all, mode, &p, tau));
        }
        if do_sweep && mode == Mode::Engine(scorer) {
            let shipped = threshold_for(&defaults, scorer);
            for (half, qs) in [("dev", &dev), ("test (held out)", &test)] {
                report(
                    &format!("## {} with the shipped defaults (tau {shipped:.1}) — {half}", mode.name()),
                    &evaluate(qs, mode, &defaults, shipped),
                );
            }
            // What HIPPO_THRESHOLD moves: the shipped scorer's threshold.
            tradeoff(&test, mode, &defaults);
            fit_gate(&dev, &test, mode, &p);
        }
        if show_failures && mode == Mode::Engine(scorer) {
            failures(&all, mode, &p, tau, &texts);
        }
        if mode == Mode::Engine(Scorer::Rerank) {
            early_exit(&dev, &test, &p, tau);
        }
    }

    // What ships: the early exit is on for the delivered numbers.
    engine.params.skip_rerank_below = Params::default().skip_rerank_below;
    // Reply size with the engine's defaults, against pasting every memory.
    let mut reply = Vec::new();
    let mut dump = Vec::new();
    let (mut delivered, mut answerable, mut n_hits) = (0u32, 0u32, 0usize);
    let mut by_kind: Vec<(String, [u32; 3])> = Vec::new();
    for (q, pq) in data.queries.iter().zip(&prepared) {
        set_clock(&mut engine, time, q.now);
        let hits = engine.recall(&scope(&q.namespace), &q.q, 5)?;
        if !pq.expected.is_empty() {
            answerable += 1;
            let got = |e: &i64| hits.iter().any(|h| h.memory.id == *e);
            delivered += u32::from(pq.expected.iter().any(got));
            let i = by_kind.iter().position(|(k, _)| *k == q.kind).unwrap_or_else(|| {
                by_kind.push((q.kind.clone(), [0; 3]));
                by_kind.len() - 1
            });
            let t = &mut by_kind[i].1;
            t[0] += 1;
            t[1] += u32::from(pq.expected.iter().any(got));
            t[2] += u32::from(pq.expected.iter().all(got));
        }
        n_hits += hits.len();
        reply.push(approx_tokens(&render_hits(&hits, 300, &Default::default())) as f64);
        let all: Vec<String> = engine.list(&q.namespace, usize::MAX, None)?.iter().map(line).collect();
        dump.push(approx_tokens(&all.join("\n")) as f64);
    }
    let mean = |v: &[f64]| v.iter().sum::<f64>() / v.len().max(1) as f64;
    set_clock(&mut engine, false, None);
    by_kind.sort();
    println!("\n## delivered by kind (what recall returns: some / every evidence memory)");
    println!("| kind | n | some | every |");
    println!("|---|---:|---:|---:|");
    for (k, [n, some, every]) in &by_kind {
        println!("| {k} | {n} | {} | {} |", pct(*some, *n), pct(*every, *n));
    }
    println!(
        "\nwhat recall actually returns: answer delivered for {:.0}% of answerable queries, {:.1} memories per reply",
        100.0 * delivered as f32 / answerable.max(1) as f32,
        n_hits as f32 / data.queries.len().max(1) as f32
    );
    println!(
        "\nreply size (≈4 chars/token): recall averages {:.0} tokens; pasting the whole namespace would be {:.0}",
        mean(&reply),
        mean(&dump)
    );
    Ok(())
}

/// `hippo scale-bench`: how long the index of `scope` takes to load, and
/// recall latency over the queries in `file`, on the real database.
pub fn scale(engine: &mut Engine, scope: &[&str], file: &std::path::Path) -> Result<()> {
    let text = std::fs::read_to_string(file).with_context(|| format!("reading {}", file.display()))?;
    let queries: Vec<&str> = text.lines().map(str::trim).filter(|l| !l.is_empty()).collect();
    let t = Instant::now();
    let live = engine.load(scope)?;
    let load = t.elapsed().as_secs_f64() * 1e3;
    let mut ms: Vec<f64> = Vec::new();
    let mut answered = 0;
    for q in &queries {
        let t = Instant::now();
        answered += usize::from(!engine.recall(scope, q, 5)?.is_empty());
        ms.push(t.elapsed().as_secs_f64() * 1e3);
    }
    ms.sort_by(f64::total_cmp);
    let at = |p: f64| ms.get(((ms.len() as f64 - 1.0) * p).round() as usize).copied().unwrap_or(0.0);
    println!(
        "{live} memories · load {load:.0} ms · {} queries, {answered} answered · recall p50 {:.1} ms, p95 {:.1} ms",
        ms.len(),
        at(0.5),
        at(0.95)
    );
    Ok(())
}

/// What `recall` hands the agent for each query, written as JSON lines for
/// the end-to-end QA harness (eval/qa). Shipped settings, with each
/// question's date as "now", plus wider variants to see what k, the reply
/// budget and abstention cost in answers.
fn dump(engine: &mut Engine, data: &Dataset, ids: &HashMap<String, i64>, out: &str) -> Result<()> {
    use std::io::Write;
    let by_engine_id: HashMap<i64, &str> = ids.iter().map(|(k, v)| (*v, k.as_str())).collect();
    let mems: HashMap<&str, &DMemory> = data.memories.iter().map(|m| (m.id.as_str(), m)).collect();
    let shipped =
        Params { rerank_n: engine.params.rerank_n, glossary: engine.params.glossary, ..Params::default() };
    let wide =
        Params { margin: f32::INFINITY, margin_rr: f32::INFINITY, margin_lex: f32::INFINITY, ..shipped };
    let open = Params {
        tau: f32::NEG_INFINITY,
        tau_rr: f32::NEG_INFINITY,
        tau_lex: f32::NEG_INFINITY,
        skip_rerank_below: f32::NEG_INFINITY,
        ..wide
    };
    // (name, params, k, reply budget in tokens)
    let variants = [
        ("default", shipped, 5, 300),
        // What an agent gets by asking for more: recall(k: 10, budget: 4000).
        ("k10_budget", shipped, 10, 4000),
        ("k10", wide, 10, 4000),
        ("k10_open", open, 10, 4000),
        ("k20_open", open, 20, 8000),
    ];
    let mut f =
        std::io::BufWriter::new(std::fs::File::create(out).with_context(|| format!("creating {out}"))?);
    let t = Instant::now();
    for (i, q) in data.queries.iter().enumerate() {
        let mut row = serde_json::Map::new();
        row.insert("id".into(), q.id.clone().unwrap_or_else(|| i.to_string()).into());
        row.insert("q".into(), q.q.clone().into());
        row.insert("kind".into(), q.kind.clone().into());
        for (name, p, k, budget) in variants {
            engine.params = Params { clock: q.now, ..p };
            let hits = engine.recall(&scope(&q.namespace), &q.q, k)?;
            let reply = render_hits(&hits, budget, &HashMap::new());
            // Only the memories the reply actually shows (the budget may cut the tail).
            // (the reply stops at the first memory that would overflow the budget)
            let shown = (1..=hits.len())
                .find(|&n| render_hits(&hits[..n], budget, &HashMap::new()) == reply)
                .unwrap_or(0);
            let hit_ids: Vec<&str> =
                hits.iter().take(shown).filter_map(|h| by_engine_id.get(&h.memory.id).copied()).collect();
            row.insert(
                name.into(),
                serde_json::json!({ "reply": reply, "ids": hit_ids, "tokens": approx_tokens(&reply) }),
            );
        }
        // Baseline with the same reply format: plain BM25, top 10, no threshold.
        let mut cands = engine.candidates(&scope(&q.namespace), &q.q)?;
        cands.sort_by(|a, b| b.bm25.total_cmp(&a.bm25));
        let top: Vec<&DMemory> = cands
            .iter()
            .take(10)
            .filter_map(|c| by_engine_id.get(&c.id).and_then(|d| mems.get(d)))
            .copied()
            .collect();
        let reply = top
            .iter()
            .map(|m| format!("{} ({})", m.text, crate::mcp::date(m.created_at.unwrap_or(0))))
            .collect::<Vec<_>>()
            .join("\n");
        let bm_ids: Vec<&str> = top.iter().map(|m| m.id.as_str()).collect();
        row.insert(
            "bm25_k10".into(),
            serde_json::json!({ "reply": reply, "ids": bm_ids, "tokens": approx_tokens(&reply) }),
        );
        writeln!(f, "{}", serde_json::Value::Object(row))?;
    }
    f.flush()?;
    eprintln!("wrote {} queries to {out} in {:.0} s", data.queries.len(), t.elapsed().as_secs_f64());
    Ok(())
}
