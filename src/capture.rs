//! Durable statements picked out of what the user types, without a model.
//!
//! The rules aim for precision over recall: a missed fact costs nothing,
//! while a wrong one is noise in every later session. Only plain first-person
//! statements of preference, identity or convention qualify, plus anything
//! the user explicitly asks to be remembered. Questions, requests, hedges and
//! anything that sounds like the current task are skipped.

use std::sync::LazyLock;

use regex::Regex;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Scope {
    /// About the user; holds in every project.
    Global,
    /// About the current project.
    Project,
    /// A request about memory itself ("never save anything about me"): not saved.
    Nowhere,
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
    "can you remember that ",
    "could you remember that ",
    "please remember this: ",
    "remember this: ",
    "save this for later: ",
    "make a note that ",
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

/// "Remember for this project that X", "remember this for the repo: X": the
/// request, for which projects, and only then the fact. What says neither a
/// place nor `this:` is left to `EXPLICIT`.
static ASKED: LazyLock<Regex> = LazyLock::new(|| {
    let ask = r"(?P<weak>keep in mind)|remember|don't forget|do not forget|never forget|make a note|save this|note this";
    let one = r"(?P<one>(?:for|in|on|about) (?:this|the|our) (?:whole |entire )?(?:project|repo|repository|codebase|app)(?: only)?)";
    let all = r"(?P<all>(?:for|in|on|across) (?:all|every|any)(?: of)?(?: my| our| the)? (?:projects?|repos?|repositories)|globally|everywhere)";
    let when = r"for (?:me|later|next time|the future|future sessions|future reference)";
    let sep = r"(?:(?: ?[:,;\u{2013}\u{2014}]+ ?| -+ )(?:that )?| that )";
    let this = r"(?: this| that| it| the following)?";
    Regex::new(&format!(
        r"(?i)^(?:(?:can|could|would) you )?(?:please )?(?:(?:{ask}){this},? (?:{one}|{all}|{when}){sep}|remember (?:this|the following)(?: ?[:,\u{{2013}}\u{{2014}}]+ ?| -+ ))"
    ))
    .expect("a pattern")
});

/// Explicit phrases that also open ordinary remarks ("note that this only
/// affects dev"): what follows must stand on its own.
const WEAK_EXPLICIT: &[&str] = &["keep in mind that ", "keep in mind ", "note that "];

/// Openings of a correction: "no, we use pnpm". What follows is judged as
/// usual, and may also be a plain "the X is Y" fact.
const CORRECTIONS: &[&str] =
    &["no", "nope", "actually", "wrong", "not quite", "that's wrong", "that's not right", "correction"];

/// Openings that make an instruction standing: "from now on, use pnpm".
const STANDING: &[&str] =
    &["from now on", "going forward", "in the future", "in future", "from here on", "moving forward"];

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
    // A choice among what is on screen: "I prefer the second option".
    "option",
    "options",
    "the first",
    "the second",
    "the former",
    "the latter",
    "the other",
    "this version",
    "that version",
    "never mind",
    "this week",
    "this sprint",
    "next sprint",
    "next week",
    "last week",
    "this month",
    "next month",
    "deadline",
    // Feedback on what the agent just proposed: "I prefer your first suggestion".
    "your first",
    "your second",
    "your last",
    "your suggestion",
    "your approach",
    "your idea",
    "your version",
    "your answer",
];

/// Phrases that name the project, not something in the conversation.
const PROJECT_REFS: &[&str] =
    &["in this repo", "in this project", "in this codebase", "in this app", "in this monorepo", "instead of"];

/// "No, the bug is in the parser": corrections about the task at hand.
#[rustfmt::skip]
const TASK_NOUNS: &[&str] = &[
    "bug", "error", "errors", "issue", "problem", "fix", "build", "crash", "failure", "output", "result",
    "change", "diff", "code", "function", "file", "line", "test", "answer", "response", "query", "plan",
];

