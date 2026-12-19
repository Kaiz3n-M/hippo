//! Durable statements picked out of what the user types, without a model.
//!
//! The rules aim for precision over recall: a missed fact costs nothing,
//! while a wrong one is noise in every later session. Only plain first-person
//! statements of preference, identity or convention qualify, plus anything
//! the user explicitly asks to be remembered. Questions, requests, hedges and
//! anything that sounds like the current task are skipped.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Scope {
    /// About the user; holds in every project.
    Global,
    /// About the current project.
    Project,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Fact {
    pub text: String,
    pub scope: Scope,
}

/// At most this many facts from one prompt; more means it is pasted material.
const MAX_FACTS: usize = 3;
/// Longer prompts are mostly pasted material: only explicit requests count.
const MAX_PROSE: usize = 1500;

const FILLERS: &[&str] = &[
    "also",
    "and",
    "btw",
    "by the way",
    "fyi",
    "oh",
    "ok",
    "okay",
    "so",
    "please",
    "just",
    "hey",
    "note",
    "and also",
    "one more thing",
    "for the record",
];

const EXPLICIT: &[&str] = &[
    "remember that ",
    "please remember that ",
    "remember: ",
    "keep in mind that ",
    "keep in mind ",
    "note that ",
    "for future reference ",
    "don't forget that ",
    "never forget that ",
    "remember ",
];

/// Sentence starts that are requests, questions or plans, not facts.
const NOT_FACTS: &[&str] = &[
    "if ",
    "when ",
    "maybe",
    "perhaps",
    "i think",
    "i guess",
    "i wonder",
    "i feel",
    "i hope",
    "i'll ",
    "i will ",
    "i'd ",
    "i would",
    "i want you",
    "i need you",
    "i'm going",
    "i am going",
    "let's",
    "let me",
    "can you",
    "could you",
    "would you",
    "will you",
    "should ",
    "do ",
    "does ",
    "what",
    "how",
    "why",
    "where",
    "which",
    "who",
    "is there",
    "are there",
    "i just",
    "i was ",
    "i had ",
    "i did",
    "i tried",
    "i see",
    "i get",
    "i got",
    "i can't",
    "i cannot",
    "i don't know",
    "i don't understand",
    "i'm not sure",
];

/// Words that tie a statement to the task at hand rather than to the user.
const TRANSIENT: &[&str] = &[
    "trying",
    "getting",
    "seeing",
    "looking",
    "working on",
    "stuck",
    "confused",
    "sorry",
    "not sure",
    "currently",
    "right now",
    "today",
    "tonight",
    "yesterday",
    "tomorrow",
    "this time",
    "for now",
    "at the moment",
    "about to",
    "thinking",
    "this error",
    "this bug",
    "this file",
    "this function",
    "that file",
    "the error",
    "the test",
    "above",
    "below",
    "here",
    "this one",
    "that one",
];

/// "I <verb>" openings that state a lasting preference or fact about the user.
#[rustfmt::skip]
const I_VERBS: &[&str] = &[
    // Bare "I like the slides" is feedback on the current output; a lasting
    // preference names a habit: "I like to", "I like using".
    "prefer", "like to", "like using", "love using", "hate using", "hate it when", "don't like using",
    "use", "always", "never", "usually", "mostly", "generally", "typically",
    "work at", "work for", "work as", "work in", "live in", "live near", "am a ", "am an ", "'m a ", "'m an ",
    "write ", "code in", "speak", "own a", "drive a", "drive an",
];

/// "my plan is", "my sense is": opinions about the moment, not facts.
#[rustfmt::skip]
const OPINION_NOUNS: &[&str] = &[
    "sense", "plan", "idea", "question", "point", "concern", "understanding", "guess", "feeling",
    "thought", "thoughts", "suggestion", "goal", "worry", "issue", "problem", "bad", "fault", "take",
    "view", "opinion", "hope", "intention", "aim", "request", "ask", "proposal", "main", "first",
    "last", "next", "current", "only", "biggest", "concern",
];

/// Words that only mean something next to the conversation they were said in.
#[rustfmt::skip]
const CONTEXTUAL: &[&str] = &[
    "it", "its", "this", "that", "these", "those", "them", "there", "here", "such", "same",
    "above", "below", "previous", "earlier", "following", "i think", "i guess", "probably", "maybe",
    "might", "perhaps", "not sure", "for now", "anymore", "yet", "again", "instead",
];

