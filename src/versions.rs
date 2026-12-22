//! Versions a memory states, and where the project pins them, so that hippo
//! notices when they change ("the frontend is on React 18").
//!
//! When a memory is saved, each version in it that follows a name is looked
//! up under that name in the project's manifests, version files, Dockerfiles,
//! compose, CI and Terraform files (`files`). If one of them pins that
//! version, the file, the key and the version are recorded. When the key
//! holds another version later, the memory is shown with both. In doubt
//! nothing is recorded, and nothing is said: a key that is gone or moved, a
//! minimum that was lowered, a branch that never had the version.
//!
//! What is kept and shown of a project's file is a version (`is_version`),
//! the name the memory itself uses, and the path of a known kind of file.
//! No failure here may cost a save or a recall: see `calmly`.

mod files;

use crate::stale;
use files::{Format, Kind, Pin, is_version};
use rayon::prelude::*;
use regex::Regex;
use rusqlite::{Connection, params};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use std::time::{Duration, Instant};

fn re(cell: &'static OnceLock<Regex>, src: &str) -> &'static Regex {
    cell.get_or_init(|| Regex::new(src).expect("valid pattern"))
}

/// `f`, or nothing if it panics: a defect here must not take a save, a
/// recall or the server with it.
fn calmly<T: Default>(f: impl FnOnce() -> T) -> T {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)).unwrap_or_default()
}

/// `memory_version`: what a live memory states and where it was pinned; `n`
/// counts the versions in one memory. `version_then`: which version a place
/// had where the history of a memory's commit and `head` part, a cache.
const SCHEMA: &str = "
CREATE TABLE IF NOT EXISTS memory_version (
    id    INTEGER NOT NULL,
    n     INTEGER NOT NULL,
    said  TEXT    NOT NULL,
    least INTEGER NOT NULL,
    file  TEXT    NOT NULL,
    key   TEXT    NOT NULL,
    held  TEXT    NOT NULL,
    PRIMARY KEY (id, n, file, key)
);
CREATE TABLE IF NOT EXISTS version_then (
    root       TEXT NOT NULL,
    commit_sha TEXT NOT NULL,
    file       TEXT NOT NULL,
    key        TEXT NOT NULL,
    head       TEXT NOT NULL,
    held       TEXT NOT NULL,
    PRIMARY KEY (root, commit_sha, file, key)
);
CREATE TRIGGER IF NOT EXISTS memory_version_gc AFTER DELETE ON memories BEGIN
    DELETE FROM memory_version WHERE id = OLD.id;
END;
CREATE TRIGGER IF NOT EXISTS memory_version_old AFTER UPDATE OF superseded_by ON memories
WHEN NEW.superseded_by IS NOT NULL BEGIN
    DELETE FROM memory_version WHERE id = NEW.id;
END;
";

pub fn migrate(conn: &Connection) -> anyhow::Result<()> {
    let has =
        conn.prepare_cached("SELECT 1 FROM sqlite_master WHERE name = 'memory_version_old'")?.exists([])?;
    if !has {
        conn.execute_batch(SCHEMA)?;
    }
    Ok(())
}

// ------------------------------------------------------------------- names

/// Other names of the same thing, as `squash` gives them.
#[rustfmt::skip]
const ALIASES: &[(&str, &str)] = &[
    ("golang", "go"), ("nodejs", "node"), ("nvmrc", "node"), ("postgresql", "postgres"), ("mongo", "mongodb"),
    ("eclipsetemurin", "java"), ("temurin", "java"), ("openjdk", "java"), ("jdk", "java"), ("jre", "java"),
    ("amazoncorretto", "java"), ("net", "dotnet"), ("netsdk", "dotnet"), ("dotnetsdk", "dotnet"), ("aspnet", "dotnet"),
    ("nextjs", "next"), ("reactjs", "react"), ("vuejs", "vue"), ("nuxtjs", "nuxt"), ("expressjs", "express"),
    ("tailwind", "tailwindcss"), ("python3", "python"), ("otp", "erlang"), ("erlangotp", "erlang"), ("rubyonrails", "rails"),
    ("orgspringframeworkboot", "springboot"), ("junitjupiter", "junit"), ("muimaterial", "mui"), ("materialui", "mui"),
    ("djangorest", "djangorestframework"), ("drf", "djangorestframework"), ("nestjs", "nest"), ("sdk", "dotnet"),
];

/// Languages and their tools: a package of the same name is something else.
#[rustfmt::skip]
const RUNTIMES: &[&str] = &[
    "node", "python", "java", "go", "ruby", "rust", "php", "dotnet", "erlang", "elixir", "deno", "bun", "swift", "kotlin", "scala",
];