/// Verbs of a "the X <verb> Y" fact after a correction.
const FACT_VERBS: &[&str] = &[
    "is", "are", "runs", "run", "lives", "live", "uses", "use", "needs", "need", "requires", "require",
    "targets", "listens", "deploys", "owns", "belongs", "sits", "goes", "starts", "reads",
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
#[rustfmt::skip]
const WE_VERBS: &[&str] = &[
    "always ", "never ", "use ", "prefer ", "deploy ", "decided ", "follow ", "require ", "release ",
    "host ", "store ", "name ", "write ", "test ", "ship ", "target ", "avoid ", "pin ", "run ",
    "squash ", "rebase ", "vendor ", "don't use ", "do not use ", "don't merge ", "don't deploy ",
    "don't commit ", "don't push ", "don't allow ", "don't ship ", "chose ", "picked ", "went with ",
    "settled on ", "standardized on ", "switched from ", "switched to ", "moved off ", "moved away from ",
    "migrated from ", "migrated off ",
];

/// "our CI is", "our API gateway is": the verb after a one- or two-word noun.
const OUR_VERBS: &[&str] = &["is", "are", "uses", "use", "runs", "run", "lives", "live", "goes", "go"];

const SUBJECTS: &[&str] =
    &["this project", "this repo", "the project", "the repo", "this codebase", "this app"];
const SUBJECT_VERBS: &[&str] =
    &["uses", "is", "runs", "deploys", "targets", "requires", "needs", "has", "lives", "builds"];

pub fn extract(prompt: &str) -> Vec<Fact> {
    // Markup means pasted or generated text, not the user's own words.
    let prose_ok = prompt.len() <= MAX_PROSE && !prompt.contains("</") && !prompt.contains("/>");
    if let Some(l) = crate::lang::of(prompt) {
        return if prose_ok { crate::heard::extract(l, &sentences(prompt), MAX_FACTS) } else { Vec::new() };
    }
    let mut out: Vec<Fact> = Vec::new();
    for s in sentences(prompt) {
        if let Some(mut f) = fact(&s, prose_ok).filter(|f| !out.contains(f)) {
            if about_saving(&s) {
                f.scope = Scope::Nowhere;
            }
            out.push(f);
        }
        if out.len() == MAX_FACTS {
            break;
        }
    }
    out
}

/// The user's own sentence that `fact`, one of `extract`, was made of. None if
/// it cannot be told, as in a long message that is read as a whole.
pub fn said(prompt: &str, fact: &str) -> Option<String> {
    sentence_of(prompt, |s| extract(s).iter().any(|f| f.text == fact))
}

/// The same for one of `extract_temporary`.
pub fn said_for_now(prompt: &str, fact: &str) -> Option<String> {
    sentence_of(prompt, |s| extract_temporary(s).iter().any(|f| f.text == fact))
}

fn sentence_of(prompt: &str, is: impl Fn(&str) -> bool) -> Option<String> {
    let short = || Some(prompt.trim()).filter(|p| p.chars().count() <= 200).map(str::to_string);
    sentences(prompt).into_iter().find(|s| is(s)).or_else(short)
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
                // Chinese and Japanese put no space after a sentence.
                '。' | '！' | '；' => out.push(std::mem::take(&mut cur)),
                '？' => cur.clear(),
                _ => cur.push(c),
            }
        }
        out.push(cur);
    }
    // "We use pnpm, so run pnpm install": the fact, then the task.
    let mut split = Vec::new();
    for s in out {
        let mut rest = s.as_str();
        while let Some(i) = CONNECTORS.iter().filter_map(|c| rest.find(c)).min() {
            split.push(rest[..i].to_string());
            rest = &rest[i + 1..];
        }
        split.push(rest.to_string());
    }
    split.into_iter().map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).collect()
}

/// Joints between a statement and a request that follows from it.
const CONNECTORS: &[&str] = &[", so ", ", then ", ", and then ", " and then "];

