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

/// The pattern, compiled once.
macro_rules! re {
    ($src:expr $(,)?) => {{
        static R: std::sync::OnceLock<regex::Regex> = std::sync::OnceLock::new();
        R.get_or_init(|| regex::Regex::new($src).expect("valid pattern"))
    }};
}
pub(crate) use re;

mod files;

use crate::stale;
use files::{Format, Pin, is_version};
use rayon::prelude::*;
use rusqlite::{Connection, params};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeSet, HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

/// `f`, or nothing if it panics: a defect here must not take a save, a
/// recall or the server with it.
pub(crate) fn calmly<T: Default>(f: impl FnOnce() -> T) -> T {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)).unwrap_or_default()
}

/// `memory_version`: what a memory states and where it was pinned; `n` counts
/// the versions in one memory. A memory that is replaced loses its rows, but
/// not one that `hippo tidy` merged away (`tidy::TAG`): it can come back.
const SCHEMA: &str = "
CREATE TABLE IF NOT EXISTS memory_version (
    id    INTEGER NOT NULL,
    n     INTEGER NOT NULL,
    place TEXT    NOT NULL,
    PRIMARY KEY (id, n)
);
CREATE TRIGGER IF NOT EXISTS memory_version_gc AFTER DELETE ON memories BEGIN
    DELETE FROM memory_version WHERE id = OLD.id;
END;
CREATE TRIGGER IF NOT EXISTS memory_version_old AFTER UPDATE OF superseded_by ON memories
WHEN NEW.superseded_by IS NOT NULL AND instr(',' || NEW.tags || ',', ',tidied,') = 0 BEGIN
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
    ("djangorest", "djangorestframework"), ("drf", "djangorestframework"), ("nestjs", "nest"), ("sdk", "dotnet"), ("turborepo", "turbo"), ("tanstackquery", "reactquery"),
];

/// Languages and their tools: a package of the same name is something else.
#[rustfmt::skip]
const RUNTIMES: &[&str] = &[
    "node", "python", "java", "go", "ruby", "rust", "php", "dotnet", "erlang", "elixir", "deno", "bun", "swift", "scala",
];

/// Programs that run on their own: a client library in a manifest has the
/// same name and says nothing about them, an image does.
#[rustfmt::skip]
const SERVERS: &[&str] = &[
    "postgres", "mysql", "mariadb", "redis", "valkey", "mongodb", "elasticsearch", "opensearch", "kafka", "rabbitmq",
    "nats", "memcached", "clickhouse", "cassandra", "minio", "nginx", "caddy", "traefik", "haproxy", "consul", "vault",
    "etcd", "prometheus", "grafana", "loki", "jaeger", "zipkin", "keycloak", "meilisearch", "typesense", "qdrant",
    "neo4j", "influxdb", "solr", "zookeeper", "temporal", "localstack", "mailhog", "docker", "kubernetes",
];

/// The end or start of a package's name that people leave out.
#[rustfmt::skip]
const SUFFIXES: &[&str] = &[
    "js", "core", "bom", "parent", "starter", "cli", "sdk", "dom", "client", "gem", "lib", "framework", "test",
    "runtime", "action", "rs", "server", "common", "kit", "java",
];
/// `@storybook/react`, `@angular/core`: the owner is the name.
#[rustfmt::skip]
const PARTS: &[&str] = &[
    "core", "react", "vue", "cli", "test", "common", "client", "kit", "framework", "action-setup", "sdk", "node",
];
#[rustfmt::skip]
const PREFIXES: &[&str] = &[
    "phoenix", "laravel", "python", "go", "node", "action", "setup", "terraform", "apache", "docker", "webjars", "lib", "plugin", "tool",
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
    out.retain(|n| n.len() > 1 && !(SUFFIXES.contains(&n.as_str()) && *n != squash(own)));
    let mut out: Vec<String> = out.into_iter().map(canon).collect();
    out.sort();
    out.dedup();
    out
}

/// Every run of up to four of `words`, the last ones first: "Entity",
/// "Framework Core", "Entity Framework Core".
fn runs(words: &[&str]) -> Vec<String> {
    let mut out = Vec::new();
    for end in (1..=words.len()).rev() {
        out.extend((end.saturating_sub(4)..end).map(|i| canon(squash(&words[i..end].concat()))));
    }
    out.retain(|n| {
        n.len() > 1 && ![SUFFIXES, PREFIXES, BETWEEN, RUNTIMES].iter().any(|l| l.contains(&n.as_str()))
    });
    out
}

/// The parts of a name: `Microsoft.EntityFrameworkCore`, `@aws-sdk/client-s3`.
fn parts(name: &str) -> Vec<&str> {
    name.split(|c: char| !c.is_alphanumeric()).filter(|p| !p.is_empty()).collect()
}

// ------------------------------------------------------------------ claims

