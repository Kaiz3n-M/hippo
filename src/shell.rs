//! Commands that hippo-mem shows for somebody to run: a person pastes them, an agent
//! runs them. What comes from outside, such as a folder's name or a note's text, is put in
//! only if no shell makes anything else of it (sh, zsh, fish, PowerShell, cmd).

/// A name as one word of a command, or None if it is only to be told, not run.
pub fn word(name: &str) -> Option<String> {
    let bare = |c: char| c.is_ascii_alphanumeric() || "._-/".contains(c);
    let fine = |c: char| c.is_alphanumeric() || " ._-/@+:,".contains(c);
    if name.trim().is_empty() || !name.chars().all(fine) || instructs(name) {
        return None;
    }
    // PowerShell parts `-a.b` at the dot, so a dash in front takes quotes.
    let plain = name.chars().all(bare) && !name.starts_with('-');
    Some(if plain { name.to_string() } else { format!("\"{name}\"") })
}

/// `-n shop`, `-n "my shop"`, `"-n=-shop"`; a flag of two dashes likewise.
pub fn option(flag: &str, name: &str) -> Option<String> {
    let w = word(name)?;
    Some(if name.starts_with('-') { format!("\"{flag}={name}\"") } else { format!("{flag} {w}") })
}

/// `option`, and any other value in single quotes, inside which sh, zsh and fish
/// run nothing. None on Windows, whose shells do not agree on a quote, and for
/// what cannot be seen.
pub fn pasted(flag: &str, value: &str) -> Option<String> {
    option(flag, value).or_else(|| {
        let shown: String =
            value.chars().filter(|c| !"\"\u{201c}\u{201d}\u{201e}\u{201f}".contains(*c)).collect();
        // fish reads a backslash inside single quotes.
        if cfg!(windows) || value.is_empty() || value.contains('\\') || seen(&shown) != shown {
            return None;
        }
        let join = if value.starts_with('-') { "=" } else { " " };
        Some(format!("{flag}{join}'{}'", value.replace('\'', "'\\''")))
    })
}

/// A name behind everything else in the command.
pub fn last(name: &str) -> Option<String> {
    word(name).map(|w| if name.starts_with('-') { format!("-- {w}") } else { w })
}

/// `last`, and a name with other signs, such as `a (1)` or `it's`, in quotes as a sentence
/// is. Only in double ones, which every shell reads alike: a name with a `$` or a backtick
/// is told and never put in a command.
pub fn given(name: &str) -> Option<String> {
    let clear = !instructs(name) && !name.contains(['$', '`', '\\', '!', '%']) && !name.chars().any(unseen);
    last(name).or_else(|| sentence(name).filter(|_| clear))
}

/// `option` for such a name.
pub fn given_option(flag: &str, name: &str) -> Option<String> {
    option(flag, name)
        .or_else(|| given(name).filter(|_| !name.starts_with('-')).map(|n| format!("{flag} {n}")))
}

/// A sentence, behind everything else in the command. PowerShell takes curly quotes for
/// straight ones, and cmd knows no single ones.
pub fn sentence(text: &str) -> Option<String> {
    let has = |signs: &str| text.chars().any(|c| c.is_control() || signs.contains(c));
    let quoted = if text.trim().is_empty() {
        return None;
    } else if !has("\"$`\\!%\u{201c}\u{201d}\u{201e}") {
        format!("\"{text}\"")
    } else if !cfg!(windows) && !has("'\\\u{2018}\u{2019}\u{201a}\u{201b}") {
        format!("'{text}'")
    } else {
        return None;
    };
    Some(if text.starts_with('-') { format!("-- {quoted}") } else { quoted })
}

/// A folder, a remote or an import can have any name, and agents read these sentences.
fn instructs(name: &str) -> bool {
    crate::inject::key(Some(name)).is_some()
}

/// Signs that take no room or turn the text round.
fn unseen(c: char) -> bool {
    matches!(c,
        '\u{ad}' | '\u{34f}' | '\u{61c}' | '\u{115f}' | '\u{1160}' | '\u{17b4}' | '\u{17b5}'
        | '\u{180b}'..='\u{180f}' | '\u{200b}'..='\u{200f}' | '\u{2028}'..='\u{202e}' | '\u{2060}'..='\u{206f}'
        | '\u{2800}' | '\u{3164}' | '\u{fe00}'..='\u{fe0f}' | '\u{feff}' | '\u{ffa0}' | '\u{fff9}'..='\u{fffb}'
        | '\u{e0000}'..='\u{e0fff}')
}

