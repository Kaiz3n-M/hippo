//! Reading manifests: which files are looked at (`survey`), and what each
//! says the project uses (`signals`). Only files named here are read; never
//! `.env` files, `.npmrc` or anything that holds credentials, and from
//! Dockerfiles and compose files only image names.

use crate::glossary;
use regex::Regex;
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

/// Folders whose subfolders are workspace packages (`apps/web`).
const CONTAINERS: &[&str] =
    &["apps", "packages", "services", "libs", "crates", "modules", "projects", "tools"];
/// Folders that are a part of the project themselves.
#[rustfmt::skip]
const PARTS: &[&str] = &[
    "backend", "frontend", "web", "api", "server", "client", "app", "site", "infra", "infrastructure",
    "terraform", "deploy",
];
/// Subfolders taken from one container, and folders scanned in all.
const PER_CONTAINER: usize = 24;
const MAX_DIRS: usize = 64;
/// Larger files are not read (a generated file, not a manifest).
const MAX_BYTES: u64 = 512 * 1024;

/// Files read for what they hold.
#[rustfmt::skip]
const READ: &[&str] = &[
    "package.json", "pyproject.toml", "Pipfile", "Cargo.toml", "go.mod", "Gemfile", "composer.json", "pom.xml",
    "build.gradle", "build.gradle.kts", ".tool-versions", ".nvmrc", ".node-version", ".python-version",
    ".ruby-version", ".java-version", "rust-toolchain", "rust-toolchain.toml", "mise.toml", ".mise.toml",
    "docker-compose.yml", "docker-compose.yaml", "compose.yml", "compose.yaml", "Dockerfile",
];

/// Files whose presence says enough: (name or prefix ending in '.', tool).
#[rustfmt::skip]
const PRESENT: &[(&str, &str)] = &[
    ("pnpm-lock.yaml", "pnpm"), ("package-lock.json", "npm"), ("npm-shrinkwrap.json", "npm"), ("yarn.lock", "yarn"),
    ("bun.lockb", "bun"), ("bun.lock", "bun"), ("uv.lock", "uv"), ("poetry.lock", "poetry"), ("Pipfile.lock", "pipenv"),
    ("pdm.lock", "pdm"), ("Gemfile.lock", "bundler"), ("composer.lock", "composer"), ("go.sum", "go modules"),
    ("tsconfig.json", "typescript"), ("next.config.", "next.js"), ("vite.config.", "vite"), ("vitest.config.", "vitest"),
    ("vitest.workspace.", "vitest"), ("jest.config.", "jest"), ("playwright.config.", "playwright"),
    ("cypress.config.", "cypress"), ("cypress.json", "cypress"), ("tailwind.config.", "tailwindcss"),
    ("svelte.config.", "svelte"), ("nuxt.config.", "nuxt"), ("astro.config.", "astro"), ("remix.config.", "remix"),
    ("webpack.config.", "webpack"), ("rollup.config.", "rollup"), ("eslint.config.", "eslint"), (".eslintrc", "eslint"),
    (".prettierrc", "prettier"), ("prettier.config.", "prettier"), ("biome.json", "biome"), ("biome.jsonc", "biome"),
    ("turbo.json", "turborepo"), ("nx.json", "nx"), ("lerna.json", "lerna"), ("pnpm-workspace.yaml", "pnpm workspaces"),
    ("angular.json", "angular"), ("drizzle.config.", "drizzle"), ("ruff.toml", "ruff"), (".ruff.toml", "ruff"),
    ("pytest.ini", "pytest"), ("conftest.py", "pytest"), ("tox.ini", "tox"), ("noxfile.py", "nox"), ("mypy.ini", "mypy"),
    (".mypy.ini", "mypy"), (".flake8", "flake8"), (".pre-commit-config.yaml", "pre-commit"), (".rubocop.yml", "rubocop"),
    (".rspec", "rspec"), ("phpunit.xml", "phpunit"), ("phpunit.xml.dist", "phpunit"), ("fly.toml", "fly.io"),
    ("vercel.json", "vercel"), ("netlify.toml", "netlify"), ("render.yaml", "render"), ("wrangler.toml", "cloudflare workers"),
    ("wrangler.jsonc", "cloudflare workers"), ("Chart.yaml", "helm"), ("Pulumi.yaml", "pulumi"),
    ("serverless.yml", "serverless framework"), (".golangci.yml", "golangci-lint"), (".golangci.yaml", "golangci-lint"),
    ("rustfmt.toml", "rustfmt"), (".rustfmt.toml", "rustfmt"), ("clippy.toml", "clippy"), ("deno.json", "deno"),
    ("deno.jsonc", "deno"), (".gitlab-ci.yml", "gitlab ci"), ("Jenkinsfile", "jenkins"),
    ("azure-pipelines.yml", "azure pipelines"), ("bitbucket-pipelines.yml", "bitbucket pipelines"),
];

/// Folders whose presence says enough: (path from the folder scanned, tool).
#[rustfmt::skip]
const PRESENT_DIRS: &[(&str, &str)] = &[
    (".github/workflows", "github actions"), (".circleci", "circleci"), (".husky", "husky"),
    (".storybook", "storybook"), ("prisma", "prisma"),
];

/// A manifest file found: its path from the root, and what changes when it does.
#[derive(Debug, Clone, Hash)]
pub struct Found {
    pub rel: String,
    pub len: u64,
    pub mtime: u128,
}

/// The manifests of a repository: what `signals` reads, and what the cache
/// compares (`fingerprint`).
#[derive(Debug, Default)]
pub struct Survey {
    pub root: PathBuf,
    pub files: Vec<Found>,
}

