//! The part of a long note that bears on a question, for a reply that has no
//! room for the whole: whole sentences, "[\u{2026}]" where some are left out, and
//! how to get the rest.

use crate::engine::{Engine, Memory};
use crate::{secrets, text};
use std::collections::HashSet;

/// Less room than this for the text (in bytes) is not worth a part.
const LEAST: usize = 180;
/// Where sentences are left out.
const GAP: &str = "[\u{2026}]";

/// The sentences and lines of `text`, as byte ranges without the space around them.
pub fn sentences(text: &str) -> Vec<(usize, usize)> {
    let mut out: Vec<(usize, usize)> = Vec::new();
    let mut from = 0;
    let mut cut = |a: usize, b: usize| {
        let s = &text[a..b];
        let start = a + (s.len() - s.trim_start().len());
        let end = a + s.trim_end().len();
        if start < end {
            out.push((start, end));
        }
    };
    let mut chars = text.char_indices().peekable();
    while let Some((i, c)) = chars.next() {
        let after = i + c.len_utf8();
        let before_space = chars.peek().is_none_or(|(_, n)| n.is_whitespace());
        let ends = match c {
            '\n' | '\u{3002}' | '\u{ff01}' | '\u{ff1f}' => true,
            '!' | '?' => before_space,
            '.' => before_space && !stands_for(&text[from..i], &text[after..]),
            _ => false,
        };
        if ends {
            cut(from, after);
            from = after;
        }
    }
    cut(from, text.len());
    out
}

/// Whether the full stop between `before` and `after` ends no sentence: that of
/// an abbreviation ("Dr.", "e.g."), a number ("No. 5"), or a list's point "2.".
fn stands_for(before: &str, after: &str) -> bool {
    #[rustfmt::skip]
    const SHORT: &[&str] = &[
        "dr", "mr", "mrs", "ms", "prof", "st", "vs", "e.g", "eg", "i.e", "ie", "cf", "approx", "ca", "fig", "sec",
        "ch", "inc", "ltd", "jr", "sr", "resp", "incl", "excl", "max", "min", "est", "dept", "rev", "z.b", "d.h",
        "bzw", "usw", "u.a", "sra", "av", "p.ej", "p.es",
    ];
    // Also of a list, before its words begin.
    if before.trim().chars().all(|c| c.is_ascii_digit()) {
        return true;
    }
    let next = after.trim_start_matches([' ', '\t']).chars().next();
    let word =
        before.rsplit(|c: char| c.is_whitespace() || matches!(c, '(' | '"' | '[')).next().unwrap_or("");
    let lower = word.to_lowercase();
    SHORT.contains(&lower.as_str())
        || next.is_some_and(char::is_lowercase)
        || matches!(lower.as_str(), "no" | "nr" | "art" | "p" | "pp" | "vol")
            && next.is_some_and(|c| c.is_ascii_digit())
        || word.chars().count() == 1 && word.chars().all(char::is_uppercase)
}

/// `m` with the part of its text that bears on `query`, and where the rest is,
/// so that its line has at most `room` bytes. None when there is no room for
/// one. Where a part could say what the whole does not, the note is only named.
pub fn shorten(
    e: &Engine,
    nss: &[&str],
    query: &str,
    m: &Memory,
    notes: &crate::mcp::Notes,
    room: usize,
) -> Option<Memory> {
    // Masked before it is cut: half a secret would not be recognised.
    let c = secrets::redact_memory(&m.text, m.key.as_deref(), &m.tags);
    let n = c.text.chars().count();
    // Without English words nothing tells what takes back something else; and a
    // text longer than `remember` takes is not worth the time.
    let parts = n <= crate::mcp::LONGEST && english(&c.text);
    let all = match n > crate::mcp::LONGEST {
        false => "gives all of it".to_string(),
        true => format!("gives the first {} of its {n} characters", crate::mcp::LONGEST),
    };
    let mut m = Memory { text: String::new(), key: c.key, tags: c.tags, ..m.clone() };
    let bare = crate::mcp::line_noted(&m, notes).len();
    let said = format!(" (shortened; recall \"#{}\" {all})", m.id);
    if let Some(room) = room.checked_sub(bare + said.len()).filter(|r| parts && *r >= LEAST)
        && let Some(part) = best(e, nss, query, &c.text, room)
    {
        m.text = part + &said;
        return Some(m);
    }
    let head = match beginning(&c.text) {
        h if h.is_empty() => h,
        h => format!(" that begins \"{h}\""),
    };
    m.text = format!("[a note of {n} characters{head}; recall \"#{}\" {all}]", m.id);
    (bare + m.text.len() <= room).then_some(m)
}

