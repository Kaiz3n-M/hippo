//! Value anchors: where in the project's config or code a value a memory
//! states is set, so that hippo notices when it changes.
//!
//! When a memory is saved ("the API listens on port 8000"), its values are
//! looked up in the files of the repository that hold settings: a port, a
//! version, a region, a host, a path, a duration, a size, a number, or the
//! value of a setting it names. Found under one key whose name fits the
//! sentence, the file, the key and the value are recorded. Later, if that
//! key holds another value of the same shape, the memory is marked with
//! both. In doubt there is no anchor, and no mark: a key that is gone, moved
//! or computed says nothing.
//!
//! No secret is read into memory's records: files that hold credentials, and
//! keys and values that look like them, are left out. What a mark shows of a
//! project file is one short value of a fixed shape.

mod read;

use crate::{glossary, secrets, text, values};
use regex::Regex;
use std::collections::HashSet;
use std::path::Path;
use std::sync::OnceLock;

fn re(cell: &'static OnceLock<Regex>, src: &str) -> &'static Regex {
    cell.get_or_init(|| Regex::new(src).expect("valid pattern"))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Kind {
    Port,
    Version,
    Region,
    Host,
    Path,
    /// A number with a unit of time.
    Duration,
    /// A number with a unit of size.
    Size,
    Number,
    /// The value of a setting the text names (`LOG_LEVEL` is debug).
    Setting,
}

const KINDS: &[(Kind, &str)] = &[
    (Kind::Port, "port"),
    (Kind::Version, "version"),
    (Kind::Region, "region"),
    (Kind::Host, "host"),
    (Kind::Path, "path"),
    (Kind::Duration, "duration"),
    (Kind::Size, "size"),
    (Kind::Number, "number"),
    (Kind::Setting, "setting"),
];

/// Where a value of a memory is set. Two anchors with the same `said` are
/// places that all held it.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Anchor {
    pub kind: Kind,
    /// The value as the memory states it.
    pub said: String,
    /// Relative to the repository root, with `/`.
    pub file: String,
    pub key: String,
    /// The value as the file had it.
    pub value: String,
}

impl Anchor {
    pub fn encode(&self) -> String {
        let kind = KINDS.iter().find(|(k, _)| *k == self.kind).map_or("", |(_, n)| n);
        format!("value\t{kind}\t{}\t{}\t{}\t{}", self.said, self.file, self.key, self.value)
    }

    /// The fields of an encoded anchor after "value".
    pub fn decode(f: &[&str]) -> Option<Anchor> {
        let [kind, said, file, key, value] = f else { return None };
        let kind = KINDS.iter().find(|(_, n)| n == kind)?.0;
        let s = |x: &&str| x.to_string();
        Some(Anchor { kind, said: s(said), file: s(file), key: s(key), value: s(value) })
    }
}

/// A value stated in a memory.
#[derive(Debug, Clone)]
struct Claim {
    kind: Kind,
    said: String,
    /// The words of its sentence, as `toks` gives them.
    words: HashSet<String>,
    /// What the value is said to be the version of ("Node", "Spring Boot"):
    /// each word whole, and its parts.
    subject: Vec<(String, Vec<String>)>,
    /// Settings the sentence names, letters and digits only, lowercase.
    names: Vec<String>,
    /// The sentence's letters, all together: "ad service" has adservice.
    flat: String,
    /// Words before the value that a place it is set in should share one of.
    about: Vec<String>,
}

// ------------------------------------------------------------------ words

/// One name for words that mean the same.
#[rustfmt::skip]
const ALIASES: &[(&str, &str)] = &[
    ("postgresql", "postgres"), ("psql", "postgres"), ("pg", "postgres"), ("nodejs", "node"), ("golang", "go"),
    ("k8s", "kubernetes"), ("kube", "kubernetes"), ("maximum", "max"), ("minimum", "min"), ("database", "db"),
    ("databases", "db"), ("prod", "production"), ("dev", "development"), ("stage", "staging"), ("jdk", "java"),
    ("openjdk", "java"), ("temurin", "java"), ("eclipse", "java"), ("mongo", "mongodb"), ("ts", "typescript"),
    ("repo", "repository"), ("conn", "connection"), ("conns", "connection"), ("msrv", "rust"), ("jre", "java"),
    ("dotnet", "net"), ("tf", "terraform"), ("tests", "test"), ("testing", "test"),
    ("concurrent", "concurrency"), ("frequency", "interval"), ("every", "interval"), ("period", "interval"),
    ("ttl", "lifetime"), ("expiry", "lifetime"), ("expire", "lifetime"), ("expires", "lifetime"),
    ("expiration", "lifetime"), ("fps", "framerate"), ("workflows", "ci"), ("workflow", "ci"), ("err", "error"),
    ("springframework", "spring"), ("angularjs", "angular"), ("reactjs", "react"), ("vuejs", "vue"),
];

/// Words in a key that say nothing about what the value is for.
#[rustfmt::skip]
const GENERIC: &[&str] = &[
    "config", "configuration", "conf", "cfg", "setting", "settings", "default", "defaults", "value", "values",
    "option", "options", "param", "params", "main", "app", "application", "server", "service", "services",
    "http", "https", "api", "backend", "web", "project", "root", "spec", "container", "containers", "template",
    "env", "environment", "bind", "version", "versions", "image", "images", "tag", "dependency",
    "dependencies", "tool", "tools", "package", "packages", "engine", "engines", "require", "requires",
    "required", "requirements", "limit", "size", "count", "num", "number", "name", "global", "globals",
    "common", "base", "var", "vars", "variable", "variables", "const", "constants", "constant", "property",
    "properties", "module", "modules", "provider", "providers", "data", "resource", "resources", "build",
    "arg", "args", "run", "from", "url", "uri", "path", "dir", "string", "int", "src", "lib", "internal",
    "core", "db", "org", "com", "io", "parent", "starter", "bom", "alpine", "slim", "bookworm", "bullseye",
    "bases", "deployment", "configmap", "script", "scripts", "start", "cmd", "entrypoint", "command", "metadata",
    "jobs", "job", "steps", "step", "with", "get", "in", "of", "to", "the", "and", "net", "dev-dependencies",
    "github", "platform", "platforms", "type", "task", "tasks", "init", "matrix", "include", "strategy", "distribution", "cargo", "pom",
    "item", "group", "reference", "gcr", "docker.io", "library", "k8s", "pool", "workspace", "poetry", "java-version", "shared",
    "public", "private", "static", "docker", "compose", "dockerfile", "pyproject", "toml", "json", "yaml", "yml",
    "ts", "js", "py", "go-mod", "manifest", "manifests", "deploy", "helm", "chart", "charts", "kustomize",
    "terraform", "infra", "apps", "cmd-", "crates", "pkg", "code", "min", "max", "x",
];

/// Words of a kind of value: in the key they need no word of the memory.
#[rustfmt::skip]
fn kind_words(k: Kind) -> &'static [&'static str] {
    match k {
        Kind::Port => &["port", "ports", "listen", "addr", "address", "host", "expose", "p", "origin", "endpoint", "published", "target"],
        Kind::Region => &["region", "location", "zone", "aws", "google", "gcp", "azure", "azurerm", "cloud"],
        Kind::Version => &["compiler", "source", "target", "release", "toolchain", "language", "runtime", "framework", "compatibility"],
        Kind::Duration => &["interval", "second", "seconds", "sec", "secs", "minute", "minutes", "mins", "hour", "hours", "day", "days", "ms", "millis", "milliseconds", "duration", "lifetime", "time", "age"],
        Kind::Size => &["mb", "gb", "kb", "bytes", "mib", "gib", "size"],
        Kind::Host | Kind::Path => &[],
        Kind::Number | Kind::Setting => &["total", "per"],
    }
}

/// Where something runs: a place set for one says nothing about another.
#[rustfmt::skip]
const SCOPES: &[&str] = &[
    "production", "staging", "development", "local", "test", "ci", "example", "sample", "debug", "qa", "preview",
    "demo", "devcontainer", "e2e", "integration", "mock", "legacy", "old", "canary", "sandbox",
];

