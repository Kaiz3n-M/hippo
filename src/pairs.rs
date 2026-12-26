//! Two rules about the same thing that differ: "Commit subjects start with
//! the area" and, a month later, "Commit subjects start with the ticket". The
//! older one may be outdated, and only the user knows (`rules`, `confirmed`).
//!
//! What marks such a pair is its form. The subject of one is wholly in the
//! other, as the user changed what is said about it; two rules that live side
//! by side differ in their subject ("Swift files ..", "Go files .."). How
//! close the notes are as a whole tells the two apart no better than chance
//! (eval/rules, round 6).

use crate::embed;
use std::collections::{HashMap, HashSet};
use std::sync::LazyLock;

/// How close the vectors of the two have to be.
const CLOSE: f32 = 0.45;
/// And for notes without a vector: the share of words they have in common.
const SHARED: f32 = 0.3;

#[rustfmt::skip]
const STOP: &[&str] = &[
    "the", "a", "an", "this", "that", "these", "those", "in", "on", "at", "by", "to", "of", "from", "for", "with",
    "into", "onto", "and", "or", "as", "it", "its", "is", "are", "was", "were", "be", "been", "being", "do", "does",
    "so", "than", "then", "but", "nor", "each", "every", "any", "all", "some", "other", "another", "user", "user's",
    "developer", "developer's", "agent", "agent's", "wants", "want", "project", "their", "them", "they", "when",
    "whenever", "if", "because", "since", "which", "who", "has", "have",
];
/// Where the subject of a sentence ends.
#[rustfmt::skip]
const VERBS: &[&str] = &[
    "is", "are", "has", "have", "get", "gets", "go", "goes", "live", "lives", "stay", "stays", "start", "starts",
    "begin", "begins", "end", "ends", "carry", "carries", "use", "uses", "run", "runs", "sit", "sits", "come",
    "comes", "take", "takes", "keep", "keeps", "kept", "put", "written", "named", "follow", "follows", "must",
    "should", "never", "always", "belong", "belongs", "wants", "want", "prefers", "prefer", "name", "names", "state",
    "states", "include", "includes", "stand", "stands", "contain", "contains", "stored", "asks", "ask", "call",
    "calls",
];

fn stem(w: &str) -> &str {
    ["ing", "ed", "es", "s", "e"]
        .iter()
        .find_map(|s| w.strip_suffix(s).filter(|r| r.chars().count() >= 3))
        .unwrap_or(w)
}

fn words(t: &str) -> Vec<String> {
    static WORD: LazyLock<regex::Regex> =
        LazyLock::new(|| regex::Regex::new(r"[a-z0-9_][a-z0-9_'.-]*[a-z0-9_]|[a-z0-9]").expect("a pattern"));
    let t = t.to_lowercase().replace('\u{2019}', "'");
    WORD.find_iter(&t).map(|m| m.as_str().to_string()).collect()
}

fn content(ws: &[String]) -> HashSet<String> {
    ws.iter().filter(|w| !STOP.contains(&w.as_str())).map(|w| stem(w).to_string()).collect()
}

/// The words of the sentence's subject.
fn subject(t: &str) -> HashSet<String> {
    static LEAD: LazyLock<regex::Regex> = LazyLock::new(|| {
        regex::Regex::new(
            r"(?i)^(in (this|\w+) project|in \w+|(the )?(user|developer) (wants|prefers|likes)),?\s*",
        )
        .expect("a pattern")
    });
    let ws = words(&LEAD.replace(t.trim(), ""));
    let mut n = 0;
    for (i, w) in ws.iter().take(10).enumerate() {
        if i > 0 && VERBS.contains(&w.as_str()) && !content(&ws[..n]).is_empty() {
            break;
        }
        n = i + 1;
    }
    content(&ws[..n])
}

/// A rule as `older` compares it.
pub struct Note<'a> {
    pub id: i64,
    /// When it was saved.
    pub at: i64,
    pub text: &'a str,
    pub vector: Option<&'a [f32]>,
}

struct Read<'a> {
    note: &'a Note<'a>,
    words: HashSet<String>,
    subject: HashSet<String>,
}

fn differ(a: &Read, b: &Read) -> Option<f32> {
    let shared = a.words.intersection(&b.words).count();
    let within = |s: &HashSet<String>, w: &HashSet<String>| !s.is_empty() && s.is_subset(w);
    if shared < 2 || !(within(&a.subject, &b.words) || within(&b.subject, &a.words)) {
        return None;
    }
    let near = match (a.note.vector, b.note.vector) {
        (Some(x), Some(y)) if x.len() == y.len() => {
            let n = (embed::dot(x, x) * embed::dot(y, y)).sqrt().max(1e-9);
            embed::dot(x, y) / n - CLOSE
        }
        _ => shared as f32 / a.words.union(&b.words).count() as f32 - SHARED,
    };
    (near > 0.0).then_some(near)
}

/// For each of `notes` that a newer one may have taken the place of: that one.
pub fn older(notes: &[Note]) -> HashMap<i64, i64> {
    let mut all: Vec<Read> = notes
        .iter()
        .map(|note| Read { note, words: content(&words(note.text)), subject: subject(note.text) })
        .collect();
    all.sort_by_key(|r| (r.note.at, r.note.id));
    // A word many of them have (the project's name) says nothing of a pair.
    let mut count: HashMap<String, usize> = HashMap::new();
    all.iter().flat_map(|r| &r.words).for_each(|w| *count.entry(w.clone()).or_default() += 1);
    let n = all.len();
    for r in &mut all {
        let tells = |w: &String| n < 20 || count.get(w).is_none_or(|c| c * 8 < n);
        r.words.retain(tells);
        r.subject.retain(tells);
    }
    let mut out = HashMap::new();
    for (i, a) in all.iter().enumerate() {
        let best = all[i + 1..].iter().filter_map(|b| Some((differ(a, b)?, b.note.id)));
        if let Some((_, id)) = best.max_by(|x, y| x.0.total_cmp(&y.0)) {
            out.insert(a.note.id, id);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pairs(t: &[&str]) -> Vec<(i64, i64)> {
        let n: Vec<Note> = t
            .iter()
            .enumerate()
            .map(|(i, t)| Note { id: i as i64 + 1, at: 0, text: t, vector: None })
            .collect();
        let mut v: Vec<_> = older(&n).into_iter().collect();
        v.sort_unstable();
        v
    }

    #[test]
    fn a_changed_rule_is_told_from_one_beside_it() {
        assert_eq!(
            pairs(&[
                "SQL keywords are written in upper case.",
                "Swift files are indented with four spaces",
                "SQL keywords are written in lower case.",
                "Go files are indented with tabs, as gofmt leaves them",
            ]),
            [(1, 3)]
        );
        assert_eq!(pairs(&["Tests go into tests/", "Ask before adding a dependency"]), []);
        assert_eq!(pairs(&["", "the", "42 %"]), []);
    }

    #[test]
    fn of_three_each_older_one_points_to_a_newer() {
        let p = pairs(&[
            "Commit subjects start with the area touched",
            "Commit subjects start with the ticket number",
            "Commit subjects start with an emoji",
        ]);
        assert_eq!(p.len(), 2);
        assert!(p.iter().all(|(a, b)| a < b));
    }
}
