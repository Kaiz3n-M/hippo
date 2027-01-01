//! How long a memory and its labels may be: one place for every way in. Who
//! saves by hand, by a tool or on the page is told that it is too long, and
//! nothing is saved. An import and a team's file come from a store that took
//! it: their texts stay whole, and a label is cut, which is said. What an older
//! version stored stays as it is, and only what is shown of it is cut.

use crate::playbook;
use std::borrow::Cow;

/// Longest memory that is saved, in characters. A longer one is no fact but
/// a document: indexing it holds up the server (100,000 characters for
/// seconds, a million for minutes), and one reply with it is more than an
/// agent accepts, so that it gets nothing at all.
pub const TEXT: usize = 20_000;
pub const KEY: usize = 200;
pub const TAG: usize = 100;
pub const TAGS: usize = 20;
/// Of all tags of one memory, this many characters are shown.
const SHOWN: usize = 400;

fn chars(s: &str) -> usize {
    s.chars().count()
}

/// The key of a playbook is made of its name.
fn most(key: &str) -> usize {
    if key.starts_with(playbook::PREFIX) { playbook::MAX_CHARS } else { KEY }
}

/// Why this is not saved, if something in it is too long.
pub fn refuse(text: &str, key: Option<&str>, tags: &[String]) -> Option<String> {
    let n = chars(text);
    if n > TEXT {
        return Some(format!(
            "not saved: {n} characters, and a memory holds at most {TEXT}. Save what matters as one or a few \
             short facts, and name the file or link that has the rest"
        ));
    }
    if let Some(k) = key.filter(|k| chars(k) > most(k)) {
        return Some(format!(
            "not saved: the key has {} characters, and may have {}. A key is a short name, such as \"user.city\"; \
             what it says goes in the text",
            chars(k),
            most(k)
        ));
    }
    if let Some(t) = tags.iter().find(|t| chars(t) > TAG) {
        return Some(format!(
            "not saved: a tag has {} characters, and may have {TAG}. A tag is a word or two; what it says goes in \
             the text",
            chars(t)
        ));
    }
    (tags.len() > TAGS).then(|| format!("not saved: {} tags, and a memory takes {TAGS}", tags.len()))
}

/// Why nothing is saved under `name`, which a tool or a command gave.
pub fn refuse_name(name: &str) -> Option<String> {
    (chars(name) > KEY).then(|| format!("not saved: a namespace has up to {KEY} characters"))
}

/// The first `n` characters of `s`, and that there were more.
fn head(s: &str, n: usize) -> Cow<'_, str> {
    match s.char_indices().nth(n) {
        Some(_) => format!("{}\u{2026}", s.chars().take(n - 1).collect::<String>()).into(),
        None => s.into(),
    }
}

/// `key` as it is stored. Of a longer one its start and a number made of all of
/// it, the same on every machine: two that start alike stay two.
pub fn key(key: &str) -> Cow<'_, str> {
    if chars(key) <= most(key) {
        return key.into();
    }
    // FNV-1a
    let hash =
        key.bytes().fold(0xcbf2_9ce4_8422_2325_u64, |h, b| (h ^ u64::from(b)).wrapping_mul(0x100_0000_01b3));
    format!("{}-{hash:016x}", key.chars().take(most(key) - 17).collect::<String>()).into()
}

/// Cut `tags` as they are stored; whether anything was cut.
pub fn tags(tags: &mut Vec<String>) -> bool {
    let long = tags.len() > TAGS || tags.iter().any(|t| chars(t) > TAG);
    tags.truncate(TAGS);
    for t in tags.iter_mut().filter(|t| chars(t) > TAG) {
        *t = head(t, TAG).into_owned();
    }
    long
}

/// What an import says of `n` memories with a label that was cut.
pub fn cut(n: usize) -> String {
    format!(
        "cut a label that was too long in {n} of them (a key has up to {KEY} characters, a tag {TAG}, and {TAGS} tags)"
    )
}

/// A key as it is shown.
pub fn key_shown(key: &str) -> Cow<'_, str> {
    head(key, KEY)
}

/// Tags as they are shown, " #one #two".
pub fn tags_shown(tags: &[&str]) -> String {
    let (mut out, mut used) = (String::new(), 0);
    for (i, t) in tags.iter().enumerate() {
        let t = head(t, TAG);
        used += chars(&t);
        if used > SHOWN {
            out.push_str(&format!(" (and {} more tags)", tags.len() - i));
            break;
        }
        out.push_str(&format!(" #{t}"));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn labels_are_refused_cut_and_shown_by_one_measure() {
        let (a, b) = (format!("{}a", "k".repeat(900)), format!("{}b", "k".repeat(900)));
        assert!(refuse("t", Some(&a), &[]).unwrap().contains("key"));
        assert!(refuse("t", None, &["x".repeat(TAG + 1)]).unwrap().contains("tag"));
        assert!(refuse("t", None, &vec!["x".to_string(); TAGS + 1]).unwrap().contains("21 tags"));
        assert!(refuse(&"\u{e9}".repeat(TEXT + 1), None, &[]).unwrap().contains("20001"));
        let full = vec!["\u{e9}".repeat(TAG); TAGS];
        assert_eq!(refuse(&"\u{e9}".repeat(TEXT), Some(&"\u{e9}".repeat(KEY)), &full), None);
        assert_eq!((chars(&key(&a)), key(&a) == key(&b)), (KEY, false));
        assert_eq!(key(&key(&a)), key(&a), "once cut, it stays");
        assert_eq!(key("user.city"), "user.city");
        let mut long = vec!["ok".to_string(), "x".repeat(5000)];
        assert!(tags(&mut long) && !tags(&mut long));
        assert_eq!((long[0].as_str(), chars(&long[1])), ("ok", TAG));
        assert_eq!(tags_shown(&["a", "b c"]), " #a #b c");
        let many = "x".repeat(90);
        let shown = tags_shown(&[many.as_str(); 50]);
        assert!(shown.ends_with("(and 46 more tags)") && chars(&shown) < 500, "{shown}");
    }
}