/// Parts of a system: a key of one is not about the other.
const ROLES: &[&[&str]] = &[
    &["api", "backend", "server"],
    &["frontend", "client", "ui"],
    &["worker", "queue"],
    &["admin"],
    &["metrics"],
];

/// Words for something a provider runs.
const HOSTED: &[&str] = &[
    "rds",
    "aurora",
    "neon",
    "supabase",
    "hosted",
    "managed",
    "elasticache",
    "heroku",
    "vercel",
    "cloudsql",
    "planetscale",
    "customer",
    "customers",
    "aws",
    "azure",
    "gcp",
];

/// Everyday verbs and nouns around a value, not what it is about.
#[rustfmt::skip]
const FILLER: &[&str] = &[
    "run", "runs", "running", "listen", "listens", "listening", "serve", "serves", "served", "start", "starts",
    "live", "lives", "expose", "exposes", "exposed", "bind", "binds", "set", "sets", "pin", "pins", "pinned",
    "keep", "keeps", "target", "targets", "need", "needs", "require", "requires", "build", "builds", "built",
    "written", "write", "deploy", "deployed", "deploys", "locally", "available", "everything", "always", "make",
    "sure", "stay", "stays", "default", "defaults", "version", "minimum", "maximum", "min", "max", "least",
    "most", "up", "allow", "allows", "allowed", "give", "gives", "take", "takes", "limit", "limited", "limits",
    "project", "repository", "code", "codebase", "app", "application", "service", "server", "api", "backend",
    "whole", "all", "each", "per", "stack", "configured", "hosted", "host", "located", "port", "region",
    "currently", "latest", "supported", "support", "supports", "work", "works", "expect", "expects", "install",
    "http", "https", "web", "site", "url", "base", "public", "value", "setting", "config",
    "infrastructure", "resources", "team", "release", "released", "releases", "published", "reachable", "reached", "mapped", "answers", "answer", "opened", "standard", "standardise", "standardize", "setup", "old", "line", "just", "only", "exactly", "still", "compile", "compiled",
];

/// The parts of a name or sentence as words: `maxRetries` → max, retri.
fn toks(s: &str) -> Vec<String> {
    let mut words: Vec<String> = Vec::new();
    let mut cur = String::new();
    let c: Vec<char> = s.chars().collect();
    for i in 0..c.len() {
        let ch = c[i];
        let split = !ch.is_alphabetic()
            || i > 0 && ch.is_uppercase() && c[i - 1].is_lowercase()
            || i > 0
                && ch.is_uppercase()
                && c[i - 1].is_uppercase()
                && c.get(i + 1).is_some_and(|n| n.is_lowercase())
                && c.get(i + 2).is_some_and(|n| n.is_lowercase());
        if split && !cur.is_empty() {
            words.push(std::mem::take(&mut cur));
        }
        if ch.is_alphabetic() {
            cur.extend(ch.to_lowercase());
        }
    }
    if !cur.is_empty() {
        words.push(cur);
    }
    words.iter().map(|w| canon(w)).collect()
}

fn canon(w: &str) -> String {
    let w = ALIASES.iter().find(|(a, _)| *a == w).map_or(w, |(_, b)| b);
    text::stem(w)
}

