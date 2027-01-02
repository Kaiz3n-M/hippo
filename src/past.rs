//! What a memory replaced, what has ended, and what must not be replaced.
//!
//! A new value under a key takes the old one out of every reply. Asked "who
//! was our contact before?", an agent then found only the present one. So
//! `recall` says beside a memory what stood in its place, up to which day;
//! a memory past its `expires` date can be found again, marked as ended; and
//! a key alone replaces nothing when the new text is only a plan, or speaks of
//! another person's weekday or another absence (`beside`).
//!
//! Fixed patterns, no model.

use crate::engine::{Engine, Memory};
use crate::named::mentioned;
use crate::{inject, playbook, text};
use anyhow::Result;
use regex::Regex;
use rusqlite::params;
use std::collections::{BTreeSet, HashMap};
use std::sync::OnceLock;

/// Characters up to which a reply quotes an old memory; a longer one is named.
const QUOTED: usize = 200;
/// Memories a reply quotes behind one, the latest.
const BEHIND: usize = 2;

fn re(cell: &'static OnceLock<Regex>, s: &str) -> &'static Regex {
    cell.get_or_init(|| Regex::new(s).expect("a valid pattern"))
}

/// What each of `mems` replaced: `before 2026-06-05: "…"`. Not a text of
/// which the new one says every word (it was only added to), nor one that
/// belonged to a session.
pub fn before(e: &Engine, mems: &[&Memory]) -> Result<HashMap<i64, String>> {
    let mut q = e.conn().prepare_cached(
        "WITH RECURSIVE old(id, depth) AS (
             SELECT id, 1 FROM memories WHERE superseded_by = ?1
             UNION SELECT m.id, depth + 1 FROM memories m JOIN old ON m.superseded_by = old.id WHERE depth < 4)
         SELECT m.text, m.key, n.created_at, m.created_at, m.id FROM old CROSS JOIN memories m ON m.id = old.id
             CROSS JOIN memories n ON n.id = m.superseded_by
         WHERE m.session IS NULL ORDER BY m.created_at DESC, m.id DESC LIMIT 8",
    )?;
    let mut found = HashMap::new();
    for m in mems.iter().filter(|m| !playbook::is_memory(m)) {
        let rows = q.query_map(params![m.id], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, Option<String>>(1)?,
                r.get::<_, i64>(2)?,
                r.get::<_, i64>(3)?,
                r.get::<_, i64>(4)?,
            ))
        })?;
        let mut said: BTreeSet<String> = text::terms(&m.text).into_iter().collect();
        let mut out = Vec::new();
        for (old, key, until, from, id) in rows.collect::<rusqlite::Result<Vec<_>>>()? {
            let terms: BTreeSet<String> = text::terms(&old).into_iter().collect();
            // Put right within the day: a slip, not something that was so.
            if playbook::is(key.as_deref(), &old)
                || terms.is_subset(&said)
                || until - from < 43_200
                || inject::flag(&old).or_else(|| inject::key(key.as_deref())).is_some()
            {
                continue;
            }
            let old = Memory { id, text: old, key, tags: vec![], created_at: from };
            out.push(format!("before {}: {}", crate::mcp::date(until), mentioned(&old, QUOTED)));
            said.extend(terms);
            if out.len() == BEHIND {
                break;
            }
        }
        if !out.is_empty() {
            found.insert(m.id, out.join("; "));
        }
    }
    Ok(found)
}

/// `notes` with those of `before` behind them.
pub fn add(notes: &mut HashMap<i64, String>, before: &HashMap<i64, String>, mems: &[&Memory]) {
    for (id, s) in mems.iter().filter_map(|m| before.get_key_value(&m.id)) {
        notes.entry(*id).and_modify(|x| *x = format!("{x}; {s}")).or_insert_with(|| s.clone());
    }
}

const DAYS: &str = r"(?i)\b(mon|tues|wednes|thurs|fri|satur|sun)days?\b";
const MONTHS: &str = "january|february|march|april|may|june|july|august|september|october|november|december";

