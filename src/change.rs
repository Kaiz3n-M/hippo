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
//!
//! With no change words at all, a later note naming another tool of the kind
//! the question asks about, in the same words ("CI runs on GitHub Actions
//! since June" after "CI runs on Jenkins"), may go first: `restates`.

use crate::day;
use crate::engine::Memory;
use crate::owner::Owner;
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
    /// What moved, where the memory says it apart from the values: "the
    /// receipt mailer" of "the receipt mailer moved off teasel".
    pub what: Vec<String>,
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
    "raised", "lowered", "increased", "decreased", "reduced", "bumped", "extended", "shortened",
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

/// What has to be done, not what was: "its input must be converted from
/// Windows-1252", "needs to be moved off barley".
fn bidden(t: &[Tok], i: usize) -> bool {
    let i = if i > 0 && is(&t[i - 1], "be") { i - 1 } else { i };
    let word = |back: usize| i.checked_sub(back).map(|j| &t[j]);
    word(1).is_some_and(|w| any(w, &["must", "can", "cannot", "can't", "shall"]))
        || word(1).is_some_and(|w| is(w, "to"))
            && word(2).is_some_and(|w| any(w, &["has", "have", "needs", "need", "had", "needed"]))
}

/// Verbs that end the name of what moved: "the cron on Pumpernickel runs …".
#[rustfmt::skip]
const DOES: &[&str] = &[
    "run", "runs", "ran", "live", "lives", "go", "goes", "use", "uses", "sit", "sits", "work", "works",
    "sends", "stays", "having", "listens", "keeps", "kept", "stores", "needs",
];

/// Who moved, where that says nothing of what: "the team moved from Jira".
const WHO: &[&str] = &["team", "everyone", "everybody", "company", "org", "organisation", "organization"];

/// Stems of words that say of what kind a thing is, not which one.
#[rustfmt::skip]
const KIND: &[&str] = &[
    "servic", "job", "api", "app", "server", "site", "page", "modul", "project", "worker", "tool", "system",
    "script", "environ", "cluster", "pipelin", "panel", "file", "data",
];

/// What a replacement whose values begin at `i` was for: "in the wishlist
/// service" of "we replaced MongoDB with Postgres in the wishlist service".
fn place(t: &[Tok], i: usize) -> Vec<String> {
    let end = clause(t, i).end;
    let of = |j: usize| any(&t[j], &["in", "for"]) && t.get(j + 1).is_some_and(|x| any(x, &["the", "our"]));
    (i..end).find(|&j| of(j)).map_or(vec![], |j| thing(t, j + 1, end))
}

/// The words from `i` that name a thing, up to `end`: "the ownership of the
/// ledger module" goes on past "of", "the cron on Pumpernickel" ends at "on".
fn thing(t: &[Tok], i: usize, end: usize) -> Vec<String> {
    let start = (i..end).find(|&j| !any(&t[j], LEAD)).unwrap_or(end);
    let ends = |w: &str| (CUT.contains(&w) && w != "of") || DOES.contains(&w);
    let words = t[start..end].iter().map_while(|w| w.as_deref().filter(|w| !ends(w)));
    let words = words.filter(|w| !WHO.contains(w));
    stems(&words.collect::<Vec<_>>().join(" "))
}

/// What the verb at `i` moved, the values beginning at `value`: named before
/// the verb, or between the verb and the value. Where the clause
/// begins with the verb ("…, having moved off teasel"), what the memory
/// begins with.
fn moved(t: &[Tok], i: usize, value: usize) -> Vec<String> {
    let mut before = thing(t, clause(t, i).start, i);
    if before.is_empty() && clause(t, i).all(|j| j >= i || any(&t[j], &["having", "was", "has", "been"])) {
        before = thing(t, 0, i);
    }
    before.extend(thing(t, i + 1, value));
    before
}