/// Programs that run on their own: a client library in a manifest has the
/// same name and says nothing about them, an image does.
#[rustfmt::skip]
const SERVERS: &[&str] = &[
    "postgres", "mysql", "mariadb", "redis", "valkey", "mongodb", "elasticsearch", "opensearch", "kafka", "rabbitmq",
    "nats", "memcached", "clickhouse", "cassandra", "minio", "nginx", "caddy", "traefik", "haproxy", "consul", "vault",
    "etcd", "prometheus", "grafana", "loki", "jaeger", "zipkin", "keycloak", "meilisearch", "typesense", "qdrant",
    "neo4j", "influxdb", "solr", "zookeeper", "temporal", "localstack", "mailhog", "sentry", "docker", "kubernetes",
];

/// The end or start of a package's name that people leave out.
#[rustfmt::skip]
const SUFFIXES: &[&str] = &[
    "js", "core", "bom", "parent", "starter", "cli", "sdk", "dom", "client", "gem", "lib", "framework", "test",
    "runtime", "action", "rs", "server", "common", "kit",
];
/// `@storybook/react`, `@angular/core`: the owner is the name.
#[rustfmt::skip]
const PARTS: &[&str] = &[
    "core", "react", "vue", "cli", "test", "common", "client", "kit", "framework", "action-setup", "sdk", "node",
];
#[rustfmt::skip]
const PREFIXES: &[&str] = &[
    "phoenix", "laravel", "python", "go", "node", "action", "setup", "terraform", "apache", "docker", "webjars",
];

fn squash(s: &str) -> String {
    s.chars().filter(|c| c.is_alphanumeric()).flat_map(char::to_lowercase).collect()
}

fn canon(s: String) -> String {
    ALIASES.iter().find(|(a, _)| *a == s).map_or(s, |(_, b)| b.to_string())
}

fn is_major(s: &str) -> bool {
    s.strip_prefix('v').is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
}

/// The part of a dependency's or image's name that names it, and what is
/// before: `github.com/labstack/echo/v4` is echo, `@angular/core` angular.
fn leaf(name: &str) -> (&str, &str) {
    let name = match name.rsplit_once('/') {
        Some((n, v)) if is_major(v) => n,
        _ => name,
    };
    let (owner, leaf) = name.rsplit_once('/').unwrap_or(("", name));
    let of = owner.rsplit('/').next().unwrap_or("").trim_start_matches('@');
    if !of.is_empty() && of != "types" && (PARTS.contains(&leaf) || of == "dotnet") {
        return (of, "");
    }
    (leaf, of)
}

/// The last two parts of a name: `clickhouse/client`.
fn full(name: &str) -> &str {
    let at = name.rmatch_indices('/').nth(1).map_or(0, |(i, _)| i + 1);
    &name[at..]
}

/// The names a memory may use for a dependency, tool or image.
fn names(name: &str) -> Vec<String> {
    let (own, of) = leaf(name);
    if of == "types" {
        return vec![];
    }
    let mut parts: Vec<&str> = own.split(['-', '_', '.']).filter(|p| !p.is_empty()).collect();
    let mut out = vec![squash(own), squash(&format!("{of}{own}")), squash(full(name))];
    while parts.len() > 1 && parts.last().is_some_and(|p| SUFFIXES.contains(&p.to_ascii_lowercase().as_str()))
    {
        parts.pop();
        out.push(squash(&parts.concat()));
    }
    while parts.len() > 1 && PREFIXES.contains(&parts[0].to_ascii_lowercase().as_str()) {
        parts.remove(0);
        out.push(squash(&parts.concat()));
    }
    let mut out: Vec<String> = out.into_iter().map(canon).collect();
    out.retain(|n| n.len() > 1 && !(SUFFIXES.contains(&n.as_str()) && *n != squash(own)));
    out.sort();
    out.dedup();
    out
}

fn runtime(names: &[String]) -> bool {
    names.iter().any(|n| RUNTIMES.contains(&n.as_str()))
}

// ------------------------------------------------------------------ claims

/// A version a memory states.
#[derive(Debug, PartialEq)]
struct Claim {
    said: String,
    /// What it may be the version of, the longest name first: `springboot`,
    /// `boot`.
    of: Vec<String>,
    /// It says "at least".
    least: bool,
    about: About,
}

/// Where a sentence says something runs.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct About {
    ci: bool,
    build: bool,
    image: bool,
    /// In production, or run by someone else: no file here decides that.
    live: bool,
}