/// Whether `t` only says what may come: a proposal, an idea, a wish.
pub fn is_plan(t: &str) -> bool {
    static R: OnceLock<Regex> = OnceLock::new();
    re(
        &R,
        r"(?ix)\b(?: propos(?:e|es|ed|al|als|ing) | suggest(?:s|ed|ion|ing)? | consider(?:s|ed|ing)? | thinking\ (?:about|of)
        | (?:would|might|may|could)\ (?:like|want|move|switch|become|be|go|take|replace) | wants?\ to | wanted\ to | wish(?:es)?
        | plan(?:s|ning)?\ to\ [a-z]\w* | (?:an|the|only\ an)\ idea | sketch(?:ed)? | in\ principle | under\ discussion | if\ (?:it\ is\ )?approved
        | nobody\ has | not\ (?:yet\ )?(?:decided|agreed|approved|built|booked|started|done) )\b",
    )
    .is_match(t)
        || only_asked(t)
}

/// Whether `t` says that somebody asked for something, and not that it is so.
/// "Priya requested that the release be on Thursdays" leaves open whether it
/// is, so nothing goes for it. Only a word that makes a rule of the request
/// says that it holds: "The bank has asked for the summary only once a quarter".
fn only_asked(t: &str) -> bool {
    static ASKED: OnceLock<Regex> = OnceLock::new();
    static OPEN: OnceLock<Regex> = OnceLock::new();
    static RULE: OnceLock<Regex> = OnceLock::new();
    let Some(asked) = re(&ASKED, r"(?i)\b(?:requested|asked for)\b").find(t) else {
        return false;
    };
    // Said to be open, or refused, whatever else is said.
    let open = r"(?ix)\b(?: undecided | pending | awaiting | waiting\ for | still\ open | to\ be\ (?:decided|agreed|approved|confirmed)
        | no\ (?:decision|answer|reply)(?:\ yet)? | planned | told\ no | (?:nothing|never|nor|neither)\ (?:\w+\ )?(?:decided|agreed|approved|promised)
        | (?:has|have|needs?|must)\ (?:still\ )?(?:to\ )?(?:agree|decide|approve|confirm|sign) | (?:will|to)\ (?:ask|check|discuss)
        | thinks?\ about | (?:would|will|do|does|did)\ not\ (?:agree|want|do) | rather\ not | not\ sure
        | refused | declined | denied | rejected | turned\ down | said\ no | put\ off | deferred | on\ hold | backlog | wish\ list )\b";
    let rule = r"(?ix)(?:^|\s)(?: only\ (?:once|twice|every|on|in|at|when|where) | always | never | every | each | once | twice | from\ now\ on )\b";
    re(&OPEN, open).is_match(t) || !re(&RULE, rule).is_match(&t[asked.end()..])
}

/// Whether `t` says itself that something changed.
fn says_change(t: &str) -> bool {
    static R: OnceLock<Regex> = OnceLock::new();
    re(
        &R,
        r"(?i)\b(?:now|no longer|not anymore|instead|moved|moves|changed|changes|switched|(?:took|taken|takes|taking) over|from now on|replac\w+|shifted|postponed|rescheduled|extended|shortened|brought forward|new dates?|as of)\b",
    )
    .is_match(t)
}

fn weekdays(t: &str) -> BTreeSet<String> {
    static R: OnceLock<Regex> = OnceLock::new();
    re(&R, DAYS).captures_iter(t).map(|c| c[1].to_lowercase()).collect()
}

