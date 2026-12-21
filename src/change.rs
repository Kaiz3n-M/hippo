//! Facts that changed. Agents and users save the move ("we moved staging
//! from Heroku to Fly.io in March") and the old state ("staging used to run
//! on Heroku", "we no longer use Jenkins") as separate memories, with no key
//! linking them, often on the same day. For a question about the present
//! ("where does staging run now?") the memory that states the current value
//! should come first, and an older one shown beside it is marked.
//!
//! Fixed patterns on the memory's words, no model:
//! - a **change** names the old value and/or the new one: "moved/switched/
//!   migrated … from A to B", "replaced A with B", "A was replaced by B",
//!   "dropped A for B", "B instead of A", "A → B", "no longer uses A",
//!   "now uses B";
//! - a memory **only about the past** has a past marker ("used to",
//!   "previously", "formerly", "no longer", "deprecated") and no sign
//!   of the present ("now", "instead", a change);
//! - a question **about the past** ("before", "used to", "previously",
//!   "did", "was") is left as the reranker ordered it.

use crate::engine::Memory;
use crate::text;
use std::collections::HashSet;

/// What a change memory says changed: the stems of the old value and of the
/// new one, each without the stems both share ("Node 18" → "Node 20": 18 and
/// 20). Either may be empty ("we migrated off Heroku", "staging now runs on
/// Fly.io").
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Change {
    pub from: Vec<String>,
    pub to: Vec<String>,
}

/// A word of a memory or question, or a clause boundary (`None`).
type Tok = Option<String>;

fn toks(text: &str) -> Vec<Tok> {
    let mut out: Vec<Tok> = Vec::new();
    let lower = text.to_lowercase().replace('→', " -> ").replace('’', "'");
    for raw in lower.split_whitespace() {
        let mut word = String::new();
        let mut chars = raw.chars().peekable();
        while let Some(c) = chars.next() {
            let inner = matches!(c, '.' | '-' | '_' | '+' | '\'' | '/' | '@' | ':')
                && !word.is_empty()
                && chars.peek().is_some_and(|n| n.is_alphanumeric());
            if c.is_alphanumeric() || inner {
                word.push(c);
            } else {
                if !word.is_empty() {
                    out.push(Some(std::mem::take(&mut word)));
                }
                if c == '-' && chars.peek() == Some(&'>') {
                    chars.next();
                    out.push(Some("->".into()));
                } else if !matches!(c, '\'' | '"' | '`' | '*' | '-') {
                    out.push(None);
                }
            }
        }
        if !word.is_empty() {
            out.push(Some(word));
        }
    }
    out
}

fn is(t: &Tok, w: &str) -> bool {
    t.as_deref() == Some(w)
}

fn any(t: &Tok, ws: &[&str]) -> bool {
    t.as_deref().is_some_and(|x| ws.contains(&x))
}

/// Verbs of a move from one value to another.
#[rustfmt::skip]
const MOVE: &[&str] = &[
    "moved", "move", "moving", "switched", "switch", "switching", "migrated", "migrate", "migrating",
    "changed", "change", "changing", "went", "upgraded", "upgrade", "upgrading", "downgraded", "transitioned",
    "converted", "ported", "swapped", "shifted", "relocated", "transferred", "moves", "switches", "migrates",
];

/// Verbs of giving something up: "dropped A for B", "stopped using A".
#[rustfmt::skip]
const DROP: &[&str] = &[
    "dropped", "ditched", "abandoned", "retired", "removed", "decommissioned", "replaced", "swapped", "sold",
    "quit",
];

/// Verbs that "off" belongs to rather than to a move: "show off", "pay off".
#[rustfmt::skip]
const PHRASAL: &[&str] = &[
    "show", "showed", "showing", "pay", "paid", "take", "took", "set", "kick", "kicked", "log", "logged",
    "sign", "signed", "turn", "turned", "cut", "send", "sent", "see", "head", "headed", "dozed", "nod",
];