/// Sentences with one of these are about another time, a plan, a defect or
/// someone else: their versions are not what the project has now.
#[rustfmt::skip]
const NOT_NOW: &[&str] = &[
    "was", "were", "had", "previously", "formerly", "before", "until", "since", "moved", "switched", "upgraded",
    "upgrading", "upgrade", "migrated", "migrating", "migrate", "bumped", "bump", "changed", "raised", "lowered", "dropped", "drop",
    "removed", "replaced", "introduced", "added", "fixed", "broke", "breaks", "broken", "bug", "crash", "crashes",
    "crashed", "fails", "failed", "failing", "incompatible", "will", "plan", "plans", "planned", "planning",
    "going", "want", "wants", "consider", "soon", "than", "if", "unless", "once", "when", "temporarily", "temporary", "tried",
    "took", "originally", "yesterday", "ago", "deprecated", "proposed", "might", "could", "would", "should", "saw", "measured",
    "reported", "incident", "outage", "competitor", "upstream", "e.g", "eg", "another", "else", "elsewhere",
    "can't", "cannot", "couldn't", "didn't", "doesn't", "won't", "wasn't", "don't", "i", "i'm", "i'd", "my",
    "prefer", "prefers", "personally", "customer", "customers", "customer's", "client's", "vendor", "partner", "partners", "back", "ended",
    "not", "never", "instead", "without", "except", "older", "legacy", "previous", "waiting", "considered", "evaluated", "someday",
];

/// Words between a name and its version.
#[rustfmt::skip]
const BETWEEN: &[&str] = &[
    "is", "are", "at", "on", "in", "to", "the", "a", "an", "our", "its", "version", "versions", "v", "pinned", "pin", "pins", "stays",
    "stay", "still", "sits", "held", "currently", "now", "set", "locked", "fixed", "tag", "tagged", "tags", "release", "releases", "line", "exactly", "just",
    "only", "least", "minimum", "crate", "package", "packages", "gem", "library", "image", "images", "container", "dependency",
    "module", "series", "major", "ci", "runs", "running", "here", "both", "this", "repo", "repository", "project", "toolchain",
    "requires", "required", "require", "needs", "constraint", "constrained", "range", "from", "old", "services", "all", "as", "of", "resolves", "declared", "by", "default", "wrapper", "provider", "installed", "must", "be",
];

fn words(s: &str) -> impl Iterator<Item = &str> {
    s.split(|c: char| !(c.is_alphanumeric() || matches!(c, '.' | '\'')))
        .map(|w| w.trim_matches('.'))
        .filter(|w| !w.is_empty())
}

/// Whether a sentence tells of something other than the project as it is.
fn not_now(lower: &str) -> bool {
    static STORY: OnceLock<Regex> = OnceLock::new();
    static OTHER: OnceLock<Regex> = OnceLock::new();
    words(lower).any(|w| NOT_NOW.contains(&w))
        || ["no longer", "for example"].iter().any(|w| lower.contains(w))
        // "It used to be 3", but "2.7, used to check input".
        || lower.match_indices("used to").any(|(i, _)| {
            let before = lower[..i].trim_end();
            ![",", " is", " are"].iter().any(|w| before.ends_with(w))
        })
        || re(&STORY, r"\bfrom\s[^,;]*[0-9][^,;]*\sto\s[^,;]*[0-9]|\bin (?:19|20)[0-9][0-9]\b|\b(?:we|they|he|she|team)\s+(?:rewrote|went|chose|cut|got|left|made|ran|lost|spent|put|built|began|found|skipped|stayed|hit)\b")
            .is_match(lower)
        || re(&OTHER, r"\b([\w-]+)\s+(?:repo|repository|codebase|project)\b").captures_iter(lower).any(|c| {
            !["the", "this", "our", "whole", "entire", "in", "a", "main", "per", "each", "of"].contains(&&c[1])
        })
}

