//! What a question asks for, when it names an attribute whose value only a
//! memory that speaks of that attribute can hold: "who is Miso's *vet*?",
//! "what's the staging database *hostname*?", "which Terraform *version* do
//! we pin?". A memory about Miso that names no vet cannot answer the first,
//! however close it scores; staying silent is better than handing it over.
//!
//! The check is deliberately narrow: only questions of the form "wh- is
//! [the/my/X's] ATTRIBUTE" or "what/which ATTRIBUTE do ...", and only for the
//! attribute words listed in `ATTRIBUTES`. A memory still answers when it has
//! the word (or a close word vector, checked by the engine), a listed
//! synonym ("handle" for "username"), or a value of the attribute's type (a
//! date for "birthday", a number for "version", a name for "name").

use regex::Regex;
use std::sync::OnceLock;

/// What kind of value answers an attribute, when one can be recognised.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Kind {
    /// No value pattern: only the word or a synonym will do.
    Word,
    /// A run of digits, as in a phone or account number.
    LongNumber,
    /// Any number.
    Number,
    Money,
    Email,
    Host,
    Ip,
    Date,
    Clock,
    /// A name: a capitalised word or an identifier the question doesn't have.
    Name,
    /// A model or make: a capitalised word or a number.
    Model,
    /// A colour word.
    Colour,
    /// A breed: a name, or a breed word, which is usually written in lower case ("a beagle").
    Breed,
}

/// The attribute words checked, each with the kind of value that answers it.
#[rustfmt::skip]
const ATTRIBUTES: &[(&str, Kind)] = &[
    ("number", Kind::LongNumber), ("phone", Kind::LongNumber), ("pin", Kind::Number),
    ("id", Kind::Word), ("username", Kind::Word), ("handle", Kind::Word), ("password", Kind::Word),
    ("passcode", Kind::Word), ("email", Kind::Email), ("address", Kind::Word), ("hostname", Kind::Host),
    ("host", Kind::Host), ("url", Kind::Host), ("ip", Kind::Ip), ("key", Kind::Word), ("token", Kind::Word),
    ("secret", Kind::Word), ("sid", Kind::Word), ("version", Kind::Number), ("edition", Kind::Number),
    ("port", Kind::Number), ("timeout", Kind::Number), ("ttl", Kind::Number), ("limit", Kind::Number),
    ("quota", Kind::Number), ("policy", Kind::Name), ("rating", Kind::Number), ("score", Kind::Number),
    ("price", Kind::Money), ("cost", Kind::Money), ("fee", Kind::Money), ("salary", Kind::Money),
    ("budget", Kind::Money), ("licence", Kind::Name), ("license", Kind::Name), ("grade", Kind::Name),
    ("size", Kind::Number), ("storage", Kind::Number), ("capacity", Kind::Number), ("date", Kind::Date),
    ("birthday", Kind::Date), ("anniversary", Kind::Date), ("deadline", Kind::Date), ("plate", Kind::Word),
    ("target", Kind::Number), ("model", Kind::Model), ("brand", Kind::Name), ("vet", Kind::Word),
    ("dentist", Kind::Word), ("doctor", Kind::Word), ("teacher", Kind::Word), ("tutor", Kind::Word),
    ("coach", Kind::Word), ("cto", Kind::Word), ("ceo", Kind::Word), ("cfo", Kind::Word),
    ("husband", Kind::Word), ("wife", Kind::Word), ("boyfriend", Kind::Word), ("girlfriend", Kind::Word),
    ("landlord", Kind::Word), ("accountant", Kind::Word), ("lawyer", Kind::Word), ("gig", Kind::Date),
    ("holiday", Kind::Date), ("vacation", Kind::Date), ("interview", Kind::Date), ("appointment", Kind::Date),
    ("flight", Kind::Word), ("topping", Kind::Word), ("flower", Kind::Word), ("colour", Kind::Colour),
    ("color", Kind::Colour), ("breed", Kind::Breed), ("age", Kind::Number), ("height", Kind::Number),
    ("weight", Kind::Number), ("time", Kind::Clock), ("name", Kind::Name),
];

