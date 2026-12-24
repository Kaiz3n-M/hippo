//! A message that may hold something for later sessions, said in passing:
//! "add the endpoint, and we never return null here". The agent is told to
//! save such things unasked, but busy with the task it often goes on
//! without. One line next to the message, when it sounds like a standing
//! order, is enough of a reminder (eval/tell).
//!
//! Fixed patterns, no model. They only decide whether to add the line; what
//! is worth keeping, and in what words, is the agent's call. So they are
//! broad: about one prompt in four, and what they miss the server's
//! instructions and the stop hook still cover.

use regex::Regex;
use std::sync::OnceLock;

/// Longer prompts are mostly pasted material.
const MAX_CHARS: usize = 6000;

/// What the hook adds.
pub const HINT: &str = "hippo: if this message says something that will still hold in a later session on another \
    task (a rule, a preference, a way of working), save that with remember now, once, then go on. Orders for this \
    task are not that.\n";

/// Whether `prompt` sounds as if some of it were said for good.
pub fn may_last(prompt: &str) -> bool {
    static R: OnceLock<Regex> = OnceLock::new();
    let r = R.get_or_init(|| {
        Regex::new(
            r"(?xi)
            \b(?:always | never | from\ now\ on | going\ forward | next\ time | every\ ?time
              | by\ default | as\ a\ default | prefer | i['’]?d\ rather
              | do\ ?n['’o]?t | do\ not | stop\ \w+ing | cannot | can['’]?t | no\ need
              | avoid | ignore | instead\ of | rather\ than | keep | remember | rule | convention
              | we\ (?:use|don['’]?t|never|always|should)
              | you\ (?:may|can|have\ to|must|are) | act\ as | stick\ to | for\ everything
              | use\ [^.\n]{2,40}\ (?:for|instead|as|when|rather))\b
            ",
        )
        .expect("a valid pattern")
    });
    prompt.len() <= MAX_CHARS && r.is_match(prompt)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hears_what_may_be_said_for_good() {
        for p in [
            "add a health check. we never return null from handlers btw",
            "fix the flaky one, and don’t squash when you merge",
            "Use uv for everything python here. Now bump the version",
            "please keep the output under 80 columns",
            "write the summary, I'd rather have it short",
            "you can run the linters without asking",
        ] {
            assert!(may_last(p), "{p}");
        }
        for p in [
            "now add a test for the parser",
            "fix the failing build",
            "What port does staging use?",
            "rename the checkout button label",
            "the total is wrong when the cart is empty",
        ] {
            assert!(!may_last(p), "{p}");
        }
        assert!(!may_last(&format!("always {}", "log line\n".repeat(900))));
    }
}