/// Words before a verb of change that make it a noun.
#[rustfmt::skip]
const NOUN_BEFORE: &[&str] = &[
    "a", "an", "the", "this", "that", "nice", "big", "small", "good", "great", "huge", "quick", "major",
    "minor", "real", "welcome", "any", "no", "some", "of", "for",
];

/// Words that end a value phrase.
#[rustfmt::skip]
const CUT: &[&str] = &[
    "to", "onto", "into", "for", "in", "on", "at", "since", "last", "this", "because", "after", "before",
    "when", "and", "but", "so", "as", "with", "by", "from", "now", "instead", "which", "that", "until", "we",
    "they", "it", "is", "was", "are", "were", "has", "have", "had", "be", "been", "off", "over", "back",
    "during", "about", "around", "->", "i", "he", "she", "you", "then", "both", "of", "rather", "than",
    "anymore", "earlier", "ago", "years", "months", "weeks", "yesterday", "today", "recently", "due",
];

/// Leading words skipped before a value: "from *the* old Jenkins box".
#[rustfmt::skip]
const LEAD: &[&str] = &[
    "the", "a", "an", "our", "my", "their", "its", "his", "her", "your", "using", "use", "uses", "on", "to",
    "old", "new", "being", "running", "run", "runs", "at", "in", "of", "over",
];

/// Words that say a sentence is a plan, not a change made.
#[rustfmt::skip]
const PLAN: &[&str] = &[
    "will", "plan", "plans", "planning", "planned", "should", "might", "may", "maybe", "consider",
    "considering", "propose", "proposed", "proposal", "want", "wants", "would", "could", "eventually",
    "someday", "if", "unless", "todo", "hoping", "hope", "thinking", "evaluate", "evaluating", "trial",
    "trialling", "trialing", "testing", "next", "soon",
];

/// A value phrase starting at `i`, up to 4 words, as content stems.
fn phrase_at(t: &[Tok], mut i: usize) -> Vec<String> {
    while i < t.len() && any(&t[i], LEAD) {
        i += 1;
    }
    let mut words = Vec::new();
    while i < t.len() && words.len() < 4 {
        match &t[i] {
            Some(w) if !CUT.contains(&w.as_str()) => words.push(w.clone()),
            _ => break,
        }
        i += 1;
    }
    stems(&words.join(" "))
}

/// A value phrase ending just before `end`, up to 3 words, as content stems.
fn phrase_before(t: &[Tok], end: usize) -> Vec<String> {
    let mut words = Vec::new();
    let mut i = end;
    while i > 0 && words.len() < 3 {
        i -= 1;
        match &t[i] {
            Some(w) if !CUT.contains(&w.as_str()) && !LEAD.contains(&w.as_str()) => words.push(w.clone()),
            _ => break,
        }
    }
    words.reverse();
    stems(&words.join(" "))
}

fn stems(s: &str) -> Vec<String> {
    let mut v = text::terms(s);
    v.retain(|w| !MARKER_STEMS.contains(&w.as_str()));
    v.dedup();
    v
}

/// "used to" as a past habit, not "got used to" (accustomed).
fn used_to(t: &[Tok], i: usize) -> bool {
    is(&t[i], "used")
        && is(t.get(i + 1).unwrap_or(&None), "to")
        && !(i > 0
            && any(
                &t[i - 1],
                &[
                    "get", "got", "getting", "gets", "be", "am", "is", "are", "was", "were", "been", "being",
                    "become", "became",
                ],
            ))
}

/// The clause (between boundaries) around position `i`.
fn clause(t: &[Tok], i: usize) -> std::ops::Range<usize> {
    let start = t[..i].iter().rposition(|x| x.is_none()).map_or(0, |p| p + 1);
    let end = t[i..].iter().position(|x| x.is_none()).map_or(t.len(), |p| i + p);
    start..end
}