/// A word list as `toks` would give its words.
fn stems(cell: &'static OnceLock<HashSet<String>>, list: &[&str]) -> &'static HashSet<String> {
    cell.get_or_init(|| list.iter().map(|w| canon(w)).collect())
}

fn generic(w: &str) -> bool {
    static G: OnceLock<HashSet<String>> = OnceLock::new();
    w.chars().count() < 2 || stems(&G, GENERIC).contains(w)
}

/// Products among the generic words: a version can be theirs.
fn brand(w: &str) -> bool {
    static P: OnceLock<HashSet<String>> = OnceLock::new();
    stems(&P, &["alpine", "terraform", "docker", "helm", "kustomize", "poetry", "net", "compose"]).contains(w)
}

fn scope(w: &str) -> bool {
    static S: OnceLock<HashSet<String>> = OnceLock::new();
    stems(&S, SCOPES).contains(w)
}

fn filler(w: &str) -> bool {
    static F: OnceLock<HashSet<String>> = OnceLock::new();
    stems(&F, FILLER).contains(w)
}

/// A name without its separators and case: `max_retries`, `maxRetries`.
fn squash(s: &str) -> String {
    s.chars().filter(|c| c.is_alphanumeric()).flat_map(char::to_lowercase).collect()
}

// ------------------------------------------------------------------ claims

/// Sentences with one of these are about another time, a plan, a defect or
/// a comparison: their values are not what the project has now.
#[rustfmt::skip]
const NOT_NOW: &[&str] = &[
    "was", "were", "had", "previously", "formerly", "before", "until", "since", "moved", "switched",
    "upgraded", "upgrading", "upgrade", "migrated", "migrating", "bumped", "changed", "raised", "lowered",
    "increased", "reduced", "dropped", "removed", "replaced", "introduced", "added", "fixed", "broke", "breaks",
    "broken", "bug", "crash", "crashes", "crashed", "fails", "failed", "failing", "incompatible", "will", "plan",
    "plans", "planned", "planning", "going", "want", "wants", "consider", "next", "soon", "than", "if", "unless",
    "temporarily", "temporary", "tried", "took", "originally",
    "yesterday", "ago", "deprecated", "proposed", "might", "could", "would", "saw", "measured", "reported",
    "incident", "outage", "competitor", "upstream", "e.g", "eg", "another", "else", "elsewhere",
    // What it can't do, or would like, and whose it is.
    "can't", "cannot", "couldn't", "didn't", "doesn't", "won't", "wasn't", "don't", "i", "i'm", "i'd", "my",
    "prefer", "prefers", "personally", "customer", "customers", "customer's", "vendor", "partner", "partners",
    "back", "last", "ended",
];

/// "We rewrote it for 3", "from 2 to 3": a story, not a setting.
fn story(lower: &str) -> bool {
    static R: OnceLock<Regex> = OnceLock::new();
    static WE: OnceLock<Regex> = OnceLock::new();
    let we = r"\b(?:we|they|he|she|team)\s+(\w+ed|rewrote|went|chose|broke|cut|got|left|made|ran|lost|spent|put|built|began|found)\b";
    re(&R, r"\bfrom\s[^,;]*\d[^,;]*\sto\s[^,;]*\d|\bin (?:19|20)\d\d\b").is_match(lower)
        || re(&WE, we)
            .captures_iter(lower)
            .any(|c| !matches!(&c[1], "pinned" | "standardised" | "standardized" | "need"))
}

const NUMBER_WORDS: &[(&str, &str)] = &[
    ("two", "2"),
    ("three", "3"),
    ("four", "4"),
    ("five", "5"),
    ("six", "6"),
    ("seven", "7"),
    ("eight", "8"),
    ("nine", "9"),
    ("ten", "10"),
    ("twelve", "12"),
];

/// Hosts many projects name: not this project's setting.
const PUBLIC_HOSTS: &[&str] = &[
    "github.com",
    "gitlab.com",
    "npmjs.com",
    "npmjs.org",
    "pypi.org",
    "crates.io",
    "docker.io",
    "ghcr.io",
    "google.com",
    "atlassian.net",
    "notion.so",
    "slack.com",
    "sentry.io",
    "linear.app",
    "figma.com",
];

fn sentences(text: &str) -> Vec<&str> {
    static END: OnceLock<Regex> = OnceLock::new();
    let end = re(&END, r"[.!?](?:\s+|$)|[;\n]|\s(?:because|so that|although|but|whereas|while)\s|\s[—–-]\s");
    let mut out = Vec::new();
    let mut at = 0;
    for m in end.find_iter(text) {
        // "e.g. 5", "approx. 5": not an end.
        if text[at..m.start()].ends_with("e.g") || text[at..m.start()].ends_with("i.e") {
            continue;
        }
        out.push(&text[at..m.start()]);
        at = m.end();
    }
    out.push(&text[at..]);
    out.retain(|s| s.len() > 3);
    out
}

/// The values `text` says the project has.
fn claims(text: &str) -> Vec<Claim> {
    let mut out: Vec<Claim> = Vec::new();
    for s in sentences(text) {
        if !s.bytes().any(|b| b.is_ascii_digit() || matches!(b, b'`' | b'/' | b'=' | b'_' | b'.'))
            && !NUMBER_WORDS.iter().any(|(w, _)| s.contains(w))
        {
            continue;
        }
        let lower = s.to_lowercase();
        let plain: Vec<&str> = lower
            .split(|c: char| !(c.is_alphanumeric() || matches!(c, '.' | '\'')))
            .map(|w| w.trim_matches('.'))
            .collect();
        if plain.iter().any(|w| NOT_NOW.contains(w))
            || lower.contains("used to")
            || lower.contains("no longer")
            || lower.contains("for example")
            || story(&lower)
            || other_repo(&lower)
        {
            continue;
        }
        claims_in(s, &mut out);
        if out.len() >= 8 {
            break;
        }
    }
    out
}

/// Whether a sentence is about another repository than this one.
fn other_repo(lower: &str) -> bool {
    static R: OnceLock<Regex> = OnceLock::new();
    re(&R, r"\b([\w-]+)\s+(?:repo|repository|codebase|project)\b").captures_iter(lower).any(|c| {
        !matches!(
            &c[1],
            "the" | "this" | "our" | "whole" | "entire" | "in" | "a" | "main" | "per" | "each" | "of"
        )
    })
}

fn claims_in(s: &str, out: &mut Vec<Claim>) {
    let mut taken: Vec<(usize, usize)> = Vec::new();
    type Subject = Vec<(String, Vec<String>)>;
    let mut found: Vec<(usize, Kind, String, Subject)> = Vec::new();
    let mut take = |a: usize, b: usize, k: Kind, said: String, subject: Subject| {
        if taken.iter().any(|(x, y)| a < *y && *x < b) {
            return;
        }
        taken.push((a, b));
        // "8000, not 3000", "instead of 3000".
        let before = s[..a].to_lowercase();
        let near: Vec<&str> = before.split_whitespace().rev().take(3).collect();
        let no = near.iter().any(|w| {
            matches!(
                w.trim_matches(|c: char| !c.is_alphanumeric()),
                "not" | "never" | "instead" | "without" | "except"
            )
        });
        // "The old API is on 3000"; but "still the old 3.3.7".
        let past = |w: &&str| matches!(*w, "old" | "older" | "legacy" | "previous");
        let gone = before.split_whitespace().rev().skip(1).any(|w| past(&w));
        if !(no || gone) {
            found.push((a, k, said, subject));
        }
    };

    static URL: OnceLock<Regex> = OnceLock::new();
    for m in re(&URL, r#"\b[a-z][a-z0-9+]*://[^\s,;)\]`"'<>]+"#).find_iter(s) {
        let rest = m.as_str().split("://").nth(1).unwrap_or("");
        let at = rest.split(['/', '?', '#']).next().unwrap_or("").trim_end_matches('.');
        let host = at.split(':').next().unwrap_or("").to_lowercase();
        // A user or password in it: not ours to look for.
        if at.contains('@') {
            take(m.start(), m.end(), Kind::Host, String::new(), vec![]);
        } else if matches!(host.as_str(), "localhost" | "127.0.0.1" | "0.0.0.0") {
            let port = at.split(':').nth(1).unwrap_or("").to_string();
            take(m.start(), m.end(), Kind::Port, port, vec![]);
        } else {
            take(m.start(), m.end(), Kind::Host, host, vec![]);
        }
    }
    static HOST: OnceLock<Regex> = OnceLock::new();
    let host = re(
        &HOST,
        r"(?i)\b(?:[a-z0-9][a-z0-9-]*\.)+(?:com|io|app|dev|net|org|co|ai|cloud|internal|local|tech|uk|eu|de|it|fr|xyz|me|is)\b",
    );
    for m in host.find_iter(s) {
        let h = m.as_str().to_lowercase();
        if !s[..m.start()].ends_with(['@', '/', '-', '_']) && !glossary::is_tool(&h) {
            take(m.start(), m.end(), Kind::Host, h, vec![]);
        }
    }
    static PATH: OnceLock<Regex> = OnceLock::new();
    for c in re(&PATH, r#"(?:^|[\s`"'(])(/[A-Za-z0-9_.-]+(?:/[A-Za-z0-9_.-]+)+)/?"#).captures_iter(s) {
        let m = c.get(1).expect("group 1");
        take(m.start(), m.end(), Kind::Path, m.as_str().trim_end_matches('.').to_string(), vec![]);
    }
    static WORD: OnceLock<Regex> = OnceLock::new();
    for m in re(&WORD, r"[A-Za-z][A-Za-z0-9-]{4,}").find_iter(s) {
        let w = m.as_str().to_lowercase();
        if values::is_region(&w) {
            take(m.start(), m.end(), Kind::Region, w, vec![]);
        }
    }
    static PORT: OnceLock<Regex> = OnceLock::new();
    let port = re(
        &PORT,
        r"(?i)(?:\bports?\b(?:\s+(?:is|number|to|on|of|defaults\s+to))*\s*[=:]?\s*[`:]?|\b(?:listen(?:s|ing)?|runs?|running|serve[sd]?|starts?|exposed|up|available|bound|binds)\s+(?:locally\s+)?(?:on|at|to)\s+[`:]{0,2}|(?:localhost|127\.0\.0\.1|0\.0\.0\.0|[a-z][a-z0-9-]+):)(\d{2,5})\b",
    );
    for c in port.captures_iter(s) {
        let m = c.get(1).expect("group 1");
        let after = &s[m.end()..];
        let number = m.as_str().parse::<u32>().unwrap_or(0);
        // "runs on 20 nodes", "listens at 10:30", "version 3.12".
        let whole = !after.starts_with(['%', '-', ':']) && !after[..after.len().min(2)].starts_with(".1");
        let named = c[0].to_lowercase().contains("port") || c[0].contains(':');
        if (named || number >= 1000) && (1..=65535).contains(&number) && whole {
            take(m.start(), m.end(), Kind::Port, m.as_str().to_string(), vec![]);
        }
    }
    static DUR: OnceLock<Regex> = OnceLock::new();
    let dur = re(
        &DUR,
        r"(?i)\b(\d[\d_,]*(?:\.\d+)?|two|three|four|five|six|seven|eight|nine|ten|twelve)[\s-]?(milliseconds?|millis|ms|seconds?|secs?|s|minutes?|mins?|hours?|hrs?|h|days?|d|weeks?)\b",
    );
    for m in dur.captures_iter(s) {
        let a = m.get(0).expect("group 0");
        take(
            a.start(),
            a.end(),
            Kind::Duration,
            format!("{} {}", digits(&m[1]), m[2].to_lowercase()),
            vec![],
        );
    }
    static SIZE: OnceLock<Regex> = OnceLock::new();
    for m in
        re(&SIZE, r"\b(\d+(?:\.\d+)?)\s?(Ki|Mi|Gi|[KkMGT]i?B|[KMG]|megabytes|gigabytes)\b").captures_iter(s)
    {
        let a = m.get(0).expect("group 0");
        take(a.start(), a.end(), Kind::Size, format!("{} {}", &m[1], &m[2]), vec![]);
    }
    static VER: OnceLock<Regex> = OnceLock::new();
    let ver = re(
        &VER,
        r"(?:^|[\s`(@=:~^>v])(\d+(?:\.\d+){0,3})(\+|\.x)?(?:[\s`),:;]|$|-(?:alpine|slim|bookworm|bullseye|jre|jdk|lts))",
    );
    let mut at = 0;
    while let Some(c) = ver.captures_at(s, at) {
        let m = c.get(1).expect("group 1");
        at = m.end();
        let subject = subject(&s[..m.start()]);
        let v = m.as_str();
        let says = s.to_lowercase().contains("version") || s.to_lowercase().contains("msrv");
        let year = v.len() == 4 && (v.starts_with("19") || v.starts_with("20"));
        let own = says || s.to_lowercase().contains("release");
        if (!subject.is_empty() || own) && !year && (v.contains('.') || says || named_before(&s[..m.start()]))
        {
            take(m.start(), m.end(), Kind::Version, v.to_string(), subject);
        }
    }
    static NUM: OnceLock<Regex> = OnceLock::new();
    let num = re(
        &NUM,
        r"(?i)(?:^|[\s`(=:~])(\d[\d_,]*(?:\.\d+)?|two|three|four|five|six|seven|eight|nine|ten|twelve)(?:%|x)?(?:[\s`).,:;]|$)",
    );
    let mut at = 0;
    while let Some(c) = num.captures_at(s, at) {
        let m = c.get(1).expect("group 1");
        at = m.end();
        let v = digits(m.as_str().trim_end_matches(','));
        if !s[..m.start()].ends_with('#') {
            take(m.start(), m.end(), Kind::Number, v, vec![]);
        }
    }
    // `LOG_LEVEL=debug`, "`strict` is true", "`mode` is set to `fast`".
    static SET: OnceLock<Regex> = OnceLock::new();
    let set = re(
        &SET,
        r#"([A-Za-z][\w.-]*[\w])`?\s*(?:=|:|\s(?:is|defaults?)\s(?:set\s)?(?:to\s)?)\s*["'`]*([A-Za-z][\w./-]*[\w])["'`]*"#,
    );
    for c in set.captures_iter(s) {
        let (k, v) = (c.get(1).expect("group 1"), c.get(2).expect("group 2"));
        let quoted = s[..v.start()].ends_with(['"', '\'', '`', '=']);
        let bool = matches!(v.as_str().to_lowercase().as_str(), "true" | "false");
        if identifier(k.as_str(), s[..k.start()].ends_with('`')) && (quoted || bool) {
            take(v.start(), v.end(), Kind::Setting, v.as_str().to_string(), vec![]);
        }
    }

    let mut words: HashSet<String> = toks(s).into_iter().collect();
    // Names with capitals inside, whole too: "JaCoCo" is jacoco.
    words.extend(s.split(|c: char| !c.is_alphanumeric()).filter(|w| w.len() > 2).map(whole));
    words.remove("");
    let flat: String = s.chars().filter(|c| c.is_alphabetic()).flat_map(char::to_lowercase).collect();
    let names: Vec<String> = s
        .split(|c: char| !(c.is_alphanumeric() || matches!(c, '_' | '.' | '-' | '`')))
        .filter(|w| identifier(w.trim_matches(['`', '.']), w.starts_with('`')))
        .map(squash)
        .filter(|n| n.len() >= 4)
        .collect();
    for (a, kind, said, subject) in found {
        if said.is_empty() || said.len() > 80 || kind == Kind::Host && !own_host(&said) {
            continue;
        }
        let about = content(&s[..a]);
        out.push(Claim {
            kind,
            said,
            words: words.clone(),
            subject,
            names: names.clone(),
            flat: flat.clone(),
            about,
        });
    }
}

fn own_host(h: &str) -> bool {
    let public = PUBLIC_HOSTS.iter().any(|p| h == *p || h.ends_with(&format!(".{p}")));
    !public && !h.contains("example.") && !h.ends_with(".example")
}

/// "1,000" → 1000, "three" → 3.
fn digits(s: &str) -> String {
    let l = s.to_lowercase();
    match NUMBER_WORDS.iter().find(|(w, _)| *w == l) {
        Some((_, n)) => n.to_string(),
        None => s.replace([',', '_'], ""),
    }
}

/// Whether a word of a memory is the name of a setting.
fn identifier(w: &str, quoted: bool) -> bool {
    let inner_cap = w.as_bytes().windows(2).any(|p| p[0].is_ascii_lowercase() && p[1].is_ascii_uppercase());
    let ok = w.chars().next().is_some_and(char::is_alphabetic) && w.len() >= 4;
    ok && (w.contains('_') || inner_cap || quoted && !w.contains('/'))
}

/// The words of `s` that say what a value is about.
fn content(s: &str) -> Vec<String> {
    text::tokens(s)
        .into_iter()
        .filter(|(w, _)| !w.chars().any(|c| c.is_ascii_digit()))
        .map(|(w, _)| canon(&w))
        .filter(|w| !filler(w) && !generic(w) && !scope(w))
        .collect()
}

/// Whether the word right before a number is a name ("Node 20", "node 20").
fn named_before(s: &str) -> bool {
    let w = s
        .trim_end_matches(['v', '`', ' ', '(', '@', '=', ':', '>', '~', '^'])
        .rsplit([' ', '`', '('])
        .next()
        .unwrap_or("");
    let w = w.trim_start_matches(|c: char| !c.is_alphanumeric());
    let l = w.to_lowercase();
    glossary::is_tool(&l)
        || matches!(
            l.as_str(),
            "go" | "java" | "ruby" | "php" | "rust" | "swift" | "react" | "scala" | "elixir"
        )
        || w.chars().next().is_some_and(char::is_uppercase)
            && !filler(&canon(&l))
            && !text::is_stopword(&l)
            && l.len() > 1
}

/// A word without looking inside it: "MySQL" is mysql, not my and sql.
fn whole(w: &str) -> String {
    let letters: String = w.chars().filter(|c| c.is_alphabetic()).flat_map(char::to_lowercase).collect();
    canon(&letters)
}

/// What a version just after `s` is the version of: the name before it.
fn subject(s: &str) -> Vec<(String, Vec<String>)> {
    let clean = s.trim_end_matches(['v', '`', '@', '=', ':', '~', '^', '>', '(']);
    let words: Vec<&str> = clean.split_whitespace().collect();
    let mut name: Vec<(String, Vec<String>)> = Vec::new();
    for w in words.iter().rev() {
        if w.ends_with([',', ')', ':']) && !name.is_empty() {
            break;
        }
        for bare in w.split('/').rev().filter(|b| b.chars().any(char::is_alphabetic)) {
            let l = bare.trim_matches(|c: char| !c.is_alphanumeric()).to_lowercase();
            let plain = toks(bare).iter().all(|t| filler(t) || name.is_empty() && generic(t) && !brand(t));
            if text::is_stopword(&l) || plain {
                if name.is_empty() && !matches!(l.as_str(), "and" | "or" | "with") {
                    continue;
                }
                return name;
            }
            // "Spring Boot 3": names go on while they are capitalised.
            if !name.is_empty() && !w.contains('/') && !bare.starts_with(char::is_uppercase) {
                return name;
            }
            name.push((whole(bare), toks(bare)));
        }
        if name.len() >= 3 {
            break;
        }
    }
    name
}

// ------------------------------------------------------------------- files

/// Files that are never read for values, whatever they hold.
fn private_file(path: &str) -> bool {
    let l = path.to_lowercase();
    let name = l.rsplit('/').next().unwrap_or(&l);
    let ext = name.rsplit_once('.').map_or("", |(_, e)| e);
    name.starts_with(".env")
        || name.ends_with(".env")
        || name.contains(".env.")
        || matches!(
            ext,
            "pem"
                | "key"
                | "p12"
                | "pfx"
                | "jks"
                | "keystore"
                | "tfvars"
                | "tfstate"
                | "crt"
                | "cer"
                | "enc"
                | "gpg"
                | "asc"
        )
        || matches!(
            name,
            ".npmrc" | ".netrc" | ".pypirc" | ".htpasswd" | "auth.json" | "kubeconfig" | "master.key"
        )
        || name.starts_with("id_")
        || [
            "secret",
            "credential",
            "password",
            "vault",
            "service-account",
            "service_account",
            "serviceaccount",
            "apikey",
            "api_key",
            "token",
        ]
        .iter()
        .any(|w| l.contains(w))
}

/// Folders whose values are not the project's own settings.
#[rustfmt::skip]
const SKIP_DIRS: &[&str] = &[
    "test", "tests", "__tests__", "testdata", "test-data", "test_data", "spec", "specs", "e2e", "fixtures", "fixture",
    "examples", "example", "samples", "sample", "demo", "demos", "docs", "doc", "documentation", "vendor",
    "third_party", "third-party", "node_modules", "dist", "locale", "locales", "i18n", "lang", "langs",
    "translations", "intl", "messages", "snapshots", "__snapshots__", "mocks", "__mocks__", "benchmarks",
    "migrations", "archive", "contrib", "assets", "static", "public", "schemas", "generated",
];

#[rustfmt::skip]
const SOURCE_EXT: &[&str] = &[
    "py", "ts", "js", "mjs", "cjs", "mts", "rs", "go", "rb", "java", "kt", "php", "ex", "exs", "cs", "scala", "swift", "dart",
];

#[rustfmt::skip]
const SOURCE_NAMES: &[&str] = &[
    "settings", "setting", "config", "configuration", "constants", "constant", "consts", "defaults", "options",
    "params", "env", "environment", "conf", "limits", "server", "main", "app", "appsettings",
];

/// Whether the file at `path` (with `/`) may set values: config formats,
/// and source files named after settings.
pub fn readable(path: &str) -> bool {
    let (dir, name) = path.rsplit_once('/').unwrap_or(("", path));
    let lower = name.to_lowercase();
    let holder = dir.rsplit('/').next().unwrap_or("");
    // The name first: it settles nearly every file of a large repository.
    sets_values(&lower, holder)
        && !dir.split('/').any(|d| SKIP_DIRS.iter().any(|s| d.eq_ignore_ascii_case(s)))
        && !private_file(path)
}

/// `readable` by a file's name in lowercase and the folder it is in.
fn sets_values(lower: &str, holder: &str) -> bool {
    let (stem, ext) = lower.rsplit_once('.').unwrap_or((lower, ""));
    let known = match ext {
        "toml" | "yaml" | "yml" | "json" | "jsonc" | "json5" | "ini" | "cfg" | "conf" | "properties"
        | "tf" | "hcl" | "gradle" | "dockerfile" | "csproj" | "props" => true,
        "kts" | "xml" => matches!(lower, "build.gradle.kts" | "settings.gradle.kts" | "pom.xml"),
        "mod" => lower == "go.mod",
        "txt" => lower.starts_with("requirements"),
        e if SOURCE_EXT.contains(&e) => {
            let base = stem.rsplit('.').next().unwrap_or(stem);
            SOURCE_NAMES.contains(&base)
                || base.ends_with("config")
                || base.ends_with("settings")
                || base.ends_with("constants")
                || lower == "mix.exs"
                || ["config", "settings", "conf", "constants"].iter().any(|h| holder.eq_ignore_ascii_case(h))
        }
        _ => {
            lower.starts_with("dockerfile")
                || lower.ends_with("_version")
                || lower.starts_with("containerfile")
                || matches!(
                    lower,
                    "makefile"
                        | "justfile"
                        | "procfile"
                        | "gemfile"
                        | "pipfile"
                        | "rust-toolchain"
                        | ".nvmrc"
                        | ".node-version"
                        | ".python-version"
                        | ".ruby-version"
                        | ".java-version"
                        | ".tool-versions"
                        | ".terraform-version"
                        | ".version"
                        | "version"
                )
        }
    };
    // Substrings last: they cost the most, and there are many files.
    known
        && !["renovate", "dependabot"].iter().any(|w| lower.starts_with(w))
        && !["lock", ".min.", "schema", "test", "example", "sample"].iter().any(|w| lower.contains(w))
}

/// The biggest file read, and how much of a repository is.
const MAX_FILE: u64 = 256 * 1024;
const MAX_FILES: usize = 600;

/// The text of a file inside `root`: a regular one, not a link (it could
/// point at a file of the user's outside the project).
fn read_in(root: &Path, rel: &str) -> Option<String> {
    if rel.split('/').any(|p| p.is_empty() || p == "..") || rel.contains(':') {
        return None;
    }
    let mut p = root.to_path_buf();
    let mut last = None;
    for part in rel.split('/') {
        p.push(part);
        let m = std::fs::symlink_metadata(&p).ok()?;
        if m.is_symlink() {
            return None;
        }
        last = Some(m);
    }
    last.filter(|m| m.is_file() && m.len() <= MAX_FILE)?;
    std::fs::read_to_string(&p).ok()
}

// ------------------------------------------------------------------ values

fn version_parts(raw: &str) -> Option<(String, Vec<String>)> {
    let raw = raw.split("@sha").next().unwrap_or(raw);
    // "< 9" is what it must stay below, not what it is.
    let bound = raw.trim_start_matches([' ', '"', '\'']).starts_with('<');
    if bound || raw.contains("||") || raw.contains(['$', '{']) || raw.len() > 100 {
        return None;
    }
    // An image: its tag. The rest names it. A download: its last part.
    let (name, tag) = match raw.rsplit_once(':') {
        Some(_) if raw.contains("://") => raw.rsplit_once('/')?,
        Some((n, t)) if !t.contains('/') => (n, t),
        _ if raw.contains('/') => return None,
        _ => ("", raw),
    };
    static NUM: OnceLock<Regex> = OnceLock::new();
    let tag = tag.replace('_', ".");
    let v: Vec<String> = re(&NUM, r"\d+(?:\.\d+)*").find_iter(&tag).map(|m| m.as_str().to_string()).collect();
    (!v.is_empty() && v.len() <= 4).then(|| (name.to_string(), v))
}

/// Whether version `v` is `said`, as far as both go: 3.12.4 is 3.12.
fn is_version(said: &str, v: &str) -> bool {
    let (mut a, mut b) = (said.split('.'), v.split('.'));
    loop {
        match (a.next(), b.next()) {
            (Some(x), Some(y)) if x == y => {}
            (Some(_), Some(_)) => return false,
            _ => return true,
        }
    }
}

fn unit_seconds(u: &str) -> Option<f64> {
    Some(match u.trim().to_lowercase().trim_end_matches('s') {
        // "s" itself loses its letter here.
        "" | "second" | "sec" => 1.0,
        "m" if u.eq_ignore_ascii_case("ms") => 0.001,
        "millisecond" | "milli" => 0.001,
        "m" | "minute" | "min" => 60.0,
        "h" | "hour" | "hr" => 3600.0,
        "d" | "day" => 86400.0,
        "week" => 604800.0,
        _ => return None,
    })
}

/// A plain number or product: `60 * 60`, `1_000`, `30L`.
fn product(raw: &str) -> Option<f64> {
    let mut n = 1.0;
    for f in raw.split('*') {
        let f = f.trim().replace('_', "");
        let f = f.trim_end_matches(|c: char| c.is_ascii_alphabetic() && !c.is_ascii_hexdigit());
        let f = ["u8", "u16", "u32", "u64", "i32", "i64", "f64", "f32"]
            .iter()
            .find_map(|s| f.strip_suffix(s))
            .unwrap_or(f);
        n *= f.parse::<f64>().ok()?;
    }
    Some(n)
}

/// A duration in seconds, and whether the file says the unit. A bare number
/// takes the unit its key names (`timeout_ms`), or none.
fn seconds(key: &str, raw: &str) -> Option<(f64, bool)> {
    static UNIT: OnceLock<Regex> = OnceLock::new();
    static CALL: OnceLock<Regex> = OnceLock::new();
    let raw = raw.trim();
    if let Some(c) = re(
        &UNIT,
        r"^(\d+(?:\.\d+)?)[\s.]?(ms|s|m|h|d|milliseconds?|secs?|seconds?|mins?|minutes?|hours?|days?)$",
    )
    .captures(raw)
    {
        return Some((c[1].parse::<f64>().ok()? * unit_seconds(&c[2])?, true));
    }
    let call = re(
        &CALL,
        r"(?i)(?:from_|of|\()(secs|millis|seconds|milliseconds|minutes|hours|days)[(=](\d[\d_]*)L?\)$",
    );
    if let Some(c) = call.captures(raw) {
        return Some((product(&c[2])? * unit_seconds(&c[1])?, true));
    }
    if raw.contains("time.") {
        let mut n = 1.0;
        for f in raw.split('*').map(str::trim) {
            n *= match f {
                "time.Millisecond" => 0.001,
                "time.Second" => 1.0,
                "time.Minute" => 60.0,
                "time.Hour" => 3600.0,
                _ => product(f)?,
            };
        }
        return Some((n, true));
    }
    let n = product(raw)?;
    let unit = key.rsplit('.').next().map(toks).unwrap_or_default().iter().rev().find_map(|w| {
        let w = if w == "milli" { "ms" } else { w.as_str() };
        (w.len() > 1).then(|| unit_seconds(w)).flatten()
    });
    match unit {
        Some(u) => Some((n * u, true)),
        None => Some((n, false)),
    }
}

/// A size in bytes, and whether the file says the unit.
fn bytes(key: &str, raw: &str) -> Option<(f64, bool)> {
    static UNIT: OnceLock<Regex> = OnceLock::new();
    let scale = |u: &str| match u.to_lowercase().chars().next() {
        Some('k') => 1024.0,
        Some('m') => 1048576.0,
        Some('g') => 1073741824.0,
        Some('t') => 1099511627776.0,
        _ => 1.0,
    };
    if let Some(c) = re(&UNIT, r"(?i)^(\d+(?:\.\d+)?)[\s.]?([kmgt]i?b?|megabytes?|gigabytes?|kilobytes?)$")
        .captures(raw.trim())
    {
        return Some((c[1].parse::<f64>().ok()? * scale(&c[2]), true));
    }
    let n = product(raw)?;
    let leaf = key.rsplit('.').next().map(toks).unwrap_or_default();
    match leaf.iter().find(|w| matches!(w.as_str(), "mb" | "gb" | "kb" | "mib" | "gib")) {
        Some(u) => Some((n * scale(u), true)),
        None => Some((n, n >= 1024.0)),
    }
}

/// The ports in a value: `8000`, `:8000`, `0.0.0.0:80`, `8080:80`, a URL.
fn ports(raw: &str) -> Vec<String> {
    static P: OnceLock<Regex> = OnceLock::new();
    let raw = raw.trim_end_matches("/tcp");
    if raw.contains(char::is_whitespace) || raw.contains('$') {
        return vec![];
    }
    re(&P, r"(?:^|:)(\d{2,5})\b")
        .captures_iter(raw)
        .filter(|c| c[1].parse::<u32>().is_ok_and(|n| n <= 65535))
        .map(|c| c[1].to_string())
        .collect()
}

fn host_of(raw: &str) -> Option<String> {
    let rest = raw.split("://").nth(1).unwrap_or(raw);
    let h = rest.split(['/', '?', '#']).next()?.split(':').next()?.to_lowercase();
    let ok = h.contains('.')
        && h.len() <= 80
        && h.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-'))
        && h.rsplit('.').next().is_some_and(|t| t.len() >= 2 && t.chars().all(|c| c.is_ascii_alphabetic()));
    (ok && !rest.contains('@')).then_some(h)
}

fn plain_path(raw: &str) -> Option<String> {
    let p = raw.trim_end_matches('/');
    let ok = p.starts_with('/') && p.len() > 1 && p.len() <= 80;
    (ok && p.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '/' | '_' | '-' | '.')))
        .then(|| p.to_string())
}

