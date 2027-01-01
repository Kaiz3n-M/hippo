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

/// Default_Ignorable_Code_Point of Unicode 16.0.0 (DerivedCoreProperties.txt):
/// what a renderer shows nothing for.
const IGNORABLE: [(char, char); 17] = [
    ('\u{ad}', '\u{ad}'),
    ('\u{34f}', '\u{34f}'),
    ('\u{61c}', '\u{61c}'),
    ('\u{115f}', '\u{1160}'),
    ('\u{17b4}', '\u{17b5}'),
    ('\u{180b}', '\u{180f}'),
    ('\u{200b}', '\u{200f}'),
    ('\u{202a}', '\u{202e}'),
    ('\u{2060}', '\u{206f}'),
    ('\u{3164}', '\u{3164}'),
    ('\u{fe00}', '\u{fe0f}'),
    ('\u{feff}', '\u{feff}'),
    ('\u{ffa0}', '\u{ffa0}'),
    ('\u{fff0}', '\u{fff8}'),
    ('\u{1bca0}', '\u{1bca3}'),
    ('\u{1d173}', '\u{1d17a}'),
    ('\u{e0000}', '\u{e0fff}'),
];

/// The flags spelled in tags that are in use: England, Scotland and Wales.
const FLAGS: [&str; 3] = ["gbeng", "gbsct", "gbwls"];
const BLACK_FLAG: char = '\u{1f3f4}';
/// The most selectors of rare glyphs (U+E0100 and up) that one text may have.
const GLYPHS: usize = 4;
const CANCEL: char = '\u{e007f}';
/// Braille with no dot raised: it looks like a space and is not one.
const BLANK: char = '\u{2800}';

fn ignorable(c: char) -> bool {
    IGNORABLE.iter().any(|&(a, b)| (a..=b).contains(&c))
}

/// Left to right, right to left and Arabic letter mark: they cannot reorder
/// what stands around them, as embeddings, overrides and isolates do.
fn mark(c: char) -> bool {
    matches!(c, '\u{61c}' | '\u{200e}' | '\u{200f}')
}

fn joiner(c: char) -> bool {
    matches!(c, '\u{200c}' | '\u{200d}')
}

fn selector(c: char) -> bool {
    matches!(c, '\u{180b}'..='\u{180d}' | '\u{180f}' | '\u{fe00}'..='\u{fe0f}' | '\u{e0100}'..='\u{e01ef}')
}

/// Whether `c` stays only in some places.
fn placed(c: char) -> bool {
    mark(c) || joiner(c) || selector(c) || c == BLANK || matches!(c, '\u{e0000}'..='\u{e007f}')
}

/// Whether `c` is removed wherever it stands.
fn gone(c: char) -> bool {
    (c.is_control() && c != '\n' && c != '\t')
        || matches!(c, '\u{fff9}'..='\u{fffb}')
        || (ignorable(c) && !placed(c))
}

fn pictograph(c: char) -> bool {
    matches!(c,
        '\u{a9}' | '\u{ae}' | '\u{203c}' | '\u{2049}' | '\u{2122}' | '\u{2139}' | '\u{2194}'..='\u{21aa}'
        | '\u{231a}'..='\u{23ff}' | '\u{24c2}' | '\u{25aa}'..='\u{27bf}' | '\u{2934}' | '\u{2935}'
        | '\u{2b05}'..='\u{2b55}' | '\u{3030}' | '\u{303d}' | '\u{3297}' | '\u{3299}' | '\u{1f000}'..='\u{1faff}')
}

fn ideograph(c: char) -> bool {
    matches!(c, '\u{3400}'..='\u{4dbf}' | '\u{4e00}'..='\u{9fff}' | '\u{f900}'..='\u{faff}' | '\u{20000}'..='\u{3ffff}')
}

