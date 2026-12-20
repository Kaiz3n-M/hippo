//! Which facts from manifests a question can be about.
//!
//! A fact is an ordinary memory, and the reranker reads "which frontend
//! framework do we use?" as close to "The project is built on Django", "which
//! CI service runs our tests?" as close to "The project's tests run with
//! pytest", and "who is the product manager?" as close to "The project's
//! package manager is pnpm". The user never said any of these, so hippo holds
//! them to a stricter rule than memories: a fact is returned only when the
//! question asks about its kind of tool in so many words ("test runner",
//! "deploy", "install", "Node") or names a tool it is about. Specific words
//! win over generic ones: "which CI service runs our tests?" asks about CI,
//! not tests.

use super::KEY_PREFIX;
use crate::engine::Memory;
use crate::glossary;
use std::sync::atomic::{AtomicBool, Ordering};

/// Off in `hippo stack-eval --no-gate`, to measure what the rule changes.
pub static GATE: AtomicBool = AtomicBool::new(true);

const PMS: &[&str] = &["package-manager", "python-package-manager", "dependency-manager"];
const FRAMEWORKS: &[&str] = &["web-framework", "rust-web-framework"];
const DEPLOY: &[&str] = &["hosting", "serverless", "orchestration", "cloud"];
const VERSIONS: &[&str] = &[
    "node-version",
    "python-version",
    "ruby-version",
    "go-version",
    "rust-version",
    "java-version",
    "php-version",
];