/// What a value is, to compare: its parts of the kind.
fn measure(kind: Kind, key: &str, raw: &str) -> Option<Vec<String>> {
    match kind {
        Kind::Port => Some(ports(raw)).filter(|p| !p.is_empty()),
        Kind::Version => version_parts(raw).map(|(_, v)| v),
        Kind::Region => {
            let r = raw.to_lowercase();
            // A zone is in its region: eu-west-1a.
            let bare = r.trim_end_matches(|c: char| c.is_ascii_lowercase());
            [r.as_str(), bare].iter().find(|x| values::is_region(x)).map(|x| vec![x.to_string()])
        }
        Kind::Host => host_of(raw).map(|h| vec![h]),
        Kind::Path => plain_path(raw).map(|p| vec![p]),
        Kind::Duration => seconds(key, raw).map(|(n, _)| vec![n.to_string()]),
        Kind::Size => bytes(key, raw).map(|(n, _)| vec![n.to_string()]),
        Kind::Number => product(raw.trim_end_matches('%')).map(|n| vec![n.to_string()]),
        Kind::Setting => {
            let ok = !raw.is_empty()
                && raw.len() <= 40
                && raw.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | '.' | '/' | ':'))
                // A name, not a sentence written with dashes.
                && raw.split(['-', '_', '/', '.']).filter(|w| w.len() > 1).count() <= 4;
            ok.then(|| vec![raw.to_string()])
        }
    }
}

