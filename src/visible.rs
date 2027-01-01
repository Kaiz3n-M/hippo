//! Text that can act on nothing and hides nothing. A note may come from a
//! cloned repository or a file: shown raw, it could rewrite the user's screen,
//! or carry words that a person does not see and an agent reads.
//!
//! It is taken out where text comes in, and again where it goes out, for what
//! older versions stored. The macros below stand in for the standard ones in
//! all modules after this one.

use serde_json::Value;
use std::borrow::Cow;
use std::io::Write;

/// Whether `c` is removed. Newline and tab stay, and so do the joiners that
/// scripts and emoji need (U+200C, U+200D, variation selectors).
fn hidden(c: char) -> bool {
    matches!(c,
        '\u{ad}' | '\u{61c}' | '\u{180e}' | '\u{200b}' | '\u{200e}' | '\u{200f}' | '\u{202a}'..='\u{202e}'
        | '\u{2060}'..='\u{2064}' | '\u{2066}'..='\u{206f}' | '\u{feff}' | '\u{fff9}'..='\u{fffb}'
        | '\u{e0000}'..='\u{e007f}')
        || (c.is_control() && c != '\n' && c != '\t')
}

/// `t` without control characters (C0 and C1), bidirectional controls and
/// invisible characters. Other line breaks become a newline.
pub fn text(t: &str) -> Cow<'_, str> {
    if !t.chars().any(hidden) {
        return Cow::Borrowed(t);
    }
    let mut out = String::with_capacity(t.len());
    let mut chars = t.chars().peekable();
    // Inside the tags that spell a flag after U+1F3F4, such as England's.
    let mut flag = false;
    while let Some(c) = chars.next() {
        flag = c == '\u{1f3f4}' || flag && matches!(c, '\u{e0020}'..='\u{e007e}');
        match c {
            '\r' if chars.peek() == Some(&'\n') => {}
            '\r' | '\u{b}' | '\u{c}' | '\u{85}' => out.push('\n'),
            '\u{e0020}'..='\u{e007e}' if flag => out.push(c),
            // The tag that ends a flag.
            '\u{e007f}' if out.ends_with(|p| matches!(p, '\u{e0020}'..='\u{e007e}')) => out.push(c),
            c if hidden(c) => {}
            c => out.push(c),
        }
    }
    Cow::Owned(out)
}

/// `text` for every string of `v`, names of fields included. Whether any changed.
pub fn value(v: &mut Value) -> bool {
    match v {
        Value::String(s) => match text(s) {
            Cow::Owned(clean) => {
                *s = clean;
                true
            }
            Cow::Borrowed(_) => false,
        },
        Value::Array(a) => a.iter_mut().fold(false, |changed, v| value(v) | changed),
        Value::Object(o) => o.values_mut().fold(false, |changed, v| value(v) | changed),
        _ => false,
    }
}

/// What is handed to a program: if it is JSON, the strings inside it too, where
/// an escape character is written as `\u001b` and read back as itself.
pub fn output(s: &str) -> Cow<'_, str> {
    if let Ok(mut v) = serde_json::from_str::<Value>(s)
        && value(&mut v)
    {
        return Cow::Owned(v.to_string());
    }
    text(s)
}

/// A writer to a terminal that takes out what `text` does.
pub struct Shown<W: Write>(pub W);

impl<W: Write> Write for Shown<W> {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        self.0.write_all(text(&String::from_utf8_lossy(buf)).as_bytes())?;
        Ok(buf.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        self.0.flush()
    }
}

pub fn stdout() -> Shown<std::io::Stdout> {
    Shown(std::io::stdout())
}

macro_rules! println {
    () => {
        std::println!()
    };
    ($($a:tt)*) => {
        std::println!("{}", $crate::visible::text(&format!($($a)*)))
    };
}

macro_rules! print {
    ($($a:tt)*) => {
        std::print!("{}", $crate::visible::text(&format!($($a)*)))
    };
}

macro_rules! eprintln {
    () => {
        std::eprintln!()
    };
    ($($a:tt)*) => {
        std::eprintln!("{}", $crate::visible::text(&format!($($a)*)))
    };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_acts_or_hides_goes_and_what_writes_a_language_stays() {
        assert_eq!(text("a\u{1b}]0;T\u{7}\u{9b}2J\u{202e}b\u{200b}\u{e0041}\u{0}"), "a]0;T2Jb");
        assert_eq!(text("a\r\nb\rc\td\u{85}e"), "a\nb\nc\td\ne");
        for kept in ["می\u{200c}خواهم", "👩\u{200d}💻 ❤\u{fe0f}", "🏴\u{e0067}\u{e0062}\u{e007f}", "a\nb\tc"]
        {
            assert_eq!(text(kept), kept);
        }
        assert_eq!(text("🏴\u{e0067}\u{e007f}\u{e0041}x"), "🏴\u{e0067}\u{e007f}x");
        assert_eq!(output(r#"{"t":"a\u001bb\u202ec"}"#), r#"{"t":"abc"}"#);
        assert_eq!(output(r#"{"t":"as it is"}"#), r#"{"t":"as it is"}"#);
    }
}