/// "took over", "has taken over".
fn takes_over(t: &[Tok], i: usize) -> bool {
    any(&t[i], &["take", "takes", "took", "taken", "taking"]) && t.get(i + 1).is_some_and(|x| is(x, "over"))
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
            || takes_over(&t, i)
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
        let noun = i > 0 && w != "longer" && any(&t[i - 1], NOUN_BEFORE);
        if !trigger || noun || planned(&t, i) || (MOVE.contains(&w) && bidden(&t, i)) {
            continue;
        }
        if takes_over(&t, i) {
            // "Rhys has taken over the send from Tamsin": who did it before.
            let Some(f) = find(&t, i + 2, i + 12, &["from"]) else { continue };
            c.from.extend(phrase_at(&t, f + 1).into_iter().take(2));
            c.what.extend(thing(&t, i + 2, f));
            let who = (0..i).rev().find(|&j| !any(&t[j], &["has", "have", "had", "is", "was", "will"]));
            c.to.extend(who.map_or(vec![], |j| phrase_before(&t, j + 1)));
            found = true;
        } else if w == "swapped"
            && let Some(x) = find(&t, i + 1, i + 7, &["for"])
        {
            c.from.extend(phrase_at(&t, i + 1));
            c.to.extend(phrase_at(&t, x + 1));
            c.what.extend(place(&t, x + 1));
            found = true;
        } else if MOVE.contains(&w) {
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
                c.what.extend(moved(&t, i, to.map_or(f, |x| x.min(f))));
            }
            if let Some(x) = to {
                c.to.extend(phrase_at(&t, x + 1));
                if from.is_none() {
                    c.what.extend(moved(&t, i, x));
                }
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
                c.what.extend(place(&t, x + 1));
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
            // "removed in 2024": when, not what.
            if t.get(i + 1).is_some_and(|x| any(x, &["in", "on", "at"])) {
                continue;
            }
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
            // "no longer uses Jenkins", "staging no longer runs on Heroku",
            // "no longer with Twilio".
            let with = t.get(i + 1).is_some_and(|x| any(x, &["with", "through", "via", "by"]));
            c.from.extend(phrase_at(&t, i + 1 + usize::from(with)));
            found = true;
        } else if w == "stopped" && i + 1 < t.len() {
            c.from.extend(phrase_at(&t, i + 1));
            found = true;
        } else if w == "now" || w == "currently" || w == "nowadays" {
            // "staging now runs on Fly.io", "we're on Fly.io now": the new value
            // is what the clause says, past any marker.
            if i > 0 && is(&t[i - 1], "from") && t.get(i + 1).is_some_and(|x| is(x, "on")) {
                continue;
            }
            let before = phrase_before(&t, i);
            let after = phrase_at(&t, i + 1);
            c.to.extend(if after.is_empty() { before } else { after });
            // "… in Backblaze now, not in S3".
            if let Some(j) = (i + 1..t.len()).find(|&j| is(&t[j], "not") && t[j - 1].is_none())
                && clause(&t, j).len() <= 5
            {
                c.from.extend(phrase_at(&t, j + 1));
            }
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
    // "from 30 to 90 days", "1 approval instead of 2": the numbers are the
    // values, the unit is in both.
    let number = |w: &String| w.chars().all(|x| x.is_ascii_digit() || x == '.');
    if c.from.iter().any(number) && c.to.iter().any(number) {
        c.from.retain(number);
        c.to.retain(number);
    }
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
    has_past(&t) && !current(&t)
}

/// Whether `text` holds a past marker at all, with or without a sign of
/// the present.
fn has_past(t: &[Tok]) -> bool {
    t.iter().enumerate().any(|(i, x)| {
        any(x, PAST)
            // "…, because the check used to wake people": why, not what was.
            || (used_to(t, i) && !planned(t, i) && !t[..i].iter().any(|p| is(p, "because")))
            || (is(x, "longer") && i > 0 && is(&t[i - 1], "no"))
            || (is(x, "until")
                && t[..i].iter().any(|p| any(p, &["was", "were", "ran", "lived", "had", "used", "worked"])))
            || (any(x, &["any", "no"]) && is(t.get(i + 1).unwrap_or(&None), "more"))
    })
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
    /// Any past marker, even beside a sign of the present.
    pastish: bool,
    subject: HashSet<String>,
    /// At most `SHORT` words: a note, not a chat turn that says "I used to"
    /// or "now" in passing. Only notes are read for changes.
    short: bool,
    /// Developer tools it names, as (category, stems of the name, whether
    /// the name counts on its own: "Zed" is also an everyday word).
    tools: Vec<(usize, Vec<String>, bool)>,
    /// What its first words name: "the session store" of "the session store
    /// uses Redis".
    head: Vec<String>,
    /// Its numbers, each with the stems beside it: 7000 after "port", 14
    /// before "days".
    numbers: Vec<(String, Vec<String>)>,
    /// Its content stems in order, markers left out.
    terms: Vec<String>,
    /// Whose fact it is: a change says nothing about another's.
    owner: Owner,
    /// The stems of the owners it names.
    names: HashSet<String>,
}

/// Words in a memory short enough for the weaker readings.
const SHORT: usize = 30;

impl Facts {
    /// `ns`: the store the memory is in.
    pub fn of(m: &Memory, ns: &str) -> Self {
        let owner = Owner::of(&m.text, ns);
        Facts {
            names: owner.stems(),
            owner,
            id: m.id,
            at: m.created_at,
            change: change(&m.text),
            past: past_only(&m.text),
            pastish: has_past(&toks(&m.text)),
            subject: subject(&m.text),
            head: thing(&toks(&m.text), 0, clause(&toks(&m.text), 0).end),
            numbers: numbers(&m.text),
            short: m.text.split_whitespace().count() <= SHORT,
            tools: crate::glossary::tools_in(&m.text)
                .into_iter()
                .map(|(c, name, counts)| (c, text::terms(name), counts))
                .collect(),
            terms: text::terms(&m.text).into_iter().filter(|w| !MARKER_STEMS.contains(&w.as_str())).collect(),
        }
    }

    /// Whether this memory states a change, so it can make another one old.
    pub fn is_change(&self) -> bool {
        self.change.is_some()
    }
}

/// Whether `old` states what `new` says has changed: `new` is a change away
/// from a value `old` holds (and `old` doesn't hold the new value, nor come
/// from a later day), on the same subject of the same owner; or `old` speaks only of the past
/// and `new` states a change on its subject.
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
            && on_subject(old, new)
    }
}