/// Which part of the value at `key` is what the memory says, if any.
fn part_said(kind: Kind, said: &str, key: &str, raw: &str) -> Option<usize> {
    let parts = measure(kind, key, raw)?;
    match kind {
        Kind::Version => {
            // The file must say at least as much as the memory.
            let deep = |v: &str| v.split('.').count() >= said.split('.').count() || said.ends_with(".0");
            parts.iter().position(|v| is_version(said, v) && deep(v))
        }
        Kind::Duration => {
            let (n, unit) = said.split_once(' ')?;
            let n = n.parse::<f64>().ok()?;
            let want = n * unit_seconds(unit)?;
            let (have, known) = seconds(key, raw)?;
            let eq = |x: f64| (have - x).abs() < 1e-9;
            (if known { eq(want) } else { eq(n) || eq(want) || want < 86400.0 && eq(want * 1000.0) })
                .then_some(0)
        }
        Kind::Size => {
            let (n, unit) = said.split_once(' ')?;
            let want = bytes("", &format!("{n}{}", &unit[..1]))?.0;
            let (have, known) = bytes(key, raw)?;
            (have == want || !known && Some(have) == n.parse().ok()).then_some(0)
        }
        Kind::Number => (product(said)? == parts[0].parse::<f64>().ok()?).then_some(0),
        Kind::Setting => (parts[0].eq_ignore_ascii_case(said)).then_some(0),
        _ => parts.iter().position(|p| p == said),
    }
}

