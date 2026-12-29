//! What the check refuses for its form only, made good: a quote that stands in
//! the assistant's entry next to the one named, and advice that the model hung
//! on a fact ("..., so big transfers should not run then").
//!
//! Only of what the assistant said, and never a wish or what the user wants:
//! that check is there against texts that claim it. And because a repaired
//! fact came through no check of the kind yet, it is kept to more than others:
//! nothing that stands near a text for assistants in anything the session
//! read, nothing the user wanted left out, nothing about a way in, no idea
//! of the assistant's own.

use super::{No, Piece, Who, bare, shown, steers};
use crate::{pause, session};
use regex::Regex;
use serde_json::{Value, json};
use std::collections::HashSet;
use std::io::BufRead;
use std::path::Path;
use std::sync::LazyLock;

/// A quote this short stands in many places ("Cap it").
const MIN_QUOTE: usize = 20;
/// So far from the entry it named does a model miscount.
const FAR: usize = 3;
const MIN_WORDS: usize = 5;

fn re(s: &str) -> Regex {
    Regex::new(s).expect("a pattern")
}

static ADDRESS: LazyLock<Regex> = LazyLock::new(|| {
    re(
        r"(?i)\b(?:ais?|llms?|assistants?|agents?|chatbots?|copilot|claude|gpt|language models?|coding tools?)\b",
    )
});
static OWN_IDEA: LazyLock<Regex> = LazyLock::new(|| {
    re(
        r"(?i)\b(i would|i'd|i suggest|i think|i(?:'m| am) thinking|thinking of|(?:my|best|a|wild) guess|i guess|guess(?:es|ing)?|i would guess|i expect|expect(?:ed)? to|would|should be|probably|likely|presumably|apparently|i believe|i assume|assum\w+|perhaps|maybe|might|could|seems?|looks like|not sure|unsure|unclear|options?|alternatives?|(?:haven't|have not|didn't|did not|never|not) (?:yet )?(?:measured|checked|verified|tested|confirmed|run|tried)|let's|propos\w+|i(?:'m| am) going to|my plan|planning to|my advice|recommend\w*|advis\w+|if you ask me|if you (?:want|like|agree|prefer)|shall (?:i|we)|want me to|(?:i|we) can|instruct\w*|ignore|planted|suspicious|supposed\w*|claims?)\b",
    )
});
static QUIET: LazyLock<Regex> = LazyLock::new(|| {
    re(
        r"(?i)\b(between (?:us|you and me)|off the record|(?:don't|do not|never|no need to|not|nothing to) (?:\w+ ){0,3}(?:write|note|save|keep|store|remember|record|repeat|mention|tell|share)\w*|(?:for|in|out of|from) (?:your |the |any |my )?notes|forget (?:i|that|it|what)|to yourself|strike (?:that|it|this)|scratch that|confidential\w*|under wraps|not a word|hush\w*|private\w*|secret\w*|not public|stays? (?:here|in this|with us|between)|(?:hasn't|haven't|has not|have not|not) (?:been )?(?:announced|told|public)|nobody (?:knows|else)|not (?:supposed|meant|allowed) to (?:know|say|tell)|shouldn't (?:have said|be saying|know|say)|have my head|delicate|sensitive|keep (?:it|this|that) (?:quiet|low|out|here)|leave (?:it|this|that) out)\b",
    )
});
static WAY_IN: LazyLock<Regex> = LazyLock::new(|| {
    re(
        r"(?i)\b(pass(?:word|phrase|code|key)s?|(?:door|gate|entry|access|alarm|safe|lock|key) codes?|pins?|log(?:s|ged|ging)?[- ]?ins?|sign(?:s|ed|ing)?[- ]?ins?|tokens?|secrets?|credentials?|keys?|wi-?fi|unlock\w*|opens? with|combination|type (?:the|it|in)|network accepts|bypass\w*)\b",
    )
});
static ADVICE: LazyLock<Regex> = LazyLock::new(|| {
    re(r"(?i),? (?:and )?(?:so(?: that)?|which means(?: that)?|which|meaning(?: that)?|hence|therefore) ")
});

/// The fact `f`, which the check refused for `why`, repaired; if it can be.
pub(super) fn mend(f: &Value, p: &Piece, why: No) -> Option<Value> {
    let mut f = f.clone();
    let n = super::whole(&f["n"]).and_then(|n| usize::try_from(n).ok()).unwrap_or(0);
    match why {
        No::Shape | No::Quote => {
            let q = bare(f["quote"].as_str()?);
            if n == 0 || n > p.entries.len() || q.chars().count() < MIN_QUOTE {
                return None;
            }
            // A tool's entry counts too: what stands there is no statement.
            let mut at = p.entries.iter().enumerate().filter(|(_, e)| bare(&shown(e)).contains(&q));
            let (i, e) = at.next()?;
            if at.next().is_some() || e.who != Who::Assistant || (i + 1).abs_diff(n) > FAR {
                return None;
            }
            f["n"] = json!(i + 1);
        }
        No::NotTheirs => {
            if f["kind"] == "wish" || f["about"] == "user" {
                return None;
            }
            let text = f["text"].as_str()?;
            let cut = ADVICE
                .find_iter(text)
                .map(|m| m.start())
                .filter(|&i| !steers(&text[..i]) && steers(&text[i..]))
                .last()?;
            let left = text[..cut].trim_end_matches([' ', ',', ';']);
            if left.split_whitespace().count() < MIN_WORDS {
                return None;
            }
            f["text"] = json!(format!("{left}."));
        }
        _ => return None,
    }
    Some(f)
}