/// A version a memory states.
#[derive(Debug, PartialEq)]
struct Claim {
    said: String,
    /// What it may be the version of, the longest name first: `springboot`,
    /// `boot`.
    of: Vec<String>,
    /// For a version as exact as 5.76.0, which is seldom that of two things:
    /// all names the sentence may hold.
    near: Vec<String>,
    /// It says "at least".
    least: bool,
    /// The sentence, in lower case.
    s: String,
}

impl Claim {
    /// Whether the sentence has one of `list`, words with spaces between.
    fn has(&self, list: &str) -> bool {
        words(&self.s).any(|w| list.split(' ').any(|x| x == w))
    }
}

/// Sentences with one of these are about another time, a defect or someone
/// else: that their version is the one the project has now is chance. A plan
/// is no danger, its version is not there yet.
#[rustfmt::skip]
const NOT_NOW: &[&str] = &[
    "was", "were", "had", "previously", "formerly", "until", "moved", "switched", "upgraded", "upgrading", "upgrade", "migrated",
    "bumped", "dropped", "drop", "removed", "replaced", "introduced", "broke", "breaks", "broken", "bug", "crash", "crashes",
    "crashed", "fails", "failed", "failing", "incompatible", "temporarily", "temporary", "tried", "took", "originally", "ago",
    "deprecated", "proposed", "want", "wants", "incident", "outage", "competitor", "eg", "another", "elsewhere",
    "can't", "cannot", "couldn't", "didn't", "won't", "wasn't", "don't", "i", "i'm", "i'd", "my", "prefer", "prefers",
    "personally", "customer", "customers", "customer's", "vendor", "partner", "partners", "ended", "never", "instead",
    "without", "except", "older", "legacy", "previous", "considered", "evaluated",
];

/// Words between a name and its version.
#[rustfmt::skip]
const BETWEEN: &[&str] = &[
    "is", "are", "at", "on", "in", "to", "the", "a", "an", "our", "its", "version", "versions", "v", "pinned", "pin", "pins", "stays",
    "stay", "still", "sits", "currently", "now", "set", "locked", "fixed", "tag", "tagged", "tags", "release", "releases", "line", "exactly", "just",
    "only", "least", "minimum", "crate", "package", "packages", "gem", "library", "image", "images", "container", "dependency",
    "module", "series", "major", "ci", "runs", "running", "here", "both", "this", "repo", "repository", "project", "toolchain",
    "requires", "required", "require", "needs", "constraint", "constrained", "range", "from", "old", "services", "all", "as", "of", "resolves", "declared", "by", "default", "wrapper", "provider", "installed", "must", "be", "has", "have", "platform", "forced", "used", "client", "chart", "helm", "driver", "held", "get", "gets",
];

pub(crate) fn words(s: &str) -> impl Iterator<Item = &str> {
    s.split(|c: char| !(c.is_alphanumeric() || matches!(c, '.' | '\'')))
        .map(|w| w.trim_matches('.'))
        .filter(|w| !w.is_empty())
}

/// Whether a sentence tells of something other than the project as it is.
pub(crate) fn not_now(lower: &str) -> bool {
    not_now_but(lower, &[])
}

/// `not_now`, where the words `usual` say nothing.
pub(crate) fn not_now_but(lower: &str, usual: &[&str]) -> bool {
    words(lower).any(|w| NOT_NOW.contains(&w) && !usual.contains(&w))
        || ["no longer", "for example"].iter().any(|w| lower.contains(w))
        // "It used to be 3", but "2.7, used to check input".
        || re!(r"(?:^|[^,\s])\s+used to\b").is_match(lower) && !re!(r"\b(?:is|are) used to\b").is_match(lower)
        || re!(r"\bfrom\s[^,;]*[0-9][^,;]*\sto\s[^,;]*[0-9]|\bin (?:19|20)[0-9][0-9]\b|\b(?:we|they|he|she|team)\s+(?:rewrote|went|chose|cut|got|left|made|ran|lost|spent|put|built|began|found|skipped|stayed|hit)\b")
            .is_match(lower)
        || re!(r"\b([\w-]+)\s+(?:repo|repository|codebase|project)\b").captures_iter(lower).any(|c| {
            !["the", "this", "our", "whole", "entire", "in", "a", "main", "per", "each", "of"].contains(&&c[1])
        })
}