/// Dates as words: month names, and the numbers and "last week" beside them.
fn dates(t: &str) -> BTreeSet<String> {
    static R: OnceLock<Regex> = OnceLock::new();
    static ISO: OnceLock<Regex> = OnceLock::new();
    let r = R.get_or_init(|| {
        Regex::new(&format!(
            r"(?ix)(?:\b(early|mid|late|start\ of|end\ of|(?:first|second|third|fourth|last)(?:\ \w+)?\ weeks?\ (?:of|in))[\s-]+)?
              (?:\b(\d{{1,2}})(?:st|nd|rd|th)?\s+(?:of\s+)?)?\b({MONTHS})\b(?:\s+(\d{{1,2}})\b)?"
        ))
        .expect("a valid pattern")
    });
    let mut out: BTreeSet<String> = r
        .captures_iter(t)
        // "it may move": a month has a capital, or a number beside it.
        .filter(|c| c[3].starts_with(char::is_uppercase))
        .map(|c| {
            let part = |i: usize| c.get(i).map_or(String::new(), |m| m.as_str().to_lowercase());
            format!("{} {}{} {}", part(1), part(2), part(4), part(3)).trim().to_string()
        })
        .collect();
    out.extend(re(&ISO, r"\b\d{4}-\d{2}-\d{2}\b").find_iter(t).map(|m| m.as_str().to_string()));
    out
}

fn away(t: &str) -> bool {
    static R: OnceLock<Regex> = OnceLock::new();
    re(
        &R,
        r"(?i)\b(?:on leave|leave|holidays?|vacation|day off|days off|week off|weeks off|is off|away|absent|out of (?:the )?office|conference|parental|sick|sabbatical|travell?ing|unavailable|not (?:be )?(?:available|reachable))\b",
    )
    .is_match(t)
}

/// Words with a capital that can be a name.
pub fn names(t: &str) -> BTreeSet<String> {
    static R: OnceLock<Regex> = OnceLock::new();
    static NOT: OnceLock<Regex> = OnceLock::new();
    let not = NOT.get_or_init(|| {
        Regex::new(&format!(
            r"(?i)^(?:the|a|an|on|in|for|user|users|team|decision|every|each|all|at|from|since|until|when|if|it|we|our|this|that|only|new|{MONTHS}|\w+days?)$"
        ))
        .expect("a valid pattern")
    });
    re(&R, r"\b[A-Z][a-z]+\b")
        .find_iter(t)
        .map(|m| m.as_str().to_string())
        .filter(|w| !not.is_match(w))
        .collect()
}

/// Whether an older note is likely about the very thing `new` says, so that a
/// save should ask which of them holds: a quarter of the words of the shorter
/// one are in the other. Of 480 notes named to an agent before this was
/// asked, 351 were about something else (eval/save); a quarter of those pass.
/// A text that says itself that something changed needs one word in common.
pub fn alike(old: &str, new: &str) -> bool {
    let set = |t: &str| text::terms(t).into_iter().collect::<BTreeSet<String>>();
    let (a, b) = (set(old), set(new));
    let both = a.intersection(&b).count();
    both >= 2 && 4 * both >= a.len().min(b.len()) || both >= 1 && crate::change::change(new).is_some()
}

/// Whether two notes say much the same with another value: half the words of the
/// shorter one, and two at least, are in the other. Or one, where the sentence
/// around it is the same ("we use npm in this repo", "we use pnpm in this repo").
pub fn worded_alike(a: &str, b: &str) -> bool {
    let set = |t: &str| text::terms(t).into_iter().collect::<BTreeSet<String>>();
    let all = |t: &str| {
        let words = t.to_lowercase();
        let words = words.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty());
        words.map(String::from).collect::<BTreeSet<String>>()
    };
    let (x, y) = (all(a), all(b));
    let (a, b) = (set(a), set(b));
    let both = a.intersection(&b).count();
    both >= 2 && 2 * both >= a.len().min(b.len())
        || both == 1 && 4 * x.intersection(&y).count() >= 3 * x.len().max(y.len())
}