fn fact(sentence: &str, prose_ok: bool) -> Option<Fact> {
    let s = strip_fillers(sentence);
    let lower = s.to_lowercase();
    let words = lower.split_whitespace().count();
    if !(3..=40).contains(&words) || s.len() > 240 || s.contains('`') || s.contains("://") {
        return None;
    }
    if let Some(c) = ASKED.captures(s) {
        let rest = strip_fillers(&s[c[0].len()..]);
        let scope = match (c.name("one"), c.name("all")) {
            (Some(_), _) => Some(Scope::Project),
            (_, Some(_)) => Some(Scope::Global),
            _ => None,
        };
        return told(rest, c.name("weak").is_some() && (!prose_ok || vague(&rest.to_lowercase())), scope);
    }
    for p in EXPLICIT {
        if let Some(rest) = lower.strip_prefix(p) {
            let rest = &s[s.len() - rest.len()..];
            let rest = rest.trim_start_matches([':', ',', ' ']);
            let weak = WEAK_EXPLICIT.contains(p) && (!prose_ok || vague(&rest.to_lowercase()));
            return told(rest, weak, None);
        }
    }
    if !prose_ok || s.ends_with(':') {
        return None;
    }
    // "No, we use pnpm": judge what follows the correction.
    if let Some(rest) = strip_lead(s, CORRECTIONS) {
        let rest = strip_fillers(rest);
        if let Some(f) = fact(rest, prose_ok) {
            return Some(f);
        }
        return corrected_fact(rest);
    }
    // "From now on, use pnpm": a standing instruction for this project.
    if let Some(rest) = strip_lead(s, STANDING) {
        let rest = strip_fillers(rest);
        let rl = rest.to_lowercase();
        let ok = rest.split_whitespace().count() >= 2
            && !NOT_FACTS.iter().any(|p| rl.starts_with(p))
            && !rl.starts_with("in this ")
            && !vague(&rl);
        return ok.then(|| Fact { text: finish(s), scope: Scope::Project });
    }
    let i_rather = lower.starts_with("i'd rather ");
    if (!i_rather && NOT_FACTS.iter().any(|p| lower.starts_with(p))) || vague(&lower) {
        return None;
    }
    if i_rather {
        return Some(Fact { text: finish(&third_person(s)), scope: Scope::Global });
    }
    if let Some(rest) = lower.strip_prefix("i ").or_else(|| lower.strip_prefix("i'm ").map(|_| &lower[1..]))
        && I_VERBS.iter().any(|v| {
            // "use", not "used the one in the lightbox".
            rest.strip_prefix(v)
                .is_some_and(|r| v.ends_with(' ') || !r.starts_with(|c: char| c.is_alphanumeric()))
        })
        && !has(&lower, "please")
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
        let w: Vec<&str> = rest.split_whitespace().take(3).collect();
        if w.iter().skip(1).take(2).any(|v| OUR_VERBS.contains(v)) {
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
    let ever = (lower.starts_with("don't ") || lower.starts_with("do not ")) && lower.ends_with(", ever");
    if ["always ", "never ", "don't ever ", "do not ever "].iter().any(|p| lower.starts_with(p)) || ever {
        return Some(Fact { text: finish(s), scope: Scope::Project });
    }
    None
}

/// What the user asked to be remembered, `rest` of the sentence. `weak`: only
/// a remark. `scope`: where it holds, if they said.
fn told(rest: &str, weak: bool, scope: Option<Scope>) -> Option<Fact> {
    let rl = rest.to_lowercase();
    // "remember to run the tests" is an instruction for now, and "remember:
    // you have a debug tool" a prompt for an agent.
    let to_agent = ["to ", "you ", "you're ", "claude "].iter().any(|p| rl.starts_with(p));
    if weak || to_agent || rest.split_whitespace().count() < 3 {
        return None;
    }
    let own = if first_person(rest) { Scope::Global } else { Scope::Project };
    Some(Fact { text: finish(&third_person(rest)), scope: scope.unwrap_or(own) })
}

/// How long a temporary instruction holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Span {
    /// The agent session it was said in ("for now", "this time", "today").
    Session,
    /// A number of days, for everyone ("this week", "this sprint").
    Days(i64),
    /// A request about memory itself ("don't save anything today"): not saved.
    Never,
}

