//! What well-known developer tools *are*, so "which package manager do I
//! use?" finds "User prefers pnpm over npm".
//!
//! A question often names a category while the memory names only the tool,
//! and neither the embeddings nor the reranker reliably know that pnpm is a
//! package manager. LongMemEval's authors close that gap by having an LLM
//! write extra facts for every memory; hippo appends a short hint from this
//! static table instead. The hint is indexed, embedded and shown to the
//! reranker, never displayed.

/// Bump when the table changes: stored embeddings carry it and are rebuilt.
pub const VERSION: u32 = 2;

use std::collections::{HashMap, HashSet};
use std::sync::OnceLock;

#[rustfmt::skip]
const TABLE: &[(&str, &[&str])] = &[
    ("JavaScript package manager, dependencies, install packages", &["npm", "pnpm", "yarn", "bun"]),
    ("Python package manager, dependencies, virtualenv", &["pip", "pipx", "poetry", "uv", "conda", "pipenv", "hatch", "pdm"]),
    ("package manager, dependencies", &["cargo", "maven", "gradle", "composer", "bundler", "nuget", "homebrew", "brew", "apt", "go modules"]),
    ("code editor, IDE", &["vim", "neovim", "nvim", "emacs", "helix", "vscode", "vs code", "visual studio code", "intellij", "webstorm", "pycharm", "goland", "rustrover", "zed", "sublime text", "xcode", "android studio", "cursor"]),
    ("hosting platform, deployment, where the app is deployed", &["fly.io", "vercel", "netlify", "heroku", "render", "railway", "cloudflare pages", "github pages", "digitalocean", "linode", "hetzner", "app engine", "elastic beanstalk", "azure app service"]),
    ("cloud provider, infrastructure", &["aws", "gcp", "google cloud", "azure", "cloudflare"]),
    ("serverless functions, compute", &["lambda", "cloud functions", "cloudflare workers", "cloud run", "fargate"]),
    ("container orchestration, deployment, cluster", &["kubernetes", "k8s", "helm", "nomad", "docker swarm", "ecs", "eks", "gke", "aks", "openshift"]),
    ("containers, images", &["docker", "podman", "docker compose", "containerd"]),
    ("infrastructure as code, provisioning", &["terraform", "pulumi", "cloudformation", "ansible", "cdk", "opentofu", "chef", "puppet"]),
    ("CI, continuous integration, build pipeline, tests run on", &["github actions", "gitlab ci", "circleci", "jenkins", "travis", "buildkite", "teamcity", "azure pipelines", "bitbucket pipelines", "drone"]),
    ("relational database, SQL", &["postgres", "postgresql", "mysql", "mariadb", "sqlite", "sql server", "oracle", "cockroachdb", "aurora", "planetscale", "neon", "supabase"]),
    ("NoSQL database, document store", &["mongodb", "mongo", "dynamodb", "couchdb", "firestore", "cassandra", "cosmos db"]),
    ("cache, key-value store, in-memory store", &["redis", "memcached", "valkey", "keydb"]),
    ("search engine, full-text search", &["elasticsearch", "opensearch", "meilisearch", "typesense", "algolia", "solr"]),
    ("vector database, embeddings store", &["pinecone", "weaviate", "qdrant", "milvus", "chroma", "pgvector"]),
    ("data warehouse, analytics database", &["snowflake", "bigquery", "redshift", "databricks", "clickhouse", "duckdb"]),
    ("message queue, event streaming, background jobs", &["kafka", "rabbitmq", "sqs", "sns", "pubsub", "nats", "kinesis", "celery", "sidekiq", "bullmq", "temporal"]),
    ("ORM, database access layer", &["prisma", "drizzle", "typeorm", "sequelize", "sqlalchemy", "django orm", "activerecord", "hibernate", "diesel", "sqlx", "gorm", "entity framework"]),
    ("error tracking, crash reports, exceptions", &["sentry", "rollbar", "bugsnag", "honeybadger", "raygun"]),
    ("monitoring, observability, metrics, dashboards, alerts", &["datadog", "grafana", "prometheus", "new relic", "honeycomb", "dynatrace", "splunk", "cloudwatch", "opentelemetry", "elastic apm"]),
    ("logging, log aggregation, logs", &["loki", "papertrail", "logtail", "better stack", "logz.io", "fluentd", "logstash"]),
    ("on-call, incident paging, alerts", &["pagerduty", "opsgenie", "incident.io", "victorops"]),
    ("payments, billing, checkout", &["stripe", "paypal", "adyen", "braintree", "paddle", "square", "lemon squeezy", "chargebee", "recurly"]),
    ("authentication, login, identity provider, SSO", &["auth0", "okta", "clerk", "cognito", "keycloak", "firebase auth", "supabase auth", "workos", "nextauth", "auth.js", "passport"]),
    ("email sending, transactional email", &["sendgrid", "mailgun", "postmark", "ses", "resend", "mailchimp", "sparkpost"]),
    ("SMS, phone, messaging API", &["twilio", "vonage", "messagebird"]),
    ("feature flags, experiments, rollouts", &["launchdarkly", "unleash", "flagsmith", "growthbook", "split.io", "statsig", "configcat"]),
    ("product analytics, tracking, events", &["mixpanel", "amplitude", "segment", "posthog", "heap", "google analytics", "plausible", "fathom"]),
    ("object storage, file storage, uploads, CDN", &["s3", "r2", "gcs", "azure blob", "backblaze", "minio", "cloudinary", "uploadthing", "cloudfront", "fastly", "akamai"]),
    ("secrets management, credentials, environment variables", &["vault", "1password", "doppler", "infisical", "aws secrets manager", "sops", "dotenv"]),
    ("version control, code hosting, pull requests", &["github", "gitlab", "bitbucket", "gitea", "git"]),
    ("issue tracker, project management, tickets", &["jira", "linear", "asana", "trello", "clickup", "shortcut", "notion", "youtrack"]),
    ("team chat, communication", &["slack", "discord", "microsoft teams", "mattermost"]),
    ("documentation site, docs", &["docusaurus", "mkdocs", "sphinx", "gitbook", "mintlify", "readme.io", "storybook"]),
    ("testing framework, unit tests", &["jest", "vitest", "mocha", "pytest", "unittest", "rspec", "junit", "go test", "xunit", "phpunit"]),
    ("end-to-end tests, browser testing", &["playwright", "cypress", "selenium", "puppeteer", "webdriverio"]),
    ("linter, static analysis, code style", &["eslint", "biome", "ruff", "flake8", "pylint", "mypy", "clippy", "golangci-lint", "rubocop", "stylelint", "sonarqube"]),
    ("code formatter, formatting", &["prettier", "black", "rustfmt", "gofmt", "isort", "dprint"]),
    ("bundler, build tool", &["webpack", "vite", "esbuild", "rollup", "parcel", "turbopack", "tsup", "swc", "babel", "turborepo", "nx", "bazel", "make", "cmake"]),
    ("frontend framework, UI library", &["react", "vue", "angular", "svelte", "solid", "preact", "htmx", "alpine.js", "lit"]),
    ("web framework, full-stack framework", &["next.js", "nextjs", "nuxt", "sveltekit", "remix", "astro", "gatsby", "rails", "ruby on rails", "django", "flask", "fastapi", "express", "nestjs", "laravel", "spring boot", "phoenix", "axum", "actix", "gin", "hono", "koa"]),
    ("CSS framework, styling", &["tailwind", "tailwindcss", "bootstrap", "sass", "styled-components", "emotion", "chakra ui", "material ui", "mui", "shadcn"]),
    ("state management", &["redux", "zustand", "mobx", "pinia", "recoil", "jotai", "xstate"]),
    ("API style, data fetching", &["graphql", "rest", "grpc", "trpc", "apollo", "react query", "tanstack query", "swr", "openapi"]),
    ("programming language", &["rust", "python", "typescript", "javascript", "golang", "java", "kotlin", "swift", "ruby", "php", "elixir", "scala", "c#", "c++", "haskell", "zig"]),
    ("JavaScript runtime", &["node", "node.js", "nodejs", "deno"]),
    ("shell, terminal", &["zsh", "bash", "fish", "powershell", "iterm", "iterm2", "warp", "wezterm", "alacritty", "kitty", "ghostty", "tmux"]),
    ("operating system, OS", &["macos", "linux", "ubuntu", "debian", "fedora", "arch linux", "windows", "wsl", "nixos"]),
    ("AI coding assistant, LLM", &["claude", "claude code", "copilot", "github copilot", "chatgpt", "codex", "gemini", "aider", "windsurf"]),
    ("design tool, mockups", &["figma", "sketch", "penpot"]),
    ("mobile framework, app", &["react native", "flutter", "expo", "swiftui", "jetpack compose", "ionic", "capacitor"]),
    ("data pipeline orchestration, workflows, ETL", &["airflow", "dagster", "prefect", "dbt", "luigi", "argo workflows", "fivetran", "airbyte"]),
    ("dataframes, data processing", &["pandas", "polars", "spark", "pyspark", "dask", "numpy", "arrow"]),
    ("machine learning framework", &["pytorch", "tensorflow", "jax", "scikit-learn", "sklearn", "hugging face", "transformers", "keras"]),
    ("notebook, data exploration", &["jupyter", "colab", "observable", "hex", "marimo"]),
    ("API testing, HTTP client", &["postman", "insomnia", "bruno", "httpie", "curl"]),
    ("reverse proxy, web server, load balancer", &["nginx", "caddy", "traefik", "haproxy", "envoy", "apache"]),
    ("DNS, domains", &["route53", "route 53", "namecheap", "gandi", "cloudflare dns"]),
    ("runtime version manager, switch Node or Python versions", &["mise", "asdf", "nvm", "fnm", "volta", "pyenv", "rbenv", "rustup", "sdkman", "goenv"]),
    ("local container runtime, Docker Desktop alternative", &["orbstack", "colima", "rancher desktop", "docker desktop", "lima"]),
    ("container registry, image registry", &["ecr", "gcr", "artifact registry", "docker hub", "ghcr", "quay", "harbor"]),
    ("command-line argument parsing, CLI flags", &["clap", "structopt", "argh", "click", "typer", "argparse", "commander", "yargs", "cobra", "urfave/cli", "picocli"]),
    ("serialization, parsing config files, JSON", &["serde", "serde_json", "pydantic", "marshmallow", "zod", "yup", "valibot", "protobuf", "jackson"]),
    ("error handling, error types", &["anyhow", "thiserror", "eyre", "color-eyre", "snafu", "miette"]),
    ("logging library, tracing, log output", &["tracing", "tracing-subscriber", "env_logger", "log4j", "logback", "slf4j", "winston", "pino", "loguru", "structlog", "zap", "zerolog", "slog"]),
    ("async runtime, concurrency", &["tokio", "async-std", "smol", "asyncio", "trio", "gevent"]),
    ("HTTP client library, requests", &["reqwest", "ureq", "hyper", "requests", "httpx", "aiohttp", "axios", "ky", "got", "okhttp", "retrofit"]),
    ("benchmarking, performance measurement", &["criterion", "divan", "hyperfine", "pytest-benchmark", "benchmark.js", "tinybench", "jmh", "k6", "locust", "jmeter", "wrk"]),
    ("property-based testing, randomized inputs, fuzzing", &["proptest", "quickcheck", "hypothesis", "fast-check", "cargo-fuzz", "afl", "libfuzzer"]),
    ("snapshot testing, golden files", &["insta", "syrupy", "jest snapshots", "approvaltests"]),
    ("mocking, test doubles", &["mockall", "mockito", "unittest.mock", "sinon", "msw", "wiremock", "nock", "responses"]),
    ("test coverage, code coverage", &["codecov", "coveralls", "tarpaulin", "cargo-llvm-cov", "istanbul", "nyc", "coverage.py", "jacoco"]),
    ("terminal UI, interactive prompts", &["dialoguer", "inquire", "ratatui", "crossterm", "indicatif", "inquirer", "prompts", "rich", "textual", "questionary", "bubbletea", "ink"]),
    ("encryption, cryptography, protecting secrets", &["age", "gpg", "gnupg", "openssl", "libsodium", "ring", "rustls", "git-crypt", "kms", "bcrypt", "argon2"]),
    ("release tooling, packaging, distributing binaries", &["cargo-dist", "goreleaser", "semantic-release", "release-please", "changesets", "cargo-release", "fpm", "electron-builder", "pyinstaller", "twine"]),
    ("changelog generation", &["git-cliff", "conventional-changelog", "towncrier", "keep a changelog"]),
    ("git hooks, pre-commit checks", &["husky", "lefthook", "pre-commit", "lint-staged"]),
    ("type checker, static types", &["mypy", "pyright", "typescript", "flow", "sorbet"]),
    ("data quality, data validation, tests for datasets", &["great expectations", "soda", "pandera", "deequ", "elementary", "monte carlo"]),
    ("data ingestion, sync data from sources, ELT connectors", &["airbyte", "fivetran", "stitch", "meltano", "singer", "debezium", "hevo"]),
    ("BI tool, business dashboards, reporting", &["metabase", "looker", "tableau", "power bi", "superset", "mode", "redash", "lightdash", "hex", "sigma"]),
    ("CRM, sales and customer data", &["salesforce", "hubspot", "pipedrive", "zoho"]),
    ("customer support, help desk", &["zendesk", "intercom", "freshdesk", "front", "help scout"]),
    ("file formats for data, columnar storage", &["parquet", "avro", "orc", "delta lake", "iceberg", "hudi"]),
    ("serverless Redis, hosted cache", &["upstash", "elasticache", "momento"]),
    ("hosted Postgres, managed database", &["neon", "supabase", "rds", "cloud sql", "aiven", "crunchy bridge", "timescale"]),
    ("launcher, Spotlight replacement, productivity app", &["raycast", "alfred", "spotlight"]),
    ("notes app, knowledge base, personal wiki", &["obsidian", "logseq", "bear", "evernote", "roam", "apple notes", "confluence"]),
    ("shell prompt, terminal customization", &["starship", "oh my zsh", "powerlevel10k", "pure"]),
    ("dotfiles manager", &["chezmoi", "stow", "yadm", "dotbot"]),
    ("window manager, tiling", &["rectangle", "yabai", "aerospace", "amethyst", "i3", "sway", "hyprland"]),
    ("password manager, secrets vault", &["bitwarden", "keepass", "lastpass", "dashlane", "keychain"]),
    ("video calls, meetings", &["zoom", "google meet", "teams"]),
    ("calendar, scheduling", &["google calendar", "outlook", "calendly", "fantastical"]),
    ("music, focus", &["spotify", "apple music"]),
    ("browser", &["chrome", "firefox", "safari", "arc", "brave", "edge"]),
    ("diagramming, architecture diagrams", &["mermaid", "excalidraw", "draw.io", "plantuml", "lucidchart", "miro", "tldraw"]),
    ("API gateway, rate limiting", &["kong", "apigee", "tyk", "api gateway"]),
    ("service mesh", &["istio", "linkerd", "consul"]),
    ("GitOps, continuous delivery", &["argo cd", "argocd", "flux", "spinnaker", "octopus deploy"]),
    ("realtime, websockets, live updates", &["socket.io", "pusher", "ably", "liveblocks", "partykit"]),
    ("CMS, content management", &["contentful", "sanity", "strapi", "wordpress", "ghost", "payload", "prismic", "storyblok"]),
    ("e-commerce platform", &["shopify", "woocommerce", "magento", "bigcommerce", "medusa", "saleor"]),
    ("i18n, translations, localization", &["i18next", "react-intl", "lokalise", "crowdin", "phrase", "fluent", "gettext"]),
    ("image processing, media", &["sharp", "imagemagick", "ffmpeg", "imgix", "mux"]),
    ("PDF generation, documents", &["puppeteer", "wkhtmltopdf", "pdfkit", "react-pdf", "weasyprint", "typst", "latex"]),
    ("job scheduling, cron", &["cron", "crontab", "eventbridge", "cloud scheduler", "hangfire", "quartz", "rufus"]),
    ("LLM API, AI model provider", &["openai", "anthropic", "bedrock", "vertex ai", "ollama", "openrouter", "together ai", "groq", "mistral"]),
    ("LLM framework, agents, RAG", &["langchain", "llamaindex", "dspy", "haystack", "semantic kernel", "vercel ai sdk", "mcp"]),
    ("Rust web framework, HTTP server", &["axum", "actix-web", "rocket", "warp", "poem", "tower"]),
    ("database migrations, schema changes", &["flyway", "liquibase", "alembic", "goose", "dbmate", "atlas", "knex", "sqitch"]),
    ("web scraping, crawling", &["scrapy", "beautifulsoup", "playwright", "crawlee", "selenium"]),
    ("validation of forms, form library", &["react-hook-form", "formik", "final-form"]),
    ("routing, URLs", &["react router", "tanstack router", "vue router", "wouter"]),
    ("component library, design system", &["radix", "headless ui", "ant design", "mantine", "daisyui", "vuetify", "storybook"]),
    ("charts, data visualization", &["d3", "chart.js", "recharts", "echarts", "plotly", "matplotlib", "seaborn", "vega", "highcharts", "nivo", "observable plot"]),
    ("maps, geolocation", &["mapbox", "leaflet", "google maps", "openstreetmap", "postgis", "maplibre"]),
    ("streaming SQL, stream processing", &["flink", "ksqldb", "materialize", "risingwave", "spark streaming", "beam", "dataflow"]),
];

