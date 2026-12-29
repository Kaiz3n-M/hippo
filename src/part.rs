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
            // "2." opens a point of a list.
            '.' => before_space && !text[from..i].trim().chars().all(|c| c.is_ascii_digit()),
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

/// `m` with the part of its text that bears on `query`, and where the rest is:
/// whole sentences, so that its line has at most `room` bytes. None when there
/// is no room for one.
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
    let said = format!(" (shortened; recall \"#{}\" gives all of it)", m.id);
    let mut m = Memory { text: said, key: c.key, tags: c.tags, ..m.clone() };
    let room = room.checked_sub(crate::mcp::line_noted(&m, notes).len()).filter(|r| *r >= LEAST)?;
    m.text.insert_str(0, &best(e, nss, query, &c.text, room)?);
    Some(m)
}

/// The sentences of `text` that bear on `query` most, in their order.
fn best(e: &Engine, nss: &[&str], query: &str, text: &str, room: usize) -> Option<String> {
    let all = sentences(text);
    let own: Vec<String> = all.iter().map(|&(a, b)| text[a..b].to_string()).collect();
    let score = scores(e, nss, query, &own);
    let mut order: Vec<usize> = (0..all.len()).collect();
    order.sort_by(|&a, &b| score[b].total_cmp(&score[a]).then(a.cmp(&b)));
    let mut keep = vec![false; all.len()];
    let mut out = None;
    // What has nothing in common with the question is no use to fill up with.
    let first = order.first().copied();
    for i in order.into_iter().filter(|i| score[*i] > 0.0 || Some(*i) == first) {
        keep[i] = true;
        let t = joined(text, &all, &keep);
        if t.len() <= room { out = Some(t) } else { keep[i] = false }
    }
    // One endless sentence: its beginning.
    out.or_else(|| {
        let mut end = room.checked_sub(GAP.len() + 1)?.min(text.len());
        while !text.is_char_boundary(end) {
            end -= 1;
        }
        let end = text[..end].rfind(char::is_whitespace).unwrap_or(end);
        Some(format!("{} {GAP}", text[..end].trim_end()))
    })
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
fn scores(e: &Engine, nss: &[&str], query: &str, sentences: &[String]) -> Vec<f32> {
    let asked: HashSet<String> = text::terms(query).into_iter().collect();
    let n = nss.iter().map(|ns| e.live(ns)).sum::<usize>().max(2) as f32;
    let cos = e.closeness(query, sentences);
    let weigh = |t: &String| (n / e.held_by(nss, t).max(1) as f32).max(1.0).ln();
    sentences
        .iter()
        .enumerate()
        .map(|(i, s)| {
            // "Don't." and "Not done today." say nothing by themselves.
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
        assert!(shorten(&e, &["p"], "the kiln", &m, &Default::default(), 150).is_none());
        // One sentence without an end.
        let endless = Memory { text: "\u{e4}pfel kiln ".repeat(200), ..m };
        let s = shorten(&e, &["p"], "the kiln", &endless, &Default::default(), 400).unwrap();
        assert!(s.text.starts_with("\u{e4}pfel") && crate::mcp::line(&s).len() <= 400, "{}", s.text);
    }
}