/// A temporary instruction or fact: steering the user gives for a while,
/// which permanent capture skips.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Steer {
    pub text: String,
    pub span: Span,
}

/// Phrases that make a statement temporary, and for how long. Longer ones
/// first, so "for the rest of this session" is removed whole.
#[rustfmt::skip]
const TEMPORARY: &[(&str, Span)] = &[
    ("for the rest of this session", Span::Session), ("for the rest of this task", Span::Session),
    ("for the rest of the session", Span::Session), ("for the time being", Span::Session),
    ("until further notice", Span::Session), ("for this session", Span::Session),
    ("in this session", Span::Session), ("for this task", Span::Session), ("for this pr", Span::Session),
    ("this session", Span::Session), ("for now", Span::Session), ("this time", Span::Session),
    ("today", Span::Session), ("this week", Span::Days(7)), ("this sprint", Span::Days(14)),
];

/// How a temporary instruction starts, once the time phrase is taken out:
/// verbs of standing instructions ("skip", "use", "keep", "don't"), not of
/// one-off actions ("undo", "commit", "run … again").
#[rustfmt::skip]
const STEER_VERBS: &[&str] = &[
    "use ", "keep ", "skip ", "don't ", "do not ", "never ", "always ", "only ", "avoid ", "ignore ",
    "stick ", "leave ", "hardcode ", "mock ", "stub ", "focus ", "target ", "answer ", "respond ",
    "reply ", "write ", "assume ", "treat ", "pin ", "prefer ",
];

/// Whether the instruction asks for one piece of work ("write the release notes for
/// this PR", "answer the review comments today", "use staging to reproduce it this
/// time"), which is done and over, and not for a way of working ("write tests in
/// pytest", "answer in Italian"). `core` is without the time phrase.
fn for_once(core: &str, phrase: &str) -> bool {
    const MAKES: &[&str] = &["write", "answer", "respond", "reply"];
    const ONE: &[&str] = &[
        "the", "a", "an", "this", "that", "these", "those", "my", "our", "me", "us", "him", "her", "them",
        "it", "up", "down", "out", "one", "another", "to", "back",
    ];
    // "For now", "in this session" are said of how to work; and so is an order of steps.
    let lasts =
        !["today", "this time", "for this pr", "for this task", "this week", "this sprint"].contains(&phrase);
    let steps = [" first ", " before ", " after ", " without ", " instead "].iter().any(|w| core.contains(w));
    if lasts || steps {
        return false;
    }
    let mut w = core.split_whitespace();
    let (verb, next) = (w.next().unwrap_or(""), w.next().unwrap_or(""));
    match verb {
        v if MAKES.contains(&v) => ONE.contains(&next),
        "use" => phrase == "this time" && core.contains(" to "),
        _ => false,
    }
}

/// "We're on a code freeze", "we're only fixing bugs": a temporary state of the project.
const WE_NOW: &[&str] = &["we're ", "we are "];
const WE_NOW_NEXT: &[&str] = &["on ", "only ", "using ", "working on ", "in "];

/// Openings that only soften an instruction: "let's keep", "I want you to write".
const SOFTENERS: &[&str] = &["let's ", "let us ", "i want you to ", "i'd like you to ", "please "];

/// Temporary instructions in a prompt ("for now, skip the e2e tests",
/// "this week we deploy from the release branch"), for memories that
/// expire. As strict as `extract`: one-off requests ("undo that for now"),
/// remarks ("it works for now"), questions and hedges are skipped.
pub fn extract_temporary(prompt: &str) -> Vec<Steer> {
    if prompt.len() > MAX_PROSE || prompt.contains("</") || prompt.contains("/>") {
        return Vec::new();
    }
    let mut out: Vec<Steer> = Vec::new();
    for s in sentences(prompt) {
        if let Some(mut f) = steer(&s).filter(|f| !out.contains(f)) {
            if about_saving(&s) {
                f.span = Span::Never;
            }
            out.push(f);
        }
        if out.len() == MAX_FACTS {
            break;
        }
    }
    out
}

