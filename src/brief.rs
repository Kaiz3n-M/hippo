//! Which memories the session-start brief shows when more are stored than fit.
//!
//! The brief is the one place a memory reaches the agent without a matching
//! prompt, so it should carry what changes how the agent works whatever the
//! task: standing instructions, conventions, corrections and preferences
//! ("we use pnpm, never npm", "type hints on every function"). Incidental
//! facts ("the nightly job takes 40 minutes") are found by recall when a task
//! touches them. A store used for weeks holds many more of those, and newer;
//! ranking by recency alone pushed the instructions out (see
//! docs/benchmarks.md, coding-agent outcomes).

use crate::engine::{Memory, source};

/// Words of a rule: something always or never done.
#[rustfmt::skip]
const STRONG: &[&str] = &[
    "always", "never", "don't", "dont", "do not", "does not", "must", "mustn't", "must not",
    "should", "shouldn't", "should not", "avoid", "instead of", "rather than", "only with", "only use",
    "only from", "only through", "not allowed", "no longer", "required", "is required", "are required",
];

/// What "every" counts when it is a schedule, not a rule.
#[rustfmt::skip]
const TIMES: &[&str] = &[
    "day", "night", "morning", "evening", "week", "weekday", "month", "quarter", "year", "hour", "minute",
    "second", "time", "sprint", "release", "monday", "tuesday", "wednesday", "thursday", "friday", "other",
    "few", "two", "now",
];

/// Words of a preference or convention.
#[rustfmt::skip]
const SOFT: &[&str] = &[
    "prefer", "prefers", "preferred", "preference", "like", "likes", "dislike", "dislikes", "want", "wants",
    "hate", "hates", "we use", "uses", "convention", "conventions", "rule", "rules", "style", "go through",
    "goes through", "policy", "standard",
];

/// How much a memory reads as a standing instruction: 2 for a rule
/// ("always", "never", "every"), 1 for a preference or convention, plus a
/// little when it is both; 0 for a plain fact.
pub fn standing(text: &str) -> f32 {
    let lower = text.to_lowercase().replace('\u{2019}', "'");
    let words: Vec<&str> = lower
        .split(|c: char| !(c.is_alphanumeric() || c == '\''))
        .map(|w| w.trim_matches('\''))
        .filter(|w| !w.is_empty())
        .collect();
    let joined = format!(" {} ", words.join(" "));
    let has = |list: &[&str]| list.iter().any(|w| joined.contains(&format!(" {w} ")));
    // "On every function" is a rule; "every quarter" is a schedule.
    let every = words.windows(2).any(|w| w[0] == "every" && !TIMES.contains(&w[1]));
    match (has(STRONG) || every, has(SOFT)) {
        (true, true) => 2.3,
        (true, false) => 2.0,
        (false, true) => 1.0,
        (false, false) => 0.0,
    }
}

/// What a memory is worth in the brief. `newer` is how many memories of its
/// scope are newer than it; `expiring` marks temporary steering ("for now,
/// skip the e2e tests"), which holds only while it lasts and so goes first.
pub fn score(m: &Memory, newer: usize, src: Option<&str>, expiring: bool) -> f32 {
    let mut s = standing(&m.text);
    if m.key.is_some() {
        // A keyed fact is one the agent or user expects to change and be
        // looked up (staging.db.port): worth more than an unkeyed one.
        s += 0.8;
    }
    if src == Some(source::CORRECTED) {
        // What the user had to put right once is a rule, however it is
        // worded, and the agent has shown that it does not know it.
        s = s.max(2.0) + 1.0;
    }
    if src == Some(source::CAPTURE) {
        // Said by the user in so many words.
        s += 0.5;
    }
    if expiring {
        s += 2.5;
    }
    // Recency still counts, but less than kind: the newest plain fact
    // scores like a preference saved a dozen memories ago.
    s + (-(newer as f32) / 8.0).exp()
}

/// Memories of one scope, best first for the brief. `srcs` and `expiring`
/// say where each came from and whether it expires.
pub fn rank<'a>(
    mems: &'a [Memory],
    src: impl Fn(i64) -> Option<&'a str>,
    expiring: impl Fn(i64) -> bool,
) -> Vec<&'a Memory> {
    let mut by_age: Vec<i64> = mems.iter().map(|m| m.id).collect();
    by_age.sort_unstable_by(|a, b| b.cmp(a));
    let mut scored: Vec<(f32, &Memory)> = mems
        .iter()
        .map(|m| {
            let newer = by_age.iter().position(|&id| id == m.id).unwrap_or(0);
            (score(m, newer, src(m.id), expiring(m.id)), m)
        })
        .collect();
    scored.sort_by(|a, b| b.0.total_cmp(&a.0).then(b.1.id.cmp(&a.1.id)));
    scored.into_iter().map(|(_, m)| m).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mem(id: i64, text: &str) -> Memory {
        Memory { id, text: text.into(), key: None, tags: vec![], created_at: 0 }
    }

    #[test]
    fn rules_and_preferences_read_as_standing() {
        assert_eq!(standing("We always deploy to eu-west-1, for every environment."), 2.0);
        assert_eq!(standing("User wants type hints and a docstring on every Python function"), 2.3);
        assert_eq!(standing("Don't edit gen/ by hand; run tools/gen.py"), 2.0);
        assert_eq!(standing("User prefers pnpm over npm"), 1.0);
        assert_eq!(standing("The nightly job that rebuilds search indexes takes about 40 minutes."), 0.0);
        assert_eq!(standing("The staging database is Postgres 16 on port 5433"), 0.0);
        // Word boundaries: "everyone" is not "every", "unlike" not "like".
        assert_eq!(standing("Everyone met unlikely deadlines"), 0.0);
        assert_eq!(standing("Old reports are archived to cold storage every quarter."), 0.0);
    }

    #[test]
    fn an_old_rule_outranks_newer_facts() {
        let mut mems = vec![mem(1, "User wants type hints on every Python function")];
        for i in 2..40 {
            mems.push(mem(i, &format!("Fact number {i} about the release channel")));
        }
        let r = rank(&mems, |_| None, |_| false);
        assert_eq!(r[0].id, 1);
        // Among plain facts, newest first.
        assert_eq!(r[1].id, 39);
        assert_eq!(r[2].id, 38);
    }

    #[test]
    fn what_the_user_put_right_goes_before_other_rules() {
        let mut mems = vec![mem(1, "Texts live in strings.ts")];
        for i in 2..40 {
            mems.push(mem(i, &format!("Never do thing number {i}")));
        }
        let src = |id| (id == 1).then_some(source::CORRECTED);
        assert_eq!(rank(&mems, src, |_| false)[0].id, 1);
    }

    #[test]
    fn temporary_steering_and_user_statements_go_first() {
        let mems = vec![mem(1, "Never commit to main"), mem(2, "Skip the e2e tests"), mem(3, "We use tabs")];
        let r = rank(&mems, |id| (id == 3).then_some(source::CAPTURE), |id| id == 2);
        assert_eq!(r.iter().map(|m| m.id).collect::<Vec<_>>(), vec![2, 1, 3]);
    }
}