fn planned(t: &[Tok], i: usize) -> bool {
    let r = clause(t, i);
    r.clone().any(|j| {
        // "may" is a plan after a subject ("we may move"), a month otherwise ("in May").
        let may = is(&t[j], "may")
            && j > 0
            && any(&t[j - 1], &["we", "i", "you", "they", "it", "he", "she", "might", "team"]);
        may || (!is(&t[j], "may") && any(&t[j], PLAN)) || t[j].as_deref().is_some_and(|w| w.ends_with("'ll"))
    })
}

/// Find `w` (one of `ws`) in t[from..to] (exclusive), within the clause.
fn find(t: &[Tok], from: usize, to: usize, ws: &[&str]) -> Option<usize> {
    (from..to.min(t.len())).take_while(|&j| t[j].is_some()).find(|&j| any(&t[j], ws))
}

/// What `text` says changed, if it states a change.
pub fn change(text: &str) -> Option<Change> {
    let t = toks(text);
    let mut c = Change::default();
    let mut found = false;
    for i in 0..t.len() {
        let Some(w) = t[i].as_deref() else { continue };
        let trigger = MOVE.contains(&w)
            || DROP.contains(&w)
            || matches!(
                w,
                "replace"
                    | "replaces"
                    | "superseded"
                    | "instead"
                    | "->"
                    | "longer"
                    | "stopped"
                    | "now"
                    | "currently"
                    | "nowadays"
                    | "used"
            );
        // "a nice change from the rush", "a big move": a noun, not a change made.
        let noun = i > 0 && any(&t[i - 1], NOUN_BEFORE);
        if !trigger || noun || planned(&t, i) {
            continue;
        }
        if MOVE.contains(&w) {
            // "moved staging from Heroku to Fly.io", "switched to pnpm from npm",
            // "migrated off Mongo onto Postgres", "moved staging to Fly.io".
            // "migrated off Mongo", "moved ledger off Heroku", not "went to a fair to show off".
            let from = find(&t, i + 1, i + 9, &["from"])
                .or_else(|| find(&t, i + 1, i + 6, &["off"]).filter(|&j| !any(&t[j - 1], PHRASAL)));
            let to = find(&t, i + 1, i + 12, &["to", "onto", "into"]);
            // "went to the gym" is no change: a move with neither side said is not one.
            if from.is_none() && (to.is_none() || matches!(w, "went" | "change" | "changed" | "changing")) {
                continue;
            }
            if let Some(f) = from {
                c.from.extend(phrase_at(&t, f + 1));
            }
            if let Some(x) = to {
                c.to.extend(phrase_at(&t, x + 1));
            }
            found = true;
        } else if w == "replaced" || w == "replace" || w == "replaces" || w == "superseded" {
            // "A was replaced by B" / "A has been replaced with B": A before.
            let passive =
                i > 0 && any(&t[i - 1], &["was", "were", "been", "got", "is", "are", "be", "being"]);
            let with = find(&t, i + 1, i + 8, &["with", "by"]);
            if passive {
                let start = (0..i)
                    .rev()
                    .find(|&j| {
                        !any(
                            &t[j],
                            &["was", "were", "been", "has", "have", "got", "is", "are", "be", "being"],
                        )
                    })
                    .map_or(0, |j| j + 1);
                c.from.extend(phrase_before(&t, start));
                if let Some(x) = with {
                    c.to.extend(phrase_at(&t, x + 1));
                }
            } else if let Some(x) = with {
                // "replaced A with B"
                c.from.extend(phrase_at(&t, i + 1));
                c.to.extend(phrase_at(&t, x + 1));
            } else {
                // "B replaced A"
                c.to.extend(phrase_before(&t, i));
                c.from.extend(phrase_at(&t, i + 1));
            }
            found = true;
        } else if DROP.contains(&w) {
            // "dropped A for B", "ditched A in favour of B", "removed A".
            let fav = find(&t, i + 1, i + 8, &["favour", "favor", "for"]);
            let from = phrase_at(&t, i + 1);
            if from.is_empty() {
                continue;
            }
            c.from.extend(from);
            if let Some(x) = fav {
                let x = if any(&t[x], &["favour", "favor"]) && is(t.get(x + 1).unwrap_or(&None), "of") {
                    x + 1
                } else {
                    x
                };
                c.to.extend(phrase_at(&t, x + 1));
            }
            found = true;
        } else if w == "instead" && is(t.get(i + 1).unwrap_or(&None), "of") {
            // "B instead of A"
            c.from.extend(phrase_at(&t, i + 2));
            c.to.extend(phrase_before(&t, i));
            found = true;
        } else if w == "->" {
            c.from.extend(phrase_before(&t, i));
            c.to.extend(phrase_at(&t, i + 1));
            found = true;
        } else if w == "longer" && i > 0 && is(&t[i - 1], "no") {
            // "no longer uses Jenkins", "staging no longer runs on Heroku".
            c.from.extend(phrase_at(&t, i + 1));
            found = true;
        } else if w == "stopped" && i + 1 < t.len() {
            c.from.extend(phrase_at(&t, i + 1));
            found = true;
        } else if w == "now" || w == "currently" || w == "nowadays" {
            // "staging now runs on Fly.io", "we're on Fly.io now": the new value
            // is what the clause says, past any marker.
            let before = phrase_before(&t, i);
            let after = phrase_at(&t, i + 1);
            c.to.extend(if after.is_empty() { before } else { after });
            found = true;
        } else if used_to(&t, i) {
            // "used to be on Heroku, now Fly.io": the old value, past the verb
            // ("be", "tag", "drive"); "now" adds the new.
            if t[i + 1..].iter().any(|x| any(x, &["now", "currently", "nowadays"])) {
                c.from.extend(phrase_at(&t, i + 3));
                found = true;
            }
        }
    }
    if !found {
        return None;
    }
    c.from.dedup();
    c.to.dedup();
    let (from, to): (HashSet<String>, HashSet<String>) =
        (c.from.iter().cloned().collect(), c.to.iter().cloned().collect());
    c.from.retain(|w| !to.contains(w));
    c.to.retain(|w| !from.contains(w));
    Some(c)
}