/// The versions `text` says the project has.
fn claims(text: &str) -> Vec<Claim> {
    let mut out = Vec::new();
    // `net8.0` is .NET 8.0.
    let text = re!(r"\bnet([0-9])").replace_all(text, "net $1");
    for s in re!(r"[.!?…](?:\s+|$)|[;\n]|\s(?:because|so that|so|although|but|whereas|while)\s|\s[—–-]\s")
        .split(&text)
    {
        let lower = s.to_lowercase();
        if !s.bytes().any(|b| b.is_ascii_digit()) || s.len() > 600 || not_now(&lower) {
            continue;
        }
        let least = re!(r"or (?:newer|later|higher|above|greater|up)\b|\bat least\b|\bminimum\b|\boldest\b|\blowest\b|>=|[0-9]\+|\bmsrv\b|\bnewer\b",
        )
        .is_match(&lower);
        let version = re!(
            r#"(?:^|[\s`(\["'“‘:@=~^>/])[vV]?([0-9]{1,4}(?:\.[0-9]{1,6}){0,3})(?:\.[x*]|\+)?(?:$|[\s`)\]"'”’,:!?]|[-_][0-9a-zA-Z]|[^\x00-\x7F])"#,
        );
        let mut at = 0;
        while let Some(m) = version.captures_at(s, at).and_then(|c| c.get(1)) {
            at = m.end();
            let (said, after) = (m.as_str(), &s[m.end()..]);
            let year = said.len() == 4 && (said.starts_with("19") || said.starts_with("20"));
            // "3.10, 3.11 and 3.12", "18 to 20", "20 seconds".
            let many = re!(r"^\s*(?:,|/|-|–|and|or|to|through)\s*(?:and\s+|or\s+)?v?[0-9]").is_match(after);
            let unit = re!(r"(?i)^\s?(?:%|(?:ms|s|secs?|seconds?|minutes?|mins?|hours?|h|days?|weeks?|months?|[kmgt]i?b|replicas?|workers?|nodes?|instances?|retries|times|tests?|files?|users?|requests?|rounds?|connections?|threads?|shards?|partitions?)\b)")
                .is_match(after);
            let mut of = subject(&s[..m.start()]);
            if of.is_empty()
                && let Some(c) = re!(r"^\s+of\s+(?:the\s+)?([\w./@-]+)").captures(after)
            {
                of = subject(&c[1]);
            }
            let exact = said.split('.').count() > 2;
            let near = if exact { runs(&parts(s)) } else { vec![] };
            if !year && !many && !unit && !(of.is_empty() && near.is_empty()) && out.len() < 6 {
                out.push(Claim { said: said.to_string(), of, near, least, s: lower.clone() });
            }
        }
    }
    out
}

/// The names a version that comes right after `before` may belong to.
fn subject(before: &str) -> Vec<String> {
    // "Bootstrap in the gateway is still 3.3", "the plugin for React is at 5".
    let place = re!(
        r"^(.*\S)\s+(?:in|for|of|on)\s+(?:[\w./-]+\s+){1,4}?(?:is|are|stays|sits)\s+((?:[a-z]+\s+){0,4})[\W&&[^,;]]*$",
    );
    let before = match place.captures(before) {
        Some(c) if c[2].split_whitespace().all(|w| BETWEEN.contains(&w)) => {
            c.get(1).map_or("", |m| m.as_str())
        }
        _ => before,
    };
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
    // "The OpenAI Python client".
    if name.len() > 1 && RUNTIMES.contains(&squash(last).as_str()) {
        out.insert(out.len() - 1, squash(name[1]));
    }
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
    "testdata", "test-data", "test_data", "fixtures", "fixture", "examples", "example", "samples", "sample", "demo", "demos", "vendor",
    "vendored", "third_party", "third-party", "external", "node_modules", "dist", "templates", "archive", "benchmarks",
];
/// Folders that are meant only by a memory that says so, and how it does.
#[rustfmt::skip]
const SIDE_DIRS: &[(&str, &str)] = &[
    ("test", "test"), ("tests", "test"), ("__tests__", "test"), ("spec", "test"), ("specs", "test"), ("e2e", "test"),
    ("docs", "doc"), ("doc", "doc"), ("documentation", "doc"), ("website", "site"), (".devcontainer", "container"),
];

/// A path that may be recorded and shown, of a file that sets versions.
fn readable(path: &str) -> bool {
    files::format(path).is_some() && plain_path(path)
}