fn steer(sentence: &str) -> Option<Steer> {
    let s = strip_fillers(sentence);
    let lower = s.to_lowercase();
    let words = lower.split_whitespace().count();
    if !(3..=30).contains(&words) || s.len() > 200 || s.contains('`') || s.contains("://") {
        return None;
    }
    let softened = SOFTENERS.iter().any(|p| lower.starts_with(p));
    if !softened && NOT_FACTS.iter().any(|p| lower.starts_with(p)) {
        return None;
    }
    // The instruction itself: the sentence without the time phrase, or
    // after "Until the release is out," what follows the comma.
    let (mut core, span, phrase) = match TEMPORARY.iter().find(|(p, _)| has(&lower, p)) {
        Some(&(phrase, span)) => (lower.replacen(phrase, " ", 1), span, phrase),
        None if lower.starts_with("until ") => (lower.clone(), Span::Session, ""),
        None => return None,
    };
    if core.trim_start().starts_with("until ") {
        core = core.split_once(',')?.1.to_string();
    }
    let mut core = core.split_whitespace().collect::<Vec<_>>().join(" ");
    core = core.trim_matches(|c: char| c == ',' || c == ' ' || c == '-' || c == ':').to_string();
    for lead in ["from now on", "going forward"] {
        if let Some(r) = core.strip_prefix(lead) {
            core = r.trim_start_matches([',', ' ']).to_string();
        }
    }
    for soft in SOFTENERS {
        if let Some(r) = core.strip_prefix(soft) {
            core = r.to_string();
        }
    }
    let core = format!("{} ", core.trim_end_matches(['.', '!', ' ']));
    let instruction = STEER_VERBS.iter().any(|v| core.starts_with(v)) && !for_once(&core, phrase);
    let state = WE_NOW.iter().any(|w| core.starts_with(w))
        && WE_NOW_NEXT.iter().any(|n| {
            core.split_once(' ').is_some_and(|(_, r)| r.strip_prefix("are ").unwrap_or(r).starts_with(n))
        });
    let rule = core.strip_prefix("we ").is_some_and(|r| WE_VERBS.iter().any(|v| r.starts_with(v)));
    let i_want = core.starts_with("i want the ") || core.starts_with("i want all ");
    (instruction || state || rule || i_want).then(|| Steer { text: finish(s), span })
}