/// What the readings that name no value need: one owner, and two words in
/// common besides its name ("Kestrel Hale's father retired" is not about
/// where Kestrel Hale lives).
fn on_subject(old: &Facts, new: &Facts) -> bool {
    old.subject.intersection(&new.subject).filter(|w| !old.names.contains(*w)).count() >= 2
        && old.owner.same(&new.owner, &[])
}

/// The numbers of a text, each with the stems of the words beside it.
fn numbers(text: &str) -> Vec<(String, Vec<String>)> {
    let t = toks(text);
    let digits = |w: &str| w.chars().all(|c| c.is_ascii_digit() || c == '.');
    let beside = |j: Option<usize>| {
        j.and_then(|j| t.get(j)?.as_deref()).filter(|w| !digits(w) && !CUT.contains(w)).map(stems)
    };
    (0..t.len())
        .filter_map(|i| {
            let w = t[i].as_deref().filter(|w| digits(w))?;
            let near = [beside(i.checked_sub(1)), beside(Some(i + 1))];
            Some((w.to_string(), near.into_iter().flatten().flatten().collect()))
        })
        .collect()
}

/// `new` gives a new value and doesn't say the old one: "the session store
/// was migrated to Valkey", "the gateway now keeps its logs for 60 days".
/// `old` is outdated by it where both begin with the same thing, and name
/// another tool of one kind, or another number of one unit.
fn given_anew(old: &Facts, new: &Facts) -> bool {
    let Some(c) = new.change.as_ref().filter(|c| c.from.is_empty() && !c.to.is_empty()) else { return false };
    // It doesn't name what it ends, so only what was saved before it can be that.
    if (new.at, new.id) <= (old.at, old.id) || new.past || new.pastish {
        return false;
    }
    if old.change.is_some() || old.head.is_empty() {
        return false;
    }
    let what = if c.what.is_empty() { &new.head } else { &c.what };
    let same: HashSet<&String> = what.iter().collect();
    if same != old.head.iter().collect() || old.head.iter().all(|w| old.names.contains(w)) {
        return false;
    }
    let tool = old.tools.iter().any(|(k, ot, oc)| {
        !new.tools.iter().any(|(_, nt, _)| nt == ot)
            && new
                .tools
                .iter()
                .any(|(nk, nt, nc)| nk == k && (*oc || *nc) && !old.tools.iter().any(|(_, x, _)| x == nt))
    });
    let number = match (&old.numbers[..], &new.numbers[..]) {
        ([(a, x)], [(b, y)]) => a != b && x.iter().any(|w| y.contains(w)),
        _ => false,
    };
    tool || number
}