/// Whether a file name is one hippo may read or count. `.env` files never are.
fn wanted(name: &str) -> bool {
    if name.starts_with(".env") || name.ends_with(".pem") || name.ends_with(".key") || name == ".npmrc" {
        return false;
    }
    READ.contains(&name)
        || name.ends_with(".tf")
        || PRESENT.iter().any(|(p, _)| if p.ends_with('.') { name.starts_with(p) } else { name == *p })
        || (name.starts_with("requirements") && name.ends_with(".txt"))
        || name.starts_with("Dockerfile")
}

fn skip_dir(name: &str) -> bool {
    name.starts_with('.') || matches!(name, "node_modules" | "target" | "dist" | "build" | "vendor" | "venv")
}

fn subdirs(dir: &Path) -> Vec<String> {
    let mut v: Vec<String> = std::fs::read_dir(dir)
        .map(|rd| {
            rd.flatten()
                .filter(|e| e.file_type().is_ok_and(|t| t.is_dir()))
                .map(|e| e.file_name().to_string_lossy().into_owned())
                .filter(|n| !skip_dir(n))
                .collect()
        })
        .unwrap_or_default();
    v.sort();
    v
}

/// The folders scanned: the root, common monorepo places and their packages.
fn dirs(root: &Path) -> Vec<String> {
    let mut out = vec![String::new()];
    let top = subdirs(root);
    for d in &top {
        if CONTAINERS.contains(&d.as_str()) {
            for s in subdirs(&root.join(d)).into_iter().take(PER_CONTAINER) {
                out.push(format!("{d}/{s}"));
            }
        } else if PARTS.contains(&d.as_str()) {
            out.push(d.clone());
        }
    }
    out.truncate(MAX_DIRS);
    out
}

fn found(root: &Path, rel: String) -> Option<Found> {
    let m = std::fs::metadata(root.join(&rel)).ok()?;
    let mtime = m.modified().ok()?.duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0);
    Some(Found { rel, len: m.len(), mtime })
}

/// Every manifest file of the repository at `root`: a directory listing per
/// folder scanned and a `stat` per file found, nothing read.
pub fn survey(root: &Path) -> Survey {
    let mut files: Vec<Found> = Vec::new();
    for d in dirs(root) {
        let dir = root.join(&d);
        let join = |n: &str| if d.is_empty() { n.to_string() } else { format!("{d}/{n}") };
        let Ok(rd) = std::fs::read_dir(&dir) else { continue };
        let mut names: Vec<String> = rd
            .flatten()
            .filter(|e| e.file_type().is_ok_and(|t| t.is_file()))
            .map(|e| e.file_name().to_string_lossy().into_owned())
            .filter(|n| wanted(n))
            .collect();
        names.sort();
        files.extend(names.into_iter().filter_map(|n| found(root, join(&n))));
        for (sub, _) in PRESENT_DIRS {
            if let Some(f) = found(root, join(sub)) {
                files.push(Found { len: 0, ..f });
            }
        }
        // Workflows are listed, not read: their names say when one is added.
        if let Ok(rd) = std::fs::read_dir(dir.join(".github/workflows")) {
            let mut w: Vec<String> = rd
                .flatten()
                .map(|e| e.file_name().to_string_lossy().into_owned())
                .filter(|n| n.ends_with(".yml") || n.ends_with(".yaml"))
                .collect();
            w.sort();
            files.extend(w.into_iter().filter_map(|n| found(root, join(&format!(".github/workflows/{n}")))));
        }
        if let Some(f) = found(root, join("prisma/schema.prisma")) {
            files.push(f);
        }
    }
    Survey { root: root.to_path_buf(), files }
}

/// What the cache compares: every manifest's path, size and time.
pub fn fingerprint(s: &Survey, salt: u64) -> i64 {
    let mut h = DefaultHasher::new();
    salt.hash(&mut h);
    s.files.hash(&mut h);
    h.finish() as i64
}

/// How a manifest names a tool, for what the fact says it was read from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Via {
    /// `packageManager` in package.json.
    Field,
    /// A lockfile or a config file.
    File,
    Dep,
    /// An image in a compose file or Dockerfile.
    Image,
}

/// One thing a manifest says: `tool` (as the glossary spells it, or a
/// runtime such as "node") is used, maybe at `version`, as `file` shows.
#[derive(Debug, Clone)]
pub struct Signal {
    pub tool: &'static str,
    pub version: Option<String>,
    pub file: String,
    pub via: Via,
}

/// A runtime version: ("node", "20", ".nvmrc"). Earlier sources win.
#[derive(Debug, Clone)]
pub struct Version {
    pub runtime: &'static str,
    pub version: String,
    pub file: String,
    /// Lower is more direct: a version file beats a Dockerfile's base image.
    pub strength: u8,
}

#[derive(Debug, Default)]
pub struct Signals {
    pub tools: Vec<Signal>,
    pub versions: Vec<Version>,
    /// Languages the manifests show, as named in facts ("TypeScript").
    pub languages: Vec<&'static str>,
}

/// Names the glossary would misfile for a dependency, or that say nothing
/// about the project's stack (PostCSS comes with Tailwind; dotenv is no
/// secrets manager).
const SKIP: &[&str] =
    &["postcss", "autoprefixer", "babel", "dotenv", "rest", "git", "github", "node", "ent", "h2"];