/// Words that say the same as an attribute word.
#[rustfmt::skip]
const SYNONYMS: &[(&str, &[&str])] = &[
    ("username", &["handle", "login"]), ("handle", &["username", "login"]),
    ("email", &["mail", "e-mail"]), ("password", &["passphrase", "passcode", "pass"]),
    ("hostname", &["host", "url", "domain", "endpoint"]), ("host", &["hostname", "url", "domain", "endpoint"]),
    ("url", &["link", "domain", "host", "address", "endpoint"]), ("id", &["identifier"]),
    ("version", &["release"]), ("licence", &["license", "licensed"]), ("license", &["licence", "licensed"]),
    ("birthday", &["born", "birth"]), ("vet", &["veterinarian", "veterinary"]),
    ("doctor", &["gp", "physician", "dr"]), ("teacher", &["tutor", "teaches", "instructor"]),
    ("tutor", &["teacher", "teaches"]), ("husband", &["married", "spouse"]), ("wife", &["married", "spouse"]),
    ("name", &["called", "named"]), ("colour", &["color"]), ("color", &["colour"]),
    ("salary", &["paid", "earns", "pay"]), ("price", &["costs", "priced"]), ("cost", &["costs", "price", "priced"]),
    ("age", &["old", "born"]), ("phone", &["mobile", "cell"]),
];

#[rustfmt::skip]
const COLOURS: &[&str] = &[
    "red", "orange", "yellow", "green", "blue", "purple", "violet", "pink", "brown", "black", "white", "grey",
    "gray", "beige", "teal", "navy", "turquoise", "gold", "golden", "silver", "magenta", "cyan", "maroon",
    "lilac", "lavender", "cream", "ivory", "coral", "olive", "mint", "ginger", "blonde", "blond", "auburn",
];

/// Common dog and cat breeds and breed words, as people write them in lower case.
#[rustfmt::skip]
const BREEDS: &[&str] = &[
    "beagle", "labrador", "lab", "retriever", "poodle", "spaniel", "terrier", "shepherd", "collie", "husky",
    "pug", "bulldog", "boxer", "dachshund", "corgi", "chihuahua", "rottweiler", "doberman", "greyhound",
    "whippet", "dalmatian", "schnauzer", "shih", "maltese", "pomeranian", "samoyed", "akita", "shiba",
    "vizsla", "weimaraner", "pointer", "setter", "hound", "mastiff", "newfoundland", "malamute", "cavapoo",
    "cockapoo", "labradoodle", "goldendoodle", "doodle", "sheepdog", "pinscher", "bichon", "havanese",
    "papillon", "basenji", "lurcher", "staffie", "staffy", "pitbull", "tabby", "siamese", "persian",
    "ragdoll", "sphynx", "bengal", "burmese", "abyssinian", "tortoiseshell", "calico", "shorthair",
    "longhair", "mutt", "mongrel", "crossbreed", "mixed",
];

/// "is", "are"...: a question of the form "what is X?".
const COPULA: &[&str] = &["is", "are", "was", "were"];
/// Auxiliaries that end the attribute in "which X does ...".
#[rustfmt::skip]
const AUX: &[&str] = &[
    "do", "does", "did", "can", "could", "should", "would", "will", "has", "have", "had", "am", "is", "are",
    "was", "were",
];
/// Skipped before the attribute.
#[rustfmt::skip]
const DETERMINERS: &[&str] = &[
    "the", "a", "an", "my", "our", "your", "their", "his", "her", "its", "this", "that", "current", "main",
    "default", "usual", "exact",
];
/// End the attribute ("the name *of* my dog").
#[rustfmt::skip]
const BOUNDARY: &[&str] = &[
    "of", "for", "in", "on", "at", "to", "from", "with", "by", "and", "or", "that", "which", "when", "whose",
    "we", "i", "you", "under",
];
/// A sum or an extreme over several things, not one attribute.
#[rustfmt::skip]
const AGGREGATE: &[&str] = &[
    "total", "average", "combined", "overall", "sum", "highest", "lowest", "maximum", "minimum", "max", "min",
    "mean", "most", "least",
];
/// Dropped from the end ("what's my sister's husband *called*?").
const TRAILING: &[&str] = &["called", "named"];