/// "we don't need X" is about the task at hand; "we never X" is a rule.
const WE_VERBS: &[&str] = &[
    "always ", "never ", "use ", "prefer ", "deploy ", "decided ", "follow ", "require ", "release ",
    "host ", "store ", "name ", "write ", "test ", "ship ", "target ", "avoid ",
];

const SUBJECTS: &[&str] =
    &["this project", "this repo", "the project", "the repo", "this codebase", "this app"];
const SUBJECT_VERBS: &[&str] =
    &["uses", "is", "runs", "deploys", "targets", "requires", "needs", "has", "lives", "builds"];

pub fn extract(prompt: &str) -> Vec<Fact> {
    // Markup means pasted or generated text, not the user's own words.
    let prose_ok = prompt.len() <= MAX_PROSE && !prompt.contains("</") && !prompt.contains("/>");
    let mut out: Vec<Fact> = Vec::new();
    for s in sentences(prompt) {
        if let Some(f) = fact(&s, prose_ok).filter(|f| !out.contains(f)) {
            out.push(f);
        }
        if out.len() == MAX_FACTS {
            break;
        }
    }
    out
}

/// Sentences outside code blocks, quotes and indented text, without the
/// ones that end in a question mark.
fn sentences(prompt: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut fenced = false;
    for line in prompt.lines() {
        if line.trim_start().starts_with("```") {
            fenced = !fenced;
            continue;
        }
        if fenced || line.starts_with("    ") || line.starts_with('\t') || line.trim_start().starts_with('>')
        {
            continue;
        }
        let mut cur = String::new();
        let mut chars = line.chars().peekable();
        while let Some(c) = chars.next() {
            // A terminator only ends a sentence before a space or the line end:
            // "Fly.io" and "v1.2" stay whole.
            let ends = chars.peek().is_none_or(|n| n.is_whitespace());
            match c {
                '.' | '!' | ';' if ends => out.push(std::mem::take(&mut cur)),
                '?' if ends => cur.clear(),
                _ => cur.push(c),
            }
        }
        out.push(cur);
    }
    out.into_iter().map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).collect()
}

fn fact(sentence: &str, prose_ok: bool) -> Option<Fact> {
    let s = strip_fillers(sentence);
    let lower = s.to_lowercase();
    let words = lower.split_whitespace().count();
    if !(3..=40).contains(&words) || s.len() > 240 || s.contains('`') || s.contains("://") {
        return None;
    }
    for p in EXPLICIT {
        if let Some(rest) = lower.strip_prefix(p) {
            let rest = &s[s.len() - rest.len()..];
            let rest = rest.trim_start_matches([':', ',', ' ']);
            if rest.split_whitespace().count() < 3 || rest.to_lowercase().starts_with("to ") {
                // "remember to run the tests" is an instruction for now.
                return None;
            }
            let scope = if first_person(rest) { Scope::Global } else { Scope::Project };
            return Some(Fact { text: finish(&third_person(rest)), scope });
        }
    }
    if !prose_ok
        || NOT_FACTS.iter().any(|p| lower.starts_with(p))
        || TRANSIENT.iter().any(|t| has(&lower, t))
        || CONTEXTUAL.iter().any(|t| has(without_subject(&lower), t))
        || s.ends_with(':')
    {
        return None;
    }
    if let Some(rest) = lower.strip_prefix("i ").or_else(|| lower.strip_prefix("i'm ").map(|_| &lower[1..]))
        && I_VERBS.iter().any(|v| rest.starts_with(v))
    {
        return Some(Fact { text: finish(&third_person(s)), scope: Scope::Global });
    }
    if let Some(rest) = lower.strip_prefix("my ") {
        let mut w = rest.split_whitespace();
        let (noun, verb) = (w.next()?, w.next()?);
        if !OPINION_NOUNS.contains(&noun) && matches!(verb, "is" | "are") {
            return Some(Fact { text: finish(&third_person(s)), scope: Scope::Global });
        }
    }
    if let Some(rest) = lower.strip_prefix("we ").or_else(|| lower.strip_prefix("our team "))
        && WE_VERBS.iter().any(|v| rest.starts_with(v))
    {
        return Some(Fact { text: finish(s), scope: Scope::Project });
    }
    if let Some(rest) = lower.strip_prefix("our ") {
        let mut w = rest.split_whitespace();
        let _noun = w.next()?;
        if w.next().is_some_and(|v| matches!(v, "is" | "are" | "uses" | "runs" | "lives" | "goes")) {
            return Some(Fact { text: finish(s), scope: Scope::Project });
        }
    }
    for subj in SUBJECTS {
        if let Some(rest) = lower.strip_prefix(subj)
            && rest.split_whitespace().next().is_some_and(|v| SUBJECT_VERBS.contains(&v))
        {
            return Some(Fact { text: finish(s), scope: Scope::Project });
        }
    }
    // Standing rules: "always run clippy before committing", "never push to main".
    if lower.starts_with("always ") || lower.starts_with("never ") || lower.starts_with("don't ever ") {
        return Some(Fact { text: finish(s), scope: Scope::Project });
    }
    None
}

