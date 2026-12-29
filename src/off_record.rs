//! `<private>…</private>` in what a user writes: that part is not stored, not
//! sent to a model and not searched with. It is taken out wherever text comes
//! in: a prompt, a dialog answer, a transcript, `remember`, an import, a
//! search. The agent's own provider still has the whole message.
//!
//! A tag that is not closed is read in two ways. In what a user types (a
//! prompt, an answer, a transcript, a search) all that follows is private
//! (`strip`). In notes and in what is given to `remember` it is more often a
//! mention of the tag, so there it counts only where it begins a line
//! (`strip_closed`).

use crate::{dialog, session};
use regex::Regex;
use serde_json::{Value, json};
use std::borrow::Cow;
use std::sync::LazyLock;

/// Said with a prompt that has such a part, and at no other time.
pub const HINT: &str =
    "hippo-mem: part of this message is marked private. Never save it with remember, in any words.\n";

/// An opening or closing tag, in any case and spacing.
static TAG: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)<\s*(/?)\s*private(?:\s[^<>]*)?\s*/?>").expect("a pattern"));

/// Whether `text` has a part that is not to be kept.
pub fn marked(text: &str) -> bool {
    TAG.captures_iter(text).any(|c| c[1].is_empty())
}

/// Whether, after line `v` of a Claude Code transcript, what the assistant says
/// and runs is to be held back: it may repeat what was marked private. `was`
/// is how it stood before the line.
///
/// A message of the user decides it anew. One typed while the assistant works
/// is no message in the file but an attachment, `queued_command`, and may
/// stand in a line of the queue too; what follows answers it as well as the
/// message before, so it can only begin the holding back. Its words are looked
/// for in the whole line: where they stand has changed between versions.
pub fn hushed(v: &Value, was: bool) -> bool {
    if ["isMeta", "isSidechain", "isCompactSummary"].iter().any(|k| v[*k] == true) {
        return was;
    }
    let content = &v["message"]["content"];
    match v["type"].as_str() {
        Some("assistant") => was,
        Some("user") => {
            if content.as_array().is_some_and(|a| a.iter().any(|i| i["type"] == "tool_result")) {
                // An answer in a question dialog that is not to be saved.
                let event = json!({"tool_name": dialog::TOOL, "tool_response": v["toolUseResult"]});
                return was || dialog::unwanted(&dialog::answered(&event)) || dialog::marked(&event);
            }
            let marked = marked(&typed(content));
            marked || was && session::typed_text(content).is_none()
        }
        Some("attachment") if v["attachment"]["type"].as_str().is_some_and(|t| !t.contains("queue")) => was,
        _ => was || marked(&v.to_string()),
    }
}

/// The text of a user's message without what Claude Code put into it.
pub fn typed(content: &Value) -> String {
    static ADDED: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"(?s)<system-reminder>.*?</system-reminder>").expect("a pattern"));
    let parts: Vec<&str> = match content {
        Value::String(s) => vec![s],
        Value::Array(a) => a.iter().filter_map(|i| i["text"].as_str()).collect(),
        _ => return String::new(),
    };
    parts.iter().map(|p| ADDED.replace_all(p, "").into_owned()).collect::<Vec<_>>().join(" ")
}

/// `text` without its private parts, each a space in its place. One that is
/// not closed goes to the end; tags count inside code too.
pub fn strip(text: &str) -> Cow<'_, str> {
    if !marked(text) {
        return Cow::Borrowed(text);
    }
    let (mut out, mut from, mut deep) = (String::new(), 0, 0u32);
    for c in TAG.captures_iter(text) {
        let tag = c.get(0).expect("the whole match");
        if c[1].is_empty() {
            if deep == 0 {
                out.push_str(&text[from..tag.start()]);
                out.push(' ');
            }
            deep += 1;
        } else if deep > 0 {
            deep -= 1;
            if deep == 0 {
                from = tag.end();
            }
        }
    }
    if deep == 0 {
        out.push_str(&text[from..]);
    }
    Cow::Owned(out.trim().to_string())
}

/// `text` without what stands between a tag and the one that closes it, and
/// without all that follows a tag that begins a line and is never closed. Any
/// other unclosed tag is a mention of it and stays.
pub fn strip_closed(text: &str) -> Cow<'_, str> {
    let (mut open, mut cuts) = (Vec::new(), Vec::new());
    for c in TAG.captures_iter(text) {
        let tag = c.get(0).expect("the whole match");
        if c[1].is_empty() {
            open.push(tag.start());
        } else if let Some(start) = open.pop() {
            cuts.push((start, tag.end()));
        }
    }
    let begins_line = |at: &usize| text[..*at].rsplit('\n').next().is_some_and(|l| l.trim().is_empty());
    cuts.extend(open.into_iter().find(begins_line).map(|at| (at, text.len())));
    if cuts.is_empty() {
        return Cow::Borrowed(text);
    }
    cuts.sort_unstable();
    let (mut out, mut from) = (String::new(), 0);
    for (start, end) in cuts {
        // One inside another is gone with it.
        if start >= from {
            out.push_str(&text[from..start]);
            out.push(' ');
        }
        from = from.max(end);
    }
    out.push_str(&text[from..]);
    Cow::Owned(out.trim().to_string())
}

/// `strip_closed` in place; whether anything went.
pub fn scrub_closed(text: &mut String) -> bool {
    let Cow::Owned(s) = strip_closed(text) else { return false };
    *text = s;
    true
}

/// `strip` in place.
pub fn scrub(text: &mut String) {
    if let Cow::Owned(s) = strip(text) {
        *text = s;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_marked_goes() {
        for (given, kept) in [
            ("a <private>b</private> c", "a   c"),
            ("a < PRIVATE >b< / Private >c", "a  c"),
            ("a <private>b\nc", "a"),
            ("<private>all</private>", ""),
            ("a\n```\n<private>\nkey\n</private>\n```\nz", "a\n```\n \n```\nz"),
            ("a <private>b <private>c</private> d</private> e", "a   e"),
            ("a <private/> b", "a"),
        ] {
            assert_eq!(strip(given), kept, "{given:?}");
        }
        for none in ["", " as it was ", "<privateKey>", "a </private> b", "private parts"] {
            assert!(matches!(strip(none), Cow::Borrowed(t) if t == none), "{none}");
        }
    }

    #[test]
    fn in_notes_a_mention_of_the_tag_takes_nothing_with_it() {
        for (given, kept) in [
            ("a <private>b</private> c", "a   c"),
            ("a\n<private>b\nc", "a"),
            ("a\n  <Private >\nb", "a"),
            ("<private>all", ""),
            ("a <private>b <private>c</private> d</private> e", "a   e"),
            // A mention, and further on a real one.
            ("Wrap it in `<private>`.\nb <private>c</private> d", "Wrap it in `<private>`.\nb   d"),
            ("x `<private>` y\n<private>\nz", "x `<private>` y"),
            ("<private>\na <private>b</private>\nc", ""),
        ] {
            assert_eq!(strip_closed(given), kept, "{given:?}");
        }
        for none in ["Use `<private>` for that.\nb", "- <private> hides it\nb", "a </private> b", " x "] {
            assert!(matches!(strip_closed(none), Cow::Borrowed(t) if t == none), "{none}");
        }
    }
}
