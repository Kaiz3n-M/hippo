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
use crate::{past, text};
use std::collections::{BTreeSet, HashMap};
use std::sync::OnceLock;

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

/// Words of how work is done in a whole project: they are said of no module.
#[rustfmt::skip]
const WORK: &[&str] = &[
    "commit", "commits", "commit message", "commit messages", "pull request", "pull requests", "pr", "prs", "merge", "merged", "merging",
    "rebase", "squash", "branch", "branches", "force push", "changelog", "release notes", "ticket", "tickets", "code review", "reviews",
    "reviewer", "reviewers", "reviewed", "review", "approval", "approve", "tests", "unit tests", "test suite", "test file", "test files",
    "test run", "coverage", "fixtures", "mocks", "lint", "linter", "linting", "format", "formatter", "formatted", "warnings", "type hints",
    "types", "type check", "typecheck", "docstring", "docstrings", "comments", "code comments", "documentation", "docs", "readme", "naming",
    "named", "variable names", "file names", "snake_case", "camelcase", "kebab case", "indentation", "indent", "tabs", "line length",
    "imports", "dependency", "dependencies", "package", "packages", "library", "libraries", "third party", "vendor", "lockfile", "secrets",
    "credentials", "passwords", "api keys", "customer data", "personal data", "ci", "pipeline", "pre commit", "build", "built with", "builds",
    "compile", "compiler", "toolchain", "locally", "dev environment", "migration", "migrations", "refactor", "refactoring", "refactors",
    "small changes", "diff", "diffs", "code", "codebase", "semver", "version numbers", "english", "spelling", "tone", "emojis", "emoji",
    "deploy", "deploys", "deployment", "on fridays", "explain", "summary", "summaries", "ask before", "ask first", "check with",
    "before starting", "before changing", "before adding", "before any", "one at a time", "the agent", "todo", "todos", "dead code",
];

/// Words by which a note says that it holds for all of a project.
#[rustfmt::skip]
const ALL: &[&str] = &[
    "anywhere", "everywhere", "whole project", "whole code base", "whole codebase", "whole repo", "entire project", "entire codebase",
    "this project", "this repo", "the repo", "repository", "project wide", "code base", "in general", "any change", "every change",
    "all code", "new code", "any file", "every file", "every commit", "any task", "every task", "every module", "all modules",
    "all services", "every service", "more than one module", "across",
];

/// Whether a note is about how work is done in the whole project: 1 for one
/// sign of it, 1.5 for more. "Commit messages are in German" says neither
/// "always" nor "never", and the limits of one module say little else.
pub fn wide(text: &str) -> f32 {
    // By their first word: a start asks this of every older note.
    static SIGNS: OnceLock<HashMap<&str, Vec<Vec<&str>>>> = OnceLock::new();
    let signs = SIGNS.get_or_init(|| {
        let mut by: HashMap<&str, Vec<Vec<&str>>> = HashMap::new();
        for sign in WORK.iter().chain(ALL) {
            let words: Vec<&str> = sign.split(' ').collect();
            by.entry(words[0]).or_default().push(words);
        }
        by
    });
    let lower = text.to_lowercase();
    let words: Vec<&str> =
        lower.split(|c: char| !(c.is_alphanumeric() || c == '_')).filter(|w| !w.is_empty()).collect();
    let mut found: Vec<&[&str]> = Vec::new();
    for (i, w) in words.iter().enumerate() {
        for sign in signs.get(w).into_iter().flatten() {
            if words[i..].starts_with(sign) && !found.contains(&sign.as_slice()) {
                found.push(sign);
            }
        }
        if found.len() > 1 {
            break;
        }
    }
    [0.0, 1.0, 1.5][found.len().min(2)]
}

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

/// What a note is worth in the brief's share for how work is done; 0 if it is
/// about something else.
pub fn on_work(text: &str) -> f32 {
    let w = wide(text);
    if w > 0.0 { 2.0 * w + standing(text) } else { 0.0 }
}

