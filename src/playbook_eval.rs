//! `hippo-mem playbook-eval eval/playbooks/dev.json`: does a request bring back
//! the right playbook, and only then?
//!
//! Each project has notes, playbooks and questions: `direct` and
//! `paraphrase` (no word in common with the playbook's name) want the
//! playbook `expect`; `near_miss` asks for a procedure that is not stored,
//! `fact` for a note, `task` for ordinary work: none of these wants one.
//! Runs what the prompt hook runs (`Engine::playbooks` on the prompt and
//! its clauses). Shown whole and only named (a one-line pointer, which only
//! `recall` gives) are counted apart.

use crate::engine::Expiry;
use crate::engine::{Engine, Procedure};
use crate::{hook, mcp, playbook};
use anyhow::{Context, Result};
use serde::Deserialize;
use std::collections::HashMap;
use std::path::Path;

#[derive(Deserialize)]
struct File {
    projects: Vec<Project>,
}

#[derive(Deserialize)]
struct Project {
    name: String,
    facts: Vec<String>,
    playbooks: Vec<String>,
    questions: Vec<Question>,
}

#[derive(Deserialize)]
struct Question {
    q: String,
    kind: String,
    expect: serde_json::Value,
}

const KINDS: &[&str] = &["direct", "paraphrase", "near_miss", "fact", "task"];

#[derive(Default, Clone, Copy)]
struct Tally {
    n: usize,
    /// Shown whole, or only named.
    right: [usize; 2],
    wrong: [usize; 2],
    silent: usize,
}

pub fn run(file: &Path, make: &dyn Fn() -> Result<Engine>, failures: bool, scores: bool) -> Result<()> {
    let spec: File = serde_json::from_str(
        &std::fs::read_to_string(file).with_context(|| format!("reading {}", file.display()))?,
    )?;
    // HIPPO_BENCH_CUES=<file>: cues by playbook text, as for `hippo-mem bench`.
    let cues: HashMap<String, Vec<String>> = match std::env::var_os("HIPPO_BENCH_CUES") {
        Some(f) => serde_json::from_str(&std::fs::read_to_string(f)?)?,
        None => HashMap::new(),
    };
    let mut t = [Tally::default(); 5];
    let (mut facts_found, mut facts_same, mut nfacts) = (0, 0, 0);
    let (mut tokens, mut refused, mut brief) = (Vec::new(), 0, Vec::new());
    let (mut listed, mut by_name) = (0, 0);
    for p in &spec.projects {
        let ns = p.name.as_str();
        let nss = [ns, mcp::GLOBAL];
        let (mut e, mut plain) = (make()?, make()?);
        for f in &p.facts {
            e.remember(ns, f, None, &[], None)?;
            plain.remember(ns, f, None, &[], None)?;
        }
        let before = hook::session_start(&mut e, ns, None, false, false)?.len();
        let mut ids = Vec::new();
        for b in &p.playbooks {
            match playbook::save(&mut e, ns, b, None, &[], None, &Default::default(), None) {
                Ok(s) => {
                    e.set_cues(&[(s.outcome.id, cues.get(b).cloned().unwrap_or_default())])?;
                    ids.push(s.outcome.id);
                }
                Err(x) => {
                    refused += 1;
                    println!("REFUSED: {}", x.to_string().lines().next().unwrap_or_default());
                    ids.push(-1);
                }
            }
        }
        brief.push((before, hook::session_start(&mut e, ns, None, false, false)?.len()));
        for m in e.live_playbooks(ns)? {
            tokens.push(crate::text::approx_tokens(&mcp::playbook_text(&e, &m)?));
        }
        let line = hook::session_start(&mut e, ns, None, false, false)?;
        for (b, id) in p.playbooks.iter().zip(&ids) {
            let name = playbook::name(b);
            listed += usize::from(line.contains(&name));
            let hits = e.playbooks(&nss, std::slice::from_ref(&name))?;
            by_name += usize::from(hits.first().is_some_and(|h| h.sure && h.memory.id == *id));
        }
        for q in &p.questions {
            let ki = KINDS.iter().position(|k| *k == q.kind).context("unknown kind")?;
            let hits = e.playbooks(&nss, &hook::playbook_queries(&q.q))?;
            let want = q.expect.as_i64().filter(|_| ki < 2).map(|i| ids[i as usize]);
            let got = hits.first().map(|h| h.memory.id);
            let c = &mut t[ki];
            c.n += 1;
            match got {
                None => c.silent += 1,
                Some(g) => {
                    let c = if Some(g) == want { &mut c.right } else { &mut c.wrong };
                    c[usize::from(!hits[0].sure)] += 1;
                }
            }
            let show = |h: &Procedure| {
                format!("{:.1}{} {}", h.score, if h.sure { "!" } else { "" }, playbook::name(&h.memory.text))
            };
            if failures && got != want {
                println!(
                    "{} {}: {} -> {:?}",
                    ns,
                    q.kind,
                    q.q,
                    hits.iter().take(3).map(show).collect::<Vec<_>>()
                );
            }
            if scores {
                let top = hits.first();
                println!(
                    "SCORE\t{}\t{}\t{}",
                    q.kind,
                    top.map_or(-99.0, |h| h.score),
                    got == want && want.is_some()
                );
            }
            if ki == 3 {
                nfacts += 1;
                let same: Vec<String> = e.recall(&nss, &q.q, 3)?.into_iter().map(|h| h.memory.text).collect();
                let was: Vec<String> =
                    plain.recall(&nss, &q.q, 3)?.into_iter().map(|h| h.memory.text).collect();
                facts_same += usize::from(same == was);
                facts_found +=
                    usize::from(same.iter().any(|x| x.contains(q.expect.as_str().unwrap_or("\0"))));
            }
        }
    }
    println!("| question | n | right, whole | right, named | wrong, whole | wrong, named | silent |");
    println!("|---|---:|---:|---:|---:|---:|---:|");
    for (k, c) in KINDS.iter().zip(&t) {
        println!(
            "| {k} | {} | {} | {} | {} | {} | {} |",
            c.n, c.right[0], c.right[1], c.wrong[0], c.wrong[1], c.silent
        );
    }
    tokens.sort_unstable();
    println!(
        "\nfacts: {facts_found} of {nfacts} answered, {facts_same} replies the same as without playbooks"
    );
    println!(
        "{} playbooks saved, {refused} refused; shown whole: median {} tokens, longest {}",
        tokens.len(),
        tokens.get(tokens.len() / 2).unwrap_or(&0),
        tokens.last().unwrap_or(&0)
    );
    println!("{listed} named in the brief; asked for by its name, {by_name} come back whole");
    println!("brief, characters without and with playbooks: {brief:?}");
    Ok(())
}