/// Words that put a memory in the past ("used to", "previously") and their
/// stems, which never count as a value or a subject.
#[rustfmt::skip]
const PAST: &[&str] = &[
    "previously", "formerly", "deprecated", "decommissioned", "retired", "anymore", "former",
];
#[rustfmt::skip]
const MARKER_STEMS: &[&str] = &[
    "previous", "former", "deprec", "decommiss", "retir", "anymor", "longer", "old", "now", "new", "switch",
    "move", "migrat", "replac", "chang", "instead", "drop", "ditch", "stop", "upgrad", "went", "back",
];

/// Whether `text` speaks only of a past state: a past marker and no sign of
/// what holds now.
pub fn past_only(text: &str) -> bool {
    let t = toks(text);
    let past = t.iter().enumerate().any(|(i, x)| {
        any(x, PAST)
            || (used_to(&t, i) && !planned(&t, i))
            || (is(x, "longer") && i > 0 && is(&t[i - 1], "no"))
            || (is(x, "until")
                && t[..i].iter().any(|p| any(p, &["was", "were", "ran", "lived", "had", "used", "worked"])))
            || (any(x, &["any", "no"]) && is(t.get(i + 1).unwrap_or(&None), "more"))
    });
    past && !current(&t)
}

/// A sign of the present: "now", "currently", "instead", a change to a value.
fn current(t: &[Tok]) -> bool {
    t.iter().enumerate().any(|(i, x)| {
        any(x, &["now", "currently", "nowadays", "instead", "today"])
            || (any(x, MOVE) && find(t, i + 1, i + 12, &["to", "onto", "into"]).is_some())
            || (is(x, "replaced") && find(t, i + 1, i + 8, &["with", "by"]).is_some())
            || (any(x, &["favour", "favor"]) && i > 0 && is(&t[i - 1], "in"))
    })
}