/// Why `new`, saved under the key of `old`, stands beside it and not in its
/// place; None when it is a new value.
pub fn beside(old: &str, new: &str) -> Option<&'static str> {
    if is_plan(new) && !is_plan(old) {
        return Some("this is only a plan, and that is how it is now");
    }
    if says_change(new) {
        return None;
    }
    let (a, b) = (weekdays(old), weekdays(new));
    if !a.is_empty() && !b.is_empty() && a.is_disjoint(&b) {
        let (p, q) = (names(old), names(new));
        if p.difference(&q).next().is_some() && q.difference(&p).next().is_some() {
            return Some("another person on another weekday");
        }
    }
    if away(old) && away(new) {
        let (a, b) = (dates(old), dates(new));
        if !a.is_empty() && !b.is_empty() && a.is_disjoint(&b) {
            return Some("another absence, on other dates");
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_plan_with_seats_is_no_plan() {
        assert!(is_plan("They plan to move the database") && is_plan("The plan to rent a machine"));
        let old = "The error-tracking plan has 9 seats.";
        assert_eq!(beside(old, "Keziah trimmed the error-tracking plan to 7 seats."), None);
    }

    #[test]
    fn what_was_asked_for_is_a_plan_unless_it_is_a_rule() {
        for t in [
            "Malik asked for a bigger machine.",
            "Hatton Library asked for a read-only mode.",
            "Dagny asked for delivery windows, and the team said no for now.",
            "Malik asked for the reports to be weekly; not decided.",
            "Hana requested a move to Fly.",
            "Emil has asked for the standup to move to Tuesday.",
            "A second terminal was requested.",
            "The bank asked for weekly reports, and Joris declined.",
            // Whether it is so now, they do not say.
            "Hana asked for all invoices as PDF.",
            "Oriel requested that calls be in the morning.",
            "Priya requested that the release be on Thursdays.",
            "The client asked for a price of 15 euros.",
            "Kestrel asked for the API limit of 500 requests per minute.",
            "Kestrel asked for the deploys every Monday, which we would rather not do.",
            "The client asked for 15 euros instead of 20.",
            "Kestrel Road asked for a monthly report instead of a weekly one.",
            "The harbour office asked for steps of 30 minutes rather than exact minutes.",
            "Ben asked for a locker, but only after the renovation.",
            "Staff asked for the office to open at 9 from now on, the owner has to agree.",
        ] {
            assert!(is_plan(t), "{t}");
        }
        for t in [
            "The bank has asked for the statement only twice a year.",
            "Hana asked for the invoices as PDF from now on.",
            "Oriel requested a call every Monday.",
        ] {
            assert!(!is_plan(t), "{t}");
        }
        let (old, new) =
            ("The bank gets a statement every month.", "The bank asked for the statement only twice a year.");
        assert_eq!((beside(old, new), beside(new, old)), (None, None));
    }

    #[test]
    fn a_key_alone_does_not_replace_what_is_still_so() {
        for (old, new) in [
            (
                "Emil takes the support inbox every Wednesday afternoon.",
                "Tobias handles the support inbox on Friday mornings.",
            ),
            (
                "Tobias is on leave from 17 May to 28 May 2026.",
                "Tobias starts parental leave in early June and will not be reachable.",
            ),
            (
                "The staging database runs on the old office server.",
                "Malik proposed moving the staging database to a rented machine; nobody has booked it.",
            ),
        ] {
            assert!(beside(old, new).is_some(), "{new}");
        }
        for (old, new) in [
            ("Hanneke Bos is the contact at Kestrel Road.", "Joris Lamm is the contact at Kestrel Road."),
            ("The standup is on Tuesday.", "The standup is on Wednesday."),
            ("Emil does triage on Tuesday.", "Aoife does triage on Friday now; Emil no longer does."),
            ("Tobias is on leave from 17 to 28 May.", "Tobias moved his leave to 7 to 11 June."),
            ("Certificates expire on 3 March 2027.", "Certificates expire on 9 May 2027."),
            ("Staging Postgres is on 5432.", "Staging Postgres is on 5433."),
            ("Malik proposed a move to Fly.", "The team would like to move to Render."),
        ] {
            assert_eq!(beside(old, new), None, "{new}");
        }
    }
}