/// The versions `text` says the project has.
fn claims(text: &str) -> Vec<Claim> {
    static END: OnceLock<Regex> = OnceLock::new();
    static VERSION: OnceLock<Regex> = OnceLock::new();
    static LIST: OnceLock<Regex> = OnceLock::new();
    static UNIT: OnceLock<Regex> = OnceLock::new();
    static LEAST: OnceLock<Regex> = OnceLock::new();
    static OF: OnceLock<Regex> = OnceLock::new();
    let mut out = Vec::new();
    // `net8.0` is .NET 8.0.
    static NET: OnceLock<Regex> = OnceLock::new();
    let text = re(&NET, r"\bnet([0-9])").replace_all(text, "net $1");
    for s in
        re(&END, r"[.!?…](?:\s+|$)|[;\n]|\s(?:because|so that|so|although|but|whereas|while)\s|\s[—–-]\s")
            .split(&text)
    {
        let lower = s.to_lowercase();
        if !s.bytes().any(|b| b.is_ascii_digit()) || s.len() > 600 || not_now(&lower) {
            continue;
        }
        let has = |l: &str| words(&lower).any(|w| l.split(' ').any(|x| x == w));
        let about = About {
            ci: has("ci workflow workflows pipeline pipelines"),
            build: has("build builds built test tests tested lint release releases"),
            image: has("docker image images container containers dockerfile compose"),
            live: has(
                "production prod staging cluster clusters hosted managed host platform rds aurora supabase neon elasticache heroku aws azure gcp server's",
            ),
        };
        let least = re(
            &LEAST,
            r"or (?:newer|later|higher|above|greater|up)\b|\bat least\b|\bminimum\b|\boldest\b|\blowest\b|>=|[0-9]\+|\bmsrv\b|\bnewer\b",
        )
        .is_match(&lower);
        let version = re(
            &VERSION,
            r#"(?:^|[\s`(\["'“‘:@=~^>/])[vV]?([0-9]{1,4}(?:\.[0-9]{1,6}){0,3})(?:\.x|\+)?(?:$|[\s`)\]"'”’,:!?]|-(?:alpine|slim|bookworm|bullseye|jre|jdk|lts|beta|rc)|[^\x00-\x7F])"#,
        );
        let mut at = 0;
        while let Some(m) = version.captures_at(s, at).and_then(|c| c.get(1)) {
            at = m.end();
            let (said, after) = (m.as_str(), &s[m.end()..]);
            let year = said.len() == 4 && (said.starts_with("19") || said.starts_with("20"));
            // "3.10, 3.11 and 3.12", "18 to 20", "20 seconds".
            let many =
                re(&LIST, r"^\s*(?:,|/|-|–|and|or|to|through)\s*(?:and\s+|or\s+)?v?[0-9]").is_match(after);
            let unit = re(&UNIT, r"(?i)^\s?(?:%|(?:ms|s|secs?|seconds?|minutes?|mins?|hours?|h|days?|weeks?|months?|[kmgt]i?b|replicas?|workers?|nodes?|instances?|retries|times|tests?|files?|users?|requests?|rounds?|connections?|threads?|shards?|partitions?)\b)")
                .is_match(after);
            let mut of = subject(&s[..m.start()]);
            if of.is_empty()
                && let Some(c) = re(&OF, r"^\s+of\s+(?:the\s+)?([\w./@-]+)").captures(after)
            {
                of = subject(&c[1]);
            }
            if !year && !many && !unit && !of.is_empty() && out.len() < 6 {
                out.push(Claim { said: said.to_string(), of, least, about });
            }
        }
    }
    out
}

/// The names a version that comes right after `before` may belong to.
fn subject(before: &str) -> Vec<String> {
    // "Bootstrap in the gateway is still 3.3", "the plugin for React is at 5".
    static WHERE: OnceLock<Regex> = OnceLock::new();
    let place = re(
        &WHERE,
        r"^(.*\S)\s+(?:in|for|of|on)\s+(?:[\w./-]+\s+){1,4}?(?:is|are|stays|sits)\s+(?:[a-z]+\s+){0,4}[\W&&[^,;]]*$",
    );
    let before = place.captures(before).map_or(before, |c| c.get(1).map_or(before, |m| m.as_str()));
    let mut name: Vec<&str> = Vec::new();
    for w in
        before.split(|c: char| c.is_whitespace() || matches!(c, ':' | '=')).rev().filter(|w| !w.is_empty())
    {
        let bare = w.trim_matches(|c: char| !c.is_alphanumeric());
        let l = bare.to_lowercase();
        if name.is_empty() && (l.is_empty() || BETWEEN.contains(&l.as_str()) || files::format(bare).is_some())
        {
            continue;
        }
        // A name does not go on over a comma, another version or small words.
        if !name.is_empty()
            && (w.ends_with([',', ')', '.', '"'])
                || l.is_empty()
                || ["and", "or", "with", "the", "for", "on", "of", "a"].contains(&l.as_str()))
        {
            break;
        }
        if !bare.chars().any(char::is_alphabetic) {
            break;
        }
        name.push(bare);
        if name.len() == 4 {
            break;
        }
    }
    let Some(last) = name.first() else { return vec![] };
    let mut out: Vec<String> = (1..=name.len())
        .rev()
        .map(|n| squash(&name[..n].iter().rev().copied().collect::<String>()))
        .collect();
    // "jinzhu/gorm", "Erlang/OTP", `GO_VERSION`.
    out.extend(last.split(['/', '@']).rev().map(squash));
    out.extend(squash(last).strip_suffix("version").map(str::to_string));
    out.into_iter().map(canon).filter(|n| n.len() > 1).collect()
}