/// Tool names that are also everyday words: they count only when the
/// sentence is about software (another known tool, or a word like "deploy").
#[rustfmt::skip]
const AMBIGUOUS: &[&str] = &[
    "rust", "go", "swift", "ruby", "java", "spark", "render", "railway", "square", "linear", "notion",
    "vault", "warp", "kitty", "hex", "arrow", "lambda", "solid", "remix", "express", "flask", "phoenix",
    "gin", "emotion", "apache", "oracle", "chef", "puppet", "temporal", "segment", "heap", "chroma",
    "neon", "aurora", "bash", "fish", "make", "node", "git", "cursor", "claude", "gemini", "codex",
    "sketch", "expo", "lit", "hono", "koa", "drone", "nomad", "helm", "vite", "rest", "black", "sops",
    "nats", "ses", "r2", "s3", "ecs", "mui", "nx", "uv", "pdm", "hatch", "apt", "brew", "maven", "plausible",
    "fathom", "observable", "marimo", "bruno", "insomnia", "envoy", "caddy", "kinesis", "celery", "vue",
    "angular", "react", "svelte", "preact", "alpine.js", "polars", "dask", "keras", "colab", "zed",
    "helix", "emacs", "sentry", "datadog", "grafana", "honeycomb", "splunk", "segment", "heap",
    "n", "age", "ring", "insta", "tracing", "front", "mode", "sigma", "soda", "bear", "pure", "stow",
    "rectangle", "zoom", "teams", "outlook", "arc", "edge", "chrome", "safari", "brave", "flux", "phrase",
    "fluent", "sharp", "cron", "atlas", "goose", "poem", "tower", "warp", "rocket", "beam", "flink", "ink",
    "rich", "prompts", "textual", "click", "typer", "ky", "got", "pure", "mint", "kong", "consul", "ghost",
    "payload", "medusa", "keychain", "spotify", "ruff", "black", "hypothesis", "responses", "elementary",
    "monte carlo", "singer", "stitch", "hevo", "looker", "pipedrive", "intercom", "salesforce", "hubspot",
    "csv", "mcp", "flow", "pdfkit", "latex", "mux", "mapbox", "sway", "i3", "amethyst", "miro", "groq",
    "mistral", "anthropic", "openai", "together ai", "momento", "timescale", "spotlight", "alfred", "roam",
    "logseq", "obsidian", "raycast", "starship", "orbstack", "lima", "harbor", "quay", "smol", "trio",
    "hyper", "requests", "divan", "criterion", "openssl", "gpg", "kms", "fpm", "twine", "bcrypt", "argon2",
];