/// What a mark says a value is: short, and only of the shape its kind has.
fn shown(kind: Kind, raw: &str, part: &str) -> Option<String> {
    let s = match kind {
        Kind::Duration | Kind::Size | Kind::Number | Kind::Setting => raw.trim(),
        _ => part,
    };
    let ok = !s.is_empty()
        && s.len() <= 48
        && s.chars().all(|c| c.is_ascii_alphanumeric() || " ._:/*%()=-".contains(c));
    ok.then(|| s.to_string())
}

/// A key that holds a credential, by its name.
fn secret_key(key: &str) -> bool {
    static S: OnceLock<HashSet<String>> = OnceLock::new();
    let s = stems(
        &S,
        &[
            "secret",
            "password",
            "passwd",
            "pwd",
            "passphrase",
            "credential",
            "credentials",
            "pin",
            "salt",
            "auth",
            "signature",
            "cert",
            "certificate",
            "dsn",
        ],
    );
    let l = squash(key);
    let low = key.to_lowercase();
    toks(key).iter().any(|w| s.contains(w))
        || ["apikey", "privatekey", "accesskey", "secretkey", "encryptionkey"].iter().any(|w| l.contains(w))
        // One token, not `max_tokens`.
        || low.split(|c: char| !c.is_alphanumeric()).any(|w| w == "token" || w == "key")
}

/// Whether the project's text may be kept or shown: no secret in it, and
/// nothing a line of a reply can't hold.
fn safe(file: &str, key: &str, value: &str) -> bool {
    let name = |s: &str, max: usize| {
        !s.is_empty()
            && s.len() <= max
            && s.chars().all(|c| c.is_alphanumeric() || " ._-/@:[]+()".contains(c))
            && s.split(' ').count() <= 3
    };
    name(file, 160)
        && name(key, 120)
        && !value.contains(char::is_control)
        && secrets::find(&format!("{key} = {value}")).is_empty()
        && secrets::find(value).is_empty()
}

// ---------------------------------------------------------------- matching