#[rustfmt::skip]
const JS: &[(&str, &str)] = &[
    ("next", "next.js"), ("@playwright/test", "playwright"), ("@prisma/client", "prisma"), ("drizzle-orm", "drizzle"),
    ("drizzle-kit", "drizzle"), ("@sveltejs/kit", "sveltekit"), ("@remix-run/react", "remix"), ("@remix-run/node", "remix"),
    ("@biomejs/biome", "biome"), ("turbo", "turborepo"), ("@tanstack/react-query", "tanstack query"),
    ("@tanstack/vue-query", "tanstack query"), ("@reduxjs/toolkit", "redux"), ("react-redux", "redux"),
    ("next-auth", "nextauth"), ("@auth/core", "auth.js"), ("@supabase/supabase-js", "supabase"), ("pg", "postgres"),
    ("postgres", "postgres"), ("mysql2", "mysql"), ("ioredis", "redis"), ("better-sqlite3", "sqlite"),
    ("react-native", "react native"), ("@mui/material", "material ui"), ("@chakra-ui/react", "chakra ui"),
    ("@headlessui/react", "headless ui"), ("@stripe/stripe-js", "stripe"), ("kafkajs", "kafka"), ("amqplib", "rabbitmq"),
    ("socket.io-client", "socket.io"), ("@changesets/cli", "changesets"), ("@testing-library/react", "react testing library"),
    ("react-router-dom", "react router"), ("react-router", "react router"), ("@tanstack/react-router", "tanstack router"),
    ("@hapi/hapi", "hapi"), ("@mikro-orm/core", "mikro-orm"), ("posthog-js", "posthog"), ("posthog-node", "posthog"),
    ("vue-router", "vue router"), ("@aws-sdk", "aws"), ("aws-sdk", "aws"), ("@google-cloud", "google cloud"),
    ("@azure", "azure"), ("@opentelemetry", "opentelemetry"), ("solid-js", "solid"), ("@nestjs", "nestjs"),
];

#[rustfmt::skip]
const PY: &[(&str, &str)] = &[
    ("torch", "pytorch"), ("psycopg", "postgres"), ("psycopg2", "postgres"), ("psycopg2-binary", "postgres"),
    ("asyncpg", "postgres"), ("pymysql", "mysql"), ("mysqlclient", "mysql"), ("pymongo", "mongodb"), ("motor", "mongodb"),
    ("boto3", "aws"), ("botocore", "aws"), ("sentry-sdk", "sentry"), ("djangorestframework", "django rest framework"),
    ("factory-boy", "factory boy"), ("scikit-learn", "scikit-learn"), ("opentelemetry-api", "opentelemetry"),
];

#[rustfmt::skip]
const RUBY: &[(&str, &str)] = &[
    ("rspec-rails", "rspec"), ("pg", "postgres"), ("mysql2", "mysql"), ("sqlite3", "sqlite"),
    ("factory_bot_rails", "factory bot"), ("factory_bot", "factory bot"), ("sentry-ruby", "sentry"),
    ("sentry-rails", "sentry"), ("rubocop-rails", "rubocop"), ("tailwindcss-rails", "tailwindcss"),
    ("solid_queue", "solid queue"), ("activerecord", "activerecord"),
];

#[rustfmt::skip]
const GO: &[(&str, &str)] = &[
    ("github.com/jackc/pgx", "postgres"), ("github.com/lib/pq", "postgres"), ("github.com/redis/go-redis", "redis"),
    ("github.com/go-redis/redis", "redis"), ("github.com/aws/aws-sdk-go-v2", "aws"), ("github.com/aws/aws-sdk-go", "aws"),
    ("github.com/golang-migrate/migrate", "golang-migrate"), ("go.mongodb.org/mongo-driver", "mongodb"),
    ("github.com/segmentio/kafka-go", "kafka"), ("github.com/rabbitmq/amqp091-go", "rabbitmq"),
    ("github.com/getsentry/sentry-go", "sentry"), ("github.com/99designs/gqlgen", "gqlgen"),
];

#[rustfmt::skip]
const PHP: &[(&str, &str)] = &[
    ("laravel/framework", "laravel"), ("symfony/framework-bundle", "symfony"), ("phpunit/phpunit", "phpunit"),
    ("livewire/livewire", "livewire"), ("predis/predis", "redis"), ("stripe/stripe-php", "stripe"),
    ("sentry/sentry-laravel", "sentry"), ("sentry/sentry-symfony", "sentry"), ("friendsofphp/php-cs-fixer", "php-cs-fixer"),
    ("phpstan/phpstan", "phpstan"), ("larastan/larastan", "phpstan"), ("mockery/mockery", "mockery"),
];

#[rustfmt::skip]
const JVM: &[(&str, &str)] = &[
    ("spring-boot-starter", "spring boot"), ("spring-boot-starter-web", "spring boot"),
    ("spring-boot-starter-webflux", "spring boot"), ("spring-boot-starter-data-jpa", "hibernate"),
    ("hibernate-core", "hibernate"), ("junit-jupiter", "junit"), ("junit-jupiter-api", "junit"), ("junit", "junit"),
    ("flyway-core", "flyway"), ("liquibase-core", "liquibase"), ("postgresql", "postgres"),
    ("mysql-connector-j", "mysql"), ("mockito-core", "mockito"), ("mockito-junit-jupiter", "mockito"),
    ("kafka-clients", "kafka"), ("spring-kafka", "kafka"), ("jackson-databind", "jackson"),
    ("spring-boot-starter-data-redis", "redis"), ("spring-boot-starter-amqp", "rabbitmq"), ("kotest-runner-junit5", "kotest"),
    ("ktor-server-core", "ktor"), ("exposed-core", "exposed"),
];

/// Images of compose files and Dockerfiles: (last part of the image name, tool).
#[rustfmt::skip]
const IMAGES: &[(&str, &str)] = &[
    ("postgres", "postgres"), ("postgis", "postgres"), ("mysql", "mysql"), ("mariadb", "mariadb"), ("mongo", "mongodb"),
    ("redis", "redis"), ("valkey", "valkey"), ("memcached", "memcached"), ("rabbitmq", "rabbitmq"),
    ("elasticsearch", "elasticsearch"), ("opensearch", "opensearch"), ("kafka", "kafka"), ("cp-kafka", "kafka"),
    ("minio", "minio"), ("mailpit", "mailpit"), ("mailhog", "mailhog"), ("clickhouse-server", "clickhouse"),
    ("nats", "nats"), ("meilisearch", "meilisearch"), ("typesense", "typesense"), ("qdrant", "qdrant"),
    ("keycloak", "keycloak"), ("mssql-server", "sql server"),
];