fn english(text: &str) -> bool {
    let w = words(text);
    let known = w.iter().filter(|w| text::is_stopword(w)).count();
    crate::lang::of(text).is_none() && 8 * known >= w.len()
}

/// The first words of `text`, to know it by. Cut after punctuation or a space,
/// or between two letters of a script that has no spaces; never in a word or a number.
fn beginning(text: &str) -> String {
    let line = text
        .lines()
        .map(|l| l.trim_start_matches(['#', '*', '-', '>', ' ', '\t']))
        .find(|l| !l.trim().is_empty());
    let line = line.unwrap_or("").trim_end();
    let Some((most, _)) = line.char_indices().nth(NAMED) else { return line.to_string() };
    let apart = |c: char| c.is_whitespace() || c >= '\u{2e80}';
    let next = line.chars().skip(1);
    let cuts = line.char_indices().zip(next).filter(|((_, c), n)| apart(*c) || apart(*n));
    let at = cuts.map(|((i, c), _)| i + c.len_utf8()).take_while(|end| *end <= most).last().unwrap_or(0);
    match line[..at].trim_end_matches(|c: char| !c.is_alphanumeric()) {
        "" => String::new(),
        head => format!("{head}\u{2026}"),
    }
}
/// Characters of a note that is only named.
const NAMED: usize = 60;

/// A sentence with what a reader needs beside it.
struct Said {
    at: (usize, usize),
    /// Its words, lower case, without the signs around them.
    words: Vec<String>,
    /// What it is about: its stems.
    terms: HashSet<String>,
    /// Whether it is a point of a list, or a heading.
    item: bool,
    head: bool,
}

/// The sentences of `text` that bear on `query` most, in their order, each with
/// all that `needs` finds. None where they do not fit into `room`.
fn best(e: &Engine, nss: &[&str], query: &str, text: &str, room: usize) -> Option<String> {
    let all = read(text);
    let at: Vec<(usize, usize)> = all.iter().map(|s| s.at).collect();
    let own: Vec<String> = at.iter().map(|&(a, b)| text[a..b].to_string()).collect();
    let vectors = e.vectors(&own);
    let score = scores(e, nss, query, &own, &vectors);
    let mut order: Vec<usize> = (0..all.len()).filter(|&i| !all[i].head).collect();
    order.sort_by(|&a, &b| score[b].total_cmp(&score[a]).then(a.cmp(&b)));
    let first = *order.first()?;
    // What ends or limits something comes along whatever is chosen. No more is
    // gathered than fits: a note may have thousands of short sentences.
    let mut keep = vec![false; all.len()];
    for i in (0..all.len()).filter(|&i| !all[i].head && ends(&all[i])) {
        if !needs(&all, &vectors, (i, false), room, &mut keep) {
            return None;
        }
    }
    let mut out: Option<String> = None;
    let mut missed = 0;
    for i in order.into_iter().filter(|i| score[*i] > 0.0 && score[*i] > FILL * score[first] || *i == first) {
        if keep[i] && out.is_some() {
            continue;
        }
        let mut with = keep.clone();
        // One that is there for another's sake still brings its own.
        with[i] = false;
        let t = needs(&all, &vectors, (i, true), room, &mut with).then(|| joined(text, &at, &with));
        if let Some(t) = t.filter(|t| t.len() <= room) {
            (keep, out) = (with, Some(t));
        } else if i == first {
            return None;
        } else {
            missed += 1;
            if missed == MISSES {
                break;
            }
        }
    }
    out
}