/// Whether `v` is version `said`, as far as both go: 18.2.0 is 18.
fn same(said: &str, v: &str) -> bool {
    said.split('.').zip(v.split('.')).all(|(a, b)| a == b)
}

/// Whether the file is as exact as the memory: `18` is no proof of 18.2.
fn states(v: &str, said: &str) -> bool {
    let n = |s: &str| s.trim_end_matches(".0").split('.').count();
    same(said, v) && n(v) >= n(said)
}

fn numbers(v: &str) -> Vec<u32> {
    v.split('.').map(|n| n.parse().unwrap_or(0)).collect()
}

// ----------------------------------------------------------------- reading

/// The biggest file read, and how much of a repository in all: files, bytes.
const MAX_FILE: u64 = 256 * 1024;
const MAX_FILES: usize = 600;
const MAX_BYTES: u64 = 8 * 1024 * 1024;

/// Folders whose versions are not the project's own.
#[rustfmt::skip]
const SKIP_DIRS: &[&str] = &[
    "test", "tests", "__tests__", "testdata", "test-data", "test_data", "spec", "specs", "e2e", "fixtures", "fixture",
    "examples", "example", "samples", "sample", "demo", "demos", "docs", "doc", "documentation", "vendor", "vendored",
    "third_party", "third-party", "external", "node_modules", "dist", "templates", "archive", "contrib", "benchmarks",
];

/// A path that may be recorded and shown, of a file that sets versions.
fn readable(path: &str) -> bool {
    let plain = |b: u8| b.is_ascii_alphanumeric() || b"._-/+@".contains(&b);
    files::format(path).is_some()
        && path.len() <= 160
        && path.bytes().all(plain)
        && !path.split('/').any(|d| d == ".." || SKIP_DIRS.iter().any(|s| d.eq_ignore_ascii_case(s)))
}

/// A file as read: its pins, and whether it may be cut off (a file still
/// being written ends without a line break).
#[derive(Debug, Clone)]
struct File {
    pins: Vec<Pin>,
    open_end: bool,
}

fn parse(path: &str, text: &str) -> File {
    File { pins: files::pins(path, text), open_end: !text.ends_with('\n') }
}

/// The file at `rel` inside `root`: a regular one, not a link (it could
/// point outside the project).
fn read(root: &Path, rel: &str) -> Option<File> {
    let mut p = root.to_path_buf();
    let mut last = None;
    for part in rel.split('/') {
        p.push(part);
        last = Some(std::fs::symlink_metadata(&p).ok().filter(|m| !m.is_symlink())?);
    }
    last.filter(|m| m.is_file() && m.len() <= MAX_FILE)?;
    Some(parse(rel, &std::fs::read_to_string(&p).ok()?))
}

/// The files of `root` that set versions, those nearest the root first, as
/// many as are read.
fn candidates(root: &Path) -> Vec<String> {
    let mut all: Vec<(String, u64)> = Vec::new();
    stale::for_each_file(root, |p, size| {
        if size <= MAX_FILE && readable(p) {
            all.push((p.to_string(), size));
        }
    });
    all.sort_by_key(|(p, _)| p.matches('/').count());
    all.dedup();
    let mut left = MAX_BYTES;
    let within = |(_, size): &(String, u64)| left.checked_sub(*size).map(|l| left = l).is_some();
    all.into_iter().take(MAX_FILES).take_while(within).map(|(p, _)| p).collect()
}

fn is_ci(file: &str) -> bool {
    files::format(file) == Some(Format::Ci)
}

/// Whether `p` of `file` can be what a claim is about, but for its version.
fn fits(c: &Claim, name: &str, file: &str, p: &Pin) -> bool {
    let named = names(&p.name);
    if !named.iter().any(|n| n == name) {
        return false;
    }
    let lib = p.kind == Kind::Library;
    // An action says which it is: "golangci-lint 1.55" needs no "in CI".
    let action = p.key.starts_with("uses ") || p.key.starts_with("version of ");
    let on_its_own = SERVERS.contains(&name) || RUNTIMES.contains(&name);
    // What runs on a developer's machine or in CI says nothing of a server.
    let f = files::format(file);
    let local = matches!(f, Some(Format::Compose | Format::Devcontainer | Format::Ci));
    // "Needs Node 20 or newer": the file that says what is needed.
    let used =
        local || matches!(f, Some(Format::Docker | Format::Whole | Format::ToolVersions | Format::Toolchain));
    !(on_its_own && lib)
        && !(c.about.live && (local || SERVERS.contains(&name)))
        && !(c.least && used)
        && (is_ci(file) == c.about.ci || action || is_ci(file) && c.about.build && !c.about.image)
}

/// More places than this that pin the version: not clear which is meant.
const MAX_PLACES: usize = 8;

