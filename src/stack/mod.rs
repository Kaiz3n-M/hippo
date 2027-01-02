//! What a repository's manifests say about its stack, kept as project facts.
//!
//! "Which test runner do we use?" is often asked before anyone saved the
//! answer, though package.json has had vitest all along. At session start
//! (and with `hippo-mem scan`), hippo reads the manifests of the repository
//! (package.json, lockfiles, pyproject.toml, Cargo.toml, go.mod, Gemfile,
//! composer.json, pom.xml, build.gradle, Dockerfile, compose files,
//! workflows, version files, framework configs, terraform) in its root and
//! in common monorepo places, and keeps at most `MAX_FACTS` sentences such as
//! "The project's tests run with Vitest (package.json)." Only tools the
//! glossary knows the category of make a fact, so the glossary hint
//! ("Vitest is a testing framework...") is what answers the category question.
//!
//! The facts are ordinary memories of the project namespace, with source
//! `manifest` and a key per slot (`manifest.test-runner`): recall, the
//! reranker, abstention and the staleness check treat them like any other,
//! a change in the manifests supersedes the old value under its key, and
//! the session brief shows them as one "Stack:" line instead of as notes.
//!
//! What the user said wins: a fact is kept out while a project memory that
//! is not from a manifest names a tool of the same kind as one in use
//! ("we're migrating to bun", "no, we use vitest, not jest") or replaces it.
//! Reading the manifests is cached by their sizes and times; between changes
//! a session start only reads the memories saved since the last one.

pub mod asks;
pub mod detect;
pub mod eval;

use crate::engine::Engine;
use crate::{glossary, secrets};
use anyhow::Result;
use detect::{Signal, Signals, Via};
use rusqlite::{OptionalExtension, params};
use std::collections::HashMap;
use std::path::Path;

/// The `source` of a fact.
pub const SOURCE: &str = "manifest";
/// Keys of facts start with this.
pub const KEY_PREFIX: &str = "manifest.";
/// Facts per repository, most useful first.
pub const MAX_FACTS: usize = 15;
/// Tools named per fact ("Vitest and Jest").
const MAX_TOOLS: usize = 3;
/// Bump when what is detected or how facts read changes: every cache misses once.
const LOGIC: u64 = 1;
/// The longest Stack line the brief shows.
pub const LINE_CHARS: usize = 220;

/// Whether manifests are read: `HIPPO_NO_MANIFEST=1` turns it off.
pub fn enabled() -> bool {
    !std::env::var("HIPPO_NO_MANIFEST")
        .is_ok_and(|v| matches!(v.trim().to_lowercase().as_str(), "1" | "true" | "yes" | "on"))
}

/// Kinds of tool a fact is about, most useful first: (key, the glossary
/// category it takes tools from, the sentence, whether the Stack line shows
/// versions).
#[rustfmt::skip]
const SLOTS: &[(&str, &str, &str, bool)] = &[
    ("package-manager", "a JavaScript package manager", "The project's package manager is {}.", true),
    ("python-package-manager", "a Python package manager", "The project manages Python dependencies with {}.", false),
    ("dependency-manager", "a package manager that installs", "The project manages dependencies with {}.", false),
    ("web-framework", "a web framework", "The project is built on {}.", true),
    ("frontend", "a frontend framework", "The project's UI is built with {}.", true),
    ("mobile", "a mobile app framework", "The project's mobile app is built with {}.", true),
    ("desktop", "a desktop app framework", "The project's desktop app is built with {}.", true),
    ("test-runner", "a testing framework", "The project's tests run with {}.", false),
    ("e2e", "an end-to-end testing tool", "The project's end-to-end (e2e) tests run with {}.", false),
    ("orm", "an ORM", "The project accesses its database through {}.", false),
    ("database", "a relational SQL database", "The project's database is {}.", true),
    ("document-database", "a NoSQL database", "The project stores documents in {}.", true),
    ("cache", "a cache, an in-memory", "The project caches with {}.", true),
    ("search", "a search engine", "The project's search runs on {}.", false),
    ("queue", "a message queue", "The project runs background jobs and messaging with {}.", false),
    ("payments", "a payments provider", "The project takes payments through {}.", false),
    ("auth", "an authentication provider", "The project's authentication uses {}.", false),
    ("error-tracking", "an error tracking service", "The project reports errors to {}.", false),
    ("linter", "a linter", "The project's code is linted with {}.", false),
    ("formatter", "a code formatter", "The project's code is formatted with {}.", false),
    ("type-checker", "a type checker", "The project checks types with {}.", false),
    ("css", "a CSS framework", "The project styles its UI with {}.", false),
    ("monorepo", "a monorepo build system", "The project is a monorepo managed with {}.", false),
    ("bundler", "a bundler", "The project's build uses {}.", false),
    ("ci", "a CI service", "The project's CI runs on {}.", false),
    ("container", "a container tool", "The project runs in containers with {}.", false),
    ("hosting", "a hosting platform", "The project is deployed to {}.", false),
    ("serverless", "a serverless functions platform", "The project is deployed to {}.", false),
    ("orchestration", "a container orchestration platform", "The project is deployed with {}.", false),
    ("iac", "an infrastructure as code tool", "The project's infrastructure is managed with {}.", false),
    ("cloud", "a cloud provider", "The project's infrastructure runs on {}.", false),
    ("migrations", "a database migration tool", "The project's database migrations use {}.", false),
    ("api", "an API style", "The project's API layer uses {}.", false),
    ("rust-web-framework", "a Rust web framework", "The project's HTTP server is built with {}.", false),
    ("app-server", "an application server", "The project's app is served by {}.", false),
    ("state", "a state management library", "The project manages app state with {}.", false),
    ("validation", "a schema validation library", "The project validates data with {}.", false),
    ("monitoring", "a monitoring and observability tool", "The project is monitored with {}.", false),
    ("analytics", "a product analytics tool", "The project tracks product analytics with {}.", false),
    ("async-runtime", "an async runtime", "The project's async code runs on {}.", false),
    ("cli-parser", "a command-line argument parser", "The project parses command-line flags with {}.", false),
    ("http-client", "an HTTP client library", "The project makes HTTP requests with {}.", false),
    ("serialization", "a serialization library", "The project serializes data with {}.", false),
    ("error-handling", "an error handling library", "The project handles errors with {}.", false),
    ("logging", "a logging library", "The project logs with {}.", false),
    ("ml", "a machine learning framework", "The project trains models with {}.", false),
    ("dataframes", "a dataframe library", "The project processes data with {}.", false),
    ("llm", "an LLM API", "The project calls {}.", false),
    ("llm-framework", "an LLM framework", "The project's LLM features use {}.", false),
    ("components", "a component library", "The project's UI components come from {}.", false),
    ("git-hooks", "a git hooks tool", "The project's git hooks run with {}.", false),
    ("mocking", "a mocking library", "The project's tests mock with {}.", false),
    ("property-testing", "a property-based testing", "The project's property tests use {}.", false),
    ("snapshot-testing", "a snapshot testing tool", "The project's snapshot tests use {}.", false),
    ("realtime", "a realtime service", "The project's realtime updates use {}.", false),
    ("storage", "object storage", "The project stores files in {}.", false),
    ("mail", "a local mail catcher", "The project catches local email with {}.", false),
    ("release", "a release tool", "The project releases with {}.", false),
];