/// The strong case of `older_f`: `new` is a change away from a value `old`
/// holds (all its words), and `old` doesn't hold the new value nor come from
/// a later day, on the same subject.
pub fn replaces(old: &Facts, new: &Facts) -> bool {
    if old.id == new.id {
        return false;
    }
    let in_order = old.past || old.at <= new.at || day::of(old.at) <= day::of(new.at);
    if old.short && new.short && in_order && given_anew(old, new) && old.owner.same(&new.owner, &[]) {
        return true;
    }
    let Some(c) = new.change.as_ref().filter(|_| old.short && new.short) else { return false };
    let (o, n) = (&old.subject, &new.subject);
    let values: HashSet<&String> = c.from.iter().chain(&c.to).collect();
    // The subject both name, besides the values: "staging" in "staging runs
    // on Heroku" and "we moved staging from Heroku to Fly.io".
    // Where the change says what moved, only that: "the planner runs on teasel"
    // stays when "the receipt mailer moved off teasel". An owner's name says
    // whose, not what.
    let mut what: Vec<&String> =
        c.what.iter().filter(|w| !new.names.contains(*w) && !values.contains(w)).collect();
    // "The order service" is not "the wishlist service".
    if what.iter().any(|w| !KIND.contains(&w.as_str())) {
        what.retain(|w| !KIND.contains(&w.as_str()));
    }
    // Two hosts say nothing of what moved from one to the other: "the image
    // resizer runs on Heroku" stays when "the admin panel moved from Heroku
    // to Fly.io".
    let shared_subject = match what.is_empty() {
        true => same_kind(c) || o.iter().any(|w| n.contains(w) && !values.contains(w)),
        false => what.into_iter().any(|w| o.contains(w)),
    };
    !c.from.is_empty()
        && c.from.iter().all(|w| o.contains(w))
        && !c.to.iter().any(|w| o.contains(w))
        && shared_subject
        && old.owner.same(&new.owner, &c.from.iter().chain(&c.to).collect::<Vec<_>>())
        && in_order
}

/// Whether `old` should follow `new` in a reply about the present: `new`
/// makes it old (`older_f`), or `old` speaks only of the past and `new`, on
/// the same subject (two words in common), doesn't.
pub fn past_beside(old: &Facts, new: &Facts) -> bool {
    if older_f(old, new) {
        return true;
    }
    old.id != new.id && old.short && new.short && old.past && !new.past && on_subject(old, new)
}