/// A name as it stands in our own text: on one line, a double quote as a single one, and
/// what cannot be seen as its number, so that it can't end where we did not end it. The
/// joiners that Persian and Indic names are written with are only left out.
pub fn seen(name: &str) -> String {
    let mut out = String::with_capacity(name.len());
    for c in name.chars() {
        match c {
            '\u{200c}' | '\u{200d}' | '\u{fe0f}' => {}
            '"' | '\u{201c}'..='\u{201f}' | '\u{2033}' | '\u{2036}' | '\u{ff02}' => out.push('\''),
            c if unseen(c) => out.push_str(&format!("\\u{{{:x}}}", c as u32)),
            c if c.is_control() => out.push(' '),
            c => out.push(c),
        }
    }
    out
}

/// `seen`, in quotes.
pub fn told(name: &str) -> String {
    if instructs(name) {
        return "a name that reads like an instruction".into();
    }
    format!("\"{}\"", crate::limits::key_shown(&seen(name)))
}

#[cfg(test)]
mod tests {
    use super::*;

    const NASTY: &[&str] = &[
        "$(touch x)",
        "a`touch x`b",
        "sho\"p",
        "a\\b",
        "n;touch x",
        "a|b",
        "a&b",
        "a>b",
        "a\ntouch x",
        "it's",
        "100%",
        "a!b",
        "#a",
        "~",
        "*",
        "a\u{201d}; b",
        "a\u{2019}b",
        "{a,b}",
        "\u{1b}[2J",
        "",
    ];

    #[test]
    fn a_name_is_a_word_or_nothing() {
        for n in NASTY {
            assert_eq!((word(n), option("-n", n), last(n)), (None, None, None), "{n:?}");
        }
        assert_eq!(option("-n", "shop").unwrap(), "-n shop");
        assert_eq!(option("-n", "my shop").unwrap(), "-n \"my shop\"");
        assert_eq!(option("-n", "-shop").unwrap(), "\"-n=-shop\"");
        assert_eq!(option("-n", "-a.b").unwrap(), "\"-n=-a.b\"");
        assert_eq!(option("--from", "-my shop").unwrap(), "\"--from=-my shop\"");
        assert_eq!(last("-shop").unwrap(), "-- \"-shop\"");
        assert_eq!(last("\u{fc}ber").unwrap(), "\"\u{fc}ber\"");
        assert_eq!(told("a\nhippo-mem x"), "\"a hippo-mem x\"");
        assert_eq!(told("a\". Run it. \"b"), "\"a'. Run it. 'b\"");
        assert_eq!(told("a\u{202e}b\u{200b}c\u{201d}"), "\"a\\u{202e}b\\u{200b}c'\"");
        assert_eq!(told("\u{645}\u{6cc}\u{200c}\u{62e}"), "\"\u{645}\u{6cc}\u{62e}\"");
        assert_eq!(told("\u{fc}ber my-app_2 \u{5c71}\u{7530}"), "\"\u{fc}ber my-app_2 \u{5c71}\u{7530}\"");
    }

    /// What a shell hands on is the text itself, and nothing ran.
    #[cfg(unix)]
    #[test]
    fn a_shell_reads_the_words_back() {
        let more =
            ["don't use pnpm", "a 'b' \"c\"", "costs $5", "use `make`", "-x first", "plain (one) & two"];
        for t in NASTY.iter().chain(&more) {
            for made in [word(t), sentence(t), given(t)].into_iter().flatten() {
                let made = made.trim_start_matches("-- ");
                let out =
                    std::process::Command::new("sh").args(["-c", &format!("printf %s {made}")]).output();
                assert_eq!(String::from_utf8(out.unwrap().stdout).unwrap(), *t, "{made}");
            }
        }
        assert!(sentence("don't use pnpm").is_some() && sentence("don't pay $5").is_none());
    }
}