#[rustfmt::skip]
const SOFTWARE: &[&str] = &[
    "api", "app", "apps", "deploy", "deploys", "deployed", "deployment", "repo", "repository", "server",
    "servers", "build", "builds", "ci", "code", "codebase", "database", "db", "framework", "library",
    "package", "packages", "install", "config", "version", "project", "service", "services", "backend",
    "frontend", "endpoint", "cluster", "container", "script", "scripts", "test", "tests", "lint", "editor",
    "ide", "terminal", "shell", "branch", "commit", "release", "staging", "production", "prod", "dev",
    "query", "queries", "schema", "migration", "migrations", "compile", "compiler", "runtime", "sdk",
    "cli", "webhook", "webhooks", "logs", "errors", "monitoring", "uses", "written", "language", "stack",
];

/// Words of `text` as matched against the table: lower case, kept together
/// across `.`, `-`, `+` and `#` inside a word ("fly.io", "c++", "c#").
fn tokens(text: &str) -> Vec<String> {
    text.to_lowercase()
        .split(|c: char| !(c.is_alphanumeric() || matches!(c, '.' | '-' | '+' | '#')))
        .map(|w| w.trim_matches(|c: char| matches!(c, '.' | '-')).to_string())
        .filter(|w| !w.is_empty())
        .collect()
}