/// Whether `new`, a note saved after `old`, gives another tool of the kind
/// `old` names, with no change words: "CI runs on GitHub Actions since June"
/// after "CI runs on Jenkins". `query` is the question's stems, without the
/// names of the namespaces searched.
///
/// - Both are notes. `old` states no change (a change names its own values,
///   and `replaces` reads it); `new` none away from a value (one that does
///   and doesn't match `old` is about something else: "we used to use Redis
///   for the job queue" beside "we use Redis for caching") and no past at
///   all ("owner was Ravi until he moved").
/// - Each names a tool of one kind that the other doesn't (Jenkins, GitHub
///   Actions: `glossary`), and the question asks about that kind: a word of
///   its description ("CI", "package manager", "editor").
/// - `new` says again every word that leads up to the tool in `old`, two
///   or more ("CI runs on" Jenkins): memories of one project or person all
///   share its name ("Developer's shell is fish" beside "Developer's
///   terminal is WezTerm"). Or `new` says "now", or `old` speaks only of
///   the past.
/// - Nothing only `old` says is in the question: "where does the API
///   deploy?" keeps "the API deploys to Fly.io" first, whatever was saved
///   later.
///
/// `new` must be the later one (saved later, or in the same second with a
/// later id), unless `old` speaks only of the past.
pub fn restates(old: &Facts, new: &Facts, query: &HashSet<String>) -> bool {
    if old.id == new.id || !old.short || !new.short || new.past || new.pastish || old.change.is_some() {
        return false;
    }
    if new.change.as_ref().is_some_and(|c| !c.from.is_empty()) {
        return false;
    }
    if !old.past && (new.at, new.id) <= (old.at, old.id) {
        return false;
    }
    let (o, n) = (&old.subject, &new.subject);
    if o.iter().any(|w| !n.contains(w) && query.contains(w)) {
        return false;
    }
    // A tool each names that the other doesn't, of a kind the question asks
    // about; an everyday word ("Zed") counts beside a tool of its kind that
    // is no such word.
    let asked = |k: usize| text::terms(crate::glossary::category(k)).iter().any(|w| query.contains(w));
    let conflict = old.tools.iter().any(|(k, ot, oc)| {
        !new.tools.iter().any(|(_, nt, _)| nt == ot)
            && new
                .tools
                .iter()
                .any(|(nk, nt, nc)| nk == k && (*oc || *nc) && !old.tools.iter().any(|(_, x, _)| x == nt))
            && asked(*k)
    });
    let tools: Vec<&String> = old.tools.iter().chain(&new.tools).flat_map(|(_, t, _)| t).collect();
    if !conflict || !old.owner.same(&new.owner, &tools) {
        return false;
    }
    if new.change.is_some() || old.past {
        return true;
    }
    // What leads up to the tool in `old` ("CI runs on" Jenkins), two words
    // or more, all said again in `new`.
    let tool_stems: HashSet<&String> = tools.into_iter().collect();
    let frame: Vec<&String> = old.terms.iter().take_while(|w| !tool_stems.contains(w)).collect();
    frame.len() >= 2 && frame.iter().all(|w| n.contains(*w))
}