/// A path of the project's own that can be shown as it is.
pub(crate) fn plain_path(path: &str) -> bool {
    let plain = |b: u8| b.is_ascii_alphanumeric() || b"._-/+@".contains(&b);
    path.len() <= 160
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

fn parse(path: &str, text: &str, wanted: files::Wanted) -> File {
    File { pins: files::pins(path, text, wanted), open_end: !text.ends_with('\n') }
}

/// The file at `rel` inside `root`: a regular one, not a link (it could
/// point outside the project).
fn read(root: &Path, rel: &str, wanted: files::Wanted) -> Option<File> {
    Some(parse(rel, &text_of(root, rel, MAX_FILE)?, wanted))
}

/// The text of the file at `rel` inside `root`, as `read` reads it.
pub(crate) fn text_of(root: &Path, rel: &str, max: u64) -> Option<String> {
    let mut p = root.to_path_buf();
    let mut last = None;
    for part in rel.split('/') {
        p.push(part);
        last = Some(std::fs::symlink_metadata(&p).ok().filter(|m| !m.is_symlink())?);
    }
    last.filter(|m| m.is_file() && m.len() <= max)?;
    std::fs::read_to_string(&p).ok()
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

/// The pins that are `wanted` in all of a project's files.
fn pins(root: &Path, wanted: impl Fn(&str, &str) -> bool + Sync) -> Vec<(String, Pin)> {
    let of = |f: String| {
        let pins = read(root, &f, &wanted).map_or(vec![], |r| r.pins);
        pins.into_iter().map(|p| (f.clone(), p)).collect::<Vec<_>>()
    };
    candidates(root).into_par_iter().flat_map_iter(of).collect()
}

/// Whether a key is one of an image: `FROM node`, `ARG NODE`.
fn image(key: &str) -> bool {
    ["FROM ", "ARG ", "image "].iter().any(|k| key.starts_with(k))
}

/// Whether two keys with the same name can be the same setting: the version
/// of an action is not that of what it installs.
fn alike(a: &str, b: &str) -> bool {
    let own = |k: &str| ["uses ", "version of "].iter().position(|s| k.starts_with(s));
    image(a) == image(b) && own(a) == own(b)
}

fn base(file: &str) -> &str {
    file.rsplit('/').next().unwrap_or(file)
}

fn is_ci(file: &str) -> bool {
    files::format(file) == Some(Format::Ci)
}

/// Whether `p` of `file` can be what a claim is about, if `name` is its
/// name and but for its version.
fn fits(c: &Claim, name: &str, file: &str, p: &Pin) -> bool {
    let lib = p.lib;
    let server = SERVERS.contains(&name);
    // An action says which it is: "golangci-lint 1.55" needs no "in CI".
    let action = p.key.starts_with("uses ") || p.key.starts_with("version of ");
    // What runs on a developer's machine or in CI says nothing of a server.
    let f = files::format(file);
    let local = matches!(f, Some(Format::Compose | Format::Ci));
    // "Needs Node 20 or newer": the file that says what is needed.
    let used =
        local || matches!(f, Some(Format::Docker | Format::Whole | Format::ToolVersions | Format::Toolchain));
    let live = "production prod staging cluster clusters hosted managed host platform rds aurora supabase \
                neon elasticache heroku aws azure gcp server's";
    let (ci, image) = (
        c.has("ci workflow workflows pipeline pipelines"),
        c.has("docker image images container containers dockerfile compose"),
    );
    let build = c.has("build builds built test tests tested lint release releases");
    let side = |d: &str| {
        let word = SIDE_DIRS.iter().find(|(s, _)| d.eq_ignore_ascii_case(s));
        word.is_none_or(|(_, w)| c.s.contains(w) && (*w != "container" || c.s.contains("dev")))
    };
    !(lib && RUNTIMES.contains(&name))
        && !(lib && server && !c.has("client clients driver library sdk jdbc connector gem adapter module"))
        && !(!lib && c.has(live) && (local || server))
        && !(c.least && used)
        && (if is_ci(file) {
            ci || c.s.contains(base(file)) || action || build && !image
        } else {
            !ci || image || build || !c.near.is_empty()
        })
        && file.split('/').all(side)
}

/// More places than this that pin the version: not clear which is meant.
const MAX_PLACES: usize = 40;

/// One place a memory's version is pinned.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
struct Place {
    /// Which of the memory's versions.
    n: usize,
    said: String,
    least: bool,
    file: String,
    key: String,
    /// The pin's own name, to find it again if its key is gone.
    name: String,
    held: String,
    /// Its path has a word of the memory: `apps/web`, "the web app".
    meant: bool,
}

/// The places the versions in `text` are pinned in the project at `root`.
fn find(text: &str, root: &Path) -> Vec<Place> {
    let claims = if text.starts_with(crate::playbook::HEAD) { vec![] } else { claims(text) };
    if claims.is_empty() {
        return vec![];
    }
    // A cheap look first: most of a big project's pins are of other names.
    let mut of: Vec<&str> = claims.iter().flat_map(|c| &c.of).map(String::as_str).collect();
    of.extend(ALIASES.iter().filter(|(_, b)| of.contains(b)).map(|(a, _)| *a).collect::<Vec<_>>());
    let exact: Vec<&str> = claims.iter().filter(|c| !c.near.is_empty()).map(|c| c.said.as_str()).collect();
    let wanted = |name: &str, raw: &str| {
        let own = squash(name);
        of.iter().any(|n| own.contains(n)) || exact.iter().any(|v| raw.contains(v))
    };
    let pins = pins(root, wanted);
    let called: Vec<Vec<String>> = pins.iter().map(|(_, p)| names(&p.name)).collect();
    let mut out = Vec::new();
    for (n, c) in claims.iter().enumerate() {
        let having = |name: &String, is: &dyn Fn(&Pin, &[String]) -> bool| {
            let it = pins.iter().zip(&called).filter(|((f, p), n)| is(p, n) && fits(c, name, f, p));
            let v: Vec<(&String, &Pin)> = it.map(|((f, p), _)| (f, p)).collect();
            (!v.is_empty()).then_some((name.clone(), v))
        };
        // The longest name the project knows: "Spring Boot Admin", not
        // "Admin"; then `@sentry/node` for "Sentry"; then an exact version
        // of something with one of the sentence's names in its own.
        let owner =
            |p: &Pin| p.name.rsplit_once('/').map(|(o, _)| canon(squash(o.rsplit('/').next().unwrap_or(o))));
        let says = |v: &Vec<(&String, &Pin)>| v.iter().any(|(_, p)| states(&p.version, &c.said));
        let found = c
            .of
            .iter()
            .find_map(|name| having(name, &|_, n| n.contains(name)))
            .or_else(|| c.of.iter().find_map(|name| having(name, &|p, _| owner(p).as_ref() == Some(name))))
            .filter(|(_, v)| says(v))
            .or_else(|| {
                let exact =
                    |p: &Pin, name: &String| p.version == c.said && runs(&parts(&p.name)).contains(name);
                c.near.iter().find_map(|name| having(name, &|p, _| exact(p, name)))
            });
        let Some((name, mut at)) = found else { continue };
        let mut prefer = |f: &dyn Fn(&(&String, &Pin)) -> bool| {
            if at.iter().any(f) {
                at.retain(f);
            }
        };
        prefer(&|(f, _)| text.contains(f.as_str()));
        prefer(&|(f, _)| {
            c.s.contains(&base(f).to_lowercase())
                || base(f).starts_with(".pre-commit") && c.s.contains("pre-commit")
        });
        if c.has("docker image images container containers dockerfile compose") {
            prefer(&|(_, p)| image(&p.key));
        } else if c.has("ci workflow workflows pipeline pipelines") {
            prefer(&|(f, _)| is_ci(f));
        }
        // Two files that disagree: which one is meant is not clear.
        let other = |f: &str, p: &Pin| {
            // By its exact version it was found alone: is it, in its file?
            let split = || {
                let all = read(root, f, &|name, _| name == p.name).map_or(vec![], |r| r.pins);
                all.iter().any(|x| x.key == p.key && x.split)
            };
            p.split
                || !same(&c.said, &p.version) && !(p.floor && numbers(&p.version) < numbers(&c.said))
                || !c.near.is_empty() && split()
        };
        if at.iter().any(|(f, p)| other(f, p)) {
            continue;
        }
        at.retain(|(_, p)| states(&p.version, &c.said));
        if at.len() > MAX_PLACES {
            continue;
        }
        let meant = |f: &str| {
            let mut parts = f.split(['/', '-', '_', '.']).map(str::to_lowercase);
            parts.any(|d| d.len() > 1 && d != name && !BETWEEN.contains(&&*d) && c.has(&d))
        };
        // The one a mark will name first: `react`, not `react-dom`.
        at.sort_by_key(|(f, p)| (!meant(f), canon(squash(leaf(&p.name).0)) != name));
        out.extend(at.into_iter().map(|(f, p)| Place {
            n,
            said: c.said.clone(),
            least: c.least,
            file: f.clone(),
            key: p.key.clone(),
            name: p.name.clone(),
            held: p.version.clone(),
            meant: meant(f),
        }));
    }
    // A long name could say anything.
    out.retain(|p| {
        let name = label(&p.key, &p.name);
        name.len() <= 45
            && parts(&name).len() <= 4 + usize::from(name.contains(' '))
            && crate::secrets::find(&format!("{} {}", p.file, p.key)).is_empty()
    });
    out
}

// ----------------------------------------------------------------- storing

/// Record where the versions in `text`, memory `id`, are pinned in `root`;
/// replaces what was recorded before. Returns whether any was found.
pub fn record(conn: &Connection, id: i64, text: &str, root: &Path) -> anyhow::Result<bool> {
    keep(conn, id, &calmly(|| find(text, root)))
}

fn keep(conn: &Connection, id: i64, places: &[Place]) -> anyhow::Result<bool> {
    conn.prepare_cached("DELETE FROM memory_version WHERE id = ?1")?.execute([id])?;
    let mut add = conn.prepare_cached("INSERT INTO memory_version VALUES (?1, ?2, ?3)")?;
    for (n, p) in places.iter().enumerate() {
        add.execute(params![id, n as i64, serde_json::to_string(p)?])?;
    }
    Ok(!places.is_empty())
}

/// What is stored beside memory `id`, also for `hippo scan`.
pub fn stored(conn: &Connection, id: i64) -> Vec<String> {
    let all = || -> rusqlite::Result<Vec<String>> {
        let mut s = conn.prepare_cached("SELECT place FROM memory_version WHERE id = ?1 ORDER BY n")?;
        s.query_map([id], |r| r.get(0))?.collect()
    };
    all().unwrap_or_default()
}

fn places(conn: &Connection, id: i64) -> Vec<Place> {
    stored(conn, id).iter().filter_map(|p| serde_json::from_str(p).ok()).collect()
}

/// Forget what was recorded for `id` that its text, now masked, no longer
/// says, or that holds a secret itself.
pub fn retain(conn: &Connection, id: i64, text: &str) -> anyhow::Result<()> {
    let mut all = places(conn, id);
    all.retain(|p| text.contains(&p.said) && is_version(&p.held));
    if stored(conn, id).iter().any(|p| !crate::secrets::find(p).is_empty()) {
        all.clear();
    }
    keep(conn, id, &all).map(|_| ())
}

// ---------------------------------------------------------------- checking

/// What a check may cost: files read, one call of git, and all of them.
#[derive(Clone, Copy)]
pub(crate) struct Limits {
    pub(crate) files: usize,
    call: Duration,
    git: Duration,
}

/// Times git was called, for the tests that count them.
#[cfg(test)]
pub(crate) static ASKED: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

/// For memories about to be shown to an agent.
pub(crate) const QUICK: Limits =
    Limits { files: 100, call: Duration::from_millis(250), git: Duration::from_millis(300) };
/// For `hippo tidy`, `doctor` and `ui`.
pub(crate) const FULL: Limits =
    Limits { files: 5000, call: Duration::from_secs(2), git: Duration::from_secs(3) };

/// A memory to check: its id, its commit and its project's folder.
pub type Memory = (i64, String, PathBuf);

/// Why the versions in memories may be outdated, by id: "react in
/// package.json is now 19.1.0, was 18.2.0; check the file". Each file is read
/// once and git asked for all at once; what there is no time for has no mark
/// this time.
pub fn reasons(conn: &Connection, of: &[Memory], full: bool) -> HashMap<i64, Vec<String>> {
    calmly(|| changed(conn, of, if full || cfg!(test) { FULL } else { QUICK }))
}

fn changed(conn: &Connection, of: &[Memory], mut left: Limits) -> HashMap<i64, Vec<String>> {
    type Of<'a> = Vec<(i64, &'a str, Vec<Place>)>;
    let mut by_root: HashMap<&Path, Of> = HashMap::new();
    for (id, commit, root) in of {
        let places = places(conn, *id);
        if !places.is_empty() {
            by_root.entry(root).or_default().push((*id, commit, places));
        }
    }
    let mut out: HashMap<i64, Vec<String>> = HashMap::new();
    for (root, of) in by_root {
        let now = Now::read(root, of.iter().flat_map(|(.., p)| p), &mut left.files);
        let mut moved = Vec::new();
        for (id, commit, places) in &of {
            let each = places.chunk_by(|a, b| a.n == b.n).filter_map(|p| now.moved(p));
            moved.extend(each.map(|m| (*id, *commit, m)));
        }
        let ask: BTreeSet<(&str, &str)> =
            moved.iter().flat_map(|(_, c, m)| [(*c, m.was.file.as_str()), (*c, m.file)]).collect();
        let then = if ask.is_empty() { None } else { at_parting(root, &ask, &mut left) };
        let Some(then) = then else { continue };
        for (id, _, m) in moved.iter().filter(|(_, c, m)| m.since(c, &then)) {
            let (file, was) = (shown(m.file), &m.was.held);
            let more = match m.more {
                0 => String::new(),
                1 => " and 1 more file".into(),
                n => format!(" and {n} more files"),
            };
            let line = format!("{} in {file}{more} is now {}, was {was}; check the file", m.label, m.now);
            let v = out.entry(*id).or_default();
            if !v.contains(&line) {
                v.push(line);
            }
        }
    }
    out
}

/// A version that is another one now.
struct Moved<'a> {
    /// The first of the places it was in.
    was: &'a Place,
    /// Where it is now: the file, and what a mark calls it there.
    file: &'a str,
    label: String,
    now: String,
    /// In how many other files that the memory may mean as well.
    more: usize,
}