/// Whether a sentence asks the agent or hippo not to keep something: "don't
/// save anything from this session", "keep that out of your notes". It names
/// the agent's notes, or what was said here; "never store tokens in the
/// repo" and "don't save drafts for now" are rules about the code. This only
/// keeps the request itself from being saved, it does not carry it out.
pub fn about_saving(sentence: &str) -> bool {
    const NOT: &str =
        r"(?:dont|do not|didnt|did not|shouldnt|never|not|stop|avoid) (?:to |ever |please |bother )*";
    const KEEP: &str = r"(?:sav(?:e|ing)|stor(?:e|ing)|keep(?:ing)?|record(?:ing)?|persist(?:ing)?|remember(?:ing)?|retain(?:ing)?|memori[sz](?:e|ing)|not(?:e|ing)|jot(?:ting)?)";
    const NOTES: &str = r"(?:your|ur) (?:\w+ )?(?:notes?|notebook|memory|memories)\b";
    static ASKS: LazyLock<[Regex; 3]> = LazyLock::new(|| {
        // Where such a request starts: in "the app doesn't save this" there is none.
        let start = format!(
            r"(?:^|[,:;(-] ?|\b(?:and|but|please|pls|just|so|also|on|now|today|session|you|remember) ){NOT}"
        );
        [
            // "don't save anything I say", "stop remembering things today"
            format!(
                r"{start}{KEEP}(?: down)? (?:anything|any of (?:this|it|that)|things|what)(?: else)?(?: down)?(?: (?:from|in|of|during|about|for) (?:the rest of )?(?:this|todays) (?:\w+ )?(?:session|chat|conversation)\b| about (?:me|my|myself|what (?:i|we))\b| (?:that )?(?:i|we) (?:say|said|tell|told|type|mention|share|paste)\b| today\b| tonight\b| until (?:i|further notice)\b|(?: for now| from now on)?(?: please| pls| thanks)?$)"
            ),
            // "don't save this, but …", "I'd rather you not remember that …"
            format!(
                r"{start}(?:{KEEP}(?: down)? (?:this|that)(?: one)?(?: down)?(?: please| pls)?(?:$| ?[^\w ]| but\b| for now$| today$)|(?:remember|retain|memori[sz]e) (?:this|that)\b)"
            ),
            // "nothing I say goes in your notes", "keep it out of your memory"
            format!(
                r"\b{NOT}(?:{KEEP}|put|write|add|go)\b.* (?:in|into|to|for) {NOTES}|\b(?:nothing|none)\b.* (?:in|into|to|for) {NOTES}|\bout of {NOTES}|\b(?:your|ur) notebook (?:shut|closed)|\bstop taking notes\b|\boff the record\b"
            ),
        ]
        .map(|p| Regex::new(&p).unwrap())
    });
    let s = sentence.trim().trim_end_matches(['.', '!']).to_lowercase().replace(['\'', '\u{2019}'], "");
    ASKS.iter().any(|r| r.is_match(&s))
}

/// Whether a sentence leans on the conversation or the moment: "it", "this
/// error", "for now". "Here" and "this repo" name the project in a convention.
fn vague(lower: &str) -> bool {
    let mut check = lower.to_string();
    for p in PROJECT_REFS {
        check = check.replace(p, " ");
    }
    let convention = lower.starts_with("we ") || lower.starts_with("our ");
    TRANSIENT.iter().any(|t| !(convention && *t == "here") && has(&check, t))
        || CONTEXTUAL.iter().any(|t| has(without_subject(&check), t))
}

/// "the API runs on port 8080, not 3000": a plain fact, but only trusted
/// right after a correction, and not about the bug or test at hand.
fn corrected_fact(s: &str) -> Option<Fact> {
    let lower = s.to_lowercase();
    let rest = lower.strip_prefix("the ")?;
    let w: Vec<&str> = rest.split_whitespace().collect();
    // Up to three words of subject, then the verb.
    let v = (1..w.len().min(4)).find(|&i| FACT_VERBS.contains(&w[i]))?;
    let next = w.get(v + 1)?;
    if w.len() < 3
        || w[..v].iter().any(|n| TASK_NOUNS.contains(&n.trim_end_matches('s')) || TASK_NOUNS.contains(n))
        || next.ends_with("ing")
        || vague(&lower)
    {
        return None;
    }
    Some(Fact { text: finish(s), scope: Scope::Project })
}