/// Base images that say the runtime's version: (image, runtime).
const RUNTIME_IMAGES: &[(&str, &str)] = &[
    ("node", "node"),
    ("python", "python"),
    ("golang", "go"),
    ("ruby", "ruby"),
    ("rust", "rust"),
    ("php", "php"),
];

fn lookup(table: &[(&str, &'static str)], name: &str) -> Option<&'static str> {
    table.iter().find(|(k, _)| *k == name).map(|(_, v)| *v)
}

/// The glossary's name for a dependency of an ecosystem, if it is a tool it knows.
fn tool_for(table: &[(&str, &'static str)], name: &str) -> Option<&'static str> {
    let name = name.trim().to_lowercase();
    let t = lookup(table, &name).or_else(|| glossary::known(&name)).or_else(|| {
        // "@sentry/node" is Sentry; "@types/react" is no tool.
        let scope = name.strip_prefix('@')?.split('/').next()?;
        lookup(table, &format!("@{scope}")).or_else(|| glossary::known(scope))
    })?;
    (!SKIP.contains(&t)).then_some(t)
}

/// "^14.2.3" -> "14", "0.31" -> "0.31", ">=3.11" -> "3.11+", "~> 7.1" -> "7.1".
pub fn clean_version(v: &str, major_only: bool) -> Option<String> {
    static RE: OnceLock<Regex> = OnceLock::new();
    let re = RE.get_or_init(|| {
        Regex::new(r"^\s*(>=|\^|~>|~=|~|==|=|v|go)?\s*(\d+)(?:\.(\d+))?(?:\.(\d+))?").unwrap()
    });
    let c = re.captures(v)?;
    let at_least = c.get(1).is_some_and(|m| m.as_str() == ">=");
    let (maj, min, patch) = (&c[2], c.get(3).map(|m| m.as_str()), c.get(4).map(|m| m.as_str()));
    let mut s = match (major_only, min) {
        (true, Some(m)) if maj == "0" => format!("0.{m}"),
        (true, _) => maj.to_string(),
        (false, Some(m)) => match patch {
            Some(p) => format!("{maj}.{m}.{p}"),
            None => format!("{maj}.{m}"),
        },
        (false, None) => maj.to_string(),
    };
    if at_least && !major_only {
        s.push('+');
    }
    (s.len() <= 12).then_some(s)
}

fn read(root: &Path, f: &Found) -> Option<String> {
    if f.len > MAX_BYTES {
        return None;
    }
    std::fs::read_to_string(root.join(&f.rel)).ok()
}

fn name_of(rel: &str) -> &str {
    rel.rsplit('/').next().unwrap_or(rel)
}

/// The languages that `Signals::language` is told of.
pub const LANGUAGES: &[&str] =
    &["Python", "JavaScript", "TypeScript", "Rust", "Go", "Ruby", "PHP", "Java", "Kotlin"];

impl Signals {
    fn tool(&mut self, tool: &'static str, version: Option<String>, file: &str, via: Via) {
        self.tools.push(Signal { tool, version, file: file.to_string(), via });
    }

    fn version(&mut self, runtime: &'static str, v: Option<String>, file: &str, strength: u8) {
        if let Some(version) = v {
            self.versions.push(Version { runtime, version, file: file.to_string(), strength });
        }
    }

    fn language(&mut self, l: &'static str) {
        debug_assert!(LANGUAGES.contains(&l), "{l}");
        if !self.languages.contains(&l) {
            self.languages.push(l);
        }
    }
}

/// What the manifests of a survey say.
pub fn signals(s: &Survey) -> Signals {
    let mut out = Signals::default();
    let mut tf_read = 0;
    for f in &s.files {
        let name = name_of(&f.rel);
        if f.rel.contains(".github/workflows/") {
            continue;
        }
        for (dir, tool) in PRESENT_DIRS {
            if (f.rel == *dir || f.rel.ends_with(&format!("/{dir}")))
                && let Some(t) = glossary::known(tool)
            {
                out.tool(t, None, &f.rel, Via::File);
            }
        }
        if name == "schema.prisma" {
            out.tool("prisma", None, &f.rel, Via::File);
            continue;
        }
        for (p, tool) in PRESENT {
            let hit = if p.ends_with('.') { name.starts_with(p) } else { name == *p };
            if hit && let Some(t) = glossary::known(tool) {
                out.tool(t, None, &f.rel, Via::File);
            }
        }
        if name.ends_with(".tf") {
            out.tool("terraform", None, &f.rel, Via::File);
            if tf_read < 20 {
                tf_read += 1;
                if let Some(txt) = read(&s.root, f) {
                    terraform(&txt, &f.rel, &mut out);
                }
            }
            continue;
        }
        if name.starts_with("requirements") && name.ends_with(".txt") {
            out.language("Python");
            out.tool("pip", None, &f.rel, Via::File);
            if let Some(txt) = read(&s.root, f) {
                requirements(&txt, &f.rel, &mut out);
            }
            continue;
        }
        if name.starts_with("Dockerfile") {
            out.tool("docker", None, &f.rel, Via::File);
            if let Some(txt) = read(&s.root, f) {
                dockerfile(&txt, &f.rel, &mut out);
            }
            continue;
        }
        if !READ.contains(&name) {
            continue;
        }
        let Some(txt) = read(&s.root, f) else { continue };
        let rel = f.rel.as_str();
        match name {
            "package.json" => package_json(&txt, rel, &mut out),
            "pyproject.toml" => pyproject(&txt, rel, &mut out),
            "Pipfile" => pipfile(&txt, rel, &mut out),
            "Cargo.toml" => cargo(&txt, rel, &mut out),
            "go.mod" => go_mod(&txt, rel, &mut out),
            "Gemfile" => gemfile(&txt, rel, &mut out),
            "composer.json" => composer(&txt, rel, &mut out),
            "pom.xml" => pom(&txt, rel, &mut out),
            "build.gradle" | "build.gradle.kts" => gradle(&txt, rel, &mut out),
            ".tool-versions" => tool_versions(&txt, rel, &mut out),
            "mise.toml" | ".mise.toml" => mise(&txt, rel, &mut out),
            ".nvmrc" | ".node-version" => out.version("node", node_version(&txt), rel, 0),
            ".python-version" => out.version("python", clean_version(first_line(&txt), false), rel, 0),
            ".ruby-version" => out.version("ruby", clean_version(first_line(&txt), false), rel, 0),
            ".java-version" => out.version("java", clean_version(first_line(&txt), false), rel, 0),
            "rust-toolchain" | "rust-toolchain.toml" => rust_toolchain(&txt, rel, &mut out),
            "docker-compose.yml" | "docker-compose.yaml" | "compose.yml" | "compose.yaml" => {
                out.tool("docker compose", None, rel, Via::File);
                compose(&txt, rel, &mut out);
            }
            _ => {}
        }
    }
    out
}

fn first_line(txt: &str) -> &str {
    txt.lines().map(str::trim).find(|l| !l.is_empty() && !l.starts_with('#')).unwrap_or("")
}

/// ".nvmrc": "20", "v20.11.0", "lts/iron".
fn node_version(txt: &str) -> Option<String> {
    let l = first_line(txt);
    if let Some(codename) = l.strip_prefix("lts/") {
        let ok = codename.chars().all(|c| c.is_ascii_alphanumeric() || c == '*') && codename.len() <= 12;
        return ok.then(|| if codename == "*" { "LTS".to_string() } else { format!("LTS ({codename})") });
    }
    clean_version(l, false)
}

fn package_json(txt: &str, rel: &str, out: &mut Signals) {
    let Ok(v) = serde_json::from_str::<serde_json::Value>(txt) else { return };
    out.language("JavaScript");
    if let Some(pm) = v.get("packageManager").and_then(|p| p.as_str()) {
        let (name, ver) = pm.split_once('@').unwrap_or((pm, ""));
        if let Some(t) = ["npm", "pnpm", "yarn", "bun"].iter().find(|n| **n == name) {
            let ver = clean_version(ver.split('+').next().unwrap_or(""), false);
            out.tool(t, ver, rel, Via::Field);
        }
    }
    if let Some(n) = v.pointer("/engines/node").and_then(|n| n.as_str()) {
        out.version("node", clean_version(n, true), rel, 2);
    }
    if v.get("workspaces").is_some() {
        // Named after the package manager once that is known (see `facts`).
        out.tool(WORKSPACES, None, rel, Via::File);
    }
    for field in ["dependencies", "devDependencies"] {
        let Some(deps) = v.get(field).and_then(|d| d.as_object()) else { continue };
        for (name, ver) in deps {
            if name == "typescript" {
                out.language("TypeScript");
            }
            if let Some(t) = tool_for(JS, name) {
                out.tool(t, ver.as_str().and_then(|s| clean_version(s, true)), rel, Via::Dep);
            }
        }
    }
    // Tools a script runs that no dependency names (installed globally, or by npx).
    if let Some(scripts) = v.get("scripts").and_then(|s| s.as_object()) {
        for cmd in scripts.values().filter_map(|c| c.as_str()) {
            for w in cmd.split(|c: char| c.is_whitespace() || matches!(c, '&' | '|' | ';')) {
                if let Some(t) = BINS.iter().find(|(b, _)| *b == w).map(|(_, t)| *t) {
                    out.tool(t, None, rel, Via::Dep);
                }
            }
        }
    }
}

/// Stands for "<package manager> workspaces" (a `workspaces` field).
pub const WORKSPACES: &str = "workspaces";

/// Commands of package.json scripts that are a tool: (command, tool).
#[rustfmt::skip]
const BINS: &[(&str, &str)] = &[
    ("vitest", "vitest"), ("jest", "jest"), ("playwright", "playwright"), ("cypress", "cypress"), ("eslint", "eslint"),
    ("prettier", "prettier"), ("biome", "biome"), ("next", "next.js"), ("vite", "vite"), ("turbo", "turborepo"),
    ("nx", "nx"), ("prisma", "prisma"), ("drizzle-kit", "drizzle"), ("mocha", "mocha"), ("tsup", "tsup"),
];

/// "django>=5.0", "uvicorn[standard]==0.30", "-r base.txt" (skipped).
fn py_dep(spec: &str) -> Option<(String, Option<String>)> {
    let s = spec.trim();
    if s.is_empty() || s.starts_with('-') || s.starts_with('#') || s.contains("://") {
        return None;
    }
    let end =
        s.find(|c: char| !(c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))).unwrap_or(s.len());
    let name = s[..end].to_lowercase().replace('_', "-");
    let rest =
        s[end..].trim_start_matches(|c: char| c == '[' || c.is_ascii_alphanumeric() || c == ',' || c == ']');
    Some((name, clean_version(rest, true)))
}

fn add_py(name: &str, ver: Option<String>, rel: &str, out: &mut Signals) {
    if let Some(t) = tool_for(PY, name) {
        out.tool(t, ver, rel, Via::Dep);
    }
}

fn requirements(txt: &str, rel: &str, out: &mut Signals) {
    for l in txt.lines() {
        if let Some((n, v)) = py_dep(l.split('#').next().unwrap_or("")) {
            add_py(&n, v, rel, out);
        }
    }
}

fn toml_strings(item: Option<&toml_edit::Item>) -> Vec<String> {
    item.and_then(|i| i.as_array())
        .map(|a| a.iter().filter_map(|v| v.as_str().map(String::from)).collect())
        .unwrap_or_default()
}

fn toml_keys(item: Option<&toml_edit::Item>) -> Vec<(String, Option<String>)> {
    let Some(t) = item.and_then(|i| i.as_table_like()) else { return vec![] };
    t.iter()
        .map(|(k, v)| {
            let ver = v
                .as_str()
                .or_else(|| v.as_table_like().and_then(|t| t.get("version")).and_then(|x| x.as_str()));
            (k.to_string(), ver.and_then(|s| clean_version(s, true)))
        })
        .collect()
}

fn pyproject(txt: &str, rel: &str, out: &mut Signals) {
    let Ok(doc) = txt.parse::<toml_edit::DocumentMut>() else { return };
    out.language("Python");
    let mut specs: Vec<String> = toml_strings(doc.get("project").and_then(|p| p.get("dependencies")));
    for sect in ["optional-dependencies"] {
        if let Some(t) = doc.get("project").and_then(|p| p.get(sect)).and_then(|t| t.as_table_like()) {
            for (_, v) in t.iter() {
                specs.extend(toml_strings(Some(v)));
            }
        }
    }
    if let Some(t) = doc.get("dependency-groups").and_then(|t| t.as_table_like()) {
        for (_, v) in t.iter() {
            specs.extend(toml_strings(Some(v)));
        }
    }
    let tool = doc.get("tool");
    specs.extend(toml_strings(tool.and_then(|t| t.get("uv")).and_then(|u| u.get("dev-dependencies"))));
    for s in specs {
        if let Some((n, v)) = py_dep(&s) {
            add_py(&n, v, rel, out);
        }
    }
    if let Some(poetry) = tool.and_then(|t| t.get("poetry")) {
        out.tool("poetry", None, rel, Via::File);
        let mut deps = toml_keys(poetry.get("dependencies"));
        deps.extend(toml_keys(poetry.get("dev-dependencies")));
        if let Some(g) = poetry.get("group").and_then(|g| g.as_table_like()) {
            for (_, grp) in g.iter() {
                deps.extend(toml_keys(grp.get("dependencies")));
            }
        }
        for (n, v) in deps {
            if n == "python" {
                out.version("python", v, rel, 2);
            } else {
                add_py(&n.to_lowercase(), v, rel, out);
            }
        }
    }
    if let Some(t) = tool.and_then(|t| t.as_table_like()) {
        for (k, _) in t.iter() {
            let k = match k {
                "pytest" => "pytest",
                "ruff" => "ruff",
                "black" => "black",
                "mypy" => "mypy",
                "isort" => "isort",
                "pyright" => "pyright",
                "uv" => "uv",
                "pdm" => "pdm",
                "hatch" => "hatch",
                _ => continue,
            };
            out.tool(k, None, rel, Via::File);
        }
    }
    if let Some(rp) = doc.get("project").and_then(|p| p.get("requires-python")).and_then(|v| v.as_str()) {
        out.version("python", clean_version(rp, false), rel, 2);
    }
}

fn pipfile(txt: &str, rel: &str, out: &mut Signals) {
    let Ok(doc) = txt.parse::<toml_edit::DocumentMut>() else { return };
    out.language("Python");
    out.tool("pipenv", None, rel, Via::File);
    for sect in ["packages", "dev-packages"] {
        for (n, v) in toml_keys(doc.get(sect)) {
            add_py(&n.to_lowercase(), v, rel, out);
        }
    }
}

fn cargo(txt: &str, rel: &str, out: &mut Signals) {
    let Ok(doc) = txt.parse::<toml_edit::DocumentMut>() else { return };
    out.language("Rust");
    out.tool("cargo", None, rel, Via::File);
    let mut deps = Vec::new();
    for sect in ["dependencies", "dev-dependencies", "build-dependencies"] {
        deps.extend(toml_keys(doc.get(sect)));
    }
    if let Some(ws) = doc.get("workspace") {
        deps.extend(toml_keys(ws.get("dependencies")));
        if ws.get("members").is_some() {
            out.tool("cargo workspaces", None, rel, Via::File);
        }
    }
    for (n, v) in deps {
        let n = match n.as_str() {
            "rusqlite" => "sqlite".to_string(),
            "tokio-postgres" => "postgres".to_string(),
            _ => n,
        };
        if let Some(t) = glossary::known(&n).filter(|t| !SKIP.contains(t)) {
            out.tool(t, v, rel, Via::Dep);
        }
    }
    let rv = doc.get("package").and_then(|p| p.get("rust-version")).and_then(|v| v.as_str());
    out.version("rust", rv.and_then(|v| clean_version(v, false)), rel, 2);
}

fn rust_toolchain(txt: &str, rel: &str, out: &mut Signals) {
    let channel = match txt.parse::<toml_edit::DocumentMut>() {
        Ok(doc) if doc.get("toolchain").is_some() => {
            doc.get("toolchain").and_then(|t| t.get("channel")).and_then(|c| c.as_str()).map(String::from)
        }
        _ => Some(first_line(txt).to_string()),
    };
    let v = channel.and_then(|c| match c.as_str() {
        "stable" | "beta" | "nightly" => Some(c.clone()),
        _ => clean_version(&c, false),
    });
    out.version("rust", v, rel, 0);
}

fn go_mod(txt: &str, rel: &str, out: &mut Signals) {
    out.language("Go");
    out.tool("go modules", None, rel, Via::File);
    let mut in_require = false;
    for l in txt.lines().map(str::trim) {
        if let Some(v) = l.strip_prefix("go ") {
            out.version("go", clean_version(v, false), rel, 1);
            continue;
        }
        let spec = if l.starts_with("require (") {
            in_require = true;
            continue;
        } else if in_require && l == ")" {
            in_require = false;
            continue;
        } else if in_require {
            l
        } else if let Some(r) = l.strip_prefix("require ") {
            r
        } else {
            continue;
        };
        if spec.ends_with("// indirect") {
            continue;
        }
        // Versions are left out: a Go major (v1) says nothing.
        let Some(module) = spec.split_whitespace().next() else { continue };
        if let Some(t) = go_tool(module) {
            out.tool(t, None, rel, Via::Dep);
        }
    }
}

fn go_tool(module: &str) -> Option<&'static str> {
    if let Some((_, t)) = GO.iter().find(|(k, _)| module == *k || module.starts_with(&format!("{k}/"))) {
        return Some(t);
    }
    let segs: Vec<&str> = module.split('/').collect();
    let mut segs: &[&str] = &segs;
    if segs
        .last()
        .is_some_and(|s| s.len() >= 2 && s.starts_with('v') && s[1..].chars().all(|c| c.is_ascii_digit()))
    {
        segs = &segs[..segs.len() - 1];
    }
    // github.com/gin-gonic/gin: the repository's name, then its owner's.
    let n = segs.len();
    let ok = |s: &&str, everyday_ok: bool| {
        glossary::known(&s.to_lowercase())
            .filter(|t| !s.contains('.') && !SKIP.contains(t) && (everyday_ok || !glossary::everyday(t)))
    };
    segs.get(n.wrapping_sub(1))
        .and_then(|s| ok(s, true))
        .or_else(|| segs.get(n.wrapping_sub(2)).and_then(|s| ok(s, false)))
}

fn gemfile(txt: &str, rel: &str, out: &mut Signals) {
    static RE: OnceLock<Regex> = OnceLock::new();
    let re = RE.get_or_init(|| {
        Regex::new(r#"^\s*(gem|ruby)\s+["']([^"']+)["'](?:\s*,\s*["']([^"']+)["'])?"#).unwrap()
    });
    out.language("Ruby");
    out.tool("bundler", None, rel, Via::File);
    for l in txt.lines() {
        let Some(c) = re.captures(l) else { continue };
        let ver = c.get(3).and_then(|v| clean_version(v.as_str(), true));
        if &c[1] == "ruby" {
            out.version("ruby", clean_version(&c[2], false), rel, 1);
        } else if let Some(t) = tool_for(RUBY, &c[2]) {
            out.tool(t, ver, rel, Via::Dep);
        }
    }
}

fn composer(txt: &str, rel: &str, out: &mut Signals) {
    let Ok(v) = serde_json::from_str::<serde_json::Value>(txt) else { return };
    out.language("PHP");
    out.tool("composer", None, rel, Via::File);
    for field in ["require", "require-dev"] {
        let Some(deps) = v.get(field).and_then(|d| d.as_object()) else { continue };
        for (name, ver) in deps {
            let ver = ver.as_str().unwrap_or("");
            if name == "php" {
                out.version(
                    "php",
                    clean_version(ver.trim_start_matches(['>', '=', '^', '~']), false),
                    rel,
                    1,
                );
                continue;
            }
            let t = lookup(PHP, name).or_else(|| {
                let (vendor, pkg) = name.split_once('/')?;
                glossary::known(pkg).or_else(|| glossary::known(vendor))
            });
            if let Some(t) = t.filter(|t| !SKIP.contains(t)) {
                out.tool(t, clean_version(ver, true), rel, Via::Dep);
            }
        }
    }
}

fn jvm_artifact(a: &str) -> Option<&'static str> {
    lookup(JVM, a)
        .or_else(|| a.starts_with("spring-boot-starter").then_some("spring boot"))
        .or_else(|| glossary::known(a).filter(|t| !SKIP.contains(t)))
}

fn pom(txt: &str, rel: &str, out: &mut Signals) {
    static RE: OnceLock<Regex> = OnceLock::new();
    let re = RE.get_or_init(|| Regex::new(r"<artifactId>\s*([A-Za-z0-9_.\-]+)\s*</artifactId>").unwrap());
    static JV: OnceLock<Regex> = OnceLock::new();
    let jv = JV.get_or_init(|| {
        Regex::new(r"<(java\.version|maven\.compiler\.release|maven\.compiler\.source)>\s*([0-9.]+)\s*<")
            .unwrap()
    });
    out.language("Java");
    out.tool("maven", None, rel, Via::File);
    for c in re.captures_iter(txt) {
        let a = &c[1];
        if a.starts_with("kotlin-") {
            out.language("Kotlin");
        }
        if let Some(t) = jvm_artifact(a) {
            out.tool(t, None, rel, Via::Dep);
        }
    }
    if let Some(c) = jv.captures(txt) {
        out.version("java", clean_version(&c[2], false), rel, 1);
    }
}

fn gradle(txt: &str, rel: &str, out: &mut Signals) {
    static RE: OnceLock<Regex> = OnceLock::new();
    let re = RE
        .get_or_init(|| Regex::new(r#"["']([A-Za-z0-9_.\-]+):([A-Za-z0-9_.\-]+)(?::[^"']*)?["']"#).unwrap());
    static TC: OnceLock<Regex> = OnceLock::new();
    let tc = TC.get_or_init(|| {
        Regex::new(
            r#"(?:JavaLanguageVersion\.of\(|jvmToolchain\(|VERSION_|sourceCompatibility\s*=\s*['"]?)(\d+)"#,
        )
        .unwrap()
    });
    out.tool("gradle", None, rel, Via::File);
    if txt.contains("kotlin(") || txt.contains("org.jetbrains.kotlin") || rel.ends_with(".kts") {
        out.language("Kotlin");
    } else {
        out.language("Java");
    }
    if txt.contains("org.springframework.boot") {
        out.tool("spring boot", None, rel, Via::Dep);
    }
    for c in re.captures_iter(txt) {
        if let Some(t) = jvm_artifact(&c[2]) {
            out.tool(t, None, rel, Via::Dep);
        }
    }
    if let Some(c) = tc.captures(txt) {
        out.version("java", clean_version(&c[1], false), rel, 1);
    }
}

fn tool_versions(txt: &str, rel: &str, out: &mut Signals) {
    for l in txt.lines() {
        let mut p = l.split_whitespace();
        let (Some(tool), Some(v)) = (p.next(), p.next()) else { continue };
        let rt = match tool {
            "nodejs" | "node" => "node",
            "python" => "python",
            "ruby" => "ruby",
            "golang" | "go" => "go",
            "rust" => "rust",
            "java" => "java",
            "php" => "php",
            _ => continue,
        };
        let v = if rt == "java" { v.rsplit('-').next().unwrap_or(v) } else { v };
        out.version(rt, clean_version(v, false), rel, 1);
    }
}

fn mise(txt: &str, rel: &str, out: &mut Signals) {
    let Ok(doc) = txt.parse::<toml_edit::DocumentMut>() else { return };
    for (k, v) in toml_keys(doc.get("tools")) {
        let rt = match k.as_str() {
            "node" | "nodejs" => "node",
            "python" => "python",
            "ruby" => "ruby",
            "go" | "golang" => "go",
            "rust" => "rust",
            "java" => "java",
            _ => continue,
        };
        // toml_keys keeps the major only; mise pins are usually exact.
        let full = doc
            .get("tools")
            .and_then(|t| t.get(&k))
            .and_then(|x| x.as_str())
            .and_then(|s| clean_version(s, false))
            .or(v);
        out.version(rt, full, rel, 1);
    }
}

fn image_parts(image: &str) -> (String, Option<String>) {
    let image = image.trim().trim_matches(['"', '\'']);
    let (name, tag) = match image.rsplit_once(':') {
        Some((n, t)) if !t.contains('/') => (n, Some(t)),
        _ => (image, None),
    };
    let last = name.rsplit('/').next().unwrap_or(name).to_lowercase();
    (last, tag.and_then(|t| clean_version(t, true)))
}

fn compose(txt: &str, rel: &str, out: &mut Signals) {
    for l in txt.lines() {
        let Some(img) = l.trim().strip_prefix("image:") else { continue };
        let (name, ver) = image_parts(img);
        if let Some(t) = lookup(IMAGES, &name) {
            out.tool(t, ver, rel, Via::Image);
        }
    }
}

fn dockerfile(txt: &str, rel: &str, out: &mut Signals) {
    for l in txt.lines() {
        let l = l.trim();
        if !(l.starts_with("FROM ") || l.starts_with("from ")) {
            continue;
        }
        let Some(img) = l[5..].split_whitespace().find(|w| !w.starts_with("--")) else { continue };
        let (name, _) = image_parts(img);
        let tag = img.rsplit_once(':').map(|(_, t)| t).unwrap_or("");
        if let Some((_, rt)) = RUNTIME_IMAGES.iter().find(|(i, _)| *i == name) {
            out.version(rt, clean_version(tag, false).filter(|_| !tag.is_empty()), rel, 3);
        }
    }
}

fn terraform(txt: &str, rel: &str, out: &mut Signals) {
    for (needle, tool) in [
        ("provider \"aws\"", "aws"),
        ("hashicorp/aws", "aws"),
        ("provider \"google\"", "google cloud"),
        ("hashicorp/google", "google cloud"),
        ("provider \"azurerm\"", "azure"),
        ("hashicorp/azurerm", "azure"),
        ("provider \"cloudflare\"", "cloudflare"),
    ] {
        if txt.contains(needle) {
            out.tool(tool, None, rel, Via::File);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn versions_read_as_people_write_them() {
        assert_eq!(clean_version("^14.2.3", true).as_deref(), Some("14"));
        assert_eq!(clean_version("0.31.2", true).as_deref(), Some("0.31"));
        assert_eq!(clean_version(">=3.11", false).as_deref(), Some("3.11+"));
        assert_eq!(clean_version("~> 7.1", true).as_deref(), Some("7"));
        assert_eq!(clean_version("v20.11.0", false).as_deref(), Some("20.11.0"));
        assert_eq!(clean_version("latest", true), None);
        assert_eq!(node_version("lts/iron\n").as_deref(), Some("LTS (iron)"));
    }

    #[test]
    fn env_files_and_credentials_are_never_read() {
        for n in [".env", ".env.local", ".env.production", ".npmrc", "server.key", "cert.pem"] {
            assert!(!wanted(n), "{n}");
        }
        for n in ["package.json", "requirements-dev.txt", "main.tf", "vite.config.ts", "Dockerfile.prod"] {
            assert!(wanted(n), "{n}");
        }
    }

    #[test]
    fn dependency_names_map_to_tools() {
        assert_eq!(tool_for(JS, "next"), Some("next.js"));
        assert_eq!(tool_for(JS, "@sentry/node"), Some("sentry"));
        assert_eq!(tool_for(JS, "@types/react"), None);
        assert_eq!(tool_for(JS, "postcss"), None);
        assert_eq!(go_tool("github.com/gin-gonic/gin"), Some("gin"));
        assert_eq!(go_tool("gorm.io/gorm"), Some("gorm"));
        assert_eq!(go_tool("github.com/jackc/pgx/v5"), Some("postgres"));
        assert_eq!(go_tool("golang.org/x/sync"), None);
        assert_eq!(py_dep("uvicorn[standard]==0.30.1"), Some(("uvicorn".into(), Some("0.30".into()))));
        assert_eq!(image_parts("postgres:16-alpine"), ("postgres".into(), Some("16".into())));
        assert_eq!(image_parts("docker.elastic.co/elasticsearch/elasticsearch:8.13.0").0, "elasticsearch");
    }
}