/// One place a memory's version is pinned.
#[derive(Clone, Debug, PartialEq)]
struct Place {
    /// Which of the memory's versions.
    n: usize,
    said: String,
    least: bool,
    file: String,
    key: String,
    held: String,
}

/// The places the versions in `text` are pinned in the project at `root`.
fn find(text: &str, root: &Path) -> Vec<Place> {
    let claims = if text.starts_with(crate::playbook::HEAD) { vec![] } else { claims(text) };
    if claims.is_empty() {
        return vec![];
    }
    let files: Vec<(String, File)> =
        candidates(root).into_par_iter().filter_map(|f| read(root, &f).map(|r| (f, r))).collect();
    let mut out = Vec::new();
    for (n, c) in claims.iter().enumerate() {
        // The longest name the project knows: "Spring Boot Admin", not "Admin".
        let Some(mut at) = c.of.iter().find_map(|name| {
            let of = files.iter().flat_map(|(f, r)| r.pins.iter().map(move |p| (f, p)));
            let v: Vec<(&String, &Pin)> = of.filter(|(f, p)| fits(c, name, f, p)).collect();
            (!v.is_empty()).then_some(v)
        }) else {
            continue;
        };
        at.retain(|(_, p)| states(&p.version, &c.said));
        let mut prefer = |f: &dyn Fn(&(&String, &Pin)) -> bool| {
            if at.iter().any(f) {
                at.retain(f);
            }
        };
        prefer(&|(f, _)| f.rsplit('/').next().is_some_and(|name| text.contains(name)));
        if c.about.image {
            prefer(&|(_, p)| ["FROM ", "ARG ", "image "].iter().any(|k| p.key.starts_with(k)));
        }
        if at.len() > MAX_PLACES {
            continue;
        }
        out.extend(at.into_iter().map(|(f, p)| Place {
            n,
            said: c.said.clone(),
            least: c.least,
            file: f.clone(),
            key: p.key.clone(),
            held: p.version.clone(),
        }));
    }
    out.retain(|p| crate::secrets::find(&format!("{} {}", p.file, p.key)).is_empty());
    out
}

// ----------------------------------------------------------------- storing

/// Record where the versions in `text`, memory `id`, are pinned in `root`;
/// replaces what was recorded before. Returns whether any was found.
pub fn record(conn: &Connection, id: i64, text: &str, root: &Path) -> anyhow::Result<bool> {
    let places = calmly(|| find(text, root));
    conn.prepare_cached("DELETE FROM memory_version WHERE id = ?1")?.execute([id])?;
    let mut add =
        conn.prepare_cached("INSERT OR IGNORE INTO memory_version VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)")?;
    for p in &places {
        add.execute(params![id, p.n as i64, p.said, p.least, p.file, p.key, p.held])?;
    }
    Ok(!places.is_empty())
}

fn places(conn: &Connection, id: i64) -> anyhow::Result<Vec<Place>> {
    let mut s = conn.prepare_cached(
        "SELECT n, said, least, file, key, held FROM memory_version WHERE id = ?1 ORDER BY n, rowid",
    )?;
    let row = |r: &rusqlite::Row| {
        Ok(Place {
            n: r.get::<_, i64>(0)? as usize,
            said: r.get(1)?,
            least: r.get(2)?,
            file: r.get(3)?,
            key: r.get(4)?,
            held: r.get(5)?,
        })
    };
    Ok(s.query_map([id], row)?.collect::<rusqlite::Result<_>>()?)
}

/// What is stored beside memory `id`, for `hippo scan`.
pub fn stored(conn: &Connection, id: i64) -> Vec<String> {
    let v = places(conn, id).unwrap_or_default();
    v.into_iter().map(|p| format!("{} {} {} {}", p.said, p.file, p.key, p.held)).collect()
}

/// Forget what was recorded for `id` that its text, now masked, no longer
/// says, or that holds a secret itself.
pub fn retain(conn: &Connection, id: i64, text: &str) -> anyhow::Result<()> {
    for (p, all) in places(conn, id)?.iter().zip(stored(conn, id)) {
        if !text.contains(&p.said) || !is_version(&p.held) || !crate::secrets::find(&all).is_empty() {
            conn.execute(
                "DELETE FROM memory_version WHERE id = ?1 AND n = ?2 AND file = ?3 AND key = ?4",
                params![id, p.n as i64, p.file, p.key],
            )?;
        }
    }
    Ok(())
}

// ---------------------------------------------------------------- checking

/// How long git may take: one call, and all calls for one reply.
const GIT_CALL: Duration = Duration::from_millis(300);
const GIT_REPLY: Duration = Duration::from_millis(400);
/// Files read for one reply.
const MAX_CHECKED: usize = 100;