/// The rest of `s` after one of `leads` and a separator, if it starts so.
fn strip_lead<'a>(s: &'a str, leads: &[&str]) -> Option<&'a str> {
    let lower = s.to_lowercase();
    leads.iter().find_map(|l| {
        let after = lower.strip_prefix(l)?;
        after.starts_with([',', ' ', ':', '-']).then(|| s[l.len()..].trim_start_matches([',', ' ', ':', '-']))
    })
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
            "i'd" => {
                out.push(if out.is_empty() { "User" } else { "the user" }.to_string());
                out.push("would".to_string());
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
            [("The API keys live in 1Password.".into(), Scope::Project)]
        );
        assert!(extract("Keep in mind this is just a prototype.").is_empty(), "a remark, not a request");
        assert!(extract("Note that this only affects the dev build.").is_empty());
    }

    #[test]
    fn a_request_to_remember_is_not_part_of_the_fact() {
        use Scope::{Global, Project};
        for (p, want, scope) in [
            (
                "Please remember for this project that the deadline is fixed",
                "The deadline is fixed.",
                Project,
            ),
            ("Remember this for the project: we deploy on Fridays", "We deploy on Fridays.", Project),
            ("remember for this repo: we deploy on Fridays.", "We deploy on Fridays.", Project),
            ("Remember in this project, tests run with make test", "Tests run with make test.", Project),
            ("please remember that for this repo: we squash commits", "We squash commits.", Project),
            (
                "Can you please remember this on this project - we squash commits",
                "We squash commits.",
                Project,
            ),
            ("Don't forget for this codebase that ports start at 9000", "Ports start at 9000.", Project),
            ("Remember for this project that I prefer tabs", "User prefers tabs.", Project),
            ("Remember this: we deploy on Fridays", "We deploy on Fridays.", Project),
            ("Remember this, we deploy on Fridays", "We deploy on Fridays.", Project),
            ("Remember this \u{2014} we deploy on Fridays", "We deploy on Fridays.", Project),
            ("Remember the following: we deploy on Fridays", "We deploy on Fridays.", Project),
            ("Please remember for later that staging is blue", "Staging is blue.", Project),
            ("Remember for all my projects that I squash commits", "User squashes commits.", Global),
            ("please remember that we deploy on Fridays", "We deploy on Fridays.", Project),
            // Words of the fact, not of the request.
            ("Remember that for this project we use pnpm", "For this project we use pnpm.", Project),
            ("Remember in this repo we use pnpm", "In this repo we use pnpm.", Project),
            ("Remember this project uses pnpm", "This project uses pnpm.", Project),
            ("Remember the project that we forked uses npm", "The project that we forked uses npm.", Project),
        ] {
            assert_eq!(texts(p), [(want.to_string(), scope)], "{p}");
        }
        for p in [
            "For this project that deadline is fixed",
            "This for the project: we deploy on Fridays",
            "Remember this: you have a debug tool",
            "Do you remember this for the project: we deploy on Fridays?",
            "Keep in mind for this project that this only affects dev",
        ] {
            assert!(extract(p).is_empty(), "{p}: {:?}", extract(p));
        }
    }

    #[test]
    fn keeps_corrections_standing_rules_and_decisions() {
        for (p, want) in [
            ("No, we use pnpm, not npm.", "We use pnpm, not npm."),
            ("Actually the API runs on port 8080, not 3000.", "The API runs on port 8080, not 3000."),
            ("Wrong, our main branch is called trunk.", "Our main branch is called trunk."),
            ("No, we use pnpm. Run pnpm install and fix the lockfile.", "We use pnpm."),
            ("From now on, use pnpm for everything.", "From now on, use pnpm for everything."),
            (
                "Please don't add emojis to commit messages, ever.",
                "Don't add emojis to commit messages, ever.",
            ),
            (
                "We chose SQLite over Postgres because the app ships as one file.",
                "We chose SQLite over Postgres because the app ships as one file.",
            ),
            ("We don't use ORMs, only raw SQL.", "We don't use ORMs, only raw SQL."),
        ] {
            assert_eq!(texts(p), [(want.to_string(), Scope::Project)], "{p}");
        }
        assert_eq!(
            texts("I prefer pnpm, so set up the workspace with it."),
            [("User prefers pnpm.".into(), Scope::Global)]
        );
        assert_eq!(
            texts("I'd rather have one big PR than a stack of tiny ones."),
            [("User would rather have one big PR than a stack of tiny ones.".into(), Scope::Global)]
        );
    }

    #[test]
    fn skips_corrections_of_the_task_at_hand() {
        for p in [
            "No, that's wrong, try again.",
            "No, the bug is in the parser, not the lexer.",
            "Actually the error is coming from the middleware.",
            "No, the test is failing because of the timezone.",
            "Actually it's port 8080.",
            "Actually, let's use Redis for this one.",
            "Never mind, just revert the last change.",
            "From now on in this session, only edit files under src/.",
            "I prefer the second option.",
            "I prefer your first suggestion.",
            "Our deadline is next week.",
        ] {
            assert!(extract(p).is_empty(), "captured from {p:?}: {:?}", extract(p));
        }
    }

    /// Precision and recall on the labelled prompts in eval/: capture ships
    /// only rules that keep precision at 95% or more.
    #[test]
    fn labelled_prompts_precision_and_recall() {
        for (file, min_recall) in [
            (include_str!("../eval/capture.jsonl"), 0.75),
            (include_str!("../eval/capture_heldout.jsonl"), 0.85),
        ] {
            let (mut tp, mut fp, mut pos) = (0.0, 0.0, 0.0);
            for l in file.lines() {
                let v: serde_json::Value = serde_json::from_str(l).unwrap();
                let save = v["save"].as_bool().unwrap();
                let got = !extract(v["prompt"].as_str().unwrap()).is_empty();
                pos += f64::from(u8::from(save));
                tp += f64::from(u8::from(save && got));
                fp += f64::from(u8::from(!save && got));
            }
            let (p, r) = (tp / (tp + fp), tp / pos);
            assert!(p >= 0.95 && r >= min_recall, "precision {p:.3}, recall {r:.3}");
        }
    }

    /// Temporary instructions (labelled `"session": true`) on the same
    /// prompts plus `capture_session.jsonl`, hard cases written before the
    /// rules: precision must stay at 95% or more there too, and none of them
    /// may be kept as permanent.
    #[test]
    fn temporary_instructions_precision_and_recall() {
        let mut lines: Vec<&str> = Vec::new();
        for f in [
            include_str!("../eval/capture.jsonl"),
            include_str!("../eval/capture_heldout.jsonl"),
            include_str!("../eval/capture_session.jsonl"),
        ] {
            lines.extend(f.lines());
        }
        let (mut tp, mut fp, mut pos) = (0.0, 0.0, 0.0);
        let mut wrong = Vec::new();
        for l in lines {
            let v: serde_json::Value = serde_json::from_str(l).unwrap();
            let p = v["prompt"].as_str().unwrap();
            let want = v["session"].as_bool().unwrap_or(false);
            let got = !extract_temporary(p).is_empty();
            if want {
                assert!(extract(p).is_empty(), "kept for good: {p}");
            }
            if want != got {
                wrong.push(format!("{}{p}", if got { "FP " } else { "FN " }));
            }
            pos += f64::from(u8::from(want));
            tp += f64::from(u8::from(want && got));
            fp += f64::from(u8::from(!want && got));
        }
        let (p, r) = (tp / (tp + fp), tp / pos);
        eprintln!("temporary: precision {p:.3}, recall {r:.3} ({tp} of {pos})\n{}", wrong.join("\n"));
        assert!(p >= 0.95 && r >= 0.8, "precision {p:.3}, recall {r:.3}\n{}", wrong.join("\n"));
    }

    #[test]
    fn temporary_instructions_and_their_span() {
        let t = |p: &str| extract_temporary(p).into_iter().map(|s| (s.text, s.span)).collect::<Vec<_>>();
        assert_eq!(
            t("For now, skip the e2e tests."),
            [("For now, skip the e2e tests.".into(), Span::Session)]
        );
        assert_eq!(
            t("btw we're on a code freeze this week"),
            [("We're on a code freeze this week.".into(), Span::Days(7))]
        );
        assert_eq!(
            t("Until the release is out, don't merge anything to main. Then fix the lint."),
            [("Until the release is out, don't merge anything to main.".into(), Span::Session)]
        );
        for p in [
            "It works for now.",
            "Undo the last change for now.",
            "Should we skip it for now?",
            "write the release for today, it's Friday",
            "Write the release notes for this PR.",
            "Answer the review comments today.",
            "Use the staging database to reproduce the bug this time.",
        ] {
            assert!(extract_temporary(p).is_empty(), "{p}");
        }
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