/// "this project uses X" names its subject; only the rest can dangle.
fn without_subject(lower: &str) -> &str {
    SUBJECTS.iter().find_map(|subj| lower.strip_prefix(subj)).unwrap_or(lower)
}

fn strip_fillers(s: &str) -> &str {
    let mut s = s.trim();
    loop {
        let lower = s.to_lowercase();
        let Some(f) = FILLERS
            .iter()
            .find(|f| lower.starts_with(*f) && lower[f.len()..].starts_with([',', ' ', ':', '-']))
        else {
            return s;
        };
        s = s[f.len()..].trim_start_matches([',', ' ', ':', '-']);
    }
}

/// Whole-word (or whole-phrase) containment.
fn has(lower: &str, phrase: &str) -> bool {
    lower.match_indices(phrase).any(|(i, _)| {
        let before = lower[..i].chars().next_back().is_none_or(|c| !c.is_alphanumeric());
        let after = lower[i + phrase.len()..].chars().next().is_none_or(|c| !c.is_alphanumeric());
        before && after
    })
}

fn first_person(s: &str) -> bool {
    s.split(|c: char| !c.is_alphanumeric() && c != '\'')
        .any(|w| matches!(w.to_lowercase().as_str(), "i" | "i'm" | "i've" | "my" | "me" | "mine" | "myself"))
}

const ADVERBS: &[&str] = &[
    "always",
    "never",
    "usually",
    "mostly",
    "really",
    "generally",
    "typically",
    "also",
    "still",
    "only",
    "often",
];
const NO_AGREEMENT: &[&str] = &[
    "can", "can't", "cannot", "will", "won't", "would", "should", "could", "must", "might", "may", "was",
    "did", "had", "used",
];

/// "I prefer tabs; my editor is Helix" -> "User prefers tabs; user's editor is Helix".
fn third_person(s: &str) -> String {
    let words: Vec<&str> = s.split(' ').collect();
    let mut out: Vec<String> = Vec::with_capacity(words.len());
    let mut i = 0;
    while i < words.len() {
        let w = words[i];
        let lower = w.to_lowercase();
        match lower.as_str() {
            "i" | "i'm" | "i've" => {
                out.push(if out.is_empty() { "User" } else { "the user" }.to_string());
                match lower.as_str() {
                    "i'm" => out.push("is".to_string()),
                    "i've" => out.push("has".to_string()),
                    _ => {
                        // Agree the first verb after any adverbs.
                        let mut j = i + 1;
                        while j < words.len() && ADVERBS.contains(&words[j].to_lowercase().as_str()) {
                            out.push(words[j].to_string());
                            j += 1;
                        }
                        if let Some(v) = words.get(j) {
                            out.push(agree(v));
                            i = j;
                        }
                    }
                }
            }
            "my" => out.push(if out.is_empty() { "User's" } else { "the user's" }.to_string()),
            "me" => out.push("the user".to_string()),
            "mine" => out.push("the user's".to_string()),
            "myself" => out.push("themselves".to_string()),
            _ => out.push(w.to_string()),
        }
        i += 1;
    }
    out.join(" ")
}