/// What git says of a file at a commit: Err if it took too long, None if it
/// has no such file or commit.
type Answer = Result<Option<File>, Slow>;

#[derive(Debug)]
struct Slow;

/// The check of the memories in one reply: each file is read once, and what
/// it may cost is limited. What there is no time for has no mark this time.
pub struct Check {
    files: HashMap<PathBuf, Option<File>>,
    /// A file where a commit's history and HEAD's part.
    then: HashMap<(PathBuf, String, String), Answer>,
    files_left: usize,
    call: Duration,
    git_left: Duration,
}

impl Check {
    /// For memories about to be shown to an agent.
    pub fn quick() -> Check {
        let (files, then) = (HashMap::new(), HashMap::new());
        // The tests run beside each other and keep every core busy.
        let n = if cfg!(test) { 100 } else { 1 };
        Check { files, then, files_left: MAX_CHECKED, call: GIT_CALL * n, git_left: GIT_REPLY * n }
    }

    /// For `hippo tidy`, `doctor` and `ui`.
    pub fn full() -> Check {
        let (call, git_left) = (Duration::from_secs(5), Duration::from_secs(20));
        Check { files_left: 5000, call, git_left, ..Check::quick() }
    }

    /// Why the versions in memory `id`, saved at `commit`, may be outdated:
    /// "react in package.json is now 19.1.0, was 18.2.0; check the file".
    pub fn reasons(&mut self, conn: &Connection, id: i64, commit: Option<&str>, root: &Path) -> Vec<String> {
        calmly(|| self.changed(conn, id, commit, root).unwrap_or_default())
    }

    fn changed(
        &mut self,
        conn: &Connection,
        id: i64,
        commit: Option<&str>,
        root: &Path,
    ) -> anyhow::Result<Vec<String>> {
        let all = places(conn, id)?;
        let mut out = Vec::new();
        for of in all.chunk_by(|a, b| a.n == b.n) {
            if let Some((p, name, new)) = self.moved(of, root)
                && self.since(conn, p, commit, root)
            {
                out.push(format!(
                    "{name} in {} is now {new}, was {}; check the file",
                    shown(&p.file),
                    p.held
                ));
            }
        }
        Ok(out)
    }

    fn file(&mut self, root: &Path, rel: &str) -> Option<&File> {
        let path = root.join(rel);
        if !self.files.contains_key(&path) {
            self.files_left = self.files_left.checked_sub(1)?;
            self.files.insert(path.clone(), if readable(rel) { read(root, rel) } else { None });
        }
        self.files.get(&path)?.as_ref()
    }

    /// The version all of `places` now have instead of the one the memory
    /// says: the place to name, what is pinned there, and the version.
    fn moved<'a>(&mut self, places: &'a [Place], root: &Path) -> Option<(&'a Place, String, String)> {
        let mut found: Option<(&Place, String, String)> = None;
        let mut read = 0;
        for p in places {
            let Some(f) = self.file(root, &p.file) else { continue };
            let Some(pin) = f.pins.iter().find(|x| x.key == p.key) else { continue };
            read += 1;
            // A minimum that was lowered still allows the old version.
            let lower = numbers(&pin.version) < numbers(&p.said);
            let cut = f.open_end && p.held.starts_with(&pin.version);
            if same(&p.said, &pin.version) || (pin.floor || p.least) && lower || cut || !is_version(&p.held) {
                return None;
            }
            let new = match found.take() {
                None => pin.version.clone(),
                // They agree as far as the memory goes: 19.1 and 19.0 are 19.
                Some((_, _, v)) => {
                    let both = v.split('.').zip(pin.version.split('.')).take_while(|(a, b)| a == b);
                    let v: Vec<&str> = both.map(|(a, _)| a).collect();
                    if v.len() < p.said.split('.').count().min(numbers(&pin.version).len()) {
                        return None;
                    }
                    v.join(".")
                }
            };
            found = Some((places.first()?, label(pin), new));
        }
        // Most of the places are gone: something else happened.
        found.filter(|(_, _, v)| 2 * read >= places.len() && is_version(v))
    }

    /// Whether `p` got its version after the memory was saved, on the way
    /// to the commit checked out here. If not, this branch never had the
    /// memory's version: it is only behind, or beside.
    fn since(&mut self, conn: &Connection, p: &Place, commit: Option<&str>, root: &Path) -> bool {
        let (Some(commit), Some(head)) = (commit, stale::head(root)) else { return false };
        let Some(now) = self.file(root, &p.file).and_then(|f| version_at(f, &p.key)) else { return false };
        let at = root.to_string_lossy();
        let known = conn
            .prepare_cached(
                "SELECT held FROM version_then
                 WHERE root = ?1 AND commit_sha = ?2 AND file = ?3 AND key = ?4 AND head = ?5",
            )
            .and_then(|mut s| {
                s.query_row(params![at, commit, p.file, p.key, head], |r| r.get::<_, String>(0))
            });
        let then = match known {
            Ok(v) => v,
            Err(_) => {
                let k = (root.to_path_buf(), commit.to_string(), p.file.clone());
                if !self.then.contains_key(&k) {
                    let f = self.at_parting(root, commit, &p.file);
                    self.then.insert(k.clone(), f);
                }
                // No answer is not "unchanged": it is asked again next time.
                let Ok(f) = &self.then[&k] else { return false };
                let v = f.as_ref().and_then(|f| version_at(f, &p.key)).unwrap_or_default();
                remember(conn, params![at, commit, p.file, p.key, head, v]);
                v
            }
        };
        !then.is_empty() && then != now
    }

    /// `file` where the histories of `commit` and HEAD part: at `commit`
    /// itself if HEAD has it.
    fn at_parting(&mut self, root: &Path, commit: &str, file: &str) -> Answer {
        let mut git = |args: &[&str]| {
            let limit = self.call.min(self.git_left);
            let t = Instant::now();
            let out = if limit.is_zero() { Err(Slow) } else { run_git(root, args, limit) };
            // One that hangs will hang again.
            self.git_left =
                if out.is_err() { Duration::ZERO } else { self.git_left.saturating_sub(t.elapsed()) };
            out
        };
        let Some(base) = git(&["merge-base", commit, "HEAD"])? else { return Ok(None) };
        let text = git(&["cat-file", "blob", &format!("{}:{file}", base.trim())])?;
        Ok(text.map(|t| parse(file, &t)))
    }
}