/// Words of a question and the facts (key without the prefix) they ask about.
#[rustfmt::skip]
const SPECIFIC: &[(&[&str], &[&str])] = &[
    (&["package manager", "package managers", "install", "installs", "installing", "dependency", "dependencies",
       "lockfile", "lock file", "add a package", "virtualenv", "venv"], PMS),
    (&["build tool", "build system"], &["dependency-manager", "bundler", "monorepo"]),
    (&["web framework", "backend framework", "backend", "api framework", "http framework", "server framework",
       "http server", "web server"], FRAMEWORKS),
    (&["frontend", "front-end", "front end", "ui framework", "ui library", "client side", "client-side"],
     &["frontend", "components"]),
    (&["mobile", "ios", "android"], &["mobile"]),
    (&["desktop"], &["desktop"]),
    (&["test runner", "test framework", "testing framework", "unit test", "unit tests", "unit testing", "test suite",
       "run the tests", "run tests", "specs"], &["test-runner"]),
    (&["e2e", "end-to-end", "end to end", "browser test", "browser tests", "browser testing"], &["e2e"]),
    (&["orm", "object-relational", "database access", "db layer", "data layer", "query builder"], &["orm"]),
    (&["database", "databases", "db", "datastore", "data store", "sql", "persist", "persists", "persistence",
       "local data", "store data", "stores data", "store its"], &["database", "document-database", "orm"]),
    (&["cache", "caching", "cached", "key-value"], &["cache"]),
    (&["search engine", "full-text", "full text", "search"], &["search"]),
    (&["queue", "queues", "background job", "background jobs", "jobs", "job runner", "worker", "workers",
       "message broker", "broker", "events", "messaging", "task queue", "streaming", "tasks", "async tasks",
       "background tasks"], &["queue"]),
    (&["lint", "linter", "linters", "linting", "static analysis", "code style"], &["linter"]),
    (&["format", "formatter", "formatting", "formats", "code style"], &["formatter"]),
    (&["type checker", "type checking", "type check", "typecheck", "static types", "types"], &["type-checker"]),
    (&["css", "styling", "styles", "style"], &["css"]),
    (&["monorepo", "workspaces", "workspace"], &["monorepo"]),
    (&["bundler", "bundle", "bundles", "bundling", "frontend build", "assets", "dev server"], &["bundler"]),
    (&["ci", "continuous integration", "pipeline", "pipelines", "workflows", "workflow"], &["ci"]),
    (&["container", "containers", "containerised", "containerized", "image", "images", "compose"], &["container"]),
    (&["deploy", "deployed", "deploys", "deploying", "deployment", "deployments", "hosting", "hosted", "host",
       "hosts", "serverless", "edge"], DEPLOY),
    (&["kubernetes", "orchestration", "cluster"], &["orchestration"]),
    (&["infrastructure", "infra", "iac", "provision", "provisioning", "provisioned"], &["iac", "cloud"]),
    (&["cloud"], &["cloud", "hosting"]),
    (&["migration", "migrations", "schema changes", "migrate"], &["migrations", "orm"]),
    (&["api layer", "api style", "data fetching", "rpc"], &["api"]),
    (&["app server", "application server", "asgi", "wsgi"], &["app-server"]),
    (&["state management", "app state", "global state"], &["state"]),
    (&["validation", "validate", "validates", "validating", "schema", "schemas"], &["validation"]),
    (&["auth", "authentication", "login", "log in", "sign-in", "sign in", "signin", "sso", "identity", "oauth"],
     &["auth"]),
    (&["payment", "payments", "billing", "checkout", "subscriptions"], &["payments"]),
    (&["error tracking", "error reporting", "exceptions", "crash", "crashes", "crash reports"], &["error-tracking"]),
    (&["error handling", "error types"], &["error-handling"]),
    (&["monitoring", "metrics", "observability", "alerts", "dashboards"], &["monitoring"]),
    (&["analytics"], &["analytics"]),
    (&["async runtime", "async code", "concurrency", "executor"], &["async-runtime"]),
    (&["cli", "command-line", "command line", "flags", "arguments", "args", "subcommands"], &["cli-parser"]),
    (&["http client", "http requests", "http calls", "api calls"], &["http-client"]),
    (&["serialization", "serialize", "serializes", "deserialize", "json"], &["serialization"]),
    (&["logging", "logs", "logger", "log"], &["logging"]),
    (&["machine learning", "ml", "train", "training", "deep learning"], &["ml"]),
    (&["dataframe", "dataframes", "data processing", "tabular", "data analysis"], &["dataframes"]),
    (&["llm", "llms", "ai", "model provider", "completions"], &["llm", "llm-framework"]),
    (&["component", "components", "design system", "ui kit"], &["components"]),
    (&["git hooks", "pre-commit", "commit hooks"], &["git-hooks"]),
    (&["mock", "mocks", "mocking", "test doubles", "stub", "stubs"], &["mocking"]),
    (&["property-based", "property tests", "property testing", "fuzz", "fuzzing"], &["property-testing"]),
    (&["snapshot", "snapshots", "golden files"], &["snapshot-testing"]),
    (&["realtime", "real-time", "websocket", "websockets", "live updates"], &["realtime"]),
    (&["storage", "uploads", "object storage", "blob"], &["storage", "database"]),
    (&["email", "emails", "mail", "smtp"], &["mail"]),
    (&["release", "releases", "releasing", "changelog", "changelogs", "versioning", "publish", "publishing"],
     &["release"]),
    (&["language", "languages", "written in"], &["language"]),
    (&["node", "nodejs", "node.js", "nvm"], &["node-version"]),
    (&["python"], &["python-version", "python-package-manager"]),
    (&["ruby"], &["ruby-version"]),
    (&["go", "golang"], &["go-version"]),
    (&["rust", "toolchain", "rustc"], &["rust-version"]),
    (&["java", "jvm", "jdk"], &["java-version"]),
    (&["php"], &["php-version"]),
    (&["version", "versions", "runtime"], VERSIONS),
];

/// Words that count only when no specific one is there: "which CI service
/// runs our tests?" is about CI.
#[rustfmt::skip]
const GENERIC: &[(&[&str], &[&str])] = &[
    (&["test", "tests", "testing"], &["test-runner", "e2e"]),
    (&["framework", "frameworks", "built on", "built with", "server", "api"], &["web-framework", "rust-web-framework",
       "frontend", "app-server"]),
    (&["errors", "error"], &["error-tracking", "error-handling"]),
    (&["requests"], &["http-client"]),
];

/// Questions about the whole stack: every fact may answer.
const WHOLE: &[&str] = &["stack", "tech stack", "technologies"];

/// `query` lowercased with every run of other characters one space, padded.
fn padded(query: &str) -> String {
    let mut s = String::from(" ");
    for c in query.to_lowercase().chars() {
        if c.is_alphanumeric() || matches!(c, '-' | '.') {
            s.push(c);
        } else if !s.ends_with(' ') {
            s.push(' ');
        }
    }
    // "node.js?" and "deploy." end in a dot that is not part of the word.
    let s = s.replace(". ", " ").trim_end_matches('.').to_string();
    format!("{s} ")
}

fn says(q: &str, words: &[&str]) -> bool {
    words.iter().any(|w| q.contains(&format!(" {w} ")))
}