/// Whether a lowercase word is the name of a known tool ("pnpm", "uv"),
/// leaving out names that are also everyday words.
pub fn is_tool(word: &str) -> bool {
    !AMBIGUOUS.contains(&word) && TABLE.iter().any(|(_, names)| names.contains(&word))
}

/// "Sentry is error tracking, crash reports, exceptions." Plain sentences:
/// the reranker was trained on natural text, not tags.
fn hint(found: &[&str], category: &str) -> String {
    let names = match found {
        [one] => one.to_string(),
        [rest @ .., last] => format!("{} and {last}", rest.join(", ")),
        [] => String::new(),
    };
    format!("{names} {} {category}.", if found.len() == 1 { "is" } else { "are" })
}

struct Names {
    /// Where each name sits in the table: (category, position), in table order.
    at: HashMap<&'static str, Vec<(usize, usize)>>,
    /// First words of names: a run of words can only be a name if it starts with one.
    first: HashSet<&'static str>,
    /// The most words a name has.
    longest: usize,
}

fn names() -> &'static Names {
    static N: OnceLock<Names> = OnceLock::new();
    N.get_or_init(|| {
        let mut at: HashMap<&str, Vec<(usize, usize)>> = HashMap::new();
        for (c, (_, names)) in TABLE.iter().enumerate() {
            for (p, n) in names.iter().enumerate() {
                at.entry(n).or_default().push((c, p));
            }
        }
        let first = at.keys().filter_map(|n| n.split(' ').next()).collect();
        let longest = at.keys().map(|n| n.split(' ').count()).max().unwrap_or(1);
        Names { at, first, longest }
    })
}