impl Moved<'_> {
    /// Whether it changed after the memory was saved, on the way to the
    /// commit checked out here, given the files as they were `then`. If not,
    /// this branch never had the memory's version: it is behind, or beside.
    fn since(&self, commit: &str, then: &HashMap<(&str, &str), File>) -> bool {
        let pins = |f| then.get(&(commit, f)).map_or(&[][..], |f: &File| &f.pins);
        let was = pins(self.was.file.as_str()).iter().find(|p| p.key == self.was.key);
        // The place it is in now had another version already then.
        let apart = |p: &Pin| p.name == self.was.name && !same(&self.was.said, &p.version);
        was.is_some_and(|p| !p.split && p.version != self.now)
            && (self.file == self.was.file || !pins(self.file).iter().any(apart))
    }
}

/// The files of a project as they are, as far as they are needed.
struct Now {
    files: HashMap<String, File>,
    /// By name: pins whose recorded key is gone, wherever they are.
    gone: HashMap<String, Vec<(String, Pin)>>,
}

impl Now {
    fn read<'a>(root: &Path, places: impl Iterator<Item = &'a Place> + Clone, left: &mut usize) -> Now {
        let names: BTreeSet<&str> = places.clone().map(|p| p.file.as_str()).filter(|f| readable(f)).collect();
        let names: Vec<&str> = names.into_iter().take(*left).collect();
        *left -= names.len();
        let files = names
            .into_par_iter()
            .filter_map(|f| Some((f.to_string(), read(root, f, &|_, _| true)?)))
            .collect();
        let mut now = Now { files, gone: HashMap::new() };
        let gone = places.filter(|p| now.files.contains_key(&p.file) && now.pin(p).is_none());
        let gone: HashSet<&str> = gone.map(|p| p.name.as_str()).collect();
        if !gone.is_empty() {
            for (f, p) in pins(root, |name, _| gone.contains(name)) {
                now.gone.entry(p.name.clone()).or_default().push((f, p));
            }
        }
        now
    }

    /// `p` as it is now: under its key, or its name elsewhere in the file.
    fn pin(&self, p: &Place) -> Option<&Pin> {
        let pins = &self.files.get(&p.file)?.pins;
        let mut named = pins.iter().filter(|x| x.name == p.name && alike(&x.key, &p.key));
        pins.iter()
            .find(|x| x.key == p.key && !x.split)
            .or_else(|| named.next().filter(|_| named.next().is_none()))
    }

    /// The version all of `places` now have instead of the one the memory
    /// says.
    fn moved<'a>(&'a self, places: &'a [Place]) -> Option<Moved<'a>> {
        let side = |f: &str| f.split('/').any(|d| SIDE_DIRS.iter().any(|(s, _)| d == *s));
        let mut found: Vec<(&Place, &str, &Pin)> = Vec::new();
        let mut read = 0;
        for p in places {
            if let Some(pin) = self.pin(p) {
                // A file still being written.
                if self.files[&p.file].open_end && p.held.starts_with(&pin.version) {
                    return None;
                }
                found.push((p, &p.file, pin));
                read += 1;
            } else if self.files.contains_key(&p.file) {
                let at = self.gone.get(&p.name).into_iter().flatten().filter(|(f, x)| {
                    alike(&x.key, &p.key) && is_ci(f) == is_ci(&p.file) && side(f) == side(&p.file)
                });
                let at: Vec<_> = at.map(|(f, x)| (p, f.as_str(), x)).collect();
                // In a place of its own, not in one the memory has anyway.
                read += usize::from(at.iter().any(|(_, f, _)| !places.iter().any(|p| p.file == *f)));
                found.extend(at);
            }
        }
        let (was, file, first) = *found.first()?;
        let mut new: Vec<&str> = first.version.split('.').collect();
        for (p, _, pin) in &found {
            // A minimum that was lowered still allows the old version.
            let lower = (pin.floor || p.least) && numbers(&pin.version) < numbers(&p.said);
            // They agree as far as the memory goes: 19.1 and 19.0 are 19.
            let both = new.iter().zip(pin.version.split('.')).take_while(|(a, b)| *a == b).count();
            let enough = p.said.split('.').count().min(numbers(&pin.version).len()).min(new.len());
            if same(&p.said, &pin.version) || lower || both < enough || !is_version(&p.held) {
                return None;
            }
            new.truncate(both);
        }
        let more: BTreeSet<&str> =
            found.iter().filter(|(p, f, _)| p.meant == was.meant && *f != file).map(|(_, f, _)| *f).collect();
        // If most of the places are gone, something else happened.
        (2 * read > places.len()).then(|| Moved {
            was,
            file,
            label: label(&first.key, &first.name),
            now: new.join("."),
            more: more.len(),
        })
    }
}