/// The notes on how work is done, best first and then the newest: those that
/// get some room of their own. Without it, in a busy project, limits of one
/// module and the newest facts fill the brief; given the room of others, they
/// pushed out fresh limits and named facts (eval/spread).
pub fn work<'a>(mems: impl Iterator<Item = &'a Memory>) -> Vec<&'a Memory> {
    let mut v: Vec<(f32, &Memory)> = mems.map(|m| (on_work(&m.text), m)).filter(|(w, _)| *w > 0.0).collect();
    v.sort_by(|a, b| b.0.total_cmp(&a.0).then(b.1.id.cmp(&a.1.id)));
    // A rule that was said again in other words may be the old one.
    parted(v.into_iter().map(|(_, m)| m).collect()).0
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
            let newer = by_age.partition_point(|&id| id > m.id);
            (score(m, newer, src(m.id), expiring(m.id)), m)
        })
        .collect();
    scored.sort_by(|a, b| b.0.total_cmp(&a.0).then(b.1.id.cmp(&a.1.id)));
    scored.into_iter().map(|(_, m)| m).collect()
}

/// Notes looked at by `apart`; behind them hardly any is shown.
const LOOKED_AT: usize = 80;

/// `ranked` with each note that says what one before it says moved to the end;
/// the newer of the two keeps the place. An agent that saves more says a thing
/// again, and three lines of a brief were about one old computer.
/// Notes with other numbers or names in them are about other things.
pub fn apart(ranked: Vec<&Memory>) -> Vec<&Memory> {
    let (first, again) = parted(ranked);
    first.into_iter().chain(again).collect()
}

/// The two parts of `apart`.
fn parted(mut ranked: Vec<&Memory>) -> (Vec<&Memory>, Vec<&Memory>) {
    let behind = ranked.split_off(ranked.len().min(LOOKED_AT));
    let mut first: Vec<(&Memory, [BTreeSet<String>; 2])> = Vec::new();
    let mut again = Vec::new();
    for m in ranked {
        let terms: BTreeSet<String> = text::terms(&m.text).into_iter().collect();
        let mut marks = past::names(&m.text);
        marks.extend(terms.iter().filter(|t| t.contains(|c: char| c.is_ascii_digit())).cloned());
        let same = |[t, k]: &[BTreeSet<String>; 2]| {
            let both = t.intersection(&terms).count();
            both >= 4
                && 5 * both >= 3 * t.len().min(terms.len())
                && (k.is_subset(&marks) || marks.is_subset(k))
        };
        match first.iter_mut().find(|(_, t)| same(t)) {
            Some(x) if m.created_at > x.0.created_at => {
                again.push(std::mem::replace(x, (m, [terms, marks])).0)
            }
            Some(_) => again.push(m),
            None => first.push((m, [terms, marks])),
        }
    }
    (first.into_iter().map(|(m, _)| m).chain(behind).collect(), again)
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
    fn how_work_is_done_goes_before_the_limits_of_a_module() {
        assert_eq!(wide("Commit messages are in German"), 1.5);
        assert_eq!(wide("Ask before adding a dependency"), 1.5);
        assert_eq!(wide("Code comments: none that repeat the code."), 1.5);
        assert_eq!(wide("Checkout reserves an item for 12 minutes and never longer"), 0.0);
        assert_eq!(wide("The prefix is committed"), 0.0);
        assert_eq!(wide(""), 0.0);
        let mut mems = vec![mem(1, "Commit messages are in German")];
        for i in 2..40 {
            mems.push(mem(i, &format!("The coupon engine must never do thing number {i}")));
        }
        mems.push(mem(40, "Never merge without a review"));
        assert_eq!(work(mems.iter()).iter().map(|m| m.id).collect::<Vec<_>>(), [40, 1]);
        // Said again with another word, only the newer is given.
        let say = |w: &str| format!("Merge a pull request with a {w} commit after one review by the owner");
        let mut two = [mem(1, &say("merge")), mem(2, &say("squash"))];
        two[1].created_at = 9;
        assert_eq!(work(two.iter()).iter().map(|m| m.id).collect::<Vec<_>>(), [2]);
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

    #[test]
    fn what_was_said_already_comes_last() {
        let texts = [
            "User works on a laptop until January because the old desktop is at their parents' house",
            "User prefers small test fixtures, a handful of rows",
            "The old desktop is at the parents' house, so the user works on a laptop until the second week of January",
            "User never wants the changelog to name functions",
            "Never touch the legacy module number 88 of the port of Ardmouth",
            "Never touch the legacy module number 87 of the port of Ardmouth",
            "Never touch the legacy module number 87 of the port of Vesting",
        ];
        let mems: Vec<Memory> = (1..)
            .zip(texts)
            .map(|(id, t)| Memory { id, text: t.into(), key: None, tags: vec![], created_at: id })
            .collect();
        let ids: Vec<i64> = apart(mems.iter().collect()).iter().map(|m| m.id).collect();
        assert_eq!(ids, [3, 2, 4, 5, 6, 7, 1]);
    }
}