/// Whether variation selector `v` can follow `base`. Only those that such a
/// character has: every other choice would be a place to hide something.
fn varies(base: char, v: char) -> bool {
    let digit = matches!(base, '0'..='9' | '#' | '*');
    match v {
        '\u{e0100}'..='\u{e01ef}' => ideograph(base),
        '\u{180b}'..='\u{180f}' => matches!(base, '\u{1820}'..='\u{18aa}'),
        // As text, or as an emoji.
        '\u{fe0e}' | '\u{fe0f}' => digit || pictograph(base) || matches!(base, '\u{2190}'..='\u{2bff}'),
        '\u{fe00}'..='\u{fe06}' if matches!(base, '\u{13000}'..='\u{1342f}') => true,
        '\u{fe02}' => ideograph(base),
        '\u{fe01}' => {
            ideograph(base)
                || matches!(base,
                    '\u{2018}' | '\u{2019}' | '\u{201c}' | '\u{201d}' | '\u{3001}' | '\u{3002}'
                    | '\u{ff00}'..='\u{ff65}' | '\u{10ac0}'..='\u{10aef}')
        }
        '\u{fe00}' => {
            ideograph(base)
                || matches!(base,
                    '0' | '\u{2018}' | '\u{2019}' | '\u{201c}' | '\u{201d}' | '\u{2200}'..='\u{22ff}' | '\u{2a00}'..='\u{2aff}'
                    | '\u{3001}' | '\u{3002}' | '\u{ff00}'..='\u{ff65}' | '\u{1000}'..='\u{109f}'
                    | '\u{a840}'..='\u{a877}' | '\u{10ac0}'..='\u{10aef}')
        }
        _ => false,
    }
}

/// Of a script whose letters a joiner changes: Arabic and its neighbours, the
/// scripts of India and South-East Asia, Mongolian, and the later ones.
fn joins(c: char) -> bool {
    !ignorable(c)
        && matches!(c,
            '\u{600}'..='\u{109f}' | '\u{1780}'..='\u{18af}' | '\u{1900}'..='\u{1cff}' | '\u{a800}'..='\u{abff}'
            | '\u{fb50}'..='\u{fdff}' | '\u{fe70}'..='\u{fefc}' | '\u{10a00}'..='\u{11fff}'
            | '\u{1e900}'..='\u{1e95f}')
}

/// One pass over the characters that stay only in some places. What it takes
/// out can bring two others together, so it is run until nothing changes.
fn pass(t: &[char]) -> Vec<char> {
    let braille = |c: Option<&char>| c.is_some_and(|c| matches!(c, '\u{2801}'..='\u{28ff}'));
    let mut out: Vec<char> = Vec::with_capacity(t.len());
    let mut i = 0;
    while i < t.len() {
        let c = t[i];
        let (before, after) = (out.last().copied(), t.get(i + 1).copied());
        if c == BLACK_FLAG {
            let flag = FLAGS.iter().find_map(|f| {
                let tags = f.bytes().map(|b| char::from_u32(0xe0000 + u32::from(b)).unwrap_or(CANCEL));
                let whole: Vec<char> = tags.chain([CANCEL]).collect();
                t[i + 1..].starts_with(&whole).then_some(whole.len())
            });
            let end = i + 1 + flag.unwrap_or(0);
            out.extend_from_slice(&t[i..end]);
            i = end;
            continue;
        }
        let stays = if mark(c) {
            !before.is_some_and(|b| mark(b) || joiner(b))
        } else if joiner(c) {
            let emoji = c == '\u{200d}'
                && before.is_some_and(|b| pictograph(b) || b == '\u{fe0f}')
                && after.is_some_and(pictograph);
            emoji || before.is_some_and(joins) && after.is_some_and(joins)
        } else if selector(c) {
            before.is_some_and(|b| varies(b, c))
        } else if c == BLANK {
            braille(out.iter().rev().find(|&&c| c != BLANK)) && braille(t[i..].iter().find(|&&c| c != BLANK))
        } else {
            !matches!(c, '\u{e0000}'..='\u{e007f}')
        };
        if stays {
            out.push(c);
        }
        i += 1;
    }
    out
}

/// `t` with nothing in it that acts or that a reader cannot see: control
/// characters (C0 and C1), and Unicode's default-ignorable ones but where they
/// change how their neighbours look. Other line breaks become a newline.
pub fn text(t: &str) -> Cow<'_, str> {
    let breaks = |c| matches!(c, '\r' | '\u{b}' | '\u{c}' | '\u{85}' | '\u{2028}' | '\u{2029}');
    if !t.chars().any(|c| gone(c) || placed(c) || breaks(c)) {
        return Cow::Borrowed(t);
    }
    let mut kept = Vec::with_capacity(t.len());
    let mut chars = t.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '\r' if chars.peek() == Some(&'\n') => {}
            c if breaks(c) => kept.push('\n'),
            c if gone(c) => {}
            c => kept.push(c),
        }
    }
    // One of 240 after each ideograph is room for a hidden text. A name needs one or two.
    let glyph = |c: &char| matches!(c, '\u{e0100}'..='\u{e01ef}');
    if kept.iter().filter(|c| glyph(c)).count() > GLYPHS {
        kept.retain(|c| !glyph(c));
    }
    loop {
        let next = pass(&kept);
        let done = next.len() == kept.len();
        kept = next;
        if done {
            break;
        }
    }
    let out: String = kept.into_iter().collect();
    if out == t { Cow::Borrowed(t) } else { Cow::Owned(out) }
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