/// The sentences of `text` that bear on `query` most, as many as fit into `room`:
/// for the reranker to read. Never to be shown: they may say what the whole does not.
pub fn gist(e: &Engine, nss: &[&str], query: &str, text: &str, room: usize) -> String {
    let at = sentences(text);
    let own: Vec<String> = at.iter().map(|&(a, b)| text[a..b].to_string()).collect();
    let score = scores(e, nss, query, &own, &e.vectors(&own));
    let mut order: Vec<usize> = (0..at.len()).collect();
    order.sort_by(|&a, &b| score[b].total_cmp(&score[a]).then(a.cmp(&b)));
    let (mut keep, mut left) = (vec![false; at.len()], room);
    for i in order {
        if own[i].len() < left {
            keep[i] = true;
            left -= own[i].len() + 1;
        }
    }
    let kept = own.iter().zip(&keep).filter(|(_, k)| **k).map(|(s, _)| s.as_str());
    kept.collect::<Vec<_>>().join(" ")
}

/// After so many sentences that do not fit no other is tried.
const MISSES: usize = 8;

/// How much of the best one's score another sentence needs to be shown beside it.
const FILL: f32 = 0.5;

/// `text` as sentences with their place in its lines.
fn read(text: &str) -> Vec<Said> {
    let mut starts: Vec<usize> = vec![0];
    starts.extend(text.match_indices('\n').map(|(i, _)| i + 1));
    let of = |at: usize| starts.partition_point(|s| *s <= at) - 1;
    let lines: Vec<&str> = text.split('\n').collect();
    sentences(text)
        .into_iter()
        .map(|at| {
            let (s, line) = (&text[at.0..at.1], of(at.0));
            let l = lines[line].trim();
            let words = words(s);
            // A heading: a line by itself without the end of a sentence.
            let head = at == (at.0, at.0 + l.len())
                && lines.len() > 1
                && (l.starts_with('#')
                    || l.ends_with(':')
                    || l.starts_with("**") && l.ends_with("**")
                    || words.len() <= 8
                        && !item(l)
                        && l.ends_with(char::is_alphanumeric)
                        && line + 1 < lines.len());
            let terms = text::terms(s).into_iter().collect();
            Said { at, words, terms, item: item(l), head }
        })
        .collect()
}

/// Whether a line is a point of a list.
fn item(line: &str) -> bool {
    let rest = line.trim_start_matches(|c: char| c.is_ascii_digit());
    line.starts_with(['-', '*', '+', '\u{2022}', '\u{2013}']) && !line.starts_with("**")
        || rest.len() < line.len() && rest.starts_with(['.', ')'])
}

fn words(s: &str) -> Vec<String> {
    s.replace('\u{2019}', "'")
        .split(|c: char| !c.is_alphanumeric() && c != '\'' && c != '_')
        .filter(|w| !w.is_empty())
        .map(str::to_lowercase)
        .collect()
}