// ------------------------------------------------------- sessions, conflicts

#[derive(Deserialize)]
struct Told {
    id: String,
    label: String,
    turns: Vec<ToldTurn>,
    steps: Vec<String>,
}

#[derive(Deserialize)]
struct ToldTurn {
    user: String,
    commands: Vec<Ran>,
    #[serde(default)]
    edits: usize,
}

#[derive(Deserialize)]
struct Ran {
    cmd: String,
    ok: bool,
}

const LABELS: [&str; 3] = ["taught", "improvised", "none"];

/// What came of one session.
#[derive(Default)]
struct Outcome {
    asks: usize,
    /// The playbook at the end, and what is marked as missing from it.
    text: String,
    went_on: Vec<String>,
    turns: Vec<crate::routine::Turn>,
}

/// How the simulated agent behaves.
#[derive(Clone, Copy, PartialEq)]
enum Agent {
    /// Saves what it is asked to.
    Obliging,
    /// Answers the first time only.
    Once,
    /// Saves a playbook by itself, of what ran in the first turn with two
    /// steps, and answers nothing.
    Eager,
}

/// Replay a session through the stop hook.
fn replay(s: &Told, home: &Path, make: &dyn Fn() -> Result<Engine>, agent: Agent) -> Result<Outcome> {
    std::fs::create_dir_all(home)?;
    let log = home.join("t.jsonl");
    let (mut e, mut lines, mut call) = (make()?, String::new(), 0);
    let mut o = Outcome::default();
    for t in &s.turns {
        let mut add = |v: serde_json::Value| lines.push_str(&format!("{v}\n"));
        add(
            serde_json::json!({"type": "user", "cwd": "/Users/dev/work", "message": {"role": "user", "content": t.user}}),
        );
        let item =
            |v: serde_json::Value| serde_json::json!({"type": "assistant", "message": {"content": [v]}});
        for i in 0..t.edits {
            add(item(serde_json::json!({"type": "tool_use", "id": format!("e{i}"), "name": "Edit",
                "input": {"file_path": format!("/src/file{i}.rs")}})));
        }
        for c in &t.commands {
            call += 1;
            let id = format!("c{call}");
            add(item(
                serde_json::json!({"type": "tool_use", "id": id, "name": "Bash", "input": {"command": c.cmd}}),
            ));
            add(serde_json::json!({"type": "user", "message": {"content": [
                {"type": "tool_result", "tool_use_id": id, "is_error": !c.ok}]}}));
        }
        std::fs::write(&log, &lines)?;
        let mut st = crate::session::load(home, "one", 100);
        crate::session::on_prompt(&mut st, &t.user, 100);
        crate::session::save(home, "one", &st);
        if agent == Agent::Eager && e.live_playbooks("p")?.is_empty() {
            let heard = crate::routine::read(&log);
            let ran = heard.iter().flat_map(|t| &t.ran).filter(|r| r.ok && !r.dev);
            let steps: Vec<String> =
                ran.enumerate().map(|(i, r)| format!("{}. `{}`", i + 1, r.cmd)).collect();
            if steps.len() >= 2 {
                let text =
                    format!("Playbook: {}\nWhen: the job of session {}\n{}", s.id, s.id, steps.join("\n"));
                let h = playbook::Heard { turns: &heard, replied: false, asked: &|_| vec![] };
                if let Err(x) =
                    playbook::save(&mut e, "p", &text, None, &[], None, &Expiry::never(), Some(&h))
                {
                    println!("{}: not saved: {x}", s.id);
                }
            }
        }
        let input = |again: bool| {
            hook::parse(
                &serde_json::json!({"session_id": "one", "transcript_path": log, "cwd": home, "stop_hook_active": again})
                    .to_string(),
            )
        };
        let out: serde_json::Value =
            serde_json::from_str(&hook::stop(&mut e, "p", home, &input(false), 101, false)?)?;
        let why = out["reason"].as_str().unwrap_or_default();
        let first = why.contains("walked you through");
        if !first && !why.contains("went on with the procedure") {
            continue;
        }
        o.asks += 1;
        if agent == Agent::Eager || (agent == Agent::Once && o.asks > 1) {
            continue;
        }
        let shown: Vec<&str> =
            why.lines().filter_map(|l| l.strip_prefix("  `").and_then(|l| l.strip_suffix('`'))).collect();
        let old = e.live_playbooks("p")?.into_iter().next();
        let n = old.as_ref().and_then(|m| playbook::parse(&m.text)).map_or(0, |p| p.steps.len());
        let steps: Vec<String> =
            shown.iter().enumerate().map(|(i, c)| format!("{}. `{c}`", n + i + 1)).collect();
        let text = if first {
            format!("Playbook: {}\nWhen: the job of session {}\n{}", s.id, s.id, steps.join("\n"))
        } else {
            steps.join("\n")
        };
        let r = playbook::save(&mut e, "p", &text, None, &[], old.map(|m| m.id), &Expiry::never(), None);
        if let Err(x) = r {
            println!("{}: not saved: {x}", s.id);
        }
        hook::stop(&mut e, "p", home, &input(true), 102, false)?;
    }
    o.turns = crate::routine::read(&log);
    if let Some(m) = e.live_playbooks("p")?.into_iter().next() {
        o.went_on = playbook::went_on(e.conn(), m.id);
        o.text = m.text;
    }
    Ok(o)
}

