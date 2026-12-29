//! `<private>…</private>` in what a user writes: that part is not stored, not
//! sent to a model and not searched with. It is taken out wherever text comes
//! in: a prompt, a dialog answer, a transcript, `remember`, an import, a
//! search. The agent's own provider still has the whole message.

use regex::Regex;
use std::borrow::Cow;
use std::sync::LazyLock;

/// Said with a prompt that has such a part, and at no other time.
pub const HINT: &str =
    "hippo: part of this message is marked private. Never save it with remember, in any words.\n";

/// An opening or closing tag, in any case and spacing.
static TAG: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)<\s*(/?)\s*private(?:\s[^<>]*)?\s*/?>").expect("a pattern"));

/// Whether `text` has a part that is not to be kept.
pub fn marked(text: &str) -> bool {
    TAG.captures_iter(text).any(|c| c[1].is_empty())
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
}