/// A key's words: those that say what the setting itself is, and those of
/// what it is part of.
fn key_words(key: &str) -> (Vec<String>, Vec<String>) {
    let k = key
        .replace("devDependencies", "dependencies")
        .replace("dev-dependencies", "dependencies")
        .replace("require-dev.", "require.");
    // A dependency, whose name may hold dots and slashes.
    let dep = k.find("ependencies.").map(|i| &k[i + "ependencies.".len()..]);
    let dep = dep
        .map(|d| d.strip_suffix(".version").unwrap_or(d))
        .or_else(|| (k.contains('/') && !k.contains([' ', '['])).then_some(&k[..]));
    if let Some(d) = dep {
        let mut parts: Vec<&str> = d.split('/').filter(|p| !p.is_empty()).collect();
        // `.../go-oidc/v3`
        if parts.len() > 1
            && parts.last().is_some_and(|p| p.starts_with('v') && p[1..].parse::<u32>().is_ok())
        {
            parts.pop();
        }
        let name = parts.pop().unwrap_or("");
        let mut leaf = toks(name);
        // `@types/node` is not node; `@chakra-ui/react` and `@biomejs/biome`
        // are their scope's.
        if parts == ["@types"] {
            leaf.push("types of".into());
        }
        return (leaf, parts.iter().flat_map(|p| toks(p)).collect());
    }
    if let Some(image) = k.strip_prefix("FROM ") {
        let (path, name) = image.rsplit_once('/').unwrap_or(("", image));
        return (toks(name), toks(path));
    }
    let (path, leaf) = k.split_at(k.rfind('.').map_or(0, |i| i + 1));
    (toks(leaf), toks(path))
}

/// How well the setting at `key` of `file` fits what a claim is about: None
/// if it doesn't.
fn fit(c: &Claim, file: &str, key: &str, raw: &str, own: &HashSet<String>) -> Option<i32> {
    let (mut leaf, path) = key_words(key);
    let dependency = key.contains("ependencies.") || key.contains(".com/") || key.starts_with("FROM ");
    let (dir, name) = file.rsplit_once('/').unwrap_or(("", file));
    let file_words = toks(&format!("{dir} {}", name.rsplit_once('.').map_or(name, |(s, _)| s)));
    let mut of: Vec<String> = Vec::new();
    if c.kind == Kind::Version
        && let Some((image, _)) = version_parts(raw)
    {
        // The image is what the version is of; `net8.0`, `VERSION_17` say it too.
        if !image.contains("://") && !image.contains("\\:") {
            leaf.extend(toks(image.rsplit('/').next().unwrap_or("")));
        }
        of = toks(raw.rsplit(['/', ':']).next().unwrap_or(""))
            .into_iter()
            .filter(|w| c.words.contains(w))
            .collect();
    }
    leaf.extend(of);
    let kinds = kind_words(c.kind);
    let kind_word = |w: &String| kinds.iter().any(|k| canon(k) == *w);
    let said = |w: &String| c.words.contains(w) || w.len() >= 5 && c.flat.contains(w.as_str());
    let weak = |w: &String| generic(w) || kind_word(w) || own.contains(w);

    let named = c.names.iter().any(|n| {
        let k = squash(key);
        k == *n
            || k.ends_with(n.as_str()) && squash(key.rsplit('.').next().unwrap_or(key)).ends_with(n.as_str())
    });
    // Set for one environment, when the memory says nothing of it.
    let all: Vec<&String> = leaf.iter().chain(&path).chain(&file_words).collect();
    // "The release workflow", "release builds": CI by the name of its file.
    let flow = dir.ends_with("workflows") && file_words.iter().rev().take(1).all(|w| c.words.contains(w));
    if all.iter().any(|w| scope(w) && !c.words.contains(*w) && !(flow && *w == "ci")) {
        return None;
    }
    let said_scope = c.words.iter().find(|w| scope(w));
    // A compose file sets what runs on a developer's machine, not what a
    // provider hosts or production runs.
    if (name.contains("compose") || dir.contains("devcontainer"))
        && !all.iter().any(|w| said_scope == Some(*w))
    {
        let hosted = |w: &String| HOSTED.iter().any(|h| canon(h) == *w);
        let live = |w: &String| [canon("production"), canon("staging")].contains(w);
        if c.words.iter().any(|w| hosted(w) || live(w)) {
            return None;
        }
    }
    if c.kind != Kind::Version
        && let Some(role) = ROLES.iter().find(|r| all.iter().any(|w| r.iter().any(|x| canon(x) == **w)))
    {
        let has = |r: &[&str]| r.iter().any(|x| c.words.contains(&canon(x)));
        if !has(role) && ROLES.iter().any(|r| r != role && has(r)) {
            return None;
        }
    }
    for (a, b) in [("max", "min"), ("min", "max")] {
        if c.words.contains(a) && all.iter().any(|w| *w == b) && !all.iter().any(|w| *w == a) {
            return None;
        }
    }
    if named {
        return Some(100 + i32::from(said_scope.is_some_and(|s| all.contains(&s))));
    }
    let shared: HashSet<&String> = all.iter().copied().filter(|w| !weak(w) && said(w)).collect();
    let mut foreign_leaf = leaf.iter().filter(|w| !weak(w) && !said(w)).count();
    let mut foreign: HashSet<&String> = file_words.iter().filter(|w| !weak(w) && !said(w)).collect();
    if dependency {
        // `@chakra-ui/react` for "Chakra UI".
        let scope_said = !path.is_empty() && path.iter().all(said) && key.contains('@');
        if scope_said && !leaf.iter().any(|w| w == "types of") {
            foreign_leaf = 0;
        }
    } else {
        foreign.extend(path.iter().filter(|w| !weak(w) && !said(w)));
    }
    let kindly = leaf.iter().chain(&path).any(kind_word);
    let ok = match c.kind {
        Kind::Host | Kind::Path => true,
        Kind::Setting => false,
        Kind::Version => {
            let have = |w: &str| all.iter().any(|x| *x == w);
            let is_own = c.subject.iter().all(|(w, _)| own.contains(w) || filler(w));
            if is_own {
                // "The current release is 1.4": the project's own version.
                leaf == ["version"] && path.iter().all(|w| generic(w)) && !file.contains('/')
            } else {
                (!shared.is_empty() || c.subject.iter().any(|(w, _)| have(w) && !filler(w)))
                    && c.subject.iter().all(|(w, parts)| {
                        let mut parts = parts.iter().filter(|p| !generic(p));
                        have(w) || own.contains(w) || parts.all(|p| have(p))
                    })
                    && foreign_leaf == 0
                    && foreign.len() <= 2
            }
        }
        Kind::Port | Kind::Region => {
            (kindly || c.kind == Kind::Port && raw.contains(':'))
                && foreign_leaf == 0
                && (!shared.is_empty() || c.about.iter().all(|w| own.contains(w)))
                && (foreign.is_empty() || shared.len() >= 2)
        }
        Kind::Duration | Kind::Size | Kind::Number => {
            !shared.is_empty() && foreign_leaf == 0 && foreign.len() <= usize::from(shared.len() >= 2)
        }
    };
    let scoped = i32::from(said_scope.is_some_and(|s| all.contains(&s)));
    ok.then_some(4 * shared.len() as i32 + 2 * scoped - foreign.len() as i32)
}

/// Places that fit equally well: more than this many, and it is not clear
/// what the memory speaks of.
const MAX_PLACES: usize = 4;

/// The files read, of all that may set values (`readable`). In a very large one, only
/// those of its root folder.
fn files(tracked: Vec<String>, named: &[String]) -> Vec<String> {
    let mut v = tracked;
    if v.len() > MAX_FILES {
        v.retain(|p| !p.contains('/') || named.contains(p));
    }
    v
}

/// The anchors for `text` in the repository at `root`, whose tracked files
/// that are `readable` `tracked` lists (called only if the text states a value). `named`: files
/// the text names; a value set in one of them is looked for only there.
pub fn find(
    text: &str,
    root: &Path,
    named: &[String],
    tracked: impl FnOnce() -> Option<Vec<String>>,
) -> Vec<Anchor> {
    scored(text, root, named, tracked).into_iter().map(|(_, a)| a).collect()
}