/// Runtimes a version fact is about: (runtime, as named, glossary name).
const RUNTIMES: &[(&str, &str, &str)] = &[
    ("node", "Node", "node"),
    ("python", "Python", "python"),
    ("ruby", "Ruby", "ruby"),
    ("go", "Go", "golang"),
    ("rust", "Rust", "rust"),
    ("java", "Java", "java"),
    ("php", "PHP", "php"),
];

/// Where version facts and the language fact rank among the slots: after
/// the package managers.
const RUNTIME_RANK: usize = 3;

/// How a tool is written in a fact, when not as the glossary lists it.
#[rustfmt::skip]
const DISPLAY: &[(&str, &str)] = &[
    ("next.js", "Next.js"), ("react", "React"), ("vue", "Vue"), ("svelte", "Svelte"), ("sveltekit", "SvelteKit"),
    ("nuxt", "Nuxt"), ("astro", "Astro"), ("remix", "Remix"), ("nestjs", "NestJS"), ("express", "Express"),
    ("fastify", "Fastify"), ("hono", "Hono"), ("django", "Django"), ("flask", "Flask"), ("fastapi", "FastAPI"),
    ("rails", "Rails"), ("laravel", "Laravel"), ("symfony", "Symfony"), ("spring boot", "Spring Boot"),
    ("prisma", "Prisma"), ("drizzle", "Drizzle"), ("typeorm", "TypeORM"), ("sqlalchemy", "SQLAlchemy"),
    ("postgres", "Postgres"), ("mysql", "MySQL"), ("mariadb", "MariaDB"), ("redis", "Redis"), ("mongodb", "MongoDB"),
    ("sqlite", "SQLite"), ("tailwindcss", "Tailwind CSS"), ("eslint", "ESLint"), ("prettier", "Prettier"),
    ("biome", "Biome"), ("ruff", "Ruff"), ("black", "Black"), ("typescript", "TypeScript"),
    ("github actions", "GitHub Actions"), ("gitlab ci", "GitLab CI"), ("circleci", "CircleCI"), ("jenkins", "Jenkins"),
    ("docker", "Docker"), ("docker compose", "Docker Compose"), ("terraform", "Terraform"), ("aws", "AWS"),
    ("google cloud", "Google Cloud"), ("azure", "Azure"), ("cloudflare", "Cloudflare"), ("vitest", "Vitest"),
    ("jest", "Jest"), ("mocha", "Mocha"), ("playwright", "Playwright"), ("cypress", "Cypress"), ("rspec", "RSpec"),
    ("junit", "JUnit"), ("phpunit", "PHPUnit"), ("turborepo", "Turborepo"), ("nx", "Nx"), ("lerna", "Lerna"),
    ("vite", "Vite"), ("storybook", "Storybook"), ("zod", "Zod"), ("stripe", "Stripe"), ("sentry", "Sentry"),
    ("celery", "Celery"), ("sidekiq", "Sidekiq"), ("tokio", "Tokio"), ("gin", "Gin"), ("gorm", "GORM"),
    ("kafka", "Kafka"), ("rabbitmq", "RabbitMQ"), ("elasticsearch", "Elasticsearch"), ("hibernate", "Hibernate"),
    ("flyway", "Flyway"), ("gradle", "Gradle"), ("maven", "Maven"), ("cargo", "Cargo"), ("composer", "Composer"),
    ("bundler", "Bundler"), ("rubocop", "RuboCop"), ("pydantic", "Pydantic"), ("pytorch", "PyTorch"),
    ("angular", "Angular"), ("helm", "Helm"), ("fly.io", "Fly.io"), ("vercel", "Vercel"), ("netlify", "Netlify"),
    ("render", "Render"), ("alembic", "Alembic"), ("uvicorn", "Uvicorn"), ("gunicorn", "Gunicorn"), ("puma", "Puma"),
    ("husky", "Husky"), ("pnpm workspaces", "pnpm workspaces"), ("yarn workspaces", "Yarn workspaces"),
    ("cargo workspaces", "Cargo workspaces"), ("go modules", "Go modules"), ("minio", "MinIO"),
    ("mailpit", "Mailpit"), ("tanstack query", "TanStack Query"), ("trpc", "tRPC"), ("graphql", "GraphQL"),
    ("redux", "Redux"), ("zustand", "Zustand"), ("clerk", "Clerk"), ("nextauth", "NextAuth"), ("auth0", "Auth0"),
    ("socket.io", "Socket.IO"), ("react testing library", "React Testing Library"), ("material ui", "Material UI"), ("chakra ui", "Chakra UI"), ("supabase", "Supabase"),
    ("mongoose", "Mongoose"), ("sequelize", "Sequelize"), ("knex", "Knex"), ("kysely", "Kysely"),
    ("bullmq", "BullMQ"), ("electron", "Electron"), ("expo", "Expo"), ("react native", "React Native"),
    ("livewire", "Livewire"), ("hotwire", "Hotwire"), ("liquibase", "Liquibase"), ("mockito", "Mockito"),
    ("jackson", "Jackson"), ("opentelemetry", "OpenTelemetry"), ("posthog", "PostHog"), ("langchain", "LangChain"),
    ("openai", "OpenAI"), ("anthropic", "Anthropic"), ("cloudflare workers", "Cloudflare Workers"),
    ("serverless framework", "Serverless Framework"), ("pulumi", "Pulumi"), ("deno", "Deno"),
];