/// The files of `ask` where the histories of their commit and HEAD part: at
/// the commit itself if HEAD has it. What is not there is left out; None if
/// git took too long.
fn at_parting<'a>(
    root: &Path,
    ask: &BTreeSet<(&'a str, &'a str)>,
    left: &mut Limits,
) -> Option<HashMap<(&'a str, &'a str), File>> {
    let mut seen: HashMap<(&str, String), File> = HashMap::new();
    let texts = texts_at_parting(root, ask, left)?.texts;
    // Most commits have the same file.
    let file = |((c, f), t): ((&'a str, &'a str), String)| {
        let file = match seen.get(&(f, t.clone())) {
            Some(x) => x.clone(),
            None => {
                let x = parse(f, &t, &|_, _| true);
                seen.insert((f, t), x.clone());
                x
            }
        };
        ((c, f), file)
    };
    Some(texts.into_iter().map(file).collect())
}

/// Files as they were where the histories of their commit and HEAD part.
pub(crate) struct Then<'a> {
    pub(crate) texts: HashMap<(&'a str, &'a str), String>,
    /// The commits that HEAD does not have.
    pub(crate) beside: HashSet<&'a str>,
}

pub(crate) fn texts_at_parting<'a>(
    root: &Path,
    ask: &BTreeSet<(&'a str, &'a str)>,
    left: &mut Limits,
) -> Option<Then<'a>> {
    let commits: BTreeSet<&str> = ask.iter().map(|(c, _)| *c).collect();
    let list: String = commits.iter().map(|c| format!("{c}\n")).collect::<String>() + "^HEAD\n";
    // Nothing but commits on top of them since: no need to ask.
    let here = commits.iter().all(|c| stale::grew_from(root, c));
    let out =
        if here { vec![] } else { git(root, &["rev-list", "--ignore-missing", "--stdin"], list, left)?? };
    let out = String::from_utf8_lossy(&out).into_owned();
    let out: HashSet<&str> = out.lines().collect();
    let beside: HashSet<&str> = commits.iter().copied().filter(|c| out.contains(c)).collect();
    let mut base: HashMap<&str, String> = HashMap::new();
    for c in commits {
        let mut at = c.to_string();
        if beside.contains(c) {
            let b = git(root, &["merge-base", c, "HEAD"], String::new(), left)?;
            at = b.map_or("none".into(), |b| String::from_utf8_lossy(&b).trim().to_string());
        }
        base.insert(c, at);
    }
    let list = ask.iter().map(|(c, f)| format!("{}:{f}\n", base[c])).collect();
    let text = git(root, &["cat-file", "--batch"], list, left)??;
    let (mut rest, mut texts) = (&text[..], HashMap::new());
    for (c, f) in ask {
        // "<id> blob <size>", the content; or "<name> missing".
        let end = rest.iter().position(|b| *b == b'\n')?;
        let head = String::from_utf8_lossy(&rest[..end]).into_owned();
        rest = &rest[end + 1..];
        let Some(n) = head.split_once(" blob ").and_then(|(_, n)| n.parse::<usize>().ok()) else {
            continue;
        };
        let body = rest.get(..n)?;
        rest = rest.get(n + 1..)?;
        if n as u64 <= MAX_FILE {
            texts.insert((*c, *f), String::from_utf8_lossy(body).into_owned());
        }
    }
    Some(Then { texts, beside })
}