/// Whether the project still sets the old value of `c` somewhere that fits
/// `text` as well as the place it was found in.
pub fn still_set(
    text: &str,
    root: &Path,
    c: &Changed,
    tracked: impl FnOnce() -> Option<Vec<String>>,
) -> bool {
    let own = own_words(root);
    let was = claims(text)
        .iter()
        .filter(|x| x.said == c.said)
        .filter_map(|x| fit(x, &c.file, &c.key, &c.was, &own))
        .max();
    scored(text, root, &[], tracked).iter().any(|(n, a)| a.said == c.said && was.is_none_or(|w| *n >= w))
}

fn own_words(root: &Path) -> HashSet<String> {
    root.file_name().map(|n| toks(&n.to_string_lossy())).unwrap_or_default().into_iter().collect()
}

fn scored(
    text: &str,
    root: &Path,
    named: &[String],
    tracked: impl FnOnce() -> Option<Vec<String>>,
) -> Vec<(i32, Anchor)> {
    use rayon::prelude::*;
    let claims = claims(text);
    if claims.is_empty() {
        return vec![];
    }
    let Some(tracked) = tracked() else { return vec![] };
    let files = files(tracked, named);
    let own = own_words(root);
    let needles: Vec<Vec<String>> = claims.iter().map(needles).collect();
    let hits: Vec<(usize, i32, Anchor)> = files
        .par_iter()
        .filter_map(|f| {
            let t = read_in(root, f)?;
            let lower = t.to_lowercase();
            let want: Vec<usize> = (0..claims.len())
                .filter(|&i| needles[i].iter().any(|n| lower.contains(n.as_str())))
                .collect();
            if want.is_empty() {
                return None;
            }
            let keys = read::keys(f, &t);
            let mut out = Vec::new();
            for i in want {
                let c = &claims[i];
                for (k, v) in &keys {
                    let Some(v) = v else { continue };
                    if part_said(c.kind, &c.said, k, v).is_some()
                        && !secret_key(k)
                        && safe(f, k, v)
                        && let Some(score) = fit(c, f, k, v, &own)
                    {
                        let a = Anchor {
                            kind: c.kind,
                            said: c.said.clone(),
                            file: f.clone(),
                            key: k.clone(),
                            value: v.clone(),
                        };
                        out.push((i, score, a));
                    }
                }
            }
            Some(out)
        })
        .flatten()
        .collect();
    let mut out: Vec<(i32, Anchor)> = Vec::new();
    for i in 0..claims.len() {
        let mut mine: Vec<&(usize, i32, Anchor)> = hits.iter().filter(|h| h.0 == i).collect();
        if mine.iter().any(|h| named.contains(&h.2.file)) {
            mine.retain(|h| named.contains(&h.2.file));
        }
        let Some(best) = mine.iter().map(|h| h.1).max() else { continue };
        mine.retain(|h| h.1 == best);
        if mine.len() > MAX_PLACES {
            continue;
        }
        let mut mine: Vec<Anchor> =
            mine.into_iter().map(|h| h.2.clone()).filter(|a| !out.iter().any(|(_, b)| a == b)).collect();
        mine.sort_by(|a, b| (&a.file, &a.key).cmp(&(&b.file, &b.key)));
        out.extend(mine.into_iter().map(|a| (best, a)));
    }
    out
}

/// Text one of which a file must hold for a claim to be set in it.
fn needles(c: &Claim) -> Vec<String> {
    let mut v = vec![c.said.to_lowercase()];
    match c.kind {
        Kind::Version => {
            v.push(c.said.replace('.', "_"));
            v.extend(c.said.strip_suffix(".0").map(str::to_string));
        }
        Kind::Duration | Kind::Size | Kind::Number => {
            let n = c.said.split(' ').next().unwrap_or("").to_string();
            if let Some(x) =
                c.said.split_once(' ').and_then(|(n, u)| Some(n.parse::<f64>().ok()? * unit_seconds(u)?))
            {
                v.extend([x.to_string(), (x * 1000.0).to_string()]);
            }
            if n.len() > 3 {
                v.push(format!("{}_{}", &n[..n.len() - 3], &n[n.len() - 3..]));
            }
            if c.kind == Kind::Size {
                v.push("1024".into());
            }
            v.push(n);
        }
        _ => {}
    }
    v
}

// ---------------------------------------------------------------- checking

/// An anchored value that is now another one.
#[derive(Debug, Clone, PartialEq)]
pub struct Changed {
    pub said: String,
    pub file: String,
    pub key: String,
    pub old: String,
    pub new: String,
    /// The value as the file has it now, to compare with other commits.
    pub raw: String,
    /// The value as the file had it.
    pub was: String,
}

impl Changed {
    /// The key as a mark shows it: only the end of a long one.
    pub fn name(&self) -> String {
        let key = self.key.trim_end_matches(".[]");
        let mut from = 0;
        while key.len() - from > 48
            && let Some(i) = key[from..].find('.')
        {
            from += i + 1;
        }
        key[from..].to_string()
    }
}

/// The value at `key` in `text`, the content of `file`, if it can be read there.
pub fn raw_in(file: &str, key: &str, text: &str) -> Option<String> {
    read::keys(file, text).remove(key).flatten()
}

/// What the working tree has for the places of one value (anchors with the
/// same `said`): changed only if at least half of them can still be read,
/// none has the old value, and all agree on the new one.
fn changed(root: &Path, places: &[&Anchor]) -> Option<Changed> {
    let mut out: Option<(Changed, String)> = None;
    let mut read = 0;
    for a in places {
        let Some(raw) = read_in(root, &a.file).and_then(|t| raw_in(&a.file, &a.key, &t)) else { continue };
        read += 1;
        if raw == a.value {
            return None;
        }
        let i = part_said(a.kind, &a.said, &a.key, &a.value)?;
        let (was, now) = (measure(a.kind, &a.key, &a.value)?, measure(a.kind, &a.key, &raw)?);
        if was.len() != now.len() || was[i] == now[i] {
            return None;
        }
        if a.kind == Kind::Version {
            let (x, y) = (version_parts(&a.value)?, version_parts(&raw)?);
            let name = |n: &str| n.trim_end_matches(|c: char| !c.is_alphabetic()).to_string();
            if name(&x.0) != name(&y.0) || is_version(&a.said, &now[i]) {
                return None;
            }
        }
        if a.kind == Kind::Setting && word_kind(&a.value) != word_kind(&raw) || !safe(&a.file, &a.key, &raw) {
            return None;
        }
        let (old, new) = (shown(a.kind, &a.value, &was[i])?, shown(a.kind, &raw, &now[i])?);
        let c = Changed {
            said: a.said.clone(),
            file: a.file.clone(),
            key: a.key.clone(),
            old,
            new,
            raw,
            was: a.value.clone(),
        };
        let agree = |n: &str| *n == now[i] || a.kind == Kind::Version && is_version(n, &now[i]);
        match &out {
            Some((_, n)) if !agree(n) => return None,
            Some(_) => {}
            None => out = Some((c, now[i].clone())),
        }
    }
    out.filter(|_| 2 * read >= places.len()).map(|(c, _)| c)
}

fn word_kind(s: &str) -> u8 {
    match s.to_lowercase().as_str() {
        "true" | "false" => 0,
        x if x.parse::<f64>().is_ok() => 1,
        _ => 2,
    }
}

/// The anchored values that changed in the working tree at `root`.
pub fn check(root: &Path, anchors: &[&Anchor]) -> Vec<Changed> {
    let mut seen: Vec<(Kind, &str)> = Vec::new();
    let mut out = Vec::new();
    for a in anchors {
        if seen.contains(&(a.kind, a.said.as_str())) {
            continue;
        }
        seen.push((a.kind, &a.said));
        let places: Vec<&Anchor> =
            anchors.iter().filter(|b| b.kind == a.kind && b.said == a.said).copied().collect();
        out.extend(changed(root, &places));
    }
    out
}
