//! A note saved after a playbook that gives another value for something in
//! one of its steps: "the mirror takes 25 minutes now" beside "3. Wait 10
//! minutes for the mirror". The playbook is shown with the note at that
//! step, and saving such a note names the step, so the agent can correct it.
//!
//! Fixed patterns, no model. The mark quotes the note and claims no more
//! than that it is newer, so a wrong one costs a line and not a step.

use crate::engine::{Engine, Memory};
use crate::{change, inject, playbook, secrets, text};
use regex::Regex;
use std::collections::{HashMap, HashSet};
use std::sync::OnceLock;

/// Notes longer than this tell a story, not a value.
const MAX_WORDS: usize = 35;
const MAX_NOTES: usize = 300;

fn re(cell: &'static OnceLock<Regex>, s: &str) -> &'static Regex {
    cell.get_or_init(|| Regex::new(s).expect("a valid pattern"))
}

/// The values in a text that can be compared, as (kind, value).
fn values(t: &str) -> Vec<(&'static str, String)> {
    static V: OnceLock<Regex> = OnceLock::new();
    let r = re(
        &V,
        r"(?ix)
        \b(?P<email>[\w.+-]+@[\w-]+(?:\.[\w-]+)+)
        |(?P<channel>\#[a-z][\w-]*\w)
        |\b(?P<day>(?:mon|tues|wednes|thurs|fri|satur|sun)day)s?\b
        |\b(?P<dur>\d+(?:\.\d+)?)[\s-]*(?P<unit>ms|seconds?|secs?|s|minutes?|mins?|m|hours?|hrs?|h|days?|d|weeks?|w)\b
        |(?P<pct>\d+(?:\.\d+)?)\s*(?:%|percent\b)
        |\b(?P<region>[a-z]{2}(?:-[a-z]+)+-?\d[a-z]?)\b
        |(?P<path>(?:[\w.~-]*/)+[\w.-]*\w)
        |\b(?P<ver>v?\d+(?:\.\d+)+)\b
        |\b(?P<host>[a-z0-9-]+(?:\.[a-z0-9-]+)*\.[a-z]{2,})\b
        |\b(?P<num>\d{1,7})\b
        |\b(?P<id>[a-z0-9]+(?:-[a-z0-9]+)+)\b",
    );
    // "two weeks"
    #[rustfmt::skip]
    const NUMBERS: &[(&str, &str)] = &[
        ("one ", "1 "), ("two ", "2 "), ("three ", "3 "), ("four ", "4 "), ("five ", "5 "), ("six ", "6 "),
        ("ten ", "10 "), ("half an hour", "30 min"), ("a full week", "7 days"), ("an hour", "1 hour"),
        ("a week", "7 days"), ("a day", "1 day"),
    ];
    let mut t = format!(" {}", t.to_lowercase());
    for (w, n) in NUMBERS {
        t = t.replace(&format!(" {w}"), &format!(" {n}"));
    }
    let mut out = Vec::new();
    for c in r.captures_iter(&t) {
        if let (Some(n), Some(u)) = (c.name("dur"), c.name("unit")) {
            let u = u.as_str().to_lowercase();
            let k = match u.as_str() {
                "ms" => 0.001,
                _ if u.starts_with('s') => 1.0,
                _ if u.starts_with('m') => 60.0,
                _ if u.starts_with('h') => 3600.0,
                _ if u.starts_with('d') => 86400.0,
                _ => 604_800.0,
            };
            out.push(("dur", format!("{}", n.as_str().parse::<f64>().unwrap_or(0.0) * k)));
            continue;
        }
        for k in ["email", "channel", "day", "pct", "region", "path", "ver", "host", "num", "id"] {
            if let Some(m) = c.name(k) {
                out.push((k, m.as_str().trim_start_matches("./").to_lowercase()));
            }
        }
    }
    out
}

fn stems(t: &str) -> HashSet<String> {
    text::terms(t).into_iter().collect()
}

/// Whether a word is said in a set of stems, a clipped form included
/// ("snapshot" and SNAP).
fn has(set: &HashSet<String>, w: &str) -> bool {
    set.contains(w)
        || set.iter().any(|s| s.len().min(w.len()) >= 4 && (s.starts_with(w) || w.starts_with(s.as_str())))
}

/// What a note is about: its words before the first verb of being or
/// doing, values left out.
fn subject(note: &str) -> Vec<String> {
    #[rustfmt::skip]
    const VERBS: &[&str] = &[
        "is", "are", "was", "were", "now", "takes", "take", "needs", "need", "goes", "go", "runs", "run", "uses",
        "use", "has", "have", "moved", "lives", "live", "should", "must", "changed", "switched", "requires",
        "keeps", "expects", "listens", "points", "answers", "deploys", "belongs", "comes", "went", "got", "became",
    ];
    let note =
        note.split_once(": ").filter(|(a, _)| a.split_whitespace().count() <= 2).map_or(note, |(_, b)| b);
    let head: Vec<&str> = note
        .split_whitespace()
        .take_while(|w| !VERBS.contains(&w.to_lowercase().trim_matches(|c: char| !c.is_alphanumeric())))
        .collect();
    // Not the occasion ("After last week's incident, ..."), nor what is
    // measured: "the soak time" is about the soak.
    #[rustfmt::skip]
    const MEASURES: &[&str] = &[
        "time", "size", "limit", "rate", "value", "default", "period", "name", "count", "number", "window",
        "percentage", "threshold", "date", "slot", "step", "new", "current", "minimum", "maximum", "bar", "setting",
    ];
    let head = head.join(" ");
    let head = head.rsplit(", ").next().unwrap_or_default();
    let head = head.split_whitespace().filter(|w| !MEASURES.contains(&w.to_lowercase().as_str()));
    text::terms(&head.collect::<Vec<_>>().join(" "))
        .into_iter()
        .filter(|w| !w.contains(|c: char| c.is_ascii_digit()))
        .collect()
}

/// How surely `note` gives another value for something in `step` (0: not
/// at all); `all` is the stems of the whole playbook.
fn conflicts(step: &str, all: &HashSet<String>, note: &str) -> u8 {
    if note.split_whitespace().count() > MAX_WORDS {
        return 0;
    }
    let (s, n) = (stems(step), stems(note));
    let lower = note.to_lowercase();
    let words: HashSet<&str> = lower.split(|c: char| !c.is_alphanumeric()).collect();
    let about: Vec<String> = subject(note);
    // "the worker's timeout" is not the API's.
    let same_thing = about.iter().all(|w| has(all, w));
    // "a week, not two days": the old value is no claim.
    static OLD: OnceLock<Regex> = OnceLock::new();
    let claim = re(&OLD, r"(?i)\b(?:not|instead of|rather than) \S+(?: \S+)?").replace_all(note, "");
    let (sv, nv) = (values(step), values(&claim));
    let shared = n.iter().filter(|w| !w.contains(|c: char| c.is_ascii_digit()) && has(&s, w)).count();
    // Away from a value the step has: "moved from A to B", "B instead of A".
    if let Some(c) = change::change(note)
        && !c.from.is_empty()
        && c.from.iter().all(|w| s.contains(w))
        && !(c.to.iter().all(|w| s.contains(w)) && !c.to.is_empty())
        && (same_thing || shared > c.from.len())
    {
        return 2;
    }
    // "renamed from blue to amber", "amber now, not blue".
    static FROM_TO: OnceLock<Regex> = OnceLock::new();
    let r = re(
        &FROM_TO,
        r"\bfrom ([#@\w./:-]*\w) to ([#@\w./:-]*\w)|([#@\w./:-]*\w)(?: \w+){0,3},? (?:and )?not ([#@\w./:-]*\w)",
    );
    if let Some(c) = r.captures(&lower) {
        let (was, is) = match c.get(1) {
            Some(a) => (a.as_str(), &c[2]),
            None => (&c[4], &c[3]),
        };
        let step_words: Vec<String> = step
            .to_lowercase()
            .split(|c: char| c.is_whitespace() || matches!(c, '`' | '=' | ',' | '\'' | '"'))
            .map(str::to_string)
            .collect();
        let holds = |v: &str| step_words.iter().any(|w| w == v || w.split(['/', ':', '@']).any(|p| p == v));
        if holds(was) && !holds(is) && (same_thing || shared >= 2) {
            return 2;
        }
    }
    // The same script or file elsewhere.
    let base = |p: &str| p.rsplit('/').next().unwrap_or(p).to_string();
    let paths = |v: &[(&str, String)]| -> Vec<String> {
        v.iter().filter(|(k, _)| *k == "path").map(|(_, p)| p.clone()).collect()
    };
    if paths(&nv).iter().any(|p| {
        base(p).contains('.')
            && !paths(&nv).iter().any(|q| paths(&sv).contains(q))
            && paths(&sv).iter().any(|q| q != p && base(q) == base(p))
    }) {
        return 2;
    }
    // Something the step names is gone.
    const GONE: &[&str] =
        &["left", "removed", "gone", "retired", "deprecated", "replaced", "deleted", "discontinued"];
    let gone =
        words.iter().any(|w| GONE.contains(w)) || lower.contains("no longer") || lower.contains("instead of");
    if gone {
        for part in lower.split([',', ';', '.']).filter(|p| {
            GONE.iter().any(|g| p.split_whitespace().any(|w| w == *g))
                || p.contains("no longer")
                || p.contains("instead of")
        }) {
            let p = stems(part);
            let named: Vec<&String> = p.iter().filter(|w| s.contains(*w)).collect();
            if !named.is_empty() && 2 * named.len() >= p.len().saturating_sub(2) && p.len() <= 5 {
                return 2;
            }
        }
    }
    // "Xcode 16.4" and "Xcode 16.2", whatever the note is about.
    static NAMED: OnceLock<Regex> = OnceLock::new();
    let named = |t: &str| -> Vec<(String, String)> {
        re(&NAMED, r"([A-Za-z][\w-]{2,}) (?:to |of |at )?v?(\d+(?:\.\d+)+)\b")
            .captures_iter(t)
            .map(|c| (text::stem(&c[1].to_lowercase()), c[2].to_string()))
            .filter(|(w, _)| !matches!(w.as_str(), "version" | "timeout" | "limit" | "and" | "with"))
            .collect()
    };
    let (sn, nn) = (named(step), named(&claim));
    if nn.iter().any(|(w, v)| sn.iter().any(|(x, y)| x == w && y != v)) {
        return 2;
    }
    if !same_thing {
        return 0;
    }
    let fresh = ["now", "since", "changed", "switched", "called", "renamed", "anymore"]
        .iter()
        .any(|w| words.contains(w))
        || ["from now on", "these days", "as of", "from this", "any more"].iter().any(|p| lower.contains(p));
    // Another value of a kind the step has one of.
    let other = nv.iter().any(|(k, v)| {
        let kin: Vec<&String> = sv.iter().filter(|(sk, _)| sk == k).map(|(_, x)| x).collect();
        // `orders-db-b` and `orders-db-c`; other names with a dash are
        // other things.
        let stem = |s: &str| s.rsplit_once('-').map(|(a, _)| a.to_string());
        let family = *k != "id" || kin.iter().any(|x| stem(x) == stem(v));
        !kin.is_empty() && !kin.contains(&v) && family
    }) && !nv.iter().any(|v| sv.contains(v) && v.0 != "id");
    if other && (shared >= 2 || (shared >= 1 && fresh)) {
        return 2;
    }
    // Another name: "the beta channel is called preview".
    static CALLED: OnceLock<Regex> = OnceLock::new();
    if let Some(c) =
        re(&CALLED, r"(?i)^(.*?)\b(?:is|are|was|got)\s+(?:now\s+)?(?:called|named|renamed(?:\s+to)?)\s+(\S+)")
            .captures(note)
    {
        let was = stems(&c[1]);
        let renamed = was.len() >= 2 && was.iter().all(|w| s.contains(w));
        return if renamed && !has(&s, &text::stem(&c[2].to_lowercase())) { 2 } else { 0 };
    }
    // An option of the step with another value: `--namespace core` and "the
    // namespace is now platform".
    static FLAG: OnceLock<Regex> = OnceLock::new();
    u8::from(
        fresh
            && re(&FLAG, r"--([a-z][a-z-]+)[ =]([\w./:-]+)").captures_iter(step).any(|c| {
                let name = c[1].replace('-', " ");
                stems(&name).iter().all(|w| n.contains(w)) && !lower.contains(&c[2].to_lowercase())
            }),
    )
}

/// The step (by index) of a playbook that `note` contradicts.
pub fn step_against(text: &str, note: &str) -> Option<usize> {
    let p = playbook::parse(text)?;
    let all = stems(text);
    let n = stems(note);
    // Of two as sure, the one that shares more words; then the first.
    let (sure, _, i) = p
        .steps
        .iter()
        .enumerate()
        .map(|(i, s)| (conflicts(s, &all, note), stems(s).intersection(&n).count(), i))
        .max_by_key(|&(sure, words, i)| (sure, words, std::cmp::Reverse(i)))?;
    (sure > 0).then_some(i)
}

/// A note of so many characters is shown whole beside the step.
const WHOLE: usize = 600;

/// For the steps of playbook `m`, the newest later note that gives another
/// value, ready to show.
pub fn notes(e: &Engine, m: &Memory) -> HashMap<usize, String> {
    let mut out = HashMap::new();
    let steps = |m: &Memory| playbook::parse(&m.text).map(|p| p.steps).unwrap_or_default();
    let versions: Vec<(Memory, Vec<String>)> =
        e.versions(m).unwrap_or_default().into_iter().map(|v| (v.clone(), steps(&v))).collect();
    let Some((first, _)) = versions.last() else { return out };
    let Ok(later) = e.later_notes(first.id, MAX_NOTES) else { return out };
    // Newer than the step, which may be older than this version. By both the
    // order of saving and the date: an import brings old notes in late, and a
    // teammate's clock may run ahead. Where they disagree nothing is claimed.
    let newer = |n: &Memory, i: usize| {
        let step = &versions[0].1[i];
        let since = versions.iter().take_while(|(_, s)| s.contains(step)).last();
        since.is_some_and(|(v, _)| n.id > v.id && n.created_at >= v.created_at)
    };
    for n in later {
        if let Some(i) = step_against(&m.text, &n.text)
            && newer(&n, i)
            && inject::flag(&n.text).is_none()
        {
            // Whole or only named: a part could leave out what takes it back.
            let t = secrets::redact(&n.text).0.split_whitespace().collect::<Vec<_>>().join(" ");
            let t = if t.chars().count() <= WHOLE { t } else { crate::named::named(&n).text };
            out.entry(i).or_insert_with(|| {
                format!("newer note #{}{}: {t}", n.id, crate::paths::shown(e.conn(), n.id))
            });
        }
    }
    out
}

/// What to tell the agent that just saved `note`: the playbooks with a
/// step it contradicts.
pub fn on_saved(e: &Engine, ns: &str, note: &str) -> String {
    let mut s = String::new();
    for m in e.live_playbooks(ns).unwrap_or_default() {
        if let Some(i) = step_against(&m.text, note) {
            s.push_str(&format!(
                "\n(step {} of playbook #{} \"{}\" may say otherwise; if this changes it, send only \
                 \"{0}. <new step>\" with replaces={1})",
                i + 1,
                m.id,
                playbook::name(&m.text)
            ));
        }
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    const P: &str = "Playbook: release the kit\nWhen: ship shipkit\n1. `shipkit publish X --mirror blue`\n\
        2. Wait 10 minutes for the mirror\n3. `python ops/notify.py`";

    fn mirror(e: &Engine, id: i64) -> Option<String> {
        notes(e, &e.get(id).unwrap()).remove(&1)
    }

    fn save(e: &mut Engine, text: &str, replaces: Option<i64>) -> i64 {
        playbook::save(e, "p", text, None, &[], replaces, &Default::default(), None).unwrap().outcome.id
    }

    #[test]
    fn a_newer_note_is_shown_whole_or_only_named() {
        let mut e = Engine::in_memory(None).unwrap();
        let a = save(&mut e, P, None);
        let note = |n: usize| {
            let t = format!("The mirror wait is 25 minutes now, says {}", "logbook".repeat(100));
            let end = " Only on Mondays";
            format!("{}{end}", t.chars().take(n - end.len()).collect::<String>())
        };
        let b = e.remember("p", &note(600), None, &[], None).unwrap().id;
        let m = mirror(&e, a).unwrap();
        assert!(
            m.starts_with(&format!("newer note #{b}: The mirror wait")) && m.ends_with("Only on Mondays"),
            "{m}"
        );
        e.remember("p", &note(601), None, &[], Some(b)).unwrap();
        let m = mirror(&e, a).unwrap();
        assert!(m.contains("[a note of 601 characters, not shown; it begins \"The mirror wait is 25"), "{m}");
        assert!(m.contains("read it with recall \"#") && !m.contains("Mondays"), "{m}");
    }

    #[test]
    fn a_step_stays_marked_when_another_changes() {
        let mut e = Engine::in_memory(None).unwrap();
        let a = save(&mut e, P, None);
        e.remember("p", "The mirror wait is 25 minutes now", None, &[], None).unwrap();
        assert!(mirror(&e, a).is_some());
        let b = save(&mut e, "3. `python tools/notify.py`", Some(a));
        assert!(mirror(&e, b).is_some(), "the edit said nothing of the mirror");
        let c = save(&mut e, "2. Wait 20 minutes for the mirror", Some(b));
        assert!(mirror(&e, c).is_none(), "this step is newer than the note");
    }

    #[test]
    fn a_note_from_before_the_step_is_not_newer() {
        let mut e = Engine::in_memory(None).unwrap();
        let a = save(&mut e, P, None);
        // Imported later, written long before.
        let n = e.remember("p", "The mirror wait is 25 minutes now", None, &[], None).unwrap().id;
        e.set_created_at("p", n, 1_600_000_000).unwrap();
        assert!(mirror(&e, a).is_none());
        // Stored first, by a clock that runs ahead.
        let mut e = Engine::in_memory(None).unwrap();
        let n = e.remember("p", "The mirror wait is 25 minutes now", None, &[], None).unwrap().id;
        e.set_created_at("p", n, e.clock() + 9_000).unwrap();
        let a = save(&mut e, P, None);
        assert!(mirror(&e, a).is_none());
    }

    #[test]
    fn another_value_for_a_step() {
        for (note, step) in [
            ("The mirror wait is 25 minutes now", 1),
            ("We publish to the amber mirror instead of blue", 0),
            ("The notify script is at tools/notify.py", 2),
        ] {
            assert_eq!(step_against(P, note), Some(step), "{note}");
        }
        for note in
            ["The docs mirror takes 40 minutes to build", "shipkit is written in Go", "The kit has 3 owners"]
        {
            assert_eq!(step_against(P, note), None, "{note}");
        }
    }
}
