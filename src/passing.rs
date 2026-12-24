//! Lasting things the user lets drop in passing: "wire up the export, we
//! moved staging to Frankfurt last week so mind the region".
//!
//! `capture` keeps only plain statements and an agent busy with the request
//! saves about a third of the rest. Here a small linear classifier over the
//! first stage's embedding of each clause and the words in it says which
//! clauses sound like that. The agent had its chance to save them with the
//! message they came in; what is in no memory by the next message, or by the
//! next session's start, is quoted to it once, and the agent decides. The weights were fitted on written messages
//! (eval/passing), none of them a real user's.

use crate::embed::{DEFAULT_MODEL, Embedder};
use crate::engine::Memory;
use crate::{capture, inject, secrets, session};
use regex::Regex;
use std::collections::HashSet;
use std::sync::OnceLock;

/// Longer prompts are mostly pasted material.
const MAX_PROMPT: usize = 1500;
/// Clauses kept of one prompt, and their length.
const PER_PROMPT: usize = 2;
const CLAUSE_CHARS: usize = 240;
/// Clauses a new session is told of from those before it.
pub const MAX_HEARD: usize = 4;
/// Score from which a clause sounds lasting.
const MIN_SCORE: f32 = 0.2;

const WORDS: &str = "always never usually every each prefer like hate we i my our us they you he she it moved switched changed now since last month week year today yesterday just still runs run lives uses use is are was were only no not don't can't must should rule by hand nobody everyone anyone who whoever because so can could please pls add fix write explain make why how what this that these there here tomorrow monday friday keep reads read whenever when if any all from until anymore instead one same have has been got get gets going think maybe probably seems looks";

fn weights() -> &'static [f32] {
    static W: OnceLock<Vec<f32>> = OnceLock::new();
    W.get_or_init(|| {
        let ints = include_str!("passing/weights.txt").split_whitespace();
        ints.map(|w| w.parse::<f32>().unwrap_or(0.0) / 1000.0).collect()
    })
}

/// `prompt` in clauses of three words or more.
fn clauses(prompt: &str) -> Vec<&str> {
    static R: OnceLock<Regex> = OnceLock::new();
    let r = R.get_or_init(|| {
        Regex::new(
            r"(?x) (?P<end>[.!?;])\s+ | \n+ | \ [-\u{2013}]\  | \s*\u{2014}\s* | :\ 
            | ,\s+(?P<next>so|and|but|because|cos|since|also|btw|which|as|please|plz|pls|can|could|just|then)\b
            | \s+(?P<why>because|cuz|cos)\b",
        )
        .expect("a valid pattern")
    });
    let (mut out, mut from) = (Vec::new(), 0);
    for c in r.captures_iter(prompt) {
        let whole = c.get(0).expect("group 0");
        let end = c.name("end").map_or(whole.start(), |e| e.end());
        out.push(&prompt[from..end]);
        from = c.name("next").or(c.name("why")).map_or(whole.end(), |w| w.start());
    }
    out.push(&prompt[from..]);
    out.into_iter().map(str::trim).filter(|c| c.split_whitespace().count() >= 3).collect()
}

/// Whether a clause says itself that it holds only now.
fn passes(clause: &str) -> bool {
    static R: OnceLock<Regex> = OnceLock::new();
    R.get_or_init(|| {
        Regex::new(r"(?i)\b(?:for (?:this (?:one|task|change|pr)|now|today)|(?:just|only) this|this (?:once|time)|right now|today)\b")
            .expect("a valid pattern")
    })
    .is_match(clause)
}

/// What `weights` weigh besides the embedding.
fn features(clause: &str) -> Vec<f32> {
    static WORD: OnceLock<Regex> = OnceLock::new();
    static NAME: OnceLock<Regex> = OnceLock::new();
    let lower = clause.to_lowercase().replace('\u{2019}', "'");
    let words: Vec<&str> = WORD
        .get_or_init(|| Regex::new("[a-z']+").expect("a valid pattern"))
        .find_iter(&lower)
        .map(|m| m.as_str())
        .collect();
    let name = NAME.get_or_init(|| Regex::new("[A-Z][a-z]+").expect("a valid pattern"));
    let rest = clause.char_indices().nth(1).map_or("", |(i, _)| &clause[i..]);
    let yes = |b: bool| f32::from(u8::from(b));
    let mut f: Vec<f32> = WORDS.split(' ').map(|w| yes(words.contains(&w))).collect();
    f.extend(WORDS.split(' ').map(|w| yes(words.first() == Some(&w))));
    f.extend([
        yes(clause.contains('?')),
        words.len().min(40) as f32 / 40.0,
        yes(words.iter().any(|w| w.ends_with("ed"))),
        yes(words.iter().any(|w| w.ends_with("ing"))),
        yes(name.is_match(rest)),
        yes(clause.chars().any(|c| c.is_ascii_digit())),
    ]);
    f
}

fn score(embedding: &[f32], clause: &str) -> f32 {
    let f = features(clause);
    let w = weights();
    if w.len() != embedding.len() + f.len() + 1 {
        return f32::MIN;
    }
    let (we, wf) = w.split_at(embedding.len());
    let e: f32 = embedding.iter().zip(we).map(|(a, b)| 3.0 * a * b).sum();
    let g: f32 = f.iter().zip(wf).map(|(a, b)| 0.7 * a * b).sum();
    e + g + w[w.len() - 1]
}