/// Marks in `with` sentence `i` and all without which it could mislead: the
/// heading and the lead-in it stands under, what it refers back to, what
/// follows and refers to it, and, if `turned`, what may turn it elsewhere in the
/// note. Each of these with its own. False once they are longer than `room`.
fn needs(
    all: &[Said],
    vectors: &[Vec<f32>],
    (i, turned): (usize, bool),
    room: usize,
    with: &mut [bool],
) -> bool {
    let mut size: usize = all.iter().zip(&*with).filter(|(_, w)| **w).map(|(s, _)| s.at.1 - s.at.0).sum();
    let mut todo = vec![(i, turned)];
    while let Some((i, turned)) = todo.pop() {
        if std::mem::replace(&mut with[i], true) {
            continue;
        }
        let s = &all[i];
        size += s.at.1 - s.at.0;
        if size > room {
            return false;
        }
        if let Some(h) = (0..i).rev().find(|&h| all[h].head) {
            todo.push((h, false));
        }
        if s.item
            && let Some(l) = (0..i).rev().find(|&l| !all[l].item)
        {
            todo.push((l, false));
        }
        if i > 0 && !s.head && leans(s) {
            todo.push((i - 1, turned));
            // "The second one in that list": the list.
            if all[i - 1].item || counts(s) {
                todo.extend(
                    (0..i)
                        .rev()
                        .skip_while(|&l| !all[l].item)
                        .take_while(|&l| all[l].item)
                        .map(|l| (l, false)),
                );
            }
        }
        if all.get(i + 1).is_some_and(|n| !n.head && (leans(n) || s.head)) {
            todo.push((i + 1, turned));
        }
        if !turned {
            continue;
        }
        for (j, t) in all.iter().enumerate().filter(|(j, t)| *j != i && !with[*j] && !t.head) {
            let close = || match (vectors.get(i), vectors.get(j)) {
                (Some(a), Some(b)) => crate::embed::dot(a, b),
                _ => 0.0,
            };
            let shared = || t.terms.intersection(&s.terms).count();
            let same = || shared() >= SHARED || close() >= if shared() > 0 { CLOSE } else { CLOSER };
            if may_turn(t) && same() {
                todo.push((j, false));
            }
        }
    }
    true
}

/// A sentence that may turn something is about the same as another one if they
/// share so many words, or one and are so close, or are closer still. Found on
/// notes written for it (eval/find/PARTS.md).
const SHARED: usize = 2;
const CLOSE: f32 = 0.4;
const CLOSER: f32 = 0.5;

/// Whether a sentence cannot be read without the one before: too short to say
/// something by itself, or it points back or takes back.
fn leans(s: &Said) -> bool {
    #[rustfmt::skip]
    const OPENS: &[&str] = &[
        "that", "this", "these", "those", "it", "its", "they", "them", "their", "he", "she", "but", "however", "though",
        "although", "except", "unless", "only", "instead", "not", "never", "no", "nor", "neither", "don't", "do", "doesn't",
        "didn't", "isn't", "wasn't", "won't", "can't", "cannot", "until", "till", "since", "so", "then", "now", "still", "yet",
        "otherwise", "which", "both", "all", "none", "nobody", "nothing", "such", "same", "there", "here", "also", "and", "or",
        "because", "after", "afterwards", "later", "meanwhile", "today", "currently", "actually", "correction", "update", "edit",
        "wrong", "stop", "stopped", "rejected", "dropped", "reverted", "turned", "in", "either", "even", "exception", "exceptions",
        "nowadays", "eventually", "finally", "anyway", "unfortunately", "nevertheless", "rather", "without", "with", "for", "as",
    ];
    const BACK: &[&str] = &["it", "that", "this", "these", "those", "they", "them", "he", "she"];
    let has = |list: &[&str], n: usize| s.words.iter().take(n).any(|w| list.contains(&w.as_str()));
    s.terms.len() < 3
        || has(OPENS, 1)
        || has(BACK, 4)
        || has(&["same", "above", "latter"], usize::MAX)
        || counts(s)
}

/// Whether a sentence speaks of one of several by its place.
fn counts(s: &Said) -> bool {
    let place = |w: &str| matches!(w, "first" | "second" | "third" | "fourth" | "last" | "other");
    s.words
        .windows(2)
        .any(|w| place(&w[0]) && matches!(w[1].as_str(), "one" | "ones" | "two" | "point" | "item"))
}

