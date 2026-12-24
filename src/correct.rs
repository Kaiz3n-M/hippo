//! A message that says something is not so any more: "that's out of date",
//! "we're on cursor pagination now", "Rosalind's stopped sitting". The
//! memory behind it is usually one the agent has just been shown, and only
//! the agent can tell which, so the prompt hook asks it to put it right.
//!
//! Fixed patterns, no model. Nothing is changed here: a wrong guess costs
//! one line in one reply.

use regex::Regex;
use std::sync::OnceLock;

/// Longer prompts are mostly pasted material.
const MAX_CHARS: usize = 800;

/// What the hook adds.
pub const HINT: &str = "(hippo: if this says that something in a stored memory is wrong or no longer so, call \
    remember with replaces: <its id> and what holds now, keeping the rest of that memory that is still true; if the \
    new fact is not known, say what no longer holds. Leave a memory that is still true alone.)\n";

/// Whether `prompt` sounds as if a fact had changed or were wrong.
pub fn says_changed(prompt: &str) -> bool {
    static R: OnceLock<Regex> = OnceLock::new();
    let r = R.get_or_init(|| {
        Regex::new(
            r"(?x)
            \b(?:any\ ?more | no\ longer | out\ of\ date | outdated | these\ days | nowadays | used\ to
              | not\ (?:true|right|correct) | (?:is|was|that's|it's|figure's)\ wrong | from\ here\ on)\b
            | \b(?:we|they|i|i've|we've|they've|he|she|it|ops|finance|team|who)\ (?:\w+\ ){0,2}
              (?:moved|switched|dropped|ditched|retired|replaced|migrated|stopped|ripped\ out|took\ over|raised
                |lowered|changed|renamed|swapped|gone)\b
            | \b(?:got|was|were|been|just)\ (?:\w+\ ){0,2}
              (?:moved|pushed|bumped|rebooked|retired|replaced|renamed|switched|changed|raised|cut)\b
            | \b(?:moved|switched|shifted|bumped)\ (?:\w+\ ){0,4}(?:to|over|from)\b
            | \bnow\ that\b | \bsince\ we\b
            | \w['’](?:s|re)\ (?:\w+\ ){0,6}now\b
            | \b(?:is|are|has|have|goes?|does|do|on|at|in|to|happens?|lives?|leave|runs?)\ (?:[\w./:-]+\ ){0,4}now\b
            ",
        )
        .expect("a valid pattern")
    });
    let said = prompt.to_lowercase().replace("for now", " ").replace("right now", " ");
    prompt.len() <= MAX_CHARS && r.is_match(&said)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hears_that_something_changed() {
        for p in [
            "No, that's wrong, we moved to Fly",
            "the budget figure is wrong, don't use it",
            "we're not on Mongo anymore, redo it",
            "Payments go to Ada now. Draft the page?",
            "the office isn't in Leeds any more",
        ] {
            assert!(says_changed(p), "{p}");
        }
        for p in [
            "now add a test for the parser",
            "fix the failing build",
            "can you move the helper to utils.rs",
            "What port does staging use?",
            "no, not like that. shorter please",
            "let's keep using the staging API for now",
        ] {
            assert!(!says_changed(p), "{p}");
        }
    }
}