/// The facts (keys without the prefix) `query` asks about, or None when it
/// asks about the whole stack.
pub fn asked(query: &str) -> Option<Vec<&'static str>> {
    let q = padded(query);
    if says(&q, WHOLE) {
        return None;
    }
    let pick = |table: &[(&[&str], &'static [&'static str])]| -> Vec<&'static str> {
        table.iter().filter(|(w, _)| says(&q, w)).flat_map(|(_, s)| s.iter().copied()).collect()
    };
    let mut slots = pick(SPECIFIC);
    // "Which e2e testing framework?" is not about the unit test runner.
    if slots.contains(&"e2e") {
        slots.retain(|s| *s != "test-runner");
    }
    if slots.is_empty() {
        slots = pick(GENERIC);
    }
    Some(slots)
}

/// Whether `m` may answer `query`: always, unless it is a fact from the
/// manifests that the question does not ask about (see the module comment).
pub fn fits(query: &str, m: &Memory) -> bool {
    let Some(slot) = m.key.as_deref().and_then(|k| k.strip_prefix(KEY_PREFIX)) else { return true };
    if !GATE.load(Ordering::Relaxed) {
        return true;
    }
    let Some(slots) = asked(query) else { return true };
    if slots.contains(&slot) {
        return true;
    }
    // A tool of the fact that is also of a kind asked about: mypy is a linter
    // and a type checker.
    let in_fact = glossary::tools_in(&m.text);
    let kinds: Vec<usize> = slots.iter().filter_map(|s| super::slot_category(s)).collect();
    if in_fact.iter().any(|(c, _, _)| kinds.contains(c)) {
        return true;
    }
    // A tool the question names ("how do I run vitest in watch mode?"), when
    // the fact names it too; not a name that is itself a kind ("bundler").
    let q = padded(query);
    glossary::tools_in(query).iter().any(|(_, n, counts)| {
        *counts
            && q.contains(&format!(" {n} "))
            && in_fact.iter().any(|(_, f, _)| f == n)
            && !SPECIFIC.iter().chain(GENERIC).any(|(w, _)| w.contains(n))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fact(key: &str, text: &str) -> Memory {
        Memory {
            id: 1,
            text: text.into(),
            key: Some(format!("{KEY_PREFIX}{key}")),
            tags: vec![],
            created_at: 0,
        }
    }

    #[test]
    fn facts_answer_only_what_is_asked() {
        let tests = fact("test-runner", "The project's tests run with pytest (pyproject.toml).");
        assert!(fits("What test runner do we use?", &tests));
        assert!(fits("how do I run the unit tests?", &tests));
        assert!(fits("add a test for the date picker", &tests));
        assert!(!fits("Which CI service runs our tests?", &tests));
        assert!(!fits("Which end-to-end browser testing tool do we use?", &tests));
        let pm = fact(
            "package-manager",
            "The project's package manager is pnpm 9.1.0 (packageManager in package.json).",
        );
        assert!(fits("install lodash and use it in utils.ts", &pm));
        assert!(!fits("Who is the product manager for checkout?", &pm));
        assert!(fits("what's our tech stack?", &pm));
        let bundler = fact("dependency-manager", "The project manages dependencies with Bundler (Gemfile).");
        assert!(!fits("Which JavaScript bundler do we use?", &bundler));
        let web = fact("web-framework", "The project is built on Django 5 (pyproject.toml).");
        assert!(!fits("Which frontend framework do we use?", &web));
        assert!(fits("Which web framework is the API built on?", &web));
        assert!(fits("how do I add a django admin page?", &web));
        let lint = fact("linter", "The project's code is linted with Ruff and mypy (pyproject.toml).");
        assert!(fits("Which type checker do we use?", &lint));
        assert!(!fits("Which formatter do we use?", &lint));
        let tools = fact("dependency-manager", "The project manages dependencies with Cargo (Cargo.toml).");
        assert!(!fits("what's the release tooling, cargo-release or cargo-dist?", &tools));
        assert!(fits("which linter/formatter is configured?", &lint));
        let node = fact("node-version", "The project's Node version is 20 (.nvmrc).");
        assert!(fits("What Node version is the project on?", &node));
        assert!(fits("which node.js do I need?", &node));
        // Memories the user saved are never held to this.
        let mem = Memory { key: None, ..fact("x", "Who owns checkout? Dana.") };
        assert!(fits("anything at all", &mem));
    }
}