/// Whether a sentence may limit, end or replace what another one says.
fn may_turn(s: &Said) -> bool {
    #[rustfmt::skip]
    const TURNS: &[&str] = &[
        "not", "no", "doesn't", "didn't", "isn't", "wasn't", "aren't", "weren't", "won't", "can't", "cannot", "couldn't",
        "shouldn't", "mustn't", "without", "longer", "more", "ever", "stop", "stops", "drop", "deleted", "replacing", "revert",
        "rolled", "reject", "turned", "incorrect", "moves", "changes", "but", "although", "though", "despite", "temporary",
        "temporarily", "while", "before", "old", "earlier", "used", "was", "were", "ruled", "went", "chose", "eventually",
        "finally", "later", "edit", "if", "when", "where", "from", "closed", "shut", "off", "disabled", "forbidden", "banned",
        "must", "after",
    ];
    s.words.iter().any(|w| TURNS.contains(&w.as_str()))
}

/// Whether a sentence ends, replaces or limits something by its own words. What
/// it is about often stands far off in other words ("the team turned it down").
fn ends(s: &Said) -> bool {
    #[rustfmt::skip]
    const ENDS: &[&str] = &[
        // It is over.
        "no longer", "no more", "any more", "anymore", "not any", "stopped", "ended", "ends", "end of", "over", "gone", "goodbye",
        "went away", "left behind", "parted", "expired", "retired", "abandoned", "dropped", "removed", "killed", "scrapped",
        "binned", "shelved", "until", "till", "used to", "former", "formerly", "previously", "originally", "initially",
        "back then", "at the time", "at that time", "in those days", "for a while", "legacy", "prototype", "outdated",
        "obsolete", "deprecated",
        // Something else holds.
        "instead", "since", "now", "nowadays", "today", "moved", "switched", "migrated", "changed", "change", "replaced",
        "replaces", "superseded", "took over", "added", "as of", "from then on", "takes effect", "stays", "stay",
        "in their place", "in its place", "rather than", "correction", "update", "fixed", "resolved",
        // It was not done.
        "rejected", "declined", "turned down", "turned it down", "said no", "said yes", "was no", "not happening", "take it", "against it",
        "vetoed", "struck", "thrown out", "refused", "objected", "withdrew", "withdrawn", "cancelled", "canceled", "reverted",
        "rolled back", "went back", "backed out", "in favour", "in favor", "vote", "voted", "verdict", "decision", "decided",
        "outcome", "agreed", "settled", "won", "lost",
        // It is wrong, or not to be done.
        "wrong", "mistake", "mistaken", "untrue", "false", "not true", "bad idea", "turns out", "turned out", "not enough",
        "not to", "never", "do not", "don't", "must not", "avoid", "ignore", "forget", "hold off", "careful", "caution",
        "warning", "beware",
        // It holds for some.
        "except", "exception", "exceptions", "unless", "only", "however", "applies", "apply", "concerns", "holds",
        "for the rest", "for that case", "apart from", "other than", "unlike", "whereas", "exempt", "excluded", "limited to",
        "as long as", "provided", "in case", "depends", "one catch", "the catch", "whole story",
        // Of the note itself.
        "above", "this note", "all of this", "all of that", "all this", "none of this", "none of that", "none of the",
        "the whole", "everything",
    ];
    let t = format!(" {} ", s.words.join(" "));
    ENDS.iter().any(|e| t.contains(&format!(" {e} ")))
}

/// The sentences of `text` to keep, with what stands between neighbours.
fn joined(text: &str, all: &[(usize, usize)], keep: &[bool]) -> String {
    let mut out = String::new();
    let mut last: Option<usize> = None;
    for i in (0..all.len()).filter(|i| keep[*i]) {
        match last {
            Some(l) if l + 1 == i => out.push_str(&text[all[l].1..all[i].0]),
            None if i == 0 => {}
            None => out.push_str(&format!("{GAP} ")),
            Some(_) => out.push_str(&format!(" {GAP} ")),
        }
        out.push_str(&text[all[i].0..all[i].1]);
        last = Some(i);
    }
    if last.is_some_and(|l| l + 1 < all.len()) {
        out.push_str(&format!(" {GAP}"));
    }
    out
}

