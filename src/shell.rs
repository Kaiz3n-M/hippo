//! Commands that hippo-mem shows for somebody to run: a person pastes them, an agent
//! runs them. What comes from outside, such as a folder's name or a note's text, is put in
//! only if no shell makes anything else of it (sh, zsh, fish, PowerShell, cmd).

/// A name as one word of a command, or None if it is only to be told, not run.
pub fn word(name: &str) -> Option<String> {
    let bare = |c: char| c.is_ascii_alphanumeric() || "._-/".contains(c);
    let fine = |c: char| c.is_alphanumeric() || " ._-/@+:,".contains(c);
    if name.trim().is_empty() || !name.chars().all(fine) {
        return None;
    }
    Some(if name.chars().all(bare) { name.to_string() } else { format!("\"{name}\"") })
}

/// `-n shop`, `-n "my shop"`, `-n=-shop`; a flag of two dashes likewise.
pub fn option(flag: &str, name: &str) -> Option<String> {
    let join = if name.starts_with('-') { "=" } else { " " };
    word(name).map(|w| format!("{flag}{join}{w}"))
}

/// A name behind everything else in the command.
pub fn last(name: &str) -> Option<String> {
    word(name).map(|w| if name.starts_with('-') { format!("-- {w}") } else { w })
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

/// A name as it is told beside a command: on one line, in quotes.
pub fn told(name: &str) -> String {
    format!("\"{}\"", name.chars().map(|c| if c.is_control() { ' ' } else { c }).collect::<String>())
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
        assert_eq!(option("-n", "-shop").unwrap(), "-n=-shop");
        assert_eq!(option("--from", "-my shop").unwrap(), "--from=\"-my shop\"");
        assert_eq!(last("-shop").unwrap(), "-- -shop");
        assert_eq!(last("\u{fc}ber").unwrap(), "\"\u{fc}ber\"");
        assert_eq!(told("a\nhippo-mem x"), "\"a hippo-mem x\"");
    }

    /// What a shell hands on is the text itself, and nothing ran.
    #[cfg(unix)]
    #[test]
    fn a_shell_reads_the_words_back() {
        let more =
            ["don't use pnpm", "a 'b' \"c\"", "costs $5", "use `make`", "-x first", "plain (one) & two"];
        for t in NASTY.iter().chain(&more) {
            for made in [word(t), sentence(t)].into_iter().flatten() {
                let made = made.trim_start_matches("-- ");
                let out =
                    std::process::Command::new("sh").args(["-c", &format!("printf %s {made}")]).output();
                assert_eq!(String::from_utf8(out.unwrap().stdout).unwrap(), *t, "{made}");
            }
        }
        assert!(sentence("don't use pnpm").is_some() && sentence("don't pay $5").is_none());
    }
}