/// The attribute a question asks for.
#[derive(Clone, Debug, PartialEq)]
pub struct Asked {
    /// The attribute word, lowercase as the question has it ("vet").
    pub word: String,
    kind: Kind,
    /// The question's words and identifiers, lowercase: a value the question
    /// itself names doesn't answer it.
    question: Vec<String>,
}

const POSSESSIVE: &str = "'s";

/// The question's words, lowercase, with "Miso's" split into "miso" and a
/// possessive marker and "what's" into "what is".
fn question_tokens(q: &str) -> Vec<String> {
    let mut out = Vec::new();
    for raw in q.split_whitespace() {
        let w = raw.to_lowercase().replace('’', "'");
        let w = w.trim_matches(|c: char| !c.is_alphanumeric() && c != '\'');
        let (stem, possessive) = if let Some(s) = w.strip_suffix("'s") {
            (s, true)
        } else if let Some(s) = w.strip_suffix("s'") {
            (s, true)
        } else {
            (w.trim_matches('\''), false)
        };
        if !stem.is_empty() {
            out.push(stem.to_string());
        }
        if possessive {
            if out.len() == 1 {
                // "what's", "who's", "when's": a contraction of "is".
                out.push("is".into());
            } else {
                out.push(POSSESSIVE.into());
            }
        }
    }
    out
}

/// The attribute `question` asks for, if it is one `ATTRIBUTES` lists.
pub fn asked(question: &str) -> Option<Asked> {
    let toks = question_tokens(question);
    let (wh, rest) = toks.split_first()?;
    if !["what", "which", "who", "whom", "when", "where"].contains(&wh.as_str()) {
        return None;
    }
    let mut phrase: Vec<&str> = Vec::new();
    if rest.first().is_some_and(|t| COPULA.contains(&t.as_str())) {
        // "who is Miso's vet?": the attribute after the possessor, if any.
        for t in &rest[1..] {
            let t = t.as_str();
            if BOUNDARY.contains(&t) || AUX.contains(&t) {
                break;
            }
            if t == POSSESSIVE {
                phrase.clear();
            } else if !DETERMINERS.contains(&t) {
                phrase.push(t);
            }
        }
    } else if wh == "what" || wh == "which" {
        // "which Terraform version do we pin?"
        for t in rest {
            let t = t.as_str();
            if AUX.contains(&t) || BOUNDARY.contains(&t) || t == POSSESSIVE {
                break;
            }
            phrase.push(t);
        }
    }
    while phrase.last().is_some_and(|t| TRAILING.contains(t)) {
        phrase.pop();
    }
    // "the total cost of...", "the highest score...": a count, a sum or an
    // extreme over several memories, not one attribute (see `many`).
    if phrase.iter().any(|t| AGGREGATE.contains(t)) || crate::many::wants_many(question) {
        return None;
    }
    let word = *phrase.last()?;
    let kind = ATTRIBUTES.iter().find(|(a, _)| *a == word)?.1;
    let question = words(question);
    Some(Asked { word: word.to_string(), kind, question })
}

/// Lowercase words and identifiers of `text` ("lumen-prod", "8443", "chess.com").
fn words(text: &str) -> Vec<String> {
    text.split(|c: char| !(c.is_alphanumeric() || "-_./@#:".contains(c)))
        .map(|w| w.trim_matches(|c: char| !c.is_alphanumeric()).to_lowercase())
        .filter(|w| !w.is_empty())
        .collect()
}

