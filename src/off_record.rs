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
/// (`Queued`) stands in a line of the queue too; what follows answers it as
/// well as the message before, so it can only begin the holding back. Its words
/// are looked for in the whole line, whatever its shape.
pub fn hushed(v: &Value, was: bool) -> bool {
    if ["isMeta", "isSidechain", "isCompactSummary"].iter().any(|k| v[*k] == true) {
        return was;
    }
    let content = &v["message"]["content"];
    match v["type"].as_str() {
        Some("assistant") => was,
        Some("user") if v["attachment"].is_null() => {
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

/// The messages a user typed while the assistant worked. In a transcript of
/// Claude Code such a one is no message but an attachment:
/// `{"type": "attachment", "attachment": {"type": "queued_command",
/// "commandMode": "prompt", "prompt": …}}`. Every reader passes its lines
/// through here, in order, and then finds a user's message in its place.
#[derive(Default)]
pub struct Queued(Vec<Waits>);

/// Such a message that may come once more.
struct Waits {
    text: String,
    ids: Vec<String>,
    /// Whether the assistant has said something since.
    answered: bool,
}

impl Queued {
    /// Whether a line may be one, before it is parsed.
    pub fn may_be(line: &str) -> bool {
        line.contains("\"queued_command\"")
    }

    /// `v` as a user's message if it is one typed so. What a program put in the
    /// queue is left as it is: a shell command, the end of a task, the message
    /// of another agent, a scheduled prompt. A text that comes a second time,
    /// with the same id or before the assistant has said anything, is marked as
    /// `isMeta`, which no reader takes for the user's. After an answer the same
    /// words are typed again on purpose ("run the tests again").
    pub fn take(&mut self, v: &mut Value) {
        let meta = |v: &Value| ["isMeta", "isSidechain", "isCompactSummary"].iter().any(|k| v[*k] == true);
        let a = &v["attachment"];
        let queued = v["type"] == "attachment" && a["type"] == "queued_command";
        if v["type"] == "assistant" && !meta(v) && speaks(&v["message"]["content"]) {
            self.0.iter_mut().for_each(|w| w.answered = true);
        }
        if meta(v) || !queued && (v["type"] != "user" || self.0.is_empty()) {
            return;
        }
        let ours = |v: &Value| {
            (v["origin"].is_null() || v["origin"]["kind"] == "human") && v["scheduledTaskId"].is_null()
        };
        if queued && (a["commandMode"] != "prompt" || meta(a) || !ours(a) || !ours(v)) {
            return;
        }
        let content = if queued { a["prompt"].clone() } else { v["message"]["content"].clone() };
        let text = typed(&content).trim().to_string();
        if !marked(&text) && session::typed_text(&content).is_none() {
            return;
        }
        let ids: Vec<String> =
            [&a["source_uuid"], &a["delivery_id"], &v["source_uuid"], &v["delivery_id"], &v["uuid"]]
                .iter()
                .filter_map(|x| x.as_str().map(str::to_string))
                .collect();
        let same = |w: &Waits| w.text == text && (!w.answered || w.ids.iter().any(|i| ids.contains(i)));
        let again = self.0.iter().position(same);
        if queued {
            v["type"] = "user".into();
            v["message"] = json!({"role": "user", "content": content});
            if again.is_none() {
                self.0.push(Waits { text, ids, answered: false });
            }
        } else if let Some(i) = again {
            self.0.remove(i);
        }
        if again.is_some() {
            v["isMeta"] = true.into();
        }
    }

    /// Whether one may come once more: then what the assistant says counts.
    pub fn waits(&self) -> bool {
        !self.0.is_empty()
    }
}

/// Whether the assistant says something in `content`, and does not only call a tool.
fn speaks(content: &Value) -> bool {
    let said = |t: &str| !t.trim().is_empty();
    content.as_str().is_some_and(said)
        || content.as_array().into_iter().flatten().any(|i| i["text"].as_str().is_some_and(said))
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
    fn a_message_typed_while_the_agent_works_is_the_users_once() {
        let line = |a: Value| {
            let mut v = json!({"type": "attachment", "attachment": {"type": "queued_command"}});
            v["attachment"].as_object_mut().unwrap().extend(a.as_object().unwrap().clone());
            v
        };
        let is = |v: &Value| v["type"] == "user" && v["isMeta"] != true;
        for a in [
            json!({"commandMode": "prompt", "prompt": "use pnpm"}),
            json!({"commandMode": "prompt", "prompt": [{"type": "text", "text": "use pnpm"}, {"type": "image"}]}),
            json!({"commandMode": "prompt", "prompt": "use pnpm", "origin": {"kind": "human"}}),
        ] {
            let (mut q, mut v) = (Queued::default(), line(a));
            assert!(Queued::may_be(&v.to_string()));
            q.take(&mut v);
            assert!(is(&v) && session::typed_text(&v["message"]["content"]).unwrap() == "use pnpm", "{v}");
            // The same as the next message, and later in earnest.
            let next = json!({"type": "user", "message": {"content": "use pnpm"}});
            let seen = [(); 2].map(|()| {
                let mut v = next.clone();
                q.take(&mut v);
                is(&v)
            });
            assert_eq!(seen, [false, true]);
        }
        // After an answer the same words are a new message, unless the id is the same.
        let ask =
            |id: &str| line(json!({"commandMode": "prompt", "prompt": "run it again", "source_uuid": id}));
        let says = |t: Value| json!({"type": "assistant", "message": {"content": [t]}});
        let text = says(json!({"type": "text", "text": "Two failures."}));
        let tool = says(json!({"type": "tool_use", "name": "Bash", "input": {"command": "make"}}));
        for (between, id, counts) in [(&text, "b", true), (&text, "a", false), (&tool, "b", false)] {
            let (mut q, mut first, mut b, mut again) =
                (Queued::default(), ask("a"), between.clone(), ask(id));
            [&mut first, &mut b, &mut again].into_iter().for_each(|v| q.take(v));
            assert!(is(&first) && is(&again) == counts, "{between} {id}");
        }
        for a in [
            json!({"prompt": "use pnpm"}),
            json!({"commandMode": "bash", "prompt": "use pnpm"}),
            json!({"commandMode": "task-notification", "prompt": "use pnpm"}),
            json!({"commandMode": "prompt", "prompt": "<task-notification>use pnpm</task-notification>"}),
            json!({"commandMode": "prompt", "prompt": "<teammate-message teammate_id=\"a\">use pnpm</teammate-message>"}),
            json!({"commandMode": "prompt", "prompt": "use pnpm", "origin": {"kind": "peer"}}),
            json!({"commandMode": "prompt", "prompt": "use pnpm", "isMeta": true}),
            json!({"commandMode": "prompt", "prompt": "use pnpm", "scheduledTaskId": "t1"}),
        ] {
            let was = line(a);
            let mut v = was.clone();
            Queued::default().take(&mut v);
            assert_eq!(v, was);
        }
        let mut side = line(json!({"commandMode": "prompt", "prompt": "use pnpm"}));
        side["isSidechain"] = true.into();
        Queued::default().take(&mut side);
        assert_eq!(side["type"], "attachment");
    }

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