/// Whether a question asks about the past ("what did we use before pnpm?",
/// "where did staging run previously?") or about a change itself ("do we
/// still use Jenkins?", "when did we switch?"), rather than what holds now.
pub fn asks_past(query: &str) -> bool {
    let t = toks(query);
    t.iter().enumerate().any(|(i, x)| {
        any(
            x,
            &[
                "before",
                "previously",
                "previous",
                "formerly",
                "former",
                "originally",
                "original",
                "old",
                "older",
                "earlier",
                "prior",
                "past",
                "first",
                "did",
                "was",
                "were",
                "had",
                "still",
                "anymore",
                "ago",
                "last",
                "when",
                "until",
                "history",
                "change",
                "changed",
                "switch",
                "switched",
                "move",
                "moved",
                "migrate",
                "migrated",
                "replace",
                "replaced",
                "why",
            ],
        ) || (is(x, "used") && is(t.get(i + 1).unwrap_or(&None), "to"))
    })
}

fn day(at: i64) -> i64 {
    at.div_euclid(86_400)
}

/// Content stems of a memory that can name its subject: not a marker.
fn subject(text: &str) -> HashSet<String> {
    // A chat turn's speaker ("Jon: …") is not what it is about.
    let text = match text.split_once(": ") {
        Some((who, rest)) if !who.is_empty() && who.len() <= 30 && who.split_whitespace().count() == 1 => {
            rest
        }
        _ => text,
    };
    text::terms(text).into_iter().filter(|w| !MARKER_STEMS.contains(&w.as_str())).collect()
}

/// What `older` and `past_beside` read of a memory, worked out once.
pub struct Facts {
    id: i64,
    at: i64,
    change: Option<Change>,
    past: bool,
    subject: HashSet<String>,
    /// At most `SHORT` words: a note, not a chat turn that says "I used to"
    /// or "now" in passing. Only notes are read for changes.
    short: bool,
}

/// Words in a memory short enough for the weaker readings.
const SHORT: usize = 30;

impl Facts {
    pub fn of(m: &Memory) -> Self {
        Facts {
            id: m.id,
            at: m.created_at,
            change: change(&m.text),
            past: past_only(&m.text),
            subject: subject(&m.text),
            short: m.text.split_whitespace().count() <= SHORT,
        }
    }

    /// Whether this memory states a change, so it can make another one old.
    pub fn is_change(&self) -> bool {
        self.change.is_some()
    }
}

/// Whether `old` states what `new` says has changed: `new` is a change away
/// from a value `old` holds (and `old` doesn't hold the new value, nor come
/// from a later day), on the same subject; or `old` speaks only of the past
/// and `new` states a change on its subject.
pub fn older(old: &Memory, new: &Memory) -> bool {
    older_f(&Facts::of(old), &Facts::of(new))
}

pub fn older_f(old: &Facts, new: &Facts) -> bool {
    replaces(old, new) || {
        // Only about the past, beside a change on its subject: two words in
        // common, not one, as memories of one project all share its name.
        new.change.as_ref().is_some_and(|c| !c.to.iter().any(|w| old.subject.contains(w)))
            && old.id != new.id
            && old.short
            && new.short
            && old.past
            && !new.past
            && old.subject.intersection(&new.subject).count() >= 2
    }
}

/// The strong case of `older_f`: `new` is a change away from a value `old`
/// holds (all its words), and `old` doesn't hold the new value nor come from
/// a later day, on the same subject.
pub fn replaces(old: &Facts, new: &Facts) -> bool {
    if old.id == new.id {
        return false;
    }
    let Some(c) = new.change.as_ref().filter(|_| old.short && new.short) else { return false };
    let (o, n) = (&old.subject, &new.subject);
    let values: HashSet<&String> = c.from.iter().chain(&c.to).collect();
    // The subject both name, besides the values: "staging" in "staging runs
    // on Heroku" and "we moved staging from Heroku to Fly.io".
    let shared_subject = o.iter().any(|w| n.contains(w) && !values.contains(w));
    !c.from.is_empty()
        && c.from.iter().all(|w| o.contains(w))
        && !c.to.iter().any(|w| o.contains(w))
        && (old.past || day(old.at) <= day(new.at))
        && (shared_subject || same_kind(c))
}