/// `text` plus a hint per recognised tool, e.g.
/// "User prefers pnpm over npm [pnpm, npm: JavaScript package manager, ...]".
pub fn expand(text: &str) -> String {
    let toks = tokens(text);
    // A name is present when it equals a run of consecutive words. This runs
    // on every memory when an index is built, so it looks runs up in a map
    // rather than scanning the whole table.
    let names = names();
    let mut hits: Vec<(usize, usize, &str)> = Vec::new();
    let mut found_name = |run: &str| {
        if let Some((n, at)) = names.at.get_key_value(run) {
            hits.extend(at.iter().map(|&(c, p)| (c, p, *n)));
        }
    };
    for i in (0..toks.len()).filter(|&i| names.first.contains(toks[i].as_str())) {
        found_name(&toks[i]);
        for j in i + 2..=(i + names.longest).min(toks.len()) {
            found_name(&toks[i..j].join(" "));
        }
    }
    if hits.is_empty() {
        return text.to_string();
    }
    hits.sort_unstable();
    hits.dedup();
    let unambiguous_tool = hits.iter().any(|(_, _, n)| !AMBIGUOUS.contains(n));
    let software = unambiguous_tool || toks.iter().any(|t| SOFTWARE.contains(&t.as_str()));
    let mut hints: Vec<String> = Vec::new();
    for group in hits.chunk_by(|a, b| a.0 == b.0) {
        let found: Vec<&str> = group
            .iter()
            .map(|&(_, _, n)| n)
            .filter(|n| software && (*n != "rest" || text.contains("REST")) || !AMBIGUOUS.contains(n))
            .collect();
        if !found.is_empty() {
            hints.push(hint(&found, TABLE[group[0].0].0));
        }
    }
    if hints.is_empty() { text.to_string() } else { format!("{text} {}", hints.join(" ")) }
}