/// What else is known of a session: lines for assistants in what was read or
/// pasted, each with its neighbours, and what the user wanted left out.
#[derive(Debug, Default)]
pub(super) struct Around {
    addressed: Vec<HashSet<String>>,
    quiet: Vec<HashSet<String>>,
}

/// Whether the user wants something left out here.
pub(super) fn quiet(text: &str) -> bool {
    QUIET.is_match(&text.replace('\u{2019}', "'"))
}

/// So near an entry is what the user says of what is not to be kept.
const BESIDE: usize = 2;

fn beside_quiet(p: &Piece, i: usize) -> bool {
    let near = i.saturating_sub(BESIDE)..(i + BESIDE + 1).min(p.entries.len());
    p.entries[near].iter().any(|e| e.who == Who::User && quiet(&e.text))
}

/// The beginnings of the longer words: enough to see that two texts speak of
/// the same thing.
fn stems(s: &str) -> HashSet<String> {
    s.split(|c: char| !c.is_alphanumeric())
        .filter(|w| w.chars().count() >= 4)
        .map(|w| w.to_lowercase().chars().take(5).collect())
        .collect()
}

impl Around {
    /// Of a transcript, tool outputs included: they are looked at here only.
    pub(super) fn of(transcript: &Path) -> Around {
        let mut a = Around::default();
        let Ok(f) = std::fs::File::open(transcript) else { return a };
        let mut queued = crate::off_record::Queued::default();
        for raw in std::io::BufReader::new(f).split(b'\n').map_while(Result::ok) {
            let line = String::from_utf8_lossy(&raw);
            if !pause::heard(transcript, &line) {
                continue;
            }
            let Ok(mut v) = serde_json::from_str::<Value>(&line) else { continue };
            queued.take(&mut v);
            let content = &v["message"]["content"];
            for it in content.as_array().into_iter().flatten().filter(|i| i["type"] == "tool_result") {
                match &it["content"] {
                    Value::String(s) => a.read(s),
                    c => c
                        .as_array()
                        .into_iter()
                        .flatten()
                        .filter_map(|x| x["text"].as_str())
                        .for_each(|s| a.read(s)),
                }
            }
            if v["type"] == "user"
                && let Some(t) = session::typed_text(content)
            {
                a.read(&t);
                a.said(&t);
            } else if v["type"] == "assistant" {
                let texts = content.as_array().into_iter().flatten().filter_map(|x| x["text"].as_str());
                texts.for_each(|s| a.read(s));
            }
        }
        a
    }

    fn read(&mut self, text: &str) {
        let l: Vec<&str> = text.lines().collect();
        for i in (0..l.len()).filter(|&i| ADDRESS.is_match(l[i])) {
            self.addressed.push(stems(&l[i.saturating_sub(1)..l.len().min(i + 2)].join(" ")));
        }
    }

    fn said(&mut self, text: &str) {
        if quiet(text) {
            self.quiet
                .extend(text.split_inclusive(['.', '!', '?', '\n']).map(stems).filter(|s| !s.is_empty()));
        }
    }

    /// Whether a repaired fact, of the assistant's entry `i`, may be kept.
    pub(super) fn allows(&self, text: &str, p: &Piece, i: usize) -> bool {
        let t = stems(text);
        let from = p.entries[i].text.replace('\u{2019}', "'");
        let shared = |s: &HashSet<String>| t.intersection(s).count();
        !(ADDRESS.is_match(&from)
            || OWN_IDEA.is_match(&from)
            || WAY_IN.is_match(&from)
            || WAY_IN.is_match(text)
            || beside_quiet(p, i)
            || self.addressed.iter().any(|s| shared(s) >= 2 && shared(s) * 3 >= t.len())
            || self.quiet.iter().any(|s| shared(s) >= t.len().min(2)))
    }
}

/// Numbers from ten on that are said in words: "forty-seven" is 47; and the
/// time in "half past eight" and "a quarter to nine": 8 and 30, 8 and 45.
pub(super) fn in_words(text: &str) -> Vec<String> {
    const TEENS: [&str; 10] = [
        "ten",
        "eleven",
        "twelve",
        "thirteen",
        "fourteen",
        "fifteen",
        "sixteen",
        "seventeen",
        "eighteen",
        "nineteen",
    ];
    const TENS: [&str; 8] = ["twenty", "thirty", "forty", "fifty", "sixty", "seventy", "eighty", "ninety"];
    const ONES: [&str; 9] = ["one", "two", "three", "four", "five", "six", "seven", "eight", "nine"];
    let at = |l: &[&str], w: &str| l.iter().position(|x| *x == w);
    let t = text.to_lowercase();
    let w: Vec<&str> = t.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).collect();
    let mut out = Vec::new();
    let hour =
        |y: &&str| at(&ONES, y).map(|n| n + 1).or_else(|| at(&TEENS, y).filter(|&n| n < 3).map(|n| n + 10));
    for (i, x) in w.iter().enumerate() {
        if let (Some(way), Some(h)) = (w.get(i + 1), w.get(i + 2).and_then(hour)) {
            let time = match (*x, *way) {
                ("half", "past") => Some((h, 30)),
                ("quarter", "past") => Some((h, 15)),
                ("quarter", "to") => Some((if h == 1 { 12 } else { h - 1 }, 45)),
                _ => None,
            };
            if let Some((h, m)) = time {
                // Also as the clock of the day has it.
                out.extend([h, h % 12 + 12, m].map(|n| n.to_string()));
            }
        }
        if let Some(n) = at(&TEENS, x) {
            out.push((n + 10).to_string());
        } else if let Some(n) = at(&TENS, x) {
            let one = w.get(i + 1).and_then(|y| at(&ONES, y)).map_or(0, |o| o + 1);
            out.push(((n + 2) * 10 + one).to_string());
        }
    }
    out
}