fn display(tool: &str) -> String {
    DISPLAY.iter().find(|(k, _)| *k == tool).map_or_else(|| tool.to_string(), |(_, v)| v.to_string())
}

/// One fact: the memory's key and text, the short label the Stack line
/// shows, its place among the facts, and what a user memory has to name to
/// keep it out (see `kept_out_by`).
#[derive(Debug, Clone, PartialEq)]
pub struct Fact {
    pub key: String,
    pub text: String,
    pub label: String,
    pub rank: usize,
    pub cats: Vec<usize>,
    /// A language or runtime version: kept out only by a memory that names
    /// the tool with a version or a change ("moving to Python 3.13"), not by
    /// every memory that mentions Python.
    pub broad: bool,
}

fn slot_cats() -> &'static Vec<Option<usize>> {
    static C: std::sync::OnceLock<Vec<Option<usize>>> = std::sync::OnceLock::new();
    C.get_or_init(|| SLOTS.iter().map(|(_, c, _, _)| glossary::category_index(c)).collect())
}

/// The glossary category of a slot (by key without the prefix): a version
/// slot's runtime, or the languages.
pub fn slot_category(key: &str) -> Option<usize> {
    if let Some(i) = SLOTS.iter().position(|(k, ..)| *k == key) {
        return slot_cats()[i];
    }
    let rt = key.strip_suffix("-version");
    match rt.and_then(|rt| RUNTIMES.iter().find(|(r, ..)| *r == rt)) {
        Some((_, _, g)) => glossary::categories_of(g).first().copied(),
        None if key == "language" => glossary::category_index("a programming language"),
        None => None,
    }
}

/// The slot a tool goes in: the first, in `SLOTS` order, of its categories.
fn slot_of(tool: &str) -> Option<usize> {
    let cats = glossary::categories_of(tool);
    slot_cats().iter().position(|c| c.is_some_and(|c| cats.contains(&c)))
}

fn list(items: &[String]) -> String {
    match items {
        [] => String::new(),
        [one] => one.clone(),
        [rest @ .., last] => format!("{} and {last}", rest.join(", ")),
    }
}

/// Where a fact says it was read from.
fn evidence(s: &Signal) -> String {
    match s.via {
        Via::Field => format!("packageManager in {}", s.file),
        _ => s.file.clone(),
    }
}