/// The clauses of a prompt that sound lasting, secrets masked, and that the
/// capture rules did not keep. Nothing without the embedder the weights are for.
pub fn hear(embedder: &dyn Embedder, prompt: &str) -> Vec<String> {
    let p = prompt.trim();
    if embedder.id() != DEFAULT_MODEL || p.len() > MAX_PROMPT || !session::is_typed(p) || p.contains("```") {
        return vec![];
    }
    let clean = secrets::redact(p).0;
    let kept = capture::extract(&clean);
    let cs = clauses(&clean);
    let vecs = embedder.embed(&cs.iter().map(|c| c.to_string()).collect::<Vec<_>>());
    let mut found: Vec<(usize, f32)> = cs
        .iter()
        .zip(&vecs)
        .map(|(c, v)| score(v, c))
        .enumerate()
        .filter(|&(i, s)| {
            s > MIN_SCORE
                && !cs[i].contains('?')
                && !passes(cs[i])
                && !cs[i].contains(secrets::MASK)
                && inject::flag(cs[i]).is_none()
                && !kept.iter().any(|k| told(cs[i], &k.text))
        })
        .collect();
    found.sort_by(|a, b| b.1.total_cmp(&a.1));
    found.truncate(PER_PROMPT);
    found.sort_by_key(|f| f.0);
    found
        .into_iter()
        .map(|(i, _)| {
            let mut c: String = cs[i].chars().take(CLAUSE_CHARS).collect();
            if c.len() < cs[i].len() {
                c.push('…');
            }
            c
        })
        .collect()
}

/// The words of a text that carry its content, cut to a stem of five letters.
fn stems(text: &str) -> HashSet<String> {
    #[rustfmt::skip]
    const COMMON: &[&str] = &[
        "that", "this", "with", "from", "have", "they", "them", "will", "would", "should", "when", "what", "were",
        "been", "just", "only", "also", "into", "your", "user", "because", "please", "their", "there", "always",
    ];
    let low = text.to_lowercase();
    let words = low.split(|c: char| !c.is_alphanumeric());
    words
        .filter(|w| w.chars().count() > 3 && !COMMON.contains(w) || w.chars().any(|c| c.is_ascii_digit()))
        .map(|w| w.chars().take(5).collect())
        .collect()
}

/// Whether memory text `m` seems to say what `clause` says: it holds most of
/// its words.
fn told(clause: &str, m: &str) -> bool {
    let c = stems(clause);
    let m = stems(m);
    !c.is_empty() && 5 * c.intersection(&m).count() >= 3 * c.len()
}

/// Of `heard`, what no memory seems to say.
pub fn untold(heard: &[String], mems: &[Memory]) -> Vec<String> {
    heard.iter().filter(|h| !mems.iter().any(|m| told(h, &m.text))).cloned().collect()
}

/// What the agent is told, with the next message or at the next session's start.
pub fn remind(heard: &[String], earlier_session: bool) -> String {
    let quoted: String = heard.iter().map(|h| format!("- \"{h}\"\n")).collect();
    format!(
        "hippo: {} the user also mentioned:\n{quoted}Not in memory yet. Along with your work, save with hippo's \
         remember tool those of them that will still hold in later sessions, whatever the task: one self-contained \
         sentence each, and nothing about the work itself. Leave out what was only for that task.\n",
        if earlier_session { "in the last session" } else { "before this message" },
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::Engine;

    /// The same vector for every clause, worth 1.0: the words alone decide.
    struct Blank;
    impl Embedder for Blank {
        fn id(&self) -> &str {
            DEFAULT_MODEL
        }
        fn embed(&self, texts: &[String]) -> Vec<Vec<f32>> {
            let w = &weights()[..256];
            let sq: f32 = w.iter().map(|x| x * x).sum();
            texts.iter().map(|_| w.iter().map(|x| x / (3.0 * sq)).collect()).collect()
        }
    }

    #[test]
    fn the_weights_fit_the_features() {
        assert_eq!(weights().len(), 256 + features("a b c").len() + 1);
        assert!(score(&[0.0; 256], "we always deploy by hand") > f32::MIN);
        assert_eq!(score(&[0.0; 8], "we always deploy by hand"), f32::MIN);
    }

    #[test]
    fn clauses_are_split_where_the_weights_were_fitted() {
        assert_eq!(
            clauses(
                "Fix the header, please. We moved to pnpm last month, so use that - it is faster because of links"
            ),
            [
                "Fix the header",
                "We moved to pnpm last month",
                "so use that",
                "it is faster",
                "because of links"
            ]
            .iter()
            .filter(|c| c.split_whitespace().count() >= 3)
            .copied()
            .collect::<Vec<_>>()
        );
    }

    #[test]
    fn what_is_heard_is_lasting_typed_and_free_of_secrets() {
        let h = |p: &str| hear(&Blank, p);
        assert_eq!(
            h("add the flag please. Jonas usually runs it on his laptop every month"),
            ["Jonas usually runs it on his laptop every month"]
        );
        assert!(h("fix the failing test in the parser").is_empty());
        assert!(h("do Jonas usually runs it on his laptop every month?").is_empty(), "a question");
        assert!(
            h("Jonas usually runs it on his laptop every month, only for this one").is_empty(),
            "says so"
        );
        assert!(h("<x> Jonas usually runs it on his laptop every month").is_empty(), "not typed");
        let key = format!("ghp_{}", "aB3dE5fG7hJ9kL1mN3pQ5rS7tU9vW1xYz2A4");
        assert!(h(&format!("Jonas usually runs {key} on his laptop every month")).is_empty());
    }

    #[test]
    fn what_a_memory_says_is_not_repeated() {
        let mut e = Engine::in_memory(None).unwrap();
        e.remember("p", "Staging runs in Frankfurt since the move last week", None, &[], None).unwrap();
        let mems = e.list("p", 9, None).unwrap();
        let heard = ["we moved staging to Frankfurt last week".to_string(), "Tobiah is colour blind".into()];
        assert_eq!(untold(&heard, &mems), ["Tobiah is colour blind"]);
    }
}