/// Whether `old` should follow `new` in a reply about the present: `new`
/// makes it old (`older_f`), or `old` speaks only of the past and `new`, on
/// the same subject (two words in common), doesn't.
pub fn past_beside(old: &Facts, new: &Facts) -> bool {
    if older_f(old, new) {
        return true;
    }
    old.id != new.id
        && old.short
        && new.short
        && old.past
        && !new.past
        && old.subject.intersection(&new.subject).count() >= 2
}

/// Both sides of a change are tools of one kind ("npm" → "pnpm"), so any
/// memory naming the old one speaks of what changed.
fn same_kind(c: &Change) -> bool {
    let kinds = |side: &[String]| -> HashSet<usize> {
        side.iter().flat_map(|w| crate::glossary::categories_of(w)).collect()
    };
    let (a, b) = (kinds(&c.from), kinds(&c.to));
    !a.is_empty() && a.iter().any(|k| b.contains(k))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mem(id: i64, text: &str) -> Memory {
        Memory { id, text: text.into(), key: None, tags: vec![], created_at: 0 }
    }

    #[test]
    fn reads_changes() {
        let c = change("We moved staging from Heroku to Fly.io in March").unwrap();
        assert_eq!(c.from, vec!["heroku"]);
        assert_eq!(c.to, vec!["fli", "io"]);
        let c = change("Upgraded Node from 18 to 20").unwrap();
        assert_eq!((c.from, c.to), (vec!["18".to_string()], vec!["20".to_string()]));
        let c = change("Jenkins was replaced by GitHub Actions").unwrap();
        assert_eq!((c.from, c.to), (vec!["jenkin".to_string()], vec!["github".to_string(), "action".into()]));
        let c = change("We use pnpm instead of npm").unwrap();
        assert_eq!((c.from, c.to), (vec!["npm".to_string()], vec!["pnpm".to_string()]));
        assert!(change("We went to the gym").is_none());
        assert!(change("We plan to move staging from Heroku to Fly.io").is_none());
        assert!(change("Staging runs on Heroku").is_none());
        // Chat turns that only look like changes.
        assert!(change("The sunset painting was inspired by a vacation").is_none());
        assert!(change("Turtles are a nice change from the rush of life").is_none());
        assert!(change("I went to a fair to show off my studio").is_none());
        let c = change("Migrated ledger's prod DB off MySQL onto Aurora Postgres").unwrap();
        assert_eq!(c.from, vec!["mysql"]);
    }

    #[test]
    fn past_only_memories() {
        assert!(past_only("Staging used to run on Heroku"));
        assert!(past_only("We no longer use Jenkins"));
        assert!(past_only("The v1 API is deprecated"));
        assert!(!past_only("Staging used to run on Heroku; now it is on Fly.io"));
        assert!(!past_only("Staging runs on Fly.io"));
        assert!(!past_only("My son is 5 years old"));
        assert!(!past_only("It took her a few days to get used to the other dogs"));
    }

    #[test]
    fn past_questions() {
        assert!(asks_past("where did staging run before Fly?"));
        assert!(asks_past("what did we use before pnpm?"));
        assert!(!asks_past("where does staging run now?"));
        assert!(!asks_past("which package manager do we use?"));
    }

    #[test]
    fn old_states_against_changes() {
        let mv = mem(1, "We moved staging from Heroku to Fly.io in March");
        assert!(older(&mem(2, "Staging used to run on Heroku"), &mv));
        assert!(older(&mem(3, "Staging runs on Heroku"), &mv));
        assert!(!older(&mv, &mem(2, "Staging used to run on Heroku")));
        assert!(!older(&mem(4, "Production runs on AWS"), &mv));
        let sw = mem(5, "We switched from npm to pnpm");
        assert!(older(&mem(6, "The package manager is npm"), &sw));
        let q = mem(7, "We used to use Redis for the job queue, now Sidekiq uses Postgres");
        assert!(!older(&mem(8, "We use Redis for caching"), &q));
    }
}