fn re(cell: &'static OnceLock<Regex>, src: &str) -> &'static Regex {
    cell.get_or_init(|| Regex::new(src).expect("valid pattern"))
}

/// Whether `memory` can hold the value `a` asks for, without having the
/// attribute word itself: a synonym, or a value of its kind that the
/// question doesn't already name.
pub fn holds(a: &Asked, memory: &str) -> bool {
    let lower = memory.to_lowercase();
    // "MIT-licensed" has "licensed".
    let mem_words: Vec<String> = words(memory)
        .into_iter()
        .flat_map(|w| {
            let parts: Vec<String> = w.split('-').map(str::to_string).collect();
            std::iter::once(w).chain(if parts.len() > 1 { parts } else { vec![] })
        })
        .collect();
    let synonyms = SYNONYMS.iter().find(|(w, _)| *w == a.word).map_or(&[][..], |s| s.1);
    if mem_words.iter().any(|w| synonyms.contains(&w.as_str())) {
        return true;
    }
    static LONG: OnceLock<Regex> = OnceLock::new();
    static MONEY: OnceLock<Regex> = OnceLock::new();
    static HOST: OnceLock<Regex> = OnceLock::new();
    static IP: OnceLock<Regex> = OnceLock::new();
    static DATE: OnceLock<Regex> = OnceLock::new();
    static CLOCK: OnceLock<Regex> = OnceLock::new();
    let has = |cell, src| re(cell, src).is_match(&lower);
    match a.kind {
        Kind::Word => false,
        Kind::LongNumber => has(&LONG, r"\d[\d \-]{5,}\d"),
        Kind::Number => number(a, memory),
        Kind::Money => has(&MONEY, r"[£$€¥]\s?\d|\d\s?(k|eur|usd|gbp|dollars?|euros?|pounds?)\b"),
        Kind::Email => lower.contains('@'),
        Kind::Host => has(&HOST, r"[a-z0-9]\.[a-z]{2,}"),
        Kind::Ip => has(&IP, r"\d+\.\d+\.\d+"),
        Kind::Date => has(
            &DATE,
            r"\b(jan(uary)?|feb(ruary)?|mar(ch)?|apr(il)?|may|june?|july?|aug(ust)?|sept?(ember)?|oct(ober)?|nov(ember)?|dec(ember)?|(mon|tues|wednes|thurs|fri|satur|sun)day)\b|\d{1,2}[/.-]\d{1,2}|\b\d{4}-\d\d",
        ),
        // A time of day, or how long something took ("a personal best time").
        Kind::Clock => has(
            &CLOCK,
            r"\d{1,2}(:\d\d|\s?[ap]\.?m\b)|\bnoon\b|\bmidnight\b|\d\s?(s|secs?|seconds?|mins?|minutes?|h|hrs?|hours?)\b",
        ),
        Kind::Name => proper_name(a, memory) || identifier(a, memory),
        Kind::Colour => mem_words.iter().any(|w| COLOURS.contains(&w.as_str()) && !a.question.contains(w)),
        Kind::Model => proper_name(a, memory) || number(a, memory),
        Kind::Breed => {
            proper_name(a, memory)
                || mem_words.iter().any(|w| BREEDS.contains(&w.as_str()) && !a.question.contains(w))
        }
    }
}

/// A number standing on its own ("3.12", "8443", "300ms", "60-second"),
/// not part of a name ("S3", "p95", "eu-west-1"), that the question doesn't have.
fn number(a: &Asked, memory: &str) -> bool {
    static NUMBER: OnceLock<Regex> = OnceLock::new();
    let re = re(&NUMBER, r"^[v~<>+-]?\d+([.,:x]\d+)*(-?[a-z%]{0,7})$");
    memory
        .split(|c: char| c.is_whitespace() || ",;:()[]'\"`".contains(c))
        .map(|t| t.trim_end_matches(['.', '!', '?']).to_lowercase())
        .any(|t| !a.question.contains(&t) && re.is_match(&t))
}

/// A capitalised word past the start of a sentence that the question doesn't have.
fn proper_name(a: &Asked, memory: &str) -> bool {
    let toks: Vec<&str> = memory.split_whitespace().collect();
    toks.iter().enumerate().skip(1).any(|(i, t)| {
        let bare: String = t.chars().filter(|c| c.is_alphabetic()).collect();
        bare.chars().next().is_some_and(char::is_uppercase)
            && bare != "User"
            && !a.question.contains(&bare.to_lowercase())
            && !toks[i - 1].ends_with(['.', ':', ';', '!', '?'])
    })
}

/// An identifier ("tidewater-oncall", "kvasir-dev", "v2") or a quoted value
/// that the question doesn't have.
fn identifier(a: &Asked, memory: &str) -> bool {
    let quoted = ['`', '\'', '"'].iter().any(|q| memory.matches(*q).count() >= 2);
    quoted
        || words(memory).iter().any(|w| {
            !a.question.contains(w)
                && (w.contains(['-', '_', '/', '@', '#'])
                    || (w.chars().any(|c| c.is_ascii_digit()) && w.chars().any(char::is_alphabetic)))
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn word(q: &str) -> Option<String> {
        asked(q).map(|a| a.word)
    }

    #[test]
    fn finds_the_attribute_asked_for() {
        assert_eq!(word("Who is Miso's vet?").as_deref(), Some("vet"));
        assert_eq!(word("What's Elena's phone number?").as_deref(), Some("number"));
        assert_eq!(word("What's my sister Giulia's husband called?").as_deref(), Some("husband"));
        assert_eq!(word("Which Kubernetes version does our EKS cluster run?").as_deref(), Some("version"));
        assert_eq!(word("What's the AWS account ID for lumen-prod?").as_deref(), Some("id"));
        assert_eq!(word("When is The Null Pointers' next gig?").as_deref(), Some("gig"));
        assert_eq!(word("What's the name of my dog?").as_deref(), Some("name"));
    }

    #[test]
    fn other_questions_ask_for_no_listed_attribute() {
        assert_eq!(word("What car do I drive?"), None);
        assert_eq!(word("How do I deploy?"), None);
        assert_eq!(word("Who must review auth changes?"), None);
        assert_eq!(word("What does Orbit use for push notifications?"), None);
        assert_eq!(word("Deploy the API"), None);
        assert_eq!(word("What is the total number of episodes I've listened to?"), None);
        assert_eq!(word("What is the total cost of the car cover and detailing spray?"), None);
        assert_eq!(word("What was my highest score in Ticket to Ride?"), None);
    }

    #[test]
    fn a_value_of_the_right_kind_answers() {
        let v = asked("Which Python version does Tidewater target?").unwrap();
        assert!(holds(&v, "Tidewater code is Python 3.12 and uses Polars."));
        assert!(!holds(&v, "Tidewater is linted with Ruff."));
        assert!(holds(&v, "Upgraded to 3.13 last week."));
        let k8s = asked("Which Kubernetes version does our EKS cluster run?").unwrap();
        assert!(!holds(&k8s, "The cluster is in eu-west-1; state in S3; p95 alerts go to Slack."));
        let u = asked("What's my Spotify username?").unwrap();
        assert!(!holds(&u, "User listens to jazz on Spotify."));
        let n = asked("What is the PagerDuty service name for Tidewater?").unwrap();
        assert!(holds(&n, "Failures page the on-call engineer through the service tidewater-oncall."));
        let u = asked("What's my GitHub username?").unwrap();
        assert!(holds(&u, "Developer's GitHub handle is kvasir-dev."));
        let p = asked("What's Elena's phone number?").unwrap();
        assert!(!holds(&p, "User's partner is Elena; her birthday is March 14."));
        assert!(holds(&p, "Elena's mobile is +39 333 123 4567."));
        let t = asked("What was my personal best time in the charity 5K run?").unwrap();
        assert!(holds(&t, "I finished the charity 5K in 27 minutes, a new record!"));
        assert!(holds(&t, "My best was 26:45."));
        assert!(!holds(&t, "I ran the charity 5K with my sister."));
        let b = asked("When is Miso's birthday?").unwrap();
        assert!(!holds(&b, "User has a ginger cat named Miso, adopted from a shelter in 2021."));
        assert!(holds(&b, "Miso was adopted on 3 March."));
        let g = asked("What bouldering grade do I climb?").unwrap();
        assert!(holds(&g, "User climbs V5 at the local gym."));
        let l = asked("What license is tidepool released under?").unwrap();
        assert!(holds(&l, "tidepool is MIT-licensed."));
        let breed = asked("Which breed is Biscuit?").unwrap();
        assert!(holds(&breed, "User's dog Biscuit is a beagle."));
        assert!(!holds(&breed, "Biscuit loves long walks."));
        let vet = asked("Who is Miso's vet?").unwrap();
        assert!(!holds(&vet, "User has a ginger cat named Miso, adopted from a shelter in 2021."));
    }
}