/// Categories of services a dependency only connects to (a database, a
/// queue, a cloud): its version is the client's.
static SERVICES: std::sync::LazyLock<Vec<usize>> = std::sync::LazyLock::new(|| {
    [
        "a relational SQL database",
        "a NoSQL database",
        "a cache, an in-memory",
        "a search engine",
        "a message queue",
        "a cloud provider",
        "object storage",
    ]
    .iter()
    .filter_map(|c| glossary::category_index(c))
    .collect()
});

/// The facts the signals of a survey make, best first, at most `MAX_FACTS`.
pub fn facts(sig: &Signals) -> Vec<Fact> {
    let js_pm = ["npm", "pnpm", "yarn", "bun"];
    let field = sig.tools.iter().any(|s| s.via == Via::Field);
    let pm: Option<&str> = sig
        .tools
        .iter()
        .find(|s| js_pm.contains(&s.tool) && (s.via == Via::Field || (!field && s.via == Via::File)))
        .map(|s| s.tool);
    let mut by_slot: HashMap<usize, Vec<Signal>> = HashMap::new();
    for s in &sig.tools {
        let mut s = s.clone();
        if s.via == Via::Dep && glossary::categories_of(s.tool).iter().any(|c| SERVICES.contains(c)) {
            // "pg" 8 is a driver's version, not Postgres's.
            s.version = None;
        }
        if s.tool == detect::WORKSPACES {
            // A `workspaces` field: yarn or npm workspaces (pnpm has its own file).
            match pm.and_then(|p| glossary::known(&format!("{p} workspaces"))) {
                Some(t) => s.tool = t,
                None => continue,
            }
        }
        let slot = if js_pm.contains(&s.tool) {
            // A package manager is the one packageManager names, else the
            // lockfiles; "npm" in a script or "bun" as a runtime is not.
            let counts = if field { s.via == Via::Field } else { s.via == Via::File };
            if !counts {
                continue;
            }
            Some(0)
        } else if s.tool == "typescript" {
            None
        } else {
            slot_of(s.tool)
        };
        let Some(slot) = slot else { continue };
        let v = by_slot.entry(slot).or_default();
        match v.iter_mut().find(|x| x.tool == s.tool) {
            Some(x) if x.version.is_none() && s.version.is_some() => x.version = s.version.clone(),
            Some(_) => {}
            None => v.push(s),
        }
    }
    let mut out: Vec<Fact> = Vec::new();
    for (slot, signals) in by_slot {
        let (key, cat, say, versions) = SLOTS[slot];
        let shown: Vec<&Signal> = signals.iter().take(MAX_TOOLS).collect();
        // Versions where they tell something: "pnpm 9.1.0", "Next.js 14", "Postgres 16".
        let named = |s: &Signal| match &s.version {
            Some(v) if versions => format!("{} {v}", display(s.tool)),
            _ => display(s.tool),
        };
        let one_file = shown.iter().all(|s| evidence(s) == evidence(shown[0]));
        let body = if one_file {
            format!("{} ({})", list(&shown.iter().map(|s| named(s)).collect::<Vec<_>>()), evidence(shown[0]))
        } else {
            list(&shown.iter().map(|s| format!("{} ({})", named(s), evidence(s))).collect::<Vec<_>>())
        };
        let label = shown.iter().map(|s| named(s)).collect::<Vec<_>>().join(" + ");
        let rank = if slot < RUNTIME_RANK { slot } else { slot + RUNTIMES.len() + 1 };
        out.push(Fact {
            key: format!("{KEY_PREFIX}{key}"),
            text: say.replace("{}", &body),
            label,
            rank,
            cats: glossary::category_index(cat).into_iter().collect(),
            broad: false,
        });
    }
    for (i, (rt, name, gname)) in RUNTIMES.iter().enumerate() {
        let Some(v) = sig.versions.iter().filter(|v| v.runtime == *rt).min_by_key(|v| v.strength) else {
            continue;
        };
        out.push(Fact {
            key: format!("{KEY_PREFIX}{rt}-version"),
            text: format!("The project's {name} version is {} ({}).", v.version, v.file),
            label: format!("{name} {}", v.version),
            rank: RUNTIME_RANK + i,
            cats: glossary::categories_of(gname),
            broad: true,
        });
    }
    let mut langs: Vec<&str> = sig.languages.clone();
    if langs.contains(&"TypeScript") {
        langs.retain(|l| *l != "JavaScript");
    }
    if !langs.is_empty() {
        let names: Vec<String> = langs.iter().map(|l| l.to_string()).collect();
        out.push(Fact {
            key: format!("{KEY_PREFIX}language"),
            text: format!("The project is written in {}.", list(&names)),
            label: langs.join(" + "),
            rank: RUNTIME_RANK + RUNTIMES.len(),
            cats: glossary::category_index("a programming language").into_iter().collect(),
            broad: true,
        });
    }
    // Text read from files: never keep one that looks like a credential.
    out.retain(|f| secrets::find(&f.text).is_empty() && secrets::find(&f.label).is_empty());
    out.sort_by_key(|f| f.rank);
    out.truncate(MAX_FACTS);
    out
}