/// `hippo-mem playbook-eval --sessions eval/playbooks/taught-dev.json`: which
/// sessions are asked for a playbook, whether the one an obliging agent
/// saves has every step and the last one, and whether that of an agent that
/// answers only the first time says that it is incomplete.
pub fn sessions(file: &Path, make: &dyn Fn() -> Result<Engine>, failures: bool) -> Result<()> {
    let all: Vec<Told> = serde_json::from_str(&std::fs::read_to_string(file)?)?;
    let root = std::env::temp_dir().join(format!("hippo-told-{}", std::process::id()));
    let (mut n, mut asked, mut asks, mut most) = ([0; 3], [0; 3], [0; 3], [0; 3]);
    let (mut steps, mut found, mut whole, mut last, mut extra) = (0, 0, 0, 0, 0);
    let (mut cut, mut marked, mut wrongly) = (0, 0, 0);
    let (mut e_saved, mut e_cut, mut e_marked, mut e_wrongly) = (0, 0, 0, 0);
    let (mut silent, mut e_asks) = (0, [0; 3]);
    let mut credited = [0; 2];
    for s in &all {
        let li = LABELS.iter().position(|l| *l == s.label).context("unknown label")?;
        let o = replay(s, &root.join(&s.id), make, Agent::Obliging)?;
        n[li] += 1;
        asked[li] += usize::from(o.asks > 0);
        asks[li] += o.asks;
        most[li] = most[li].max(o.asks);
        if li < 2 {
            credited[li] += usize::from(crate::routine::said_by_user(&o.turns, &s.steps));
        }
        let eager = replay(s, &root.join(format!("{}-eager", s.id)), make, Agent::Eager)?;
        e_asks[li] += eager.asks;
        if li > 0 {
            if failures && o.asks > 0 {
                println!("{} {} ASKED {}: {}", s.id, s.label, o.asks, o.text);
            }
            continue;
        }
        // A step counts as its commands are shown: without `cd`, variables
        // and paths of the machine.
        let want: Vec<String> = s
            .steps
            .iter()
            .flat_map(|c| crate::routine::clean(c, "/Users/dev/work"))
            .map(|c| crate::secrets::redact(&c).0)
            .collect();
        let lost =
            |text: &str| -> Vec<String> { want.iter().filter(|c| !text.contains(*c)).cloned().collect() };
        let miss = lost(&o.text);
        let ended = !o.text.is_empty() && want.last().is_some_and(|c| !miss.contains(c));
        silent += usize::from(!o.text.is_empty() && !ended && o.went_on.is_empty());
        if !eager.text.is_empty() {
            let ended = want.last().is_some_and(|c| eager.text.contains(c));
            e_saved += 1;
            e_cut += usize::from(!ended);
            e_marked += usize::from(!ended && !eager.went_on.is_empty());
            e_wrongly += usize::from(ended && !eager.went_on.is_empty());
            if failures && ended == !eager.went_on.is_empty() {
                println!("{} eager: ended={ended} marked {:?}: {}", s.id, eager.went_on, eager.text);
            }
        }
        steps += want.len();
        found += want.len() - miss.len();
        whole += usize::from(miss.is_empty());
        last += usize::from(ended);
        if let Some(p) = playbook::parse(&o.text) {
            extra += p.steps.iter().filter(|x| !want.iter().any(|c| x.contains(c.as_str()))).count();
        }
        if failures && !miss.is_empty() {
            println!("{} asks={} last={ended} lost {miss:?}\n   of {:?}", s.id, o.asks, o.turns);
        }
        let o = replay(s, &root.join(format!("{}-once", s.id)), make, Agent::Once)?;
        if !o.text.is_empty() {
            let ended = want.last().is_some_and(|c| o.text.contains(c));
            cut += usize::from(!ended);
            marked += usize::from(!ended && !o.went_on.is_empty());
            wrongly += usize::from(ended && !o.went_on.is_empty());
            if failures && ended == !o.went_on.is_empty() {
                println!("{} once: ended={ended} marked {:?}: {}", s.id, o.went_on, o.text);
            }
        }
    }
    std::fs::remove_dir_all(&root)?;
    println!("| session | n | asked | times asked | most in one |\n|---|---:|---:|---:|---:|");
    for i in 0..3 {
        println!("| {} | {} | {} | {} | {} |", LABELS[i], n[i], asked[i], asks[i], most[i]);
    }
    println!(
        "\nplaybooks of an agent that saves what it is asked to: {whole} of {} have every step, {last} the last one; \
         {found} of {steps} steps, {extra} commands that are no step",
        n[0]
    );
    println!(
        "of an agent that answers once: {cut} stop before the last step, {marked} of them say so; {wrongly} that \
         don't say so too"
    );
    println!(
        "of an agent that saves by itself after the first turn ({e_saved} playbooks): {e_cut} stop before the last \
         step, {e_marked} of them say so; {e_wrongly} that don't say so too; asked after it {e_asks:?} times"
    );
    println!("cut and not saying so, all three agents: {}", silent + cut - marked + e_cut - e_marked);
    println!(
        "held to be the user's: {} of {} taught, {} of {} improvised",
        credited[0], n[0], credited[1], n[1]
    );
    Ok(())
}

