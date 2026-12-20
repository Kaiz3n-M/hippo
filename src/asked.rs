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
    /// A typeface: a font name or a font word.
    Font,
    /// A timezone: "Europe/Rome", "UTC", "CET", "UTC+2".
    Zone,
    /// A currency: a code, a symbol, a currency word.
    Currency,
    /// A region: a cloud region code, or a name.
    Region,
    /// A screen or image resolution: "2560x1600", "4K", "1080p".
    Resolution,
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
    ("weight", Kind::Number), ("time", Kind::Clock), ("name", Kind::Name), ("font", Kind::Font),
    ("typeface", Kind::Font), ("timezone", Kind::Zone), ("zone", Kind::Zone),
    ("currency", Kind::Currency), ("region", Kind::Region),
    ("resolution", Kind::Resolution), ("dsn", Kind::Word),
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
    ("age", &["old", "born"]), ("phone", &["mobile", "cell"]), ("font", &["typeface", "typography", "fonts"]),
    ("typeface", &["font", "typography"]), ("timezone", &["tz"]),
    ("currency", &["currencies"]), ("region", &["regions", "located"]),
];

/// Typefaces people name.
#[rustfmt::skip]
const FONTS: &[&str] = &[
    "inter", "roboto", "helvetica", "arial", "verdana", "georgia", "garamond", "futura", "baskerville",
    "lato", "montserrat", "poppins", "nunito", "raleway", "merriweather", "playfair", "lora", "rubik",
    "manrope", "ubuntu", "consolas", "menlo", "monaco", "courier", "fira", "jetbrains", "iosevka", "hack",
    "cascadia", "sf", "segoe", "calibri", "cambria", "avenir", "gotham", "proxima", "akzidenz", "univers",
    "frutiger", "geist", "noto", "oswald", "bitter", "karla", "mulish", "barlow", "dm", "ibm", "plex",
    "times", "tahoma", "trebuchet", "comic", "papyrus", "didot", "bodoni", "caslon", "sans", "serif",
    "monospace", "mono", "typeface", "typography", "font",
];