/// The facts of the repository at `root`, read now (no cache).
pub fn detect(root: &Path) -> Vec<Fact> {
    facts(&detect::signals(&detect::survey(root)))
}

/// Words of a memory that say what the project uses or is moving to.
#[rustfmt::skip]
const USAGE: &[&str] = &[
    "use", "uses", "using", "used", "migrate", "migrating", "migrated", "migration", "moving", "moved", "move",
    "switch", "switching", "switched", "replace", "replacing", "replaced", "adopt", "adopting", "adopted", "drop",
    "dropping", "dropped", "deprecated", "prefer", "prefers", "instead", "not", "now", "runs", "run", "upgrade",
    "upgrading", "upgraded",
];

/// Changes.
#[rustfmt::skip]
const CHANGE: &[&str] = &[
    "migrate", "migrating", "migrated", "moving", "moved", "switch", "switching", "switched", "upgrade", "upgrading",
    "upgraded",
];

/// What says a tool is on its way out.
#[rustfmt::skip]
const DROP: &[&str] = &[
    "drop", "dropping", "dropped", "replace", "replacing", "replaced", "instead", "not", "legacy", "deprecated",
    "removed", "removing",
];

/// Whether a memory the user (or the agent) saved speaks for the kind of
/// tool `fact` is about, so the fact must give way: it names a tool of that
/// kind and says something about using it.
pub fn kept_out_by(fact: &Fact, text: &str) -> bool {
    let lower = text.to_lowercase();
    let words: Vec<&str> = lower.split(|c: char| !(c.is_alphanumeric() || c == '\'')).collect();
    let has = |l: &[&str]| words.iter().any(|w| l.contains(w));
    if !(has(USAGE) || crate::brief::standing(text) > 0.0) {
        return false;
    }
    let tools = glossary::tools_in(text);
    let facts = fact.text.to_lowercase();
    if !fact.broad {
        // Another tool of the kind ("no, we use vitest, not jest"), or the
        // same one with a change ("we switched from black"); "always run
        // pnpm lint" agrees with the fact.
        let rival = tools.iter().any(|(c, n, _)| fact.cats.contains(c) && !facts.contains(n));
        let same = tools.iter().any(|(c, n, _)| fact.cats.contains(c) && facts.contains(n));
        return rival || (same && (has(CHANGE) || has(DROP)));
    }
    // A runtime or language: only a memory about that one, with a version
    // or a change ("we're moving to bun" says nothing about Node's version).
    let same = tools.iter().any(|(c, n, _)| fact.cats.contains(c) && facts.contains(n));
    same && (has(CHANGE) || text.chars().any(|c| c.is_ascii_digit()))
}

const SCHEMA: &str = "
CREATE TABLE IF NOT EXISTS manifest_scan (
    namespace   TEXT PRIMARY KEY,
    fingerprint INTEGER NOT NULL,
    seen        INTEGER NOT NULL
);
CREATE TABLE IF NOT EXISTS manifest_facts (
    namespace TEXT NOT NULL,
    key       TEXT NOT NULL,
    label     TEXT NOT NULL,
    rank      INTEGER NOT NULL,
    cats      TEXT NOT NULL,
    broad     INTEGER NOT NULL,
    text      TEXT NOT NULL,
    kept_out  INTEGER,
    PRIMARY KEY (namespace, key)
);
";

/// What a refresh did, for `hippo-mem scan`.
#[derive(Debug, Default)]
pub struct Report {
    /// Every fact the manifests make, with the memory a user memory kept it out by.
    pub facts: Vec<(Fact, Option<i64>)>,
    pub added: usize,
    pub updated: usize,
    pub removed: usize,
    /// The manifests had not changed: only new memories were checked.
    pub cached: bool,
}

fn stored(engine: &Engine, ns: &str) -> Result<Vec<(Fact, Option<i64>)>> {
    let mut s = engine.conn().prepare(
        "SELECT key, text, label, rank, cats, broad, kept_out FROM manifest_facts WHERE namespace = ?1 ORDER BY rank",
    )?;
    let rows = s.query_map([ns], |r| {
        let cats: String = r.get(4)?;
        Ok((
            Fact {
                key: r.get(0)?,
                text: r.get(1)?,
                label: r.get(2)?,
                rank: r.get::<_, i64>(3)? as usize,
                cats: cats.split(',').filter_map(|c| c.parse().ok()).collect(),
                broad: r.get(5)?,
            },
            r.get(6)?,
        ))
    })?;
    Ok(rows.collect::<rusqlite::Result<_>>()?)
}

/// A fact that hippo made, here or in the store it was imported from (`settle`
/// says which of those are). What the user saved under such a key is theirs.
pub(crate) const MADE: &str = "(source = 'manifest' OR source = 'import' AND source_there = 'manifest')";