fn version_at(f: &File, key: &str) -> Option<String> {
    f.pins.iter().find(|p| p.key == key).map(|p| p.version.clone())
}

/// Keep an answer of git. A reply never waits for this: another process may
/// be writing.
fn remember(conn: &Connection, row: &[&dyn rusqlite::ToSql]) {
    let wait = conn.query_row("PRAGMA busy_timeout", [], |r| r.get::<_, u32>(0)).unwrap_or(5000);
    let _ = conn.busy_timeout(Duration::ZERO);
    let _ = conn.execute("INSERT OR REPLACE INTO version_then VALUES (?1, ?2, ?3, ?4, ?5, ?6)", row);
    let _ = conn
        .execute("DELETE FROM version_then WHERE rowid <= (SELECT max(rowid) FROM version_then) - 5000", []);
    let _ = conn.busy_timeout(Duration::from_millis(wait.into()));
}

/// What `git args` prints: Ok(None) if it fails, Err if it takes too long.
fn run_git(root: &Path, args: &[&str], limit: Duration) -> Result<Option<String>, Slow> {
    use std::io::Read;
    use std::process::{Command, Stdio};
    let child = Command::new("git")
        .arg("-C")
        .arg(root)
        .args(args)
        // Nothing from the network for a partial clone, and no lock taken.
        .envs([("GIT_NO_LAZY_FETCH", "1"), ("GIT_OPTIONAL_LOCKS", "0"), ("GIT_TERMINAL_PROMPT", "0")])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn();
    let Ok(mut child) = child else { return Ok(None) };
    let Some(out) = child.stdout.take() else { return Ok(None) };
    let (send, got) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let mut s = Vec::new();
        let ok = out.take(4 * MAX_FILE).read_to_end(&mut s).is_ok();
        let _ = send.send((ok, s));
    });
    let Ok((ok, s)) = got.recv_timeout(limit) else {
        let _ = child.kill();
        let _ = child.wait();
        return Err(Slow);
    };
    let done = child.wait().is_ok_and(|s| s.success());
    Ok((ok && done).then(|| String::from_utf8_lossy(&s).into_owned()))
}

/// What a mark calls a pin: the part of its name the memory says too.
fn label(p: &Pin) -> String {
    let name = leaf(&p.name).0;
    let from = ["FROM ", "image "].iter().find(|k| p.key.starts_with(*k)).unwrap_or(&"");
    format!("{from}{name}")
}

/// The path as a mark shows it: only the file's name if a folder's is long
/// enough to say something.
fn shown(file: &str) -> &str {
    let (dir, name) = file.rsplit_once('/').unwrap_or(("", file));
    let short =
        |d: &str| d.len() <= 24 && d.split(['-', '_', '.', '+', '@']).filter(|w| !w.is_empty()).count() <= 3;
    if dir.split('/').count() <= 5 && dir.split('/').all(short) { file } else { name }
}

#[cfg(test)]
mod tests;