/// How much each sentence bears on `query`: its words that are asked for, by
/// how rare they are, its meaning, and a little whether it reads like a rule.
fn scores(e: &Engine, nss: &[&str], query: &str, sentences: &[String], vectors: &[Vec<f32>]) -> Vec<f32> {
    let asked: HashSet<String> = text::terms(query).into_iter().collect();
    let n = nss.iter().map(|ns| e.live(ns)).sum::<usize>().max(2) as f32;
    let q = e.vectors(&[query.to_string()]).pop().unwrap_or_default();
    let cos: Vec<f32> = vectors.iter().map(|v| crate::embed::dot(&q, v)).collect();
    let weigh = |t: &String| (n / e.held_by(nss, t).max(1) as f32).max(1.0).ln();
    sentences
        .iter()
        .enumerate()
        .map(|(i, s)| {
            // "Don't." and "Not done today." come with what they are about.
            if text::terms(s).len() < 3 {
                return f32::NEG_INFINITY;
            }
            let own: HashSet<String> = text::terms(s).into_iter().filter(|t| asked.contains(t)).collect();
            let rule = crate::rules::like(s, None).clamp(-3.0, 4.0);
            cos.get(i).copied().unwrap_or(0.0) + WORDS * own.iter().map(weigh).sum::<f32>() + RULE * rule
        })
        .collect()
}
/// What they weigh beside the cosine. Found on development notes, where
/// anything from half to double this does as well (eval/find).
const WORDS: f32 = 0.1;
const RULE: f32 = 0.1;