/// The stems a question is matched on by `restates`: its subject words,
/// without the names of the namespaces searched.
pub fn query_stems(query: &str, nss: &[&str]) -> HashSet<String> {
    let names: HashSet<String> = nss.iter().flat_map(|ns| text::terms(ns)).collect();
    subject(query).into_iter().filter(|w| !names.contains(w)).collect()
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

    fn older(old: &Memory, new: &Memory) -> bool {
        older_f(&Facts::of(old, "d"), &Facts::of(new, "d"))
    }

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

    #[test]
    fn a_change_is_about_what_moved() {
        let old = |o: &str, n: &str| older(&mem(1, o), &mem(2, n));
        let mailer = "The rider receipt mailer runs on the machine burdock, having moved off teasel.";
        assert!(!old("The nightly planner job runs on teasel (from ops/hosts.md)", mailer));
        assert!(!old("teasel's hosting contract runs out on 31 January.", mailer));
        assert!(old("The receipt mailer runs on teasel", mailer));
        let cron = "The backfill cron on Pumpernickel runs every Wednesday at 03:00, moved from Tuesdays \
                    because the monthly maintenance reboot on the first Tuesday collided with it.";
        let reboot = "Pumpernickel is rebooted for maintenance on the first Tuesday of every month at 03:00.";
        assert!(!old(reboot, cron));
        assert!(old("The backfill cron runs on Tuesday at 03:00", cron));
        let previews = "The sound archive waveform preview job has been moved off barley and runs on teasel";
        assert!(old("The sound archive previews are generated on the host barley.", previews));
        let alarm = "The sound archive disk-space alarm waits for 92 percent, because the nightly checksum \
                     run briefly reaches the high eighties and used to wake people";
        assert!(!old(alarm, previews));
        // What has to be done is no change.
        assert!(!old(
            "The lab's CSV export is Windows-1252, not UTF-8, so it must be converted before parsing.",
            "The lab importer should not be simplified, because its input must be converted from \
             Windows-1252 before parsing."
        ));
        let signoff = "Osei has taken over the final release sign-off from Maren";
        assert!(!old(
            "The team decided against Maren's proposed uptime check (recorded in the notes)",
            signoff
        ));
        assert!(old("Maren gives the final sign-off on each release", signoff));
        let search = "Catalogue search moved from Bramble to Teasel because Bramble was short of memory.";
        assert!(old("SEARCH_URL points at bramble, the box running the catalogue search", search));
    }

    #[test]
    fn a_change_is_about_its_owner() {
        let f = |id: i64, ns: &str, text: &str| Facts::of(&mem(id, text), ns);
        let sensors =
            "Sensors transmit over LoRaWAN every 15 minutes, and the readings land on an MQTT broker.";
        let flintdock = "Flintdock moved from MQTT to CoAP over DTLS in February 2026 to cut radio airtime by \
                         roughly 40 percent on the sensor links.";
        assert!(!past_beside(&f(1, "mosswork", sensors), &f(2, "global", flintdock)));
        assert!(!past_beside(&f(1, "global", sensors), &f(2, "global", flintdock)));
        assert!(older_f(&f(1, "flintdock", sensors), &f(2, "flintdock", flintdock)));
        // Two projects of one kind, and words one owner's name lends.
        assert!(!older_f(
            &f(1, "global", "Orbit uses npm"),
            &f(2, "global", "atlas switched from npm to pnpm")
        ));
        let father = f(1, "global", "Kestrel Hale's father retired in September");
        assert!(!past_beside(&father, &f(2, "global", "Kestrel Hale moved to a flat in May")));
        // When, not what.
        assert!(change("A mole was removed in 2024").is_none());
        // A later note about another project, with no change words.
        let q = query_stems("what's our CI?", &[]);
        let ci = f(1, "orbit", "CI runs on Jenkins");
        assert!(restates(&ci, &f(2, "orbit", "CI runs on GitHub Actions since June"), &q));
        assert!(!restates(&ci, &f(2, "global", "Tidewater CI runs on GitHub Actions since June"), &q));
    }

    fn at(id: i64, text: &str, created_at: i64) -> Facts {
        Facts::of(&Memory { id, text: text.into(), key: None, tags: vec![], created_at }, "ledger")
    }

    #[test]
    fn later_tools_of_a_kind() {
        let q = |s: &str| query_stems(s, &["ledger"]);
        let old = at(1, "CI runs on Jenkins", 100);
        let new = at(2, "CI runs on GitHub Actions since June", 200);
        assert!(restates(&old, &new, &q("what's our CI?")));
        // Saved earlier: the order stays the reranker's.
        assert!(!restates(&new, &old, &q("what's our CI?")));
        assert!(!restates(&at(3, "CI runs on Jenkins", 300), &new, &q("what's our CI?")));
        // The question names what only the older one says.
        let api = at(4, "The API deploys to Fly.io", 100);
        let web = at(5, "The web app deploys to Vercel", 200);
        assert!(!restates(&api, &web, &q("where does the API deploy?")));
        // A change away from another value is about something else.
        let cache = at(6, "We use Redis for caching", 100);
        let queue = at(7, "We used to use Redis for the job queue; now jobs go through Postgres", 200);
        assert!(!restates(&cache, &queue, &q("what do we use for caching?")));
        // Not tools of one kind, or no tool at all.
        assert!(!restates(&at(8, "CI runs on Jenkins", 100), &at(9, "CI runs in Docker", 200), &q("CI?")));
        // The question asks about another kind than the tools'.
        assert!(!restates(&old, &new, &q("who set up the runners?")));
        // Different words lead up to the tools: two true facts.
        let dag = at(19, "Tidewater's orchestration runs on Dagster", 100);
        let dbt = at(20, "Tidewater's transformations are dbt models; run them with `dbt build`", 200);
        assert!(!restates(&dag, &dbt, &q("which scheduler runs our pipeline?")));
        let term = at(17, "Developer's terminal emulator is WezTerm with the Iosevka font", 100);
        let shell = at(18, "Developer's shell is fish with the Starship prompt", 200);
        assert!(!restates(&term, &shell, &q("what is my shell?")));
        assert!(!restates(&at(10, "User is vegetarian", 100), &at(11, "User is vegan", 200), &q("diet?")));
        // A newer note that speaks of the past doesn't go first.
        let was = at(12, "CI was GitHub Actions until the outage", 200);
        assert!(!restates(&old, &was, &q("what's our CI?")));
        // One only about the past gives way whatever the dates.
        let gone = at(13, "User doesn't use VS Code anymore", 100);
        assert!(restates(&gone, &at(14, "User codes in Zed", 50), &q("what's my editor?")));
        // "now" with no subject in common: "atlas uses npm", "We're on pnpm now".
        assert!(restates(
            &at(15, "atlas uses npm; CI runs `npm ci`", 100),
            &at(16, "We're on pnpm now", 200),
            &q("package manager?")
        ));
    }

    /// Two things on one host, one of them moves: the note on the other holds.
    #[test]
    fn a_change_marks_only_what_moved() {
        let marks = |old: &str, new: &str| older(&mem(1, old), &mem(2, new));
        let moved = "We moved the admin panel from Hetzner to Render";
        assert!(!marks("The image resizer runs on Hetzner", moved));
        assert!(marks("The admin panel runs on Hetzner", moved));
        assert!(!marks(
            "Product images are stored in S3",
            "The nightly backups moved from S3 to Backblaze B2"
        ));
        let replaced = "We replaced MongoDB with Postgres in the wishlist service";
        assert!(!marks("The order service keeps its data in MongoDB", replaced));
        assert!(marks("The wishlist service keeps its data in MongoDB", replaced));
        // Nobody says what moved, or only who did.
        assert!(marks("We use npm", "Switched from npm to pnpm"));
        assert!(marks("We track work in Jira", "The team moved from Jira to Linear for tracking work"));
    }

    #[test]
    fn a_change_that_does_not_name_the_old_value() {
        let marks = |old: &str, new: &str| older(&mem(1, old), &mem(2, new));
        let port = "The billing service listens on port 7000";
        assert!(marks(port, "The billing service moved to port 5000"));
        assert!(!marks(port, "The audit service moved to port 5000"));
        assert!(!marks(port, "The billing service now keeps its logs for 60 days"));
        assert!(marks("The session store uses Redis", "The session store was migrated to Valkey"));
        assert!(!marks("The job queue uses Redis", "The session store was migrated to Valkey"));
        // Another kind of tool.
        assert!(!marks("The docs site uses npm", "The docs site now runs on Vercel"));
        // Saved after it: back to what was.
        let (now, back) = ("The docs site now runs on Vercel", "The docs site runs on Netlify");
        assert!(older(&mem(1, back), &mem(2, now)) && !older(&mem(2, back), &mem(1, now)));
    }

    #[test]
    fn reads_numbers_and_what_is_no_longer_so() {
        let of = |s: &str| change(s).map(|c| (c.from.join(" "), c.to.join(" "))).unwrap();
        let is = |a: &str, b: &str| (a.to_string(), b.to_string());
        assert_eq!(of("Log retention was raised from 30 to 90 days"), is("30", "90"));
        assert_eq!(of("We swapped Jest for Vitest in the backend"), is("jest", "vitest"));
        assert_eq!(of("From now on the receiver uses 3001 instead of 3000"), is("3000", "3001"));
        assert_eq!(of("We keep images in Cloudinary now, not in S3").0, "s3");
        assert_eq!(of("We send SMS with Plivo now, no longer with Twilio").0, "twilio");
    }

    /// Not a test: every mark and move between two memories one recall could
    /// show together, for `eval/marks`. HIPPO_MARKS_IN: a bench set, or
    /// `{"pairs": [{id, old, new, old_ns, new_ns, …}]}`; HIPPO_MARKS_OUT: JSON lines.
    #[test]
    #[ignore = "a measurement: see eval/marks/README.md"]
    fn every_mark() {
        use serde_json::{Value, json};
        use std::io::Write;
        let read = std::env::var("HIPPO_MARKS_IN").expect("HIPPO_MARKS_IN");
        let d: Value = serde_json::from_str(&std::fs::read_to_string(read).unwrap()).unwrap();
        let mut out = std::fs::File::create(std::env::var("HIPPO_MARKS_OUT").unwrap()).unwrap();
        // The widest question there is: every kind of tool.
        let asked: HashSet<String> = (0..)
            .map(crate::glossary::category)
            .take_while(|c| !c.is_empty())
            .flat_map(text::terms)
            .collect();
        let s = |v: &Value, k: &str| v[k].as_str().unwrap_or_default().to_string();
        let fact = |id: i64, text: String, ns: &str| Facts::of(&mem(id, &text), ns);
        let kind = |o: &Facts, n: &Facts| {
            if older_f(o, n) {
                Some("mark")
            } else if past_beside(o, n) {
                Some("past")
            } else {
                restates(o, n, &asked).then_some("restates")
            }
        };
        for p in d["pairs"].as_array().into_iter().flatten() {
            let old = fact(1, s(p, "old"), &s(p, "old_ns"));
            let new = fact(2, s(p, "new"), &s(p, "new_ns"));
            writeln!(out, "{}", json!({"id": p["id"], "kind": kind(&old, &new)})).unwrap();
        }
        let ms: Vec<(String, String, String, Facts)> = (d["memories"].as_array().into_iter().flatten())
            .enumerate()
            .map(|(i, m)| {
                let (id, text, ns) = (s(m, "id"), s(m, "text"), s(m, "namespace"));
                let f = fact(i as i64, text.clone(), &ns);
                (id, text, ns, f)
            })
            .collect();
        let global = crate::mcp::GLOBAL;
        for (oid, ot, ons, o) in &ms {
            for (nid, nt, nns, n) in &ms {
                let read = n.change.is_some() || o.past || !(o.tools.is_empty() || n.tools.is_empty());
                if oid == nid || !read || (ons != nns && ons != global && nns != global) {
                    continue;
                }
                if let Some(k) = kind(o, n) {
                    let row = json!({"kind": k, "old_id": oid, "new_id": nid, "old_ns": ons, "new_ns": nns, "old": ot, "new": nt});
                    writeln!(out, "{row}").unwrap();
                }
            }
        }
    }

    #[test]
    fn no_longer_is_a_change() {
        let c = change("Kestrel's firmware builds no longer run on a Mac mini").unwrap();
        assert_eq!((c.from, c.to), (stems("Mac mini"), vec![]));
        assert_eq!(change("The longer cable is in the drawer"), None);
        assert_eq!(change("There is no change in the plan"), None);
    }

    #[test]
    fn who_took_over_from_whom() {
        let c =
            change("Rhys has taken over the recall SMS send from Tamsin and is nervous about it.").unwrap();
        assert_eq!((c.from, c.to), (stems("Tamsin"), stems("Rhys")));
        let c = change("Petra took over from Rasmus on Fridays").unwrap();
        assert_eq!((c.from, c.to), (stems("Rasmus"), stems("Petra")));
        assert_eq!(change("The job took over an hour"), None);
        assert_eq!(change("Rhys would like to take over the send from Tamsin"), None);
    }
}