/// Imported by a hippo that did not keep where a memory came from: a fact only
/// if both its key and its text are as hippo writes them.
fn settle(engine: &Engine, ns: &str) -> Result<()> {
    let rows: Vec<(i64, String, String)> = {
        let mut q = engine.conn().prepare_cached(
            "SELECT id, key, text FROM memories WHERE namespace = ?1 AND source = 'import'
             AND source_there IS NULL AND substr(key, 1, 9) = 'manifest.'",
        )?;
        q.query_map([ns], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))?.collect::<rusqlite::Result<_>>()?
    };
    for (id, key, text) in rows {
        let from = if as_written(&key, &text) { SOURCE } else { "" };
        engine
            .conn()
            .prepare_cached("UPDATE memories SET source_there = ?1 WHERE id = ?2")?
            .execute(params![from, id])?;
    }
    Ok(())
}

/// Whether hippo writes `text` under `key`, to the letter: the sentence of the
/// key, tools that it knows, each list of them with the file it is from.
fn as_written(key: &str, text: &str) -> bool {
    use regex::Regex;
    use std::sync::LazyLock;
    static LISTS: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"^(.+?) \((?:packageManager in )?([^()\s]+)\)(?:, | and |$)").expect("a pattern")
    });
    static VERSION: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"^(?:\d[\w.+-]*|LTS(?: \(\w+\))?) \([^()\s]+\)$").expect("a pattern"));
    let Some(key) = key.strip_prefix(KEY_PREFIX) else { return false };
    let names = |s: &str| -> Vec<String> {
        s.split(", ").flat_map(|p| p.split(" and ")).map(str::to_string).collect()
    };
    if key == "language" {
        let body = text.strip_prefix("The project is written in ").and_then(|t| t.strip_suffix('.'));
        return body.is_some_and(|b| {
            let v = names(b);
            v.iter().all(|l| detect::LANGUAGES.contains(&l.as_str())) && list(&v) == b
        });
    }
    if let Some((_, name, _)) = RUNTIMES.iter().find(|(rt, ..)| key.strip_suffix("-version") == Some(rt)) {
        let body =
            text.strip_prefix(&format!("The project's {name} version is ")).and_then(|t| t.strip_suffix('.'));
        return body.is_some_and(|b| VERSION.is_match(b));
    }
    let Some((_, _, say, _)) = SLOTS.iter().find(|(k, ..)| *k == key) else { return false };
    let (before, after) = say.split_once("{}").expect("a sentence with a place for the tools");
    let Some(mut rest) = text.strip_prefix(before).and_then(|t| t.strip_suffix(after)) else { return false };
    let tool = |s: &str| {
        let is = |n: &str| DISPLAY.iter().any(|(_, d)| *d == n) || glossary::known(n) == Some(n);
        is(s) || s.rsplit_once(' ').is_some_and(|(n, v)| v.starts_with(|c: char| c.is_ascii_digit()) && is(n))
    };
    if rest.is_empty() {
        return false;
    }
    while !rest.is_empty() {
        let Some(c) = LISTS.captures(rest) else { return false };
        if !names(&c[1]).iter().all(|n| tool(n)) {
            return false;
        }
        rest = &rest[c[0].len()..];
    }
    true
}

fn live_text(engine: &Engine, ns: &str, key: &str) -> Result<Option<String>> {
    Ok(engine
        .conn()
        .query_row(
            "SELECT text FROM memories WHERE namespace = ?1 AND key = ?2 AND +superseded_by IS NULL",
            params![ns, key],
            |r| r.get(0),
        )
        .optional()?)
}

/// A live memory, not from a manifest, that replaced the fact under `key`
/// (an agent's `remember(..., replaces: id)`).
fn replaced_by(engine: &Engine, ns: &str, key: &str) -> Result<Option<i64>> {
    let mut q = engine.conn().prepare_cached(
        "SELECT n.id, n.source = 'manifest' OR n.source = 'import' AND n.source_there = 'manifest'
         FROM memories o JOIN memories n ON n.id = o.superseded_by
         WHERE o.namespace = ?1 AND o.key = ?2 AND n.superseded_by IS NULL AND (n.key IS NULL OR n.key != ?2)
         ORDER BY n.id DESC",
    )?;
    let mut rows = q.query(params![ns, key])?;
    while let Some(r) = rows.next()? {
        if r.get::<_, Option<bool>>(1)? != Some(true) {
            return Ok(Some(r.get(0)?));
        }
    }
    Ok(None)
}

/// The live, lasting memory under `key` that is no fact: the user's own.
fn theirs(engine: &Engine, ns: &str, key: &str) -> Result<Option<i64>> {
    let q = format!(
        "SELECT id FROM memories WHERE namespace = ?1 AND key = ?2 AND +superseded_by IS NULL
         AND expires_at IS NULL AND NOT coalesce({MADE}, 0) ORDER BY id DESC"
    );
    Ok(engine.conn().prepare_cached(&q)?.query_row(params![ns, key], |r| r.get(0)).optional()?)
}