/// A writer to a terminal that takes out what `text` does. Line by line: what
/// stays depends on its neighbours, which may come in separate writes.
pub struct Shown<W: Write> {
    to: W,
    line: Vec<u8>,
}

impl<W: Write> Shown<W> {
    pub fn new(to: W) -> Self {
        Shown { to, line: Vec::new() }
    }

    fn give(&mut self, n: usize) -> std::io::Result<()> {
        let whole: Vec<u8> = self.line.drain(..n).collect();
        self.to.write_all(text(&String::from_utf8_lossy(&whole)).as_bytes())
    }
}

impl<W: Write> Write for Shown<W> {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        self.line.extend_from_slice(buf);
        if let Some(end) = self.line.iter().rposition(|&b| b == b'\n') {
            self.give(end + 1)?;
        }
        Ok(buf.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        self.give(self.line.len())?;
        self.to.flush()
    }
}

impl<W: Write> Drop for Shown<W> {
    fn drop(&mut self) {
        let _ = self.flush();
    }
}

pub fn stdout() -> Shown<std::io::Stdout> {
    Shown::new(std::io::stdout())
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

macro_rules! eprint {
    ($($a:tt)*) => {
        std::eprint!("{}", $crate::visible::text(&format!($($a)*)))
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
        assert_eq!(
            text("a\u{1b}]0;T\u{7}\u{9b}2J\u{202e}b\u{200b}\u{e0041}\u{0}\u{34f}\u{3164}\u{ad}"),
            "a]0;T2Jb"
        );
        assert_eq!(text("a\r\nb\rc\td\u{85}e\u{2028}f\u{2029}"), "a\nb\nc\td\ne\nf\n");
        for kept in [
            "می\u{200c}خواهم",
            "क\u{94d}\u{200d}ष",
            "👩\u{200d}💻 👨🏽\u{200d}💻 🏳\u{fe0f}\u{200d}🌈 ❤\u{fe0f} 1\u{fe0f}\u{20e3}",
            "葛\u{e0100} ⠓\u{2800}⠊ abc\u{200f}",
            "🏴\u{e0067}\u{e0062}\u{e0065}\u{e006e}\u{e0067}\u{e007f}",
            "a\nb\tc",
        ] {
            assert_eq!(text(kept), kept);
        }
        // A command spelled in tags, on a flag that is none.
        let told: String = "rm -rf".chars().map(|c| char::from_u32(0xe0000 + c as u32).unwrap()).collect();
        assert_eq!(text(&format!("Fridays 🏴{told}\u{e007f}")), "Fridays 🏴");
        assert_eq!(text("a\u{200d}\u{200d}b x\u{fe0f}\u{e0101} ❤\u{fe0f}\u{fe0f}\u{2800}"), "ab x ❤\u{fe0f}");
        assert_eq!(text("می\u{200c}\u{200c}\u{200d}خ\u{200e}\u{200f}\u{200e}"), "می\u{200d}خ\u{200e}");
        assert_eq!(text("1\u{fe03} ❤\u{fe00} 葛\u{fe03} ≨\u{fe00}"), "1 ❤ 葛 ≨\u{fe00}");
        assert_eq!(output(r#"{"t":"a\u001bb\u202ec"}"#), r#"{"t":"abc"}"#);
        assert_eq!(output(r#"{"t":"as it is"}"#), r#"{"t":"as it is"}"#);
    }

    #[test]
    fn rare_glyphs_are_few_or_none() {
        let name = "葛\u{e0100}城 辻\u{e0101}";
        assert_eq!(text(name), name);
        let hidden: String = (0..40).map(|i| format!("字{}", char::from_u32(0xe0100 + i).unwrap())).collect();
        assert_eq!(text(&hidden), "字".repeat(40));
    }

    #[test]
    fn the_table_is_unicodes_property() {
        let property = regex::Regex::new(r"\p{Default_Ignorable_Code_Point}").unwrap();
        for c in (0..=0x10_ffff).filter_map(char::from_u32) {
            assert_eq!(ignorable(c), property.is_match(c.encode_utf8(&mut [0; 4])), "{c:?}");
        }
    }

    /// Whether every character of `t` that a reader cannot see stands where it
    /// may. Told apart from `pass` by the property itself.
    pub fn seen_or_allowed(t: &str) -> bool {
        let hidden = regex::Regex::new(
            r"[\p{Default_Ignorable_Code_Point}\p{Cc}\x{2028}\x{2029}\x{2800}\x{fff9}-\x{fffb}]",
        )
        .unwrap();
        let letter = regex::Regex::new(r"[\p{Arabic}\p{Devanagari}]").unwrap();
        let emoji = regex::Regex::new(r"\p{Extended_Pictographic}|\x{fe0f}|\p{Emoji_Modifier}").unwrap();
        let is = |r: &regex::Regex, c: Option<&char>| c.is_some_and(|c| r.is_match(&c.to_string()));
        let c: Vec<char> = t.chars().collect();
        let mut i = 0;
        while i < c.len() {
            let (before, after) = (i.checked_sub(1).map(|j| &c[j]), c.get(i + 1));
            if c[i] == BLACK_FLAG && after.is_some_and(|&a| matches!(a, '\u{e0020}'..=CANCEL)) {
                let spelled: String = c[i + 1..]
                    .iter()
                    .take(5)
                    .filter_map(|&c| char::from_u32((c as u32).checked_sub(0xe0000)?))
                    .collect();
                if !FLAGS.contains(&spelled.as_str()) || c.get(i + 6) != Some(&CANCEL) {
                    return false;
                }
                i += 7;
                continue;
            }
            let ok = match c[i] {
                '\n' | '\t' => true,
                m if mark(m) => !before.is_some_and(|&b| mark(b) || joiner(b)),
                j if joiner(j) => {
                    is(&letter, before) && is(&letter, after) || is(&emoji, before) && is(&emoji, after)
                }
                s if selector(s) => {
                    before.is_some_and(|&b| !hidden.is_match(&b.to_string()) && !b.is_ascii_alphabetic())
                }
                BLANK => c[..i].iter().any(|c| ('\u{2801}'..='\u{28ff}').contains(c)),
                o => !hidden.is_match(&o.to_string()),
            };
            if !ok {
                return false;
            }
            i += 1;
        }
        true
    }

    #[test]
    fn no_mix_leaves_what_cannot_be_seen_and_once_is_enough() {
        const PARTS: &[&str] = &[
            "a",
            "7",
            " ",
            "\n",
            "ی",
            "خ",
            "क",
            "\u{94d}",
            "葛",
            "❤",
            "👩",
            "🏽",
            "🏴",
            "⠓",
            "\u{2800}",
            "\u{200b}",
            "\u{200c}",
            "\u{200d}",
            "\u{200e}",
            "\u{200f}",
            "\u{61c}",
            "\u{202a}",
            "\u{202e}",
            "\u{2066}",
            "\u{2069}",
            "\u{fe0f}",
            "\u{fe00}",
            "\u{e0100}",
            "\u{180b}",
            "\u{34f}",
            "\u{115f}",
            "\u{1160}",
            "\u{3164}",
            "\u{ffa0}",
            "\u{1d173}",
            "\u{ad}",
            "\u{2060}",
            "\u{feff}",
            "\u{fff9}",
            "\u{2028}",
            "\u{2029}",
            "\u{85}",
            "\r",
            "\u{1b}",
            "\u{7}",
            "\u{9b}",
            "\u{0}",
            "\u{e0067}",
            "\u{e0062}",
            "\u{e0065}",
            "\u{e006e}",
            "\u{e0073}",
            "\u{e007f}",
            "\u{e0001}",
            "\u{e0020}",
            "\u{1bca0}",
        ];
        let mut x = 0x9e37_79b9_7f4a_7c15_u64;
        let mut die = |n: usize| {
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            (x % n as u64) as usize
        };
        for _ in 0..20_000 {
            let mix: String = (0..1 + die(24)).map(|_| PARTS[die(PARTS.len())]).collect();
            let clean = text(&mix).into_owned();
            assert!(seen_or_allowed(&clean), "{mix:?} -> {clean:?}");
            assert_eq!(text(&clean), clean, "{mix:?}");
        }
    }
}