#[rustfmt::skip]
const CURRENCY_WORDS: &[&str] = &[
    "eur", "usd", "gbp", "chf", "jpy", "cad", "aud", "sek", "nok", "dkk", "pln", "inr", "cny", "brl", "euro",
    "euros", "dollar", "dollars", "pound", "pounds", "sterling", "yen", "franc", "francs", "rupee", "rupees",
    "yuan", "krona", "kronor", "krone", "kroner", "zloty", "bitcoin", "btc",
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
        Kind::Font => mem_words.iter().any(|w| FONTS.contains(&w.as_str()) && !a.question.contains(w)),
        Kind::Zone => {
            static ZONE: OnceLock<Regex> = OnceLock::new();
            re(
                &ZONE,
                r"\b(africa|america|asia|atlantic|australia|europe|pacific|indian)/[a-z_]+|\b(utc|gmt|cet|cest|eet|bst|pst|pdt|mst|cst|est|edt|ist|jst|kst|aest|aedt)\b|\butc ?[+-]",
            )
            .is_match(&lower)
        }
        Kind::Currency => {
            has(&MONEY, r"[£$€¥]\s?\d|\d\s?(k|eur|usd|gbp|dollars?|euros?|pounds?)\b")
                || mem_words.iter().any(|w| CURRENCY_WORDS.contains(&w.as_str()) && !a.question.contains(w))
        }
        Kind::Region => {
            mem_words.iter().any(|w| crate::values::is_region(w) && !a.question.contains(w))
                || proper_name(a, memory)
        }
        Kind::Resolution => {
            static RES: OnceLock<Regex> = OnceLock::new();
            re(&RES, r"\b\d{3,5} ?[x×] ?\d{3,5}\b|\b(4k|5k|8k|1080p|1440p|2160p|720p|retina)\b")
                .is_match(&lower)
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

/// An identifier ("tidewater-oncall", "kvasir-dev", "v2", "io.fernweh.android")
/// or a quoted value that the question doesn't have.
fn identifier(a: &Asked, memory: &str) -> bool {
    let quoted = ['`', '\'', '"'].iter().any(|q| memory.matches(*q).count() >= 2);
    quoted
        || words(memory).iter().any(|w| {
            !a.question.contains(w)
                && (w.contains(['-', '_', '/', '@', '#'])
                    || w.split('.').filter(|p| p.chars().any(char::is_alphabetic)).count() >= 3
                    || (w.chars().any(|c| c.is_ascii_digit()) && w.chars().any(char::is_alphabetic)))
        })
}

/// Words that name the same qualifier ("prod" and "production", "mum" and
/// "mother"): never a contrast with each other.
#[rustfmt::skip]
const SAME: &[&[&str]] = &[
    &["production", "prod", "prd"], &["staging", "stg", "preprod"], &["dev", "development"],
    &["ios", "iphone", "ipad"], &["macos", "mac", "osx"],
    &["my", "our", "user", "developer", "i", "me", "mine", "we", "us", "ours"],
    &["mum", "mom", "mother", "mam", "mummy", "mommy"], &["dad", "father", "papa", "daddy"],
    &["partner", "spouse", "husband", "wife", "boyfriend", "girlfriend", "fiance", "fiancee"],
    &["sister", "sis"], &["brother", "bro"], &["grandma", "grandmother", "nan", "nana", "granny", "gran"],
    &["grandpa", "grandfather", "grandad", "granddad"], &["db", "database"],
    &["kid", "kids", "child", "children"],
];

/// Qualifiers that contrast with each other even on their own, without a
/// noun after them: "what port does *production* use?" against "*staging*
/// listens on 8443". Each class lists its groups (see `SAME`).
#[rustfmt::skip]
const CLASSES: &[&[&str]] = &[
    &["production", "prod", "prd", "staging", "stg", "preprod", "dev", "development", "qa", "uat", "sandbox"],
    &["ios", "iphone", "ipad", "android", "macos", "osx", "windows", "linux"],
];

/// Possessive pronouns that say nothing about whose it is out of context.
const PRONOUNS: &[&str] = &["her", "his", "their", "its", "your", "whose"];

/// Whether two lowercase words name the same qualifier.
fn same(a: &str, b: &str) -> bool {
    a == b
        || crate::text::stem(a) == crate::text::stem(b)
        || SAME.iter().any(|g| g.contains(&a) && g.contains(&b))
}

fn class_of(w: &str) -> Option<usize> {
    CLASSES.iter().position(|c| c.contains(&w))
}

/// A word of a question or memory: lowercase, or `POSSESSIVE`; `cut` when
/// punctuation separates it from the word before.
#[derive(Clone, Debug)]
struct Tok {
    w: String,
    cut: bool,
    /// Written as a name: capitalised, then lower case ("John", "Postgres").
    name: bool,
}

/// `text` as `Tok`s: "Miso's" is "miso" and a possessive marker; in a
/// question, a leading "what's" is "what is".
fn toks(text: &str, question: bool) -> Vec<Tok> {
    let mut out: Vec<Tok> = Vec::new();
    let mut cut = true;
    for raw in text.split_whitespace() {
        let r = raw.replace('’', "'");
        let lead = r.starts_with(['(', '"', '\'', '`', '[']);
        let w = r.to_lowercase();
        let w = w.trim_matches(|c: char| !c.is_alphanumeric() && c != '\'');
        let (stem, possessive) = if let Some(s) = w.strip_suffix("'s") {
            (s, true)
        } else if let Some(s) = w.strip_suffix("s'") {
            (s, true)
        } else {
            (w.trim_matches('\''), false)
        };
        if !stem.is_empty() {
            let mut letters = r.chars().filter(|c| c.is_alphabetic());
            let name = letters.next().is_some_and(char::is_uppercase) && letters.any(char::is_lowercase);
            out.push(Tok { w: stem.to_string(), cut: cut || lead, name });
        }
        if possessive {
            let w = if question && out.len() == 1 { "is" } else { POSSESSIVE };
            out.push(Tok { w: w.into(), cut: false, name: false });
        }
        cut = r.ends_with([',', '.', ';', ':', '!', '?', ')', '"', '`', ']']);
    }
    out
}

/// A word that can qualify or be qualified: not a stopword, determiner,
/// auxiliary or marker.
fn content(w: &str) -> bool {
    w != POSSESSIVE
        && !w.contains('\'')
        && !crate::text::is_stopword(w)
        && !DETERMINERS.contains(&w)
        && !AUX.contains(&w)
        && !BOUNDARY.contains(&w)
        && w.chars().any(char::is_alphabetic)
}

/// Adjectives that rank or compare rather than name a kind: "the *first*
/// BBQ event" against "a *backyard* BBQ party" is no contrast.
#[rustfmt::skip]
const GENERIC: &[&str] = &[
    "first", "second", "third", "last", "next", "previous", "new", "old", "different", "same", "other", "own",
    "preferred", "favourite", "favorite", "best", "worst", "whole", "entire", "recent", "latest", "big",
    "small", "little", "good", "great", "usual", "certain", "particular", "specific", "real", "actual",
];

/// A word that can qualify a noun after it ("search" in "search service").
fn qualifier_word(w: &str) -> bool {
    content(w) && !GENERIC.contains(&w)
}

/// Whether the noun phrase ends after word `i` of `t`: "the search
/// *service*?", "the routing *service* is called", not "the first BBQ
/// event" (whose head is "event").
fn phrase_ends(t: &[Tok], i: usize) -> bool {
    t.get(i + 1).is_none_or(|n| n.cut || !content(&n.w) || TRAILING.contains(&n.w.as_str()))
}

/// Possessives that make a kind of thing, not say whose it is: "a
/// Bachelor's degree", "the farmers' market", "last year's trip".
#[rustfmt::skip]
const COMPOUND: &[&str] = &[
    "bachelor", "master", "men", "women", "children", "people", "farmer", "today", "tomorrow", "yesterday",
    "tonight", "week", "weekend", "month", "year", "day", "night", "season", "world", "beginner", "valentine",
];

/// What a question restricts the thing it asks about to: "the release owner
/// for the *search* service", "my *mum's* birthday", "what port does
/// *production* use?". See `clashes`.
#[derive(Clone, Debug, PartialEq)]
pub struct Qualified {
    /// The attribute asked for: the last word of its phrase ("owner"), or
    /// the noun a possessor owns ("birthday").
    head: String,
    /// The attribute as `asked` reads it, when it is a listed one.
    asked: Option<Asked>,
    /// "my mum's birthday": the possessor ("mum") and what it owns ("birthday").
    possessor: Option<(String, String)>,
    /// Adjacent words, the first qualifying the second ("search", "service").
    pairs: Vec<(String, String)>,
    /// Words of a contrast class (`CLASSES`), with the class.
    classed: Vec<(String, usize)>,
}

/// The qualifiers of a question of the form "wh- is [the/X's] ATTRIBUTE ..."
/// or "what/which ATTRIBUTE do ...", if it has any.
pub fn qualified(question: &str) -> Option<Qualified> {
    let t = toks(question, true);
    let (wh, rest) = t.split_first()?;
    if !["what", "which", "who", "whom", "when", "where"].contains(&wh.w.as_str()) {
        return None;
    }
    if crate::many::wants_many(question) {
        return None;
    }
    let words: Vec<&str> = rest.iter().map(|x| x.w.as_str()).collect();
    // The attribute phrase, as `asked` reads it.
    let mut phrase: Vec<&str> = Vec::new();
    if words.first().is_some_and(|w| COPULA.contains(w)) {
        for w in &words[1..] {
            if BOUNDARY.contains(w) || AUX.contains(w) {
                break;
            }
            if *w == POSSESSIVE {
                phrase.clear();
            } else if !DETERMINERS.contains(w) {
                phrase.push(w);
            }
        }
    } else if wh.w == "what" || wh.w == "which" {
        for w in &words {
            if AUX.contains(w) || BOUNDARY.contains(w) || *w == POSSESSIVE {
                break;
            }
            phrase.push(w);
        }
    }
    while phrase.last().is_some_and(|w| TRAILING.contains(w)) {
        phrase.pop();
    }
    // A sum or an extreme over several memories; "the minimum supported
    // version" is still one thing.
    let minmax = ["minimum", "maximum", "min", "max"];
    if phrase.iter().any(|w| AGGREGATE.contains(w) && !minmax.contains(w)) {
        return None;
    }
    // The possessor nearest the thing it owns: "my mum's birthday" is mum's.
    let mut possessor = None;
    for i in 0..rest.len() {
        let whose = &rest[i].w;
        let marked = rest.get(i + 1).is_some_and(|m| m.w == POSSESSIVE);
        if marked && content(whose) && !COMPOUND.contains(&whose.as_str()) {
            if let Some(owned) = rest.get(i + 2).filter(|o| content(&o.w)) {
                possessor = Some((whose.clone(), owned.w.clone()));
            }
        } else if whose == "my"
            && let Some(o) =
                rest.get(i + 1).filter(|o| content(&o.w) && rest.get(i + 2).is_none_or(|n| n.w != POSSESSIVE))
        {
            possessor = Some(("my".to_string(), o.w.clone()));
        }
    }
    let head = phrase.last().map(|w| w.to_string()).or_else(|| possessor.as_ref().map(|p| p.1.clone()))?;
    // "the search service": the first word opens a noun phrase (after a
    // determiner, a preposition or the wh- word) that the second ends, so
    // it qualifies the second. Not before a name: in "his friend John",
    // John is who it is. Not the attribute itself: in "which
    // container image", the memory's word before "image" is the answer
    // ("the godot-ci image"), not a rival.
    let pairs: Vec<(String, String)> = (0..rest.len().saturating_sub(1))
        .filter(|&i| {
            let opens = i == 0 || rest[i].cut || opens_phrase(&rest[i - 1].w);
            opens
                && !rest[i + 1].cut
                && qualifier_word(&rest[i].w)
                && content(&rest[i + 1].w)
                && !rest[i + 1].name
                && phrase_ends(rest, i + 1)
                && rest[i + 1].w != head
        })
        .map(|i| (rest[i].w.clone(), rest[i + 1].w.clone()))
        .collect();
    let classed: Vec<(String, usize)> =
        rest.iter().filter_map(|x| class_of(&x.w).map(|c| (x.w.clone(), c))).collect();
    if possessor.is_none() && pairs.is_empty() && classed.is_empty() {
        return None;
    }
    let asked = asked(question);
    Some(Qualified { head, asked, possessor, pairs, classed })
}

/// Whether a noun phrase can start after `w`: a determiner, a possessive
/// marker or a preposition ("the payments service", "for staging"). Not
/// "and": "Linux and macOS exports" lists, it doesn't contrast.
fn opens_phrase(w: &str) -> bool {
    w == POSSESSIVE
        || DETERMINERS.contains(&w)
        || ["for", "of", "in", "on", "at", "to", "from", "with", "by", "under"].contains(&w)
}

/// Kin words: a question about "my" birthday contrasts with a memory
/// about a relative's, not with one about a project's.
fn kin(w: &str) -> bool {
    #[rustfmt::skip]
    const KIN: &[&str] = &[
        "mum", "mom", "mother", "mam", "mummy", "mommy", "dad", "father", "papa", "daddy", "partner", "spouse",
        "husband", "wife", "boyfriend", "girlfriend", "fiance", "fiancee", "sister", "sis", "brother", "bro",
        "grandma", "grandmother", "nan", "nana", "granny", "gran", "grandpa", "grandfather", "grandad",
        "granddad", "kid", "kids", "child", "children", "son", "daughter", "aunt", "uncle", "cousin", "nephew",
        "niece", "friend", "boss", "manager", "parents", "parent",
    ];
    KIN.contains(&w)
}

/// Whether `memory` has the attribute `q` asks for in its own words: the
/// word, a listed synonym, or a value of its kind.
fn has_head(q: &Qualified, mem: &[Tok], memory: &str) -> bool {
    let stem = crate::text::stem(&q.head);
    let synonyms = SYNONYMS.iter().find(|(w, _)| *w == q.head).map_or(&[][..], |s| s.1);
    mem.iter().any(|t| crate::text::stem(&t.w) == stem || synonyms.contains(&t.w.as_str()))
        || q.asked.as_ref().is_some_and(|a| holds(a, memory))
}

/// Whether `memory` holds what `q` asks for, but for another qualifier of the
/// same kind, and never names the one asked about: "Release owner for the
/// payments service is Priya" for "who is the release owner for the search
/// service?", "User's birthday is 9 February" for "when is my mum's
/// birthday?", "Staging listens on 8443" for "what port does production use?".
pub fn clashes(q: &Qualified, memory: &str) -> bool {
    let mem = toks(memory, false);
    let has = |w: &str| mem.iter().any(|t| same(&t.w, w));
    // Who owns it: the word before "'s", or "my"; pronouns say nothing.
    if let Some((who, owned)) = &q.possessor {
        let owned = crate::text::stem(owned);
        let mut theirs = Vec::new();
        for (i, t) in mem.iter().enumerate().skip(1) {
            if crate::text::stem(&t.w) != owned || t.cut {
                continue;
            }
            let prev = &mem[i - 1].w;
            if prev == POSSESSIVE && i >= 2 {
                theirs.push(mem[i - 2].w.as_str());
                // "User and Elena's anniversary" is both of theirs.
                if i >= 4 && mem[i - 3].w == "and" {
                    theirs.push(mem[i - 4].w.as_str());
                }
            } else if prev == "my" {
                theirs.push("my");
            } else if PRONOUNS.contains(&prev.as_str()) || prev == "our" {
                theirs.clear();
                break;
            }
        }
        let mine = who == "my";
        let contrast = |t: &&str| !same(t, who) && (!mine || kin(t));
        if !theirs.is_empty() && theirs.iter().all(contrast) && (mine || !has(who)) {
            return true;
        }
    }
    if !has_head(q, &mem, memory) {
        return false;
    }
    // "the payments service" for "the search service".
    for (qual, noun) in &q.pairs {
        if has(qual) {
            continue;
        }
        let noun = crate::text::stem(noun);
        let mut other = false;
        for (i, t) in mem.iter().enumerate().skip(1) {
            let c = &mem[i - 1];
            let opens = i == 1 || c.cut || opens_phrase(&mem[i - 2].w);
            if crate::text::stem(&t.w) == noun
                && !t.cut
                && qualifier_word(&c.w)
                && opens
                && phrase_ends(&mem, i)
            {
                other = true;
            }
        }
        if other {
            return true;
        }
    }
    // "staging" for "production".
    q.classed
        .iter()
        .any(|(w, c)| !has(w) && mem.iter().any(|t| CLASSES[*c].contains(&t.w.as_str()) && !same(&t.w, w)))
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
        let pkg = asked("What's the Android package name?").unwrap();
        assert!(holds(
            &pkg,
            "The iOS bundle id is io.fernweh.app; the Android package is io.fernweh.android."
        ));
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

    fn clash(q: &str, m: &str) -> bool {
        qualified(q).is_some_and(|ql| clashes(&ql, m))
    }

    #[test]
    fn silent_on_another_qualifier_of_the_same_kind() {
        let owner = "Release owner for the payments service is Priya.";
        assert!(clash("Who is the release owner for the search service?", owner));
        assert!(!clash("Who is the release owner for the payments service?", owner));
        assert!(!clash("Who owns payments releases?", owner));
        let bday = "User's birthday is 9 February.";
        assert!(clash("When is my mum's birthday?", bday));
        assert!(!clash("When is my birthday?", bday));
        let phone = "User's mum's phone number is 07700 900123.";
        assert!(clash("What's my dad's phone number?", phone));
        assert!(clash("What's Chiara's phone number?", phone));
        assert!(!clash("What's my mother's phone number?", phone));
        assert!(!clash("What's my mum's number?", phone));
        assert!(clash("What port does production use?", "Staging listens on 8443."));
        assert!(!clash("What port does prod use?", "Production listens on 8443."));
        assert!(clash(
            "What port does the production API listen on?",
            "The staging API listens on port 8443."
        ));
        assert!(!clash("What port does the staging API listen on?", "The staging API listens on port 8443."));
        let ios = "The minimum supported iOS version is 15.";
        assert!(clash("What is the minimum supported Android version?", ios));
        assert!(!clash("What is the minimum iOS version we support?", ios));
    }

    #[test]
    fn pronouns_and_other_attributes_do_not_clash() {
        let cat = "User's cat Pepper is a tabby; her vet is Greenway Vets on Mill Lane.";
        assert!(!clash("Who is my cat's vet?", cat));
        assert!(!clash("Who is Pepper's vet?", cat));
        // The memory names the asked qualifier somewhere: not a contrast.
        assert!(!clash(
            "What is the name of the production database?",
            "Prod Postgres is on RDS; the database is called quarry_main."
        ));
        // Not the attribute asked for.
        assert!(!clash("What port does production use?", "Staging deploys go through Argo CD."));
        // A speaker's own words, in chat: "my" is the speaker's.
        assert!(!clash("What is Caroline's identity?", "Caroline: I'm proud of my identity."));
        assert!(clash("What is Melanie's identity?", "Caroline: I'm proud of my identity."));
    }

    #[test]
    fn kinds_ranks_and_verbs_are_no_qualifier() {
        // Found on LongMemEval and LoCoMo: answers the first rules silenced.
        let degree = "I'm considering pursuing a Master's degree in Data Science.";
        assert!(!clash("Where did I complete my Bachelor's degree in Computer Science?", degree));
        let martini = "I've been experimenting with different gin-to-vermouth ratios in my classic martini recipe, \
                       and I've settled on a 3:1 ratio.";
        assert!(!clash("What is my preferred gin-to-vermouth ratio for a classic gin martini?", martini));
        let bbq = "I attended a backyard BBQ party at my colleague's house on the 3rd of June.";
        assert!(!clash("What was the date on which I attended the first BBQ event in June?", bbq));
        let trip = "John: We're planning to take a team trip next month to explore a new city.";
        assert!(!clash("Where are John and his teammates planning to explore on a team trip?", trip));
        let map =
            "Tim: Hey John! Haven't talked in a few days, wanted to let you know I joined a travel club!";
        assert!(!clash("What map does Tim show to his friend John?", map));
        let issue = "Sam: I'm coming from the shop and I had a frustrating issue with the self-checkout.";
        assert!(!clash("What recurring issue frustrates Sam at the grocery store?", issue));
        let anniversary = "User and Elena's anniversary is 2 October; they met in 2018.";
        assert!(!clash("When is my anniversary with Elena?", anniversary));
        let kafka = "Tidewater's Kafka cluster is managed by Confluent Cloud.";
        assert!(!clash("Who manages our Kafka cluster?", kafka));
        let ci = "Emberfall's CI builds Windows, Linux and macOS exports with the barichello/godot-ci image.";
        assert!(!clash("Which container image does CI use to produce the desktop exports?", ci));
    }
}