/// Live, lasting memories of `ns` not from a manifest, newer than `after`.
fn user_memories(engine: &Engine, ns: &str, after: i64) -> Result<Vec<(i64, String)>> {
    let mut s = engine.conn().prepare(&format!(
        "SELECT id, text FROM memories WHERE id > ?1 AND namespace = ?2 AND superseded_by IS NULL
           AND NOT coalesce({MADE}, 0) AND expires_at IS NULL AND NOT {} ORDER BY id",
        // `pnpm publish` in a release's steps says nothing about the choice of tool.
        crate::playbook::SQL
    ))?;
    let rows = s.query_map(params![after, ns], |r| Ok((r.get(0)?, r.get(1)?)))?;
    Ok(rows.collect::<rusqlite::Result<_>>()?)
}

fn newest_id(engine: &Engine) -> Result<i64> {
    Ok(engine.conn().query_row("SELECT coalesce(max(id), 0) FROM memories", [], |r| r.get(0))?)
}

/// Store `fact` under its key unless it says the same already.
fn upsert(engine: &mut Engine, ns: &str, fact: &Fact) -> Result<Option<bool>> {
    let old = live_text(engine, ns, &fact.key)?;
    if old.as_deref() == Some(fact.text.as_str()) {
        return Ok(None);
    }
    let was = std::mem::replace(&mut engine.source, SOURCE);
    let r = engine.remember(ns, &fact.text, Some(&fact.key), &[], None);
    engine.source = was;
    if crate::never::or_none(r)?.is_none() {
        return Ok(None);
    }
    Ok(Some(old.is_some()))
}

fn save_fact(engine: &Engine, ns: &str, f: &Fact, kept_out: Option<i64>) -> Result<()> {
    let cats: Vec<String> = f.cats.iter().map(|c| c.to_string()).collect();
    engine.conn().execute(
        "INSERT OR REPLACE INTO manifest_facts (namespace, key, label, rank, cats, broad, text, kept_out)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
        params![ns, f.key, f.label, f.rank as i64, cats.join(","), f.broad, f.text, kept_out],
    )?;
    Ok(())
}

/// Delete the fact under `key` and its older values. A memory that `tidy`
/// merged into it is no fact of the manifests, and is there again.
fn drop_fact(engine: &mut Engine, ns: &str, key: &str) -> Result<usize> {
    let ids: Vec<i64> = {
        let q =
            format!("SELECT id FROM memories WHERE namespace = ?1 AND key = ?2 AND {MADE} ORDER BY id DESC");
        let mut q = engine.conn().prepare_cached(&q)?;
        q.query_map(params![ns, key], |r| r.get(0))?.collect::<rusqlite::Result<_>>()?
    };
    if ids.is_empty() {
        return Ok(0);
    }
    engine.forget_alone(&ids, |b| b.key.as_deref() == Some(key) && b.source.as_deref() == Some(SOURCE))
}

/// Bring the facts of `ns` in line with the manifests of the repository at
/// `root`. Cheap when nothing changed (a directory listing per folder
/// scanned and a `stat` per manifest); `force` reads them anyway.
pub fn refresh(engine: &mut Engine, ns: &str, root: &Path, force: bool) -> Result<Report> {
    engine.conn().execute_batch(SCHEMA)?;
    if !enabled() {
        clear(engine, ns)?;
        return Ok(Report::default());
    }
    settle(engine, ns)?;
    let survey = detect::survey(root);
    let fp = detect::fingerprint(&survey, LOGIC);
    let state: Option<(i64, i64)> = engine
        .conn()
        .query_row("SELECT fingerprint, seen FROM manifest_scan WHERE namespace = ?1", [ns], |r| {
            Ok((r.get(0)?, r.get(1)?))
        })
        .optional()?;
    let mut report = Report::default();
    // An import brings the facts of another day, or of another project.
    let brought = |seen: i64| {
        let q = format!(
            "SELECT 1 FROM memories WHERE id > ?1 AND namespace = ?2 AND source = 'import' AND {MADE}"
        );
        engine.conn().prepare_cached(&q)?.exists(params![seen, ns])
    };
    let brought = state.map(|(_, seen)| brought(seen)).transpose()?.unwrap_or(false);
    // What the user said instead of a fact was deleted: the fact holds again.
    let gone =
        "SELECT 1 FROM manifest_facts WHERE namespace = ?1 AND kept_out NOT IN (SELECT id FROM memories)";
    let brought = brought || engine.conn().prepare_cached(gone)?.exists([ns])?;
    match state {
        Some((old, seen)) if old == fp && !force && !brought => {
            report.cached = true;
            if newest_id(engine)? > seen {
                // Only what was saved since: does it speak for a fact in use?
                let new = user_memories(engine, ns, seen)?;
                for (f, kept) in stored(engine, ns)? {
                    if kept.is_some() {
                        continue;
                    }
                    if let Some((id, _)) = new.iter().find(|(_, t)| kept_out_by(&f, t)) {
                        report.removed += drop_fact(engine, ns, &f.key)?.min(1);
                        save_fact(engine, ns, &f, Some(*id))?;
                    }
                }
                set_state(engine, ns, fp)?;
            }
            report.facts = stored(engine, ns)?;
            return Ok(report);
        }
        _ => {}
    }
    let facts = facts(&detect::signals(&survey));
    report.facts = apply(engine, ns, &facts, &mut report)?;
    set_state(engine, ns, fp)?;
    Ok(report)
}