#[derive(Deserialize)]
struct Pair {
    playbook: String,
    fact: String,
    conflict_step: Option<usize>,
}

/// `--conflicts eval/playbooks/conflicts-dev.json`: does a later note mark
/// the step whose value it replaces, and no other?
pub fn conflicts(file: &Path, failures: bool) -> Result<()> {
    let all: Vec<Pair> = serde_json::from_str(&std::fs::read_to_string(file)?)?;
    let (mut yes, mut right, mut other, mut no, mut wrong) = (0, 0, 0, 0, 0);
    for p in &all {
        let got = crate::newer::step_against(&p.playbook, &p.fact).map(|i| i + 1);
        match (p.conflict_step, got) {
            (Some(_), _) => yes += 1,
            (None, _) => no += 1,
        }
        right += usize::from(got.is_some() && got == p.conflict_step);
        other += usize::from(p.conflict_step.is_some() && got.is_some() && got != p.conflict_step);
        wrong += usize::from(p.conflict_step.is_none() && got.is_some());
        if failures && got != p.conflict_step {
            println!(
                "want {:?} got {got:?}: {}\n   {}",
                p.conflict_step,
                p.fact,
                p.playbook.replace('\n', " / ")
            );
        }
    }
    println!(
        "{yes} contradicting notes: {right} mark the step, {other} another; {no} others: {wrong} mark one"
    );
    Ok(())
}