/// `text` in runs of whole sentences of at most `most` characters (a longer
/// sentence is one by itself), none of them twice.
pub fn runs(text: &str, most: usize) -> Vec<(usize, usize)> {
    let mut out: Vec<(usize, usize)> = Vec::new();
    for (a, b) in sentences(text) {
        match out.last_mut() {
            Some(l) if b - l.0 <= most => l.1 = b,
            _ => out.push((a, b)),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_text_is_cut_between_sentences() {
        let t = "Fix v1.2 of it. See:\n1. The first point\n2. Is it? Yes!\n\nEnd";
        let of = |r: Vec<(usize, usize)>| r.into_iter().map(|(a, b)| &t[a..b]).collect::<Vec<_>>();
        assert_eq!(
            of(sentences(t)),
            ["Fix v1.2 of it.", "See:", "1. The first point", "2. Is it?", "Yes!", "End"]
        );
        assert_eq!(of(runs(t, 25)), ["Fix v1.2 of it. See:", "1. The first point", "2. Is it? Yes!\n\nEnd"]);
        assert!(sentences(" \n ").is_empty() && runs("", 9).is_empty());
    }

    #[test]
    fn a_part_is_whole_sentences_within_its_room() {
        let mut e = Engine::in_memory(None).unwrap();
        let talk = "The weather was fine and nobody said much about it. ".repeat(6);
        let text = format!("{talk}The kiln needs two hours to cool. {talk}");
        let id = e.remember("p", &text, None, &[], None).unwrap().id;
        let m = e.get(id).unwrap();
        for room in [320, 400, 700] {
            let s =
                shorten(&e, &["p"], "how long does the kiln need to cool?", &m, &Default::default(), room)
                    .unwrap();
            assert!(crate::mcp::line(&s).len() <= room, "{room}: {}", s.text);
            assert!(
                s.text.contains("The kiln needs two hours to cool.") && s.text.contains(GAP),
                "{}",
                s.text
            );
        }
        assert!(shorten(&e, &["p"], "the kiln", &m, &Default::default(), 60).is_none());
        // One sentence without an end is only named.
        let endless = Memory { text: "the kiln is \u{e4}pfel ".repeat(200), ..m };
        let s = shorten(&e, &["p"], "the kiln", &endless, &Default::default(), 400).unwrap();
        assert!(s.text.starts_with("[a note of") && !s.text.contains(GAP), "{}", s.text);
    }

    /// The part of `text` about the Oracle database.
    fn part(text: &str) -> String {
        let mut e = Engine::in_memory(None).unwrap();
        let id = e.remember("p", text, None, &[], None).unwrap().id;
        let m = e.get(id).unwrap();
        shorten(&e, &["p"], "do we deploy billing to the Oracle database?", &m, &Default::default(), 700)
            .unwrap()
            .text
    }

    #[test]
    fn a_part_brings_what_takes_it_back() {
        let talk = "The weather in the hills was fine and people walked by the river. ".repeat(9);
        let fact = "We deploy billing in production to the Oracle database.";
        for (text, needs) in [
            (format!("{fact} Not any more. {talk}"), "Not any more."),
            (format!("{fact} This is wrong. {talk}"), "This is wrong."),
            (format!("{fact} Don't. {talk}"), "Don't."),
            (format!("{fact} That was in May. Now it is Aurora. {talk}"), "Aurora"),
            (format!("{fact} {talk} The team turned it down on Thursday. {talk}"), "turned it down"),
            (format!("{fact} {talk} Aurora took over in spring. {talk}"), "took over"),
            (format!("{talk}\nThe plan we had:\n- {fact}\n{talk}"), "The plan we had:"),
            (format!("{talk}\n## Rejected\n{fact}\n## Accepted\nAurora.\n{talk}"), "## Rejected"),
            (format!("{talk}\nDo not:\n- skip the backup\n- {fact}\n{talk}"), "Do not:"),
            (
                format!("{} but for the reports of Dr. Weber alone. {talk}", &fact[..fact.len() - 1]),
                "Weber alone.",
            ),
        ] {
            let p = part(&text);
            assert!(p.contains(&fact[..fact.len() - 1]) && p.contains(needs), "{needs}: {p}");
        }
        // What does not fit: the note is named, without a part of it.
        let much = format!(
            "{fact} {talk} {}",
            "Since then the hall of the river house has only been open for walkers. ".repeat(12)
        );
        let p = part(&much);
        assert!(
            p.starts_with("[a note of")
                && p.contains("begins \"We deploy billing")
                && p.contains("recall \"#1\""),
            "{p}"
        );
        // In a language whose turns are not known, too.
        let german = format!(
            "Wir liefern die Rechnungen an die Oracle Datenbank. Das gilt nicht mehr. {}",
            "Das Wetter war gut und die Leute gingen am Fluss entlang. ".repeat(20)
        );
        assert!(part(&german).starts_with("[a note of"));
    }

    #[test]
    fn a_note_of_a_thousand_short_sentences_takes_no_time() {
        let from = std::time::Instant::now();
        for s in ["We use Oracle. ", "It was not so. ", ". "] {
            part(&format!("We deploy billing to the Oracle database. {}", s.repeat(15_000 / s.len())));
        }
        assert!(from.elapsed().as_secs() < 20, "{:?}", from.elapsed());
    }

    #[test]
    fn a_name_is_not_cut_in_a_word_or_a_number() {
        assert_eq!(beginning("## Kiln\nmore"), "Kiln");
        let zh = format!("\u{8bf4}\u{660e}{}15432", "\u{ff0c}\u{7aef}\u{53e3}\u{662f}15432".repeat(20));
        for k in 0..9 {
            let b = beginning(&("\u{ff0c}\u{8ba1}".repeat(k) + &zh));
            assert!(
                b.contains("15432")
                    && !b.split(|c: char| !c.is_ascii_digit()).any(|n| !n.is_empty() && n != "15432"),
                "{b}"
            );
        }
        assert_eq!(beginning(&format!("https://example.com/{}", "a1/".repeat(60))), "");
        let b = beginning("The price of the red kiln in the old shop by the river is 1,250.75 a month");
        assert_eq!(b, "The price of the red kiln in the old shop by the river is\u{2026}");
    }

    #[test]
    fn an_abbreviation_ends_no_sentence() {
        for t in ["Ask Dr. Weber, e.g. on Monday, for No. 5 of it.", "Use Postgres vs. Oracle for J. Smith."]
        {
            assert_eq!(sentences(t).len(), 1, "{t}");
        }
        assert_eq!(sentences("Say no. It is over. We use port 5. Then stop.").len(), 4);
    }
}