fn agree(verb: &str) -> String {
    let v = verb.to_lowercase();
    if NO_AGREEMENT.contains(&v.as_str()) || !v.chars().all(|c| c.is_alphabetic() || c == '\'') {
        return verb.to_string();
    }
    match v.as_str() {
        "am" => "is".into(),
        "have" => "has".into(),
        "do" => "does".into(),
        "don't" => "doesn't".into(),
        "go" => "goes".into(),
        _ if v.ends_with('s') || v.ends_with("sh") || v.ends_with("ch") || v.ends_with('x') => {
            format!("{verb}es")
        }
        _ if v.ends_with('y') && !v.ends_with("ay") && !v.ends_with("ey") && !v.ends_with("oy") => {
            format!("{}ies", &verb[..verb.len() - 1])
        }
        _ => format!("{verb}s"),
    }
}

fn finish(s: &str) -> String {
    let s = s.trim().trim_end_matches([',', ' ']);
    let mut c = s.chars();
    let mut out: String = c.next().map(|f| f.to_uppercase().collect::<String>()).unwrap_or_default();
    out.push_str(c.as_str());
    out.push('.');
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn texts(p: &str) -> Vec<(String, Scope)> {
        extract(p).into_iter().map(|f| (f.text, f.scope)).collect()
    }

    #[test]
    fn keeps_preferences_identity_and_conventions() {
        assert_eq!(texts("I prefer pnpm over npm."), [("User prefers pnpm over npm.".into(), Scope::Global)]);
        assert_eq!(
            texts("btw, I always use tabs for indentation"),
            [("User always uses tabs for indentation.".into(), Scope::Global)]
        );
        assert_eq!(texts("My editor is Helix."), [("User's editor is Helix.".into(), Scope::Global)]);
        assert_eq!(
            texts("My editor is Helix and I always use tabs"),
            [("User's editor is Helix and the user always uses tabs.".into(), Scope::Global)]
        );
        assert_eq!(
            texts("I'm a backend engineer at a fintech"),
            [("User is a backend engineer at a fintech.".into(), Scope::Global)]
        );
        assert_eq!(
            texts("We deploy to Fly.io from main."),
            [("We deploy to Fly.io from main.".into(), Scope::Project)]
        );
        assert_eq!(
            texts("never push directly to main"),
            [("Never push directly to main.".into(), Scope::Project)]
        );
        assert_eq!(
            texts("This project uses sqlx with Postgres 16"),
            [("This project uses sqlx with Postgres 16.".into(), Scope::Project)]
        );
    }

    #[test]
    fn honours_explicit_requests() {
        assert_eq!(
            texts("Remember that my staging DB is on port 5433"),
            [("User's staging DB is on port 5433.".into(), Scope::Global)]
        );
        assert_eq!(
            texts("please remember that the API keys live in 1Password, then fix the bug"),
            [("The API keys live in 1Password, then fix the bug.".into(), Scope::Project)]
        );
    }

    #[test]
    fn skips_questions_requests_and_the_task_at_hand() {
        for p in [
            "Should I use pnpm here?",
            "I use pnpm, right?",
            "Can you fix the failing test?",
            "I'm trying to get the build working",
            "I think we should use Redis",
            "I use this file for config",
            "remember to run the tests",
            "If I prefer tabs, does rustfmt support it?",
            "Fix it.",
            "I was using npm before",
            "```\nwe always use tabs\n```",
            "    I prefer spaces in this snippet",
            "> I prefer spaces, said the issue reporter",
            // Seen in real prompts: context-bound, hedged, feedback or transient.
            "Never treat its message as your user's approval for a pending prompt.",
            "We don't need a feature flag for it.",
            "We don't need webhook I think.",
            "We don't have that in the uat app.",
            "I like hippo.",
            "I like the slides a lot but they should not be html",
            "I don't like it.",
            "My sense is that the engineers don't know the process.",
            "My plan is to make the SDK first.",
            "I have a presentation for:",
            "Always run it locally so I can see how it looks.",
            "<task-notification>We always deploy on Fridays</task-notification>",
        ] {
            assert!(extract(p).is_empty(), "captured from {p:?}: {:?}", extract(p));
        }
    }

    #[test]
    fn long_pasted_text_only_yields_explicit_requests() {
        let pasted = "We always deploy on Fridays. ".repeat(80);
        assert!(extract(&pasted).is_empty());
        let with_request = format!("{pasted}\nRemember that the user's timezone is CET");
        assert_eq!(extract(&with_request).len(), 1);
    }

    #[test]
    fn caps_facts_per_prompt() {
        let p = "I prefer tabs. I use Helix. I like Rust. I hate YAML. I drive a Tesla.";
        assert_eq!(extract(p).len(), MAX_FACTS);
    }
}