/// The most read of one call of git.
const MAX_OUT: u64 = 100 * 1024 * 1024;

/// What `git args` prints, given `input`: Some(None) if it fails, None if it
/// takes too long or prints too much. Then it is not tried again.
fn git(root: &Path, args: &[&str], input: String, left: &mut Limits) -> Option<Option<Vec<u8>>> {
    use std::io::{Read, Write};
    use std::process::{Command, Stdio};
    let (start, in_all) = (Instant::now(), std::mem::take(&mut left.git));
    if in_all.is_zero() {
        return None;
    }
    #[cfg(test)]
    ASKED.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let mut child = Command::new("git")
        .arg("-C")
        .arg(root)
        .args(args)
        // Nothing from the network for a partial clone, and no lock taken.
        .envs([("GIT_NO_LAZY_FETCH", "1"), ("GIT_OPTIONAL_LOCKS", "0"), ("GIT_TERMINAL_PROMPT", "0")])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .ok()?;
    let (out, mut to) = (child.stdout.take()?, child.stdin.take()?);
    std::thread::spawn(move || to.write_all(input.as_bytes()));
    let (send, got) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let mut s = Vec::new();
        let ok = out.take(MAX_OUT).read_to_end(&mut s).is_ok() && (s.len() as u64) < MAX_OUT;
        let _ = send.send(ok.then_some(s));
    });
    let printed = got.recv_timeout(left.call.min(in_all)).ok().flatten();
    if printed.is_none() {
        let _ = child.kill();
    }
    let done = child.wait().is_ok_and(|s| s.success());
    let printed = printed?;
    left.git = in_all.saturating_sub(start.elapsed());
    Some(done.then_some(printed))
}

/// What a mark calls a pin: `react`, `FROM node`, `node` for `NODE_VERSION`.
fn label(key: &str, name: &str) -> String {
    let from = ["FROM ", "image "].iter().find(|k| key.starts_with(*k)).unwrap_or(&"");
    // `docker/cli` is not docker.
    let own = if !image(key) && short(full(name)) { full(name) } else { leaf(name).0 };
    let own = if key.starts_with("ARG ") { own.to_lowercase() } else { own.to_string() };
    format!("{from}{own}")
}

/// Whether a name is too short to say something.
fn short(s: &str) -> bool {
    s.len() <= 24 && parts(s).len() <= 3
}

/// The path as a mark shows it: only the file's name if a folder's is long
/// enough to say something.
pub(crate) fn shown(file: &str) -> &str {
    let (dir, name) = file.rsplit_once('/').unwrap_or(("", file));
    if dir.split('/').count() <= 5 && dir.split('/').all(short) { file } else { name }
}

#[cfg(test)]
mod tests;