/// Verbs in a request that memories usually put in other words: "ship it to
/// production" is a deploy. Only rewrites queries (the prompt hook's extra
/// clauses); memories are indexed as written.
#[rustfmt::skip]
const QUERY_SYNONYMS: &[(&str, &str)] = &[
    ("ship", "deploy"), ("roll out", "deploy"), ("push to production", "deploy to production"),
    ("push to prod", "deploy to production"), ("go live", "deploy to production"),
];

/// `query` with the first of `QUERY_SYNONYMS` it contains replaced (whole
/// words, any case), or None.
pub fn rewrite_query(query: &str) -> Option<String> {
    let lower = query.to_lowercase();
    if lower.len() != query.len() {
        return None;
    }
    let boundary = |i: usize| lower[..i].chars().next_back().is_none_or(|c| !c.is_alphanumeric());
    for (from, to) in QUERY_SYNONYMS {
        let mut at = 0;
        while let Some(i) = lower[at..].find(from).map(|i| i + at) {
            let end = i + from.len();
            if boundary(i) && lower[end..].chars().next().is_none_or(|c| !c.is_alphanumeric()) {
                return Some(format!("{}{to}{}", &query[..i], &query[end..]));
            }
            at = end;
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hints_known_tools() {
        assert!(expand("User prefers pnpm over npm").contains("npm and pnpm are JavaScript package manager"));
        assert!(expand("The shop deploys to Fly.io from main").contains("fly.io is hosting platform"));
        assert!(expand("Errors go to Sentry.").contains("error tracking"));
        assert!(expand("Written in C++ and built with CMake").contains("c++ is programming language."));
    }

    /// The original scan over the whole table, kept as the reference.
    fn expand_by_scan(text: &str) -> String {
        let toks = tokens(text);
        let joined = format!(" {} ", toks.join(" "));
        let present = |n: &str| joined.contains(&format!(" {n} "));
        let unambiguous_tool =
            TABLE.iter().flat_map(|(_, names)| names.iter()).any(|n| !AMBIGUOUS.contains(n) && present(n));
        let software = unambiguous_tool || toks.iter().any(|t| SOFTWARE.contains(&t.as_str()));
        let mut hints: Vec<String> = Vec::new();
        for (category, names) in TABLE {
            let found: Vec<&str> = names
                .iter()
                .copied()
                .filter(|n| present(n))
                .filter(|n| software && (*n != "rest" || text.contains("REST")) || !AMBIGUOUS.contains(n))
                .collect();
            if !found.is_empty() {
                hints.push(hint(&found, category));
            }
        }
        if hints.is_empty() { text.to_string() } else { format!("{text} {}", hints.join(" ")) }
    }

    #[test]
    fn same_hints_as_a_full_scan() {
        let mut texts: Vec<String> = Vec::new();
        for f in ["eval/dataset.json", "eval/heldout_dataset.json"] {
            let v: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(f).unwrap()).unwrap();
            for m in v["memories"].as_array().unwrap() {
                texts.push(m["text"].as_str().unwrap().to_string());
            }
            for q in v["queries"].as_array().unwrap() {
                texts.push(q["q"].as_str().unwrap().to_string());
            }
        }
        if let Ok(extra) = std::env::var("HIPPO_GLOSSARY_CHECK") {
            let v: serde_json::Value =
                serde_json::from_str(&std::fs::read_to_string(extra).unwrap()).unwrap();
            for m in v["memories"].as_array().unwrap() {
                texts.push(m["text"].as_str().unwrap().to_string());
            }
        }
        texts.push(
            "Deployed with Visual Studio Code and GitHub Actions on Google Cloud, plus go modules".into(),
        );
        let mut hinted = 0;
        for t in &texts {
            let e = expand(t);
            assert_eq!(e, expand_by_scan(t), "{t}");
            hinted += usize::from(e != *t);
        }
        assert!(hinted > 50, "{hinted}");
    }

    #[test]
    fn leaves_other_text_alone() {
        assert_eq!(expand("We decided to ship on Fridays"), "We decided to ship on Fridays");
        assert_eq!(expand("Take a rest after lunch"), "Take a rest after lunch");
        assert_eq!(expand("The bash party is at Kim's"), "The bash party is at Kim's");
        assert_eq!(expand("Had a gin and tonic in Rust Valley"), "Had a gin and tonic in Rust Valley");
    }

    #[test]
    fn everyday_words_count_in_a_software_context() {
        assert!(
            expand("The API is written in Rust with Gin-style handlers")
                .contains("rust is programming language.")
        );
        assert!(expand("The worker uses Celery with Redis").contains("celery is message queue"));
        assert!(expand("Our REST API is documented with OpenAPI").contains("rest and openapi are API style"));
        assert!(!expand("We are the same age").contains("encryption"));
    }

    #[test]
    fn query_synonyms_replace_whole_words() {
        assert_eq!(
            rewrite_query("Ship the current version to production.").unwrap(),
            "deploy the current version to production."
        );
        assert_eq!(rewrite_query("can we roll out v2?").unwrap(), "can we deploy v2?");
        assert_eq!(rewrite_query("add shipping_cost to shipping.py"), None);
        assert_eq!(rewrite_query("fix the friendship graph"), None);
    }
}