/// Store `facts` as the facts of `ns`: each one kept out by a user memory
/// is removed, the others upserted, and facts no longer made are forgotten.
fn apply(
    engine: &mut Engine,
    ns: &str,
    facts: &[Fact],
    report: &mut Report,
) -> Result<Vec<(Fact, Option<i64>)>> {
    let users = user_memories(engine, ns, 0)?;
    let mut out = Vec::new();
    for f in facts {
        let kept = match replaced_by(engine, ns, &f.key)?.or(theirs(engine, ns, &f.key)?) {
            Some(id) => Some(id),
            None => users.iter().find(|(_, t)| kept_out_by(f, t)).map(|(id, _)| *id),
        };
        if kept.is_some() {
            if live_text(engine, ns, &f.key)?.is_some() && theirs(engine, ns, &f.key)?.is_none() {
                drop_fact(engine, ns, &f.key)?;
                report.removed += 1;
            }
        } else {
            match upsert(engine, ns, f)? {
                Some(true) => report.updated += 1,
                Some(false) => report.added += 1,
                None => {}
            }
        }
        save_fact(engine, ns, f, kept)?;
        out.push((f.clone(), kept));
    }
    let mut there: Vec<String> = stored(engine, ns)?.into_iter().map(|(f, _)| f.key).collect();
    {
        let q = format!(
            "SELECT DISTINCT key FROM memories WHERE namespace = ?1 AND source = 'import' AND {MADE}"
        );
        let mut q = engine.conn().prepare_cached(&q)?;
        let more = q.query_map([ns], |r| r.get(0))?.collect::<rusqlite::Result<Vec<String>>>()?;
        there.extend(more.into_iter().filter(|k| !there.contains(k)).collect::<Vec<_>>());
    }
    for key in there {
        if !facts.iter().any(|f| f.key == key) {
            if drop_fact(engine, ns, &key)? > 0 {
                report.removed += 1;
            }
            engine
                .conn()
                .execute("DELETE FROM manifest_facts WHERE namespace = ?1 AND key = ?2", params![ns, key])?;
        }
    }
    Ok(out)
}

fn set_state(engine: &Engine, ns: &str, fp: i64) -> Result<()> {
    let seen = newest_id(engine)?;
    engine.conn().execute(
        "INSERT OR REPLACE INTO manifest_scan (namespace, fingerprint, seen) VALUES (?1, ?2, ?3)",
        params![ns, fp, seen],
    )?;
    Ok(())
}

/// Forget every fact of `ns` (the off switch).
pub fn clear(engine: &mut Engine, ns: &str) -> Result<usize> {
    engine.conn().execute_batch(SCHEMA)?;
    let keys: Vec<String> = stored(engine, ns)?.into_iter().map(|(f, _)| f.key).collect();
    let mut n = 0;
    for k in keys {
        n += drop_fact(engine, ns, &k)?.min(1);
    }
    engine.conn().execute("DELETE FROM manifest_facts WHERE namespace = ?1", [ns])?;
    engine.conn().execute("DELETE FROM manifest_scan WHERE namespace = ?1", [ns])?;
    Ok(n)
}

/// Whether a memory is a fact from the manifests (by its key).
pub fn is_fact(key: Option<&str>) -> bool {
    key.is_some_and(|k| k.starts_with(KEY_PREFIX))
}

/// "Stack (from the repository's manifests): pnpm 9.1.0, Node 20, ...":
/// the labels of the live facts of `ns`, best first, within `LINE_CHARS`.
pub fn line(engine: &Engine, ns: &str) -> Option<String> {
    let mut s = engine
        .conn()
        .prepare(
            "SELECT f.label FROM manifest_facts f
             JOIN memories m ON m.namespace = f.namespace AND m.key = f.key AND m.superseded_by IS NULL
             WHERE f.namespace = ?1 AND f.kept_out IS NULL ORDER BY f.rank",
        )
        .ok()?;
    let labels: Vec<String> = s.query_map([ns], |r| r.get(0)).ok()?.collect::<rusqlite::Result<_>>().ok()?;
    let mut line = String::from("Stack (from the repository's manifests):");
    let mut any = false;
    for l in labels {
        let sep = if any { ", " } else { " " };
        if line.len() + sep.len() + l.len() > LINE_CHARS {
            break;
        }
        line.push_str(sep);
        line.push_str(&l);
        any = true;
    }
    any.then_some(line)
}

/// `hippo-mem scan`: refresh the facts of the project and say what they are.
pub fn print_report(r: &Report, ns: &str) {
    if r.facts.is_empty() {
        println!("no stack facts from manifests for {}", crate::shell::told(ns));
        return;
    }
    println!(
        "stack facts from the manifests of {} ({} added, {} updated, {} removed):",
        crate::shell::told(ns),
        r.added,
        r.updated,
        r.removed
    );
    for (f, kept) in &r.facts {
        match kept {
            Some(id) => println!("  - {} (kept out: #{id} says otherwise)", f.text),
            None => println!("  {} [{}]", f.text, f.key),
        }
    }
}

#[cfg(test)]
mod tests;
