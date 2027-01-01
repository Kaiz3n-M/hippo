//! Code-aware staleness: memories that name files, scripts, tools or symbols
//! of the repository they were saved in, checked against the code as it is now.
//!
//! When a project memory is saved inside a git repository, hippo records the
//! repository root, the commit (HEAD) and the code references in the text
//! that hold *at that moment*: files that exist, `npm run`/`make`/`just`
//! scripts that are defined, tools the repository visibly uses (a lockfile, a
//! config file, a dependency). A reference that did not hold when the memory
//! was saved is never recorded, so a path in another repository, a file the
//! memory only plans to create, or a tool it says was dropped cannot be
//! flagged later. That rule is what keeps false alarms rare.
//!
//! Later, a recorded reference that no longer holds marks the memory as
//! possibly outdated: the file is gone (or, with git, was renamed), the
//! script is no longer defined, or the repository now uses a rival tool
//! (pnpm-lock.yaml and no package-lock.json for a memory about npm). Those
//! checks are a few `stat`s and small file reads, cheap enough for every
//! prompt. Symbols (`parseConfig`, `UserService`) need a search of the code,
//! so only `hippo-mem tidy`, `doctor` and `ui` check them (with `git grep`) and
//! cache the result for the hooks. Nothing is ever changed or deleted here.

use crate::glossary;
use crate::versions;
use anyhow::{Context, Result};
use rusqlite::{Connection, params};
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::process::Command;

/// Provenance of memories, one row per memory saved inside a git repository.
/// A separate table (not columns on `memories`) so older versions of hippo,
/// and the `rev` triggers, never see it; the trigger drops a memory's row
/// when the memory is deleted.
const SCHEMA: &str = "
CREATE TABLE IF NOT EXISTS memory_code (
    id         INTEGER PRIMARY KEY,
    root       TEXT    NOT NULL,
    commit_sha TEXT,
    refs       TEXT    NOT NULL,
    gone       TEXT    NOT NULL DEFAULT ''
);
CREATE TRIGGER IF NOT EXISTS memory_code_gc AFTER DELETE ON memories BEGIN
    DELETE FROM memory_code WHERE id = OLD.id;
END;
";

/// Add the provenance table to a database that has none yet.
pub fn migrate(conn: &Connection) -> Result<()> {
    let has = conn
        .prepare_cached("SELECT 1 FROM sqlite_master WHERE type = 'table' AND name = 'memory_code'")?
        .exists([])?;
    if !has {
        conn.execute_batch(SCHEMA)?;
    }
    versions::migrate(conn)
}

/// The repository hippo is running in, for the project namespace `ns`.
#[derive(Clone, Debug)]
pub struct Repo {
    pub root: PathBuf,
    pub ns: String,
    /// Where paths in a memory are read from when they are not relative to
    /// the root (a subdirectory the agent works in).
    pub cwd: PathBuf,
}

impl Repo {
    /// The git repository enclosing `dir`, if any. `ns` is the project
    /// namespace memories saved from there go to.
    pub fn detect(dir: &Path, ns: &str) -> Option<Repo> {
        let root = dir.ancestors().find(|d| d.join(".git").exists())?.to_path_buf();
        Some(Repo { root, ns: ns.to_string(), cwd: dir.to_path_buf() })
    }
}

/// The git directory of a work tree (`.git`, or where a `.git` file points).
fn git_dir(root: &Path) -> Option<PathBuf> {
    let dot = root.join(".git");
    if dot.is_dir() {
        return Some(dot);
    }
    let s = std::fs::read_to_string(&dot).ok()?;
    let p = PathBuf::from(s.trim().strip_prefix("gitdir:")?.trim());
    Some(if p.is_absolute() { p } else { root.join(p) })
}

/// The branch checked out in the work tree at `root`; None on no branch.
pub fn branch(root: &Path) -> Option<String> {
    let h = std::fs::read_to_string(git_dir(root)?.join("HEAD")).ok()?;
    Some(h.trim().strip_prefix("ref: refs/heads/")?.to_string())
}

/// The commit HEAD points at, read from the git files (no `git` process):
/// a detached SHA, a loose ref, or packed-refs. None in a new repository.
pub fn head(root: &Path) -> Option<String> {
    let gd = git_dir(root)?;
    let h = std::fs::read_to_string(gd.join("HEAD")).ok()?;
    let h = h.trim();
    let Some(r) = h.strip_prefix("ref:") else {
        return is_sha(h).then(|| h.to_string());
    };
    let r = r.trim();
    let common = match std::fs::read_to_string(gd.join("commondir")) {
        Ok(c) => {
            let c = PathBuf::from(c.trim());
            if c.is_absolute() { c } else { gd.join(c) }
        }
        Err(_) => gd.clone(),
    };
    for d in [&gd, &common] {
        if let Ok(s) = std::fs::read_to_string(d.join(r)) {
            let s = s.trim();
            if is_sha(s) {
                return Some(s.to_string());
            }
        }
    }
    let packed = std::fs::read_to_string(common.join("packed-refs")).ok()?;
    packed.lines().find_map(|l| {
        let (sha, name) = l.split_once(' ')?;
        (name.trim() == r && is_sha(sha)).then(|| sha.to_string())
    })
}

fn is_sha(s: &str) -> bool {
    s.len() >= 40 && s.bytes().all(|b| b.is_ascii_hexdigit())
}

/// A code reference a memory makes, as recorded.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Ref {
    /// A file or directory, relative to the repository root.
    File(String),
    /// A file named without its folder ("billing.py"): the name, and the one
    /// tracked file of that name when the memory was saved.
    Name { name: String, path: String },
    /// A script: its runner (npm, pnpm, yarn, bun, make, just), the file
    /// defining it (relative to the root) and its name.
    Script { runner: String, file: String, name: String },
    /// A tool the repository uses (npm, jest, poetry, eslint ...).
    Tool(String),
    /// An identifier from the code.
    Symbol(String),
}

impl Ref {
    fn encode(&self) -> String {
        match self {
            Ref::File(p) => format!("file\t{p}"),
            Ref::Name { name, path } => format!("name\t{name}\t{path}"),
            Ref::Script { runner, file, name } => format!("script\t{runner}\t{file}\t{name}"),
            Ref::Tool(t) => format!("tool\t{t}"),
            Ref::Symbol(s) => format!("symbol\t{s}"),
        }
    }

    /// Whether a text with these mentions names this.
    fn named_in(&self, m: &Mentions) -> bool {
        match self {
            // Recorded relative to the root, maybe written from a subfolder.
            Ref::File(f) => m.paths.iter().chain(&m.spaced).any(|p| f == p || f.ends_with(&format!("/{p}"))),
            Ref::Name { name, .. } => m.paths.contains(name) || m.spaced.contains(name),
            Ref::Script { runner, name, .. } => m.commands.iter().any(|(r, n)| r == runner && n == name),
            Ref::Tool(t) => m.tools.iter().any(|x| x == t),
            Ref::Symbol(s) => m.symbols.contains(s),
        }
    }

    fn decode(line: &str) -> Option<Ref> {
        let f: Vec<&str> = line.split('\t').collect();
        match f.as_slice() {
            ["file", p] => Some(Ref::File(p.to_string())),
            ["name", n, p] => Some(Ref::Name { name: n.to_string(), path: p.to_string() }),
            ["script", r, file, n] => {
                Some(Ref::Script { runner: r.to_string(), file: file.to_string(), name: n.to_string() })
            }
            ["tool", t] => Some(Ref::Tool(t.to_string())),
            ["symbol", s] => Some(Ref::Symbol(s.to_string())),
            _ => None,
        }
    }
}

// ---------------------------------------------------------------- extraction

/// Code references in a memory's text, before checking them against a repository.
#[derive(Debug, Default, PartialEq)]
pub struct Mentions {
    pub paths: Vec<String>,
    /// What stands in backticks with a space and may be one file name, which
    /// only git can tell: `my dir/run.sh`, but also `cargo run.sh`.
    pub spaced: Vec<String>,
    /// (runner, script name): `npm run build`, `make deploy`.
    pub commands: Vec<(String, String)>,
    pub tools: Vec<&'static str>,
    pub symbols: Vec<String>,
}

#[rustfmt::skip]
const EXTENSIONS: &[&str] = &[
    "rs", "ts", "tsx", "js", "jsx", "mjs", "cjs", "mts", "cts", "py", "pyi", "go", "rb", "java", "kt", "kts",
    "swift", "c", "h", "cc", "cpp", "hpp", "cs", "fs", "php", "sh", "bash", "zsh", "fish", "ps1", "toml",
    "yaml", "yml", "json", "jsonc", "json5", "md", "mdx", "rst", "txt", "sql", "html", "css", "scss", "sass",
    "less", "vue", "svelte", "astro", "lock", "lockb", "cfg", "ini", "conf", "xml", "gradle", "tf", "tfvars",
    "proto", "graphql", "gql", "ex", "exs", "erl", "hs", "ml", "scala", "clj", "lua", "dart", "zig", "nix",
    "dockerfile", "env", "example", "sample", "tmpl", "j2", "mk", "cmake", "pl", "r", "jl", "ipynb", "csv",
];

/// File names that are code references on their own.
#[rustfmt::skip]
const KNOWN_FILES: &[&str] = &[
    "Makefile", "makefile", "GNUmakefile", "justfile", "Justfile", "Dockerfile", "Containerfile", "Procfile",
    "Gemfile", "Rakefile", "Pipfile", "Brewfile", "Taskfile", "Vagrantfile", "Jenkinsfile", "CODEOWNERS",
    "LICENSE", ".env", ".envrc", ".gitignore", ".dockerignore", ".npmrc", ".nvmrc", ".editorconfig",
    ".tool-versions", ".python-version", ".node-version", ".prettierrc", ".eslintrc",
];

/// First path components that mark a slash-separated word as a path
/// ("src/x", not "CI/CD" or "and/or").
#[rustfmt::skip]
const DIRS: &[&str] = &[
    "src", "lib", "libs", "app", "apps", "packages", "pkg", "cmd", "internal", "crates", "scripts", "script",
    "bin", "tools", "docs", "doc", "test", "tests", "spec", "specs", "e2e", "config", "configs", "public",
    "static", "assets", "migrations", "db", "infra", "deploy", "k8s", "charts", "terraform", "ci", "build",
    "dist", "web", "server", "client", "api", "services", "modules", "components", "pages", "routes",
    "examples", "benches", "fixtures", "vendor", "third_party", "include", ".github", ".circleci", ".cargo",
    ".vscode", ".devcontainer", "eval", "data", "templates", "styles", "hooks", "utils", "frontend", "backend",
];

/// `X.js` words that are products, not files ("Node.js", "Next.js").
#[rustfmt::skip]
const PRODUCT_JS: &[&str] = &[
    "node", "next", "nuxt", "vue", "express", "three", "chart", "d3", "ember", "backbone", "angular", "react",
    "socket", "moment", "day", "p5", "pixi", "babylon", "paper", "fabric", "handlebars", "underscore", "deno",
    "nest", "alpine", "solid", "preact", "knockout", "meteor", "sails", "koa", "hapi", "electron", "anime",
    "video", "highlight", "math", "mathjax", "tf", "brain", "ml5", "leaflet", "mapbox", "lottie", "popper",
];

/// Tools whose use the repository shows; see `present`.
const TOOLS: &[&str] = &[
    "npm", "pnpm", "yarn", "bun", "pip", "poetry", "uv", "pipenv", "pdm", "jest", "vitest", "mocha",
    "eslint", "biome", "prettier", "webpack", "vite", "flake8", "black", "isort", "ruff",
];

/// Tools that do the same job: using one usually means not using the others.
const RIVALS: &[&[&str]] = &[
    &["npm", "pnpm", "yarn", "bun"],
    &["pip", "poetry", "uv", "pipenv", "pdm"],
    &["jest", "vitest", "mocha"],
    &["eslint", "biome"],
    &["prettier", "biome"],
    &["webpack", "vite"],
    &["flake8", "ruff"],
    &["black", "ruff"],
    &["isort", "ruff"],
];

/// CamelCase product names that are not identifiers in the code.
#[rustfmt::skip]
const BRANDS: &[&str] = &[
    "github", "gitlab", "javascript", "typescript", "postgresql", "mysql", "graphql", "macos", "ios", "ipados",
    "youtube", "linkedin", "pypi", "oauth", "websocket", "websockets", "devops", "nodejs", "openai",
    "chatgpt", "iphone", "ipad", "mongodb", "dynamodb", "bigquery", "cloudflare", "digitalocean", "nextjs",
    "fastapi", "openapi", "jetbrains", "intellij", "webstorm", "pycharm", "vscode", "powershell", "wordpress",
    "sqlite", "mariadb", "redis", "rabbitmq", "elasticsearch", "opensearch", "clickhouse", "cockroachdb",
    "planetscale", "testflight", "appstore", "playstation", "xcode", "homebrew", "graalvm", "openjdk",
    "pagerduty", "datadog", "newrelic", "statuspage", "launchdarkly", "storybook", "tailwindcss", "html5",
];

fn ext_ok(name: &str) -> bool {
    match name.rsplit_once('.') {
        Some((stem, ext)) if !stem.is_empty() => EXTENSIONS.contains(&ext.to_ascii_lowercase().as_str()),
        _ => false,
    }
}

/// The path a word names, normalised ("./scripts/x.sh" -> "scripts/x.sh"), or None.
fn as_path(word: &str) -> Option<String> {
    let w = word.trim_matches(|c: char| {
        matches!(c, '"' | '\'' | '`' | '(' | ')' | '<' | '>' | ',' | ';' | '!' | '?' | '*')
    });
    let w = w.trim_end_matches([':', '.']);
    if w.is_empty() || w.contains("://") || w.starts_with("www.") || w.contains('@') {
        return None;
    }
    // Absolute, home, parent or variable paths are outside the repository.
    if w.starts_with(['/', '~', '$', '\\']) || w.starts_with("../") {
        return None;
    }
    if !w.chars().all(|c| c.is_alphanumeric() || matches!(c, '_' | '-' | '.' | '/' | '+' | '[' | ']')) {
        return None;
    }
    let dotted = w.starts_with("./");
    let w = w.trim_start_matches("./");
    if w.is_empty() || w.contains("//") || w.split('/').any(|c| c == "..") {
        return None;
    }
    if w.contains('/') {
        let parts: Vec<&str> = w.trim_end_matches('/').split('/').collect();
        let last = parts.last().copied().unwrap_or("");
        let ok = dotted
            || w.ends_with('/') && parts.iter().all(|p| !p.is_empty())
            || ext_ok(last) && !last.chars().next().is_some_and(char::is_uppercase)
            || ext_ok(last) && parts.len() >= 2
            || DIRS.contains(&parts[0])
            || parts.len() >= 3 && parts.iter().all(|p| p.chars().all(|c| !c.is_uppercase()));
        // "CI/CD", "TCP/IP": acronyms, not paths.
        let acronyms = parts.iter().all(|p| p.chars().all(|c| c.is_ascii_uppercase() || c.is_ascii_digit()));
        return (ok && !acronyms && !last.is_empty()).then(|| w.trim_end_matches('/').to_string());
    }
    if KNOWN_FILES.contains(&w) {
        return Some(w.to_string());
    }
    if !ext_ok(w) {
        return None;
    }
    let (stem, ext) = w.rsplit_once('.').unwrap_or((w, ""));
    let lower = w.to_lowercase();
    if glossary::is_tool(&lower) || glossary::is_tool(&stem.to_lowercase()) && matches!(ext, "js" | "io") {
        return None;
    }
    if ext.eq_ignore_ascii_case("js")
        && (PRODUCT_JS.contains(&stem.to_lowercase().as_str()) || stem.starts_with(char::is_uppercase))
    {
        return None;
    }
    // "v1.2", "e.g", "i.e": not files.
    if stem.len() < 2 && ext.len() < 3 {
        return None;
    }
    Some(w.to_string())
}

/// A whole backtick span that may name one file with a space in its path.
fn as_spaced(span: &str) -> Option<&str> {
    let s = span.trim().trim_matches(['"', '\'']);
    let s = s.strip_prefix("./").unwrap_or(s);
    let last = s.rsplit('/').next().unwrap_or(s);
    let ok = s.contains(' ')
        && !s.contains(['\n', '\t', '\\'])
        && !s.contains("//")
        && !s.starts_with(['/', '~', '$', '-'])
        && !s.split('/').any(|c| c == "..")
        && (ext_ok(last) || s.contains('/') && !last.is_empty());
    ok.then_some(s)
}

/// Runners whose next word names a script, and whether they need `run` first
/// for names that are also their own subcommands.
const RUNNERS: &[&str] = &["npm", "pnpm", "yarn", "bun", "make", "just"];

/// Words split as a shell would, with backticks and quotes removed at the edges.
fn shell_words(text: &str) -> Vec<String> {
    text.split(|c: char| c.is_whitespace() || c == '`')
        .map(|w| w.trim_matches(|c: char| matches!(c, '"' | '\'' | '(' | ')' | ',' | ';' | '!' | '?')))
        .map(|w| w.trim_end_matches(['.', ':']))
        .filter(|w| !w.is_empty())
        .map(str::to_string)
        .collect()
}

fn script_name(w: &str) -> Option<String> {
    let ok = !w.is_empty()
        && w.chars().next().is_some_and(|c| c.is_ascii_alphanumeric())
        && w.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, ':' | '_' | '-' | '.' | '/'));
    ok.then(|| w.to_string())
}

fn commands(text: &str) -> Vec<(String, String)> {
    let w = shell_words(text);
    let mut out: Vec<(String, String)> = Vec::new();
    for i in 0..w.len() {
        let runner = w[i].as_str();
        if !RUNNERS.contains(&runner) {
            continue;
        }
        let mut j = i + 1;
        if matches!(runner, "npm" | "pnpm" | "yarn" | "bun") && w.get(j).is_some_and(|x| x == "run") {
            j += 1;
        }
        // Flags between the runner and the name: `make -C dir target` is too
        // much; `pnpm -w build`, `make -j4 build` are kept.
        while w.get(j).is_some_and(|x| x.starts_with('-') && !x.contains('=') && x.len() <= 4) {
            j += 1;
        }
        if let Some(name) = w.get(j).and_then(|n| script_name(n)) {
            let pair = (runner.to_string(), name);
            if !out.contains(&pair) {
                out.push(pair);
            }
        }
    }
    out
}

/// Words before a tool that make it something other than a claim that the
/// repository uses it: "not npm", "instead of jest", "over yarn".
const NEGATING: &[&str] = &[
    "not", "never", "no", "nor", "instead", "than", "over", "from", "without", "avoid", "don't", "dont",
    "replaced", "drop", "dropped", "removed", "ditch", "ditched", "unlike", "except", "vs", "versus",
];

/// Words after a tool that mean the ecosystem, not the tool ("the npm registry").
const OTHER_SENSE: &[&str] =
    &["registry", "package", "packages", "org", "scope", "account", "token", "website"];

/// The tools of `TOOLS` that `text` says the repository uses. A tool named
/// after a negation ("not npm", "instead of jest"), right after another tool
/// ("uv pip": a uv command), or as an ecosystem ("the npm registry") doesn't count.
fn tools(text: &str) -> Vec<&'static str> {
    let lower = text.to_lowercase();
    let words: Vec<&str> = lower
        .split(|c: char| !(c.is_ascii_alphanumeric() || c == '-' || c == '\''))
        .filter(|w| !w.is_empty())
        .collect();
    let mut out: Vec<&'static str> = Vec::new();
    for (i, w) in words.iter().enumerate() {
        let w = w.trim_matches('\'');
        let Some(t) = TOOLS.iter().copied().find(|t| *t == w) else { continue };
        let before = &words[i.saturating_sub(3)..i];
        let negated = before.iter().any(|b| NEGATING.contains(b));
        let after_tool = i > 0 && TOOLS.contains(&words[i - 1]);
        let other_sense = words.get(i + 1).is_some_and(|n| OTHER_SENSE.contains(n));
        if !(negated || after_tool || other_sense) && !out.contains(&t) {
            out.push(t);
        }
    }
    out
}

/// An identifier that looks like code: snake_case, camelCase, CamelCase with
/// an inner capital, or `Type::item`.
fn as_symbol(word: &str, quoted: bool) -> Option<String> {
    let w = word.trim_end_matches("()");
    let w = w.rsplit("::").next().unwrap_or(w);
    let w = if quoted { w.rsplit('.').next().unwrap_or(w) } else { w };
    if w.len() < 4 || !w.chars().next().is_some_and(|c| c.is_ascii_alphabetic() || c == '_') {
        return None;
    }
    if !w.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
        return None;
    }
    let lower = w.to_lowercase();
    if BRANDS.contains(&lower.as_str()) || glossary::is_tool(&lower) {
        return None;
    }
    let snake = w.contains('_')
        && w.trim_matches('_').contains('_')
        && !w.chars().all(|c| c.is_ascii_uppercase() || c == '_' || c.is_ascii_digit());
    let b = w.as_bytes();
    let inner_cap = (1..b.len()).any(|i| b[i].is_ascii_uppercase() && b[i - 1].is_ascii_lowercase());
    // All-caps constants count when quoted: `MAX_RETRIES`.
    let constant = quoted
        && w.contains('_')
        && w.chars().all(|c| c.is_ascii_uppercase() || c == '_' || c.is_ascii_digit());
    (snake || inner_cap || constant || quoted && word.ends_with("()")).then(|| w.to_string())
}

/// Every code reference in `text`, unchecked.
pub fn mentions(text: &str) -> Mentions {
    let mut m = Mentions::default();
    let mut quoted: Vec<String> = Vec::new();
    for (i, part) in text.split('`').enumerate() {
        if i % 2 == 1 {
            quoted.push(part.to_string());
        }
    }
    for w in text.split(|c: char| c.is_whitespace() || c == '`') {
        if let Some(p) = as_path(w)
            && !m.paths.contains(&p)
        {
            m.paths.push(p);
        }
    }
    for q in &quoted {
        if let Some(p) = as_spaced(q)
            && !m.spaced.iter().any(|s| s == p)
        {
            m.spaced.push(p.to_string());
        }
    }
    m.commands = commands(text);
    m.tools = tools(text);
    let add_symbol = |s: String, m: &mut Mentions| {
        if !m.symbols.contains(&s) && !m.paths.iter().any(|p| p.contains(&s)) {
            m.symbols.push(s);
        }
    };
    for q in &quoted {
        let q = q.trim();
        if !q.contains(char::is_whitespace)
            && let Some(s) = as_symbol(q, true)
        {
            add_symbol(s, &mut m);
        }
    }
    for w in text.split(|c: char| c.is_whitespace() || c == '`') {
        let w = w.trim_matches(|c: char| {
            !(c.is_ascii_alphanumeric() || c == '_' || c == ':' || c == '(' || c == ')')
        });
        let w = w.trim_start_matches(['(', ':']).trim_end_matches(':');
        let w = if w.ends_with(')') && !w.ends_with("()") { w.trim_end_matches(')') } else { w };
        if w.contains('.') || w.contains('/') {
            continue;
        }
        if let Some(s) = as_symbol(w, false) {
            add_symbol(s, &mut m);
        }
    }
    m
}

// ------------------------------------------------------------- the repository

/// What hippo reads of a repository, each file at most once.
pub struct Probe {
    root: PathBuf,
    exists: HashMap<String, bool>,
    /// Script names per defining file (package.json, Makefile, justfile).
    scripts: HashMap<String, Option<HashSet<String>>>,
    /// Root file names.
    listing: Option<Vec<String>>,
    /// Dependency names and top-level keys of the root package.json.
    pkg: Option<HashSet<String>>,
    pyproject: Option<String>,
    /// Whether a tracked file of this name exists, by bare name.
    names: HashMap<String, bool>,
}

impl Probe {
    pub fn new(root: &Path) -> Probe {
        Probe {
            root: root.to_path_buf(),
            exists: HashMap::new(),
            scripts: HashMap::new(),
            listing: None,
            pkg: None,
            pyproject: None,
            names: HashMap::new(),
        }
    }

    fn exists(&mut self, rel: &str) -> bool {
        let root = &self.root;
        *self.exists.entry(rel.to_string()).or_insert_with(|| root.join(rel).exists())
    }

    fn listing(&mut self) -> &[String] {
        let root = &self.root;
        self.listing.get_or_insert_with(|| {
            std::fs::read_dir(root)
                .map(|d| {
                    d.filter_map(|e| e.ok()).map(|e| e.file_name().to_string_lossy().into_owned()).collect()
                })
                .unwrap_or_default()
        })
    }

    fn pkg(&mut self) -> &HashSet<String> {
        let root = &self.root;
        self.pkg.get_or_insert_with(|| {
            let mut s = HashSet::new();
            let Ok(txt) = std::fs::read_to_string(root.join("package.json")) else { return s };
            let Ok(v) = serde_json::from_str::<serde_json::Value>(&txt) else { return s };
            if let Some(o) = v.as_object() {
                for (k, val) in o {
                    s.insert(format!("key:{k}"));
                    if k.ends_with("ependencies") {
                        for d in val.as_object().into_iter().flat_map(|d| d.keys()) {
                            s.insert(d.clone());
                        }
                    }
                }
            }
            s
        })
    }

    /// Scripts defined in `file` (relative to the root), None if it can't be read.
    fn scripts(&mut self, file: &str) -> Option<&HashSet<String>> {
        let root = &self.root;
        self.scripts.entry(file.to_string()).or_insert_with(|| read_scripts(&root.join(file))).as_ref()
    }

    /// Whether the repository visibly uses `tool`.
    fn present(&mut self, tool: &str) -> bool {
        let listed =
            |p: &mut Probe, pre: &[&str]| p.listing().iter().any(|f| pre.iter().any(|x| f.starts_with(x)));
        let dep = |p: &mut Probe, d: &str| p.pkg().contains(d);
        match tool {
            "npm" => self.exists("package-lock.json") || self.exists("npm-shrinkwrap.json"),
            "pnpm" => self.exists("pnpm-lock.yaml") || self.exists("pnpm-workspace.yaml"),
            "yarn" => self.exists("yarn.lock") || self.exists(".yarnrc.yml"),
            "bun" => self.exists("bun.lockb") || self.exists("bun.lock"),
            "pip" => listed(self, &["requirements"]),
            "poetry" => self.exists("poetry.lock") || self.pyproject().contains("[tool.poetry"),
            "uv" => self.exists("uv.lock"),
            "pipenv" => self.exists("Pipfile") || self.exists("Pipfile.lock"),
            "pdm" => self.exists("pdm.lock"),
            "jest" => listed(self, &["jest.config."]) || dep(self, "jest") || dep(self, "key:jest"),
            "vitest" => listed(self, &["vitest.config.", "vitest.workspace."]) || dep(self, "vitest"),
            "mocha" => listed(self, &[".mocharc"]) || dep(self, "mocha"),
            "eslint" => {
                listed(self, &["eslint.config.", ".eslintrc"])
                    || dep(self, "eslint")
                    || dep(self, "key:eslintConfig")
            }
            "biome" => listed(self, &["biome.json"]) || dep(self, "@biomejs/biome"),
            "prettier" => {
                listed(self, &[".prettierrc", "prettier.config."])
                    || dep(self, "prettier")
                    || dep(self, "key:prettier")
            }
            "webpack" => listed(self, &["webpack.config."]) || dep(self, "webpack"),
            "vite" => listed(self, &["vite.config."]) || dep(self, "vite"),
            "flake8" => self.exists(".flake8") || self.pyproject().contains("[tool.flake8"),
            "black" => self.pyproject().contains("[tool.black"),
            "isort" => self.exists(".isort.cfg") || self.pyproject().contains("[tool.isort"),
            "ruff" => {
                self.exists("ruff.toml")
                    || self.exists(".ruff.toml")
                    || self.pyproject().contains("[tool.ruff")
            }
            _ => false,
        }
    }

    /// Whether some tracked file (on disk) is called `name`, in any folder.
    fn has_name(&mut self, name: &str) -> bool {
        if let Some(&b) = self.names.get(name) {
            return b;
        }
        let found = tracked_named(&self.root, name);
        let b = found.is_none_or(|v| v.iter().any(|p| self.root.join(p).exists()));
        self.names.insert(name.to_string(), b);
        b
    }

    fn pyproject(&mut self) -> &str {
        let root = &self.root;
        self.pyproject
            .get_or_insert_with(|| std::fs::read_to_string(root.join("pyproject.toml")).unwrap_or_default())
    }

    /// The rival `tool` lost to, if the repository uses one instead of it.
    fn replaced_by(&mut self, tool: &str) -> Option<&'static str> {
        if self.present(tool) {
            return None;
        }
        RIVALS
            .iter()
            .filter(|g| g.contains(&tool))
            .flat_map(|g| g.iter().copied())
            .find(|&r| r != tool && self.present(r))
    }
}

/// Names of the scripts a package.json, Makefile or justfile defines.
fn read_scripts(path: &Path) -> Option<HashSet<String>> {
    let txt = std::fs::read_to_string(path).ok()?;
    let name = path.file_name()?.to_string_lossy().to_lowercase();
    let mut s = HashSet::new();
    if name == "package.json" {
        let v: serde_json::Value = serde_json::from_str(&txt).ok()?;
        if let Some(o) = v.get("scripts").and_then(|x| x.as_object()) {
            s.extend(o.keys().cloned());
        }
        return Some(s);
    }
    let just = name.contains("justfile");
    for line in txt.lines() {
        if line.starts_with([' ', '\t', '#']) || line.trim().is_empty() {
            continue;
        }
        // `target: deps` / `recipe arg: deps`; not `VAR := x` or `VAR = x`.
        let Some((head, rest)) = line.split_once(':') else { continue };
        // A just recipe's parameters may have defaults (`serve port="80":`).
        let first = head.split_whitespace().next().unwrap_or("");
        if rest.starts_with('=')
            || (if just { first.contains('=') } else { head.contains('=') })
            || head.contains('$')
        {
            continue;
        }
        let head = head.trim_start_matches('@');
        let names: Vec<&str> =
            if just { head.split_whitespace().take(1).collect() } else { head.split_whitespace().collect() };
        for n in names {
            if !n.starts_with('.') && !n.contains('%') {
                s.insert(n.to_string());
            }
        }
    }
    Some(s)
}

/// The file defining a runner's scripts, nearest `cwd` (both relative to the root).
fn script_file(probe: &mut Probe, runner: &str, cwd_rel: &Path) -> Option<String> {
    let names: &[&str] = match runner {
        "make" => &["GNUmakefile", "makefile", "Makefile"],
        "just" => &["justfile", "Justfile", ".justfile"],
        _ => &["package.json"],
    };
    for dir in cwd_rel.ancestors() {
        for n in names {
            let rel = rel_str(&dir.join(n));
            if probe.exists(&rel) {
                return Some(rel);
            }
        }
    }
    None
}

fn rel_str(p: &Path) -> String {
    p.components().map(|c| c.as_os_str().to_string_lossy()).collect::<Vec<_>>().join("/")
}

/// The references of `text` that hold in the repository right now: what is
/// recorded when a memory is saved.
pub fn holding(text: &str, repo: &Repo) -> Vec<Ref> {
    let mut m = mentions(text);
    let mut probe = Probe::new(&repo.root);
    let cwd_rel = repo.cwd.strip_prefix(&repo.root).map(Path::to_path_buf).unwrap_or_default();
    let mut out: Vec<Ref> = Vec::new();
    let mut files: Vec<String> = Vec::new();
    // A name with a space is one only if git tracks a file of exactly that
    // name; its parts are then no names of their own.
    let mut rest = text.to_string();
    for s in &m.spaced {
        let from_cwd = rel_str(&cwd_rel.join(s));
        if let Some(at) = [s, &from_cwd].into_iter().find(|p| probe.exists(p) && tracked_file(&repo.root, p))
        {
            files.push(at.clone());
        } else if !s.contains('/')
            && let Some([only]) = tracked_named(&repo.root, s).as_deref()
        {
            out.push(Ref::Name { name: s.clone(), path: only.clone() });
        } else {
            continue;
        }
        rest = rest.replace(s.as_str(), " ");
    }
    if rest != text {
        m = mentions(&rest);
    }
    for p in &m.paths {
        let from_cwd = rel_str(&cwd_rel.join(p));
        if probe.exists(p) {
            files.push(p.clone());
        } else if !cwd_rel.as_os_str().is_empty() && probe.exists(&from_cwd) {
            files.push(from_cwd);
        } else if !p.contains('/')
            && let Some([only]) = tracked_named(&repo.root, p).as_deref()
        {
            // A bare name that one tracked file has, somewhere in the tree.
            out.push(Ref::Name { name: p.clone(), path: only.clone() });
        }
    }
    // Only files git tracks: build output and local files (dist/, .env)
    // come and go without the memory being wrong.
    if let Some(tracked) = tracked(&repo.root, &files) {
        files.retain(|f| tracked.contains(f));
    }
    out.extend(files.into_iter().map(Ref::File));
    for (runner, name) in &m.commands {
        let Some(file) = script_file(&mut probe, runner, &cwd_rel) else { continue };
        if probe.scripts(&file).is_some_and(|s| s.contains(name)) {
            out.push(Ref::Script { runner: runner.clone(), file, name: name.clone() });
        }
    }
    for t in &m.tools {
        if probe.present(t) {
            out.push(Ref::Tool(t.to_string()));
        }
    }
    // Symbols can't be checked without searching the code: recorded as
    // mentioned, and only flagged if they were in the code at this commit.
    out.extend(m.symbols.iter().map(|s| Ref::Symbol(s.clone())));
    out
}

/// Which of `paths` (files or folders, relative to the root) git tracks,
/// read from the git index (spawning `git` costs more than the whole hook).
/// None when the index can't be read.
fn tracked(root: &Path, paths: &[String]) -> Option<HashSet<String>> {
    if paths.is_empty() {
        return Some(HashSet::new());
    }
    let data = std::fs::read(git_dir(root)?.join("index")).ok()?;
    let mut found: HashSet<String> = HashSet::new();
    for_each_indexed(&data, |p| {
        for w in paths {
            if p == w.as_bytes() || p.starts_with(w.as_bytes()) && p.get(w.len()) == Some(&b'/') {
                found.insert(w.clone());
            }
        }
    })?;
    Some(found)
}

/// Whether git tracks a file of exactly this path.
fn tracked_file(root: &Path, path: &str) -> bool {
    let mut found = false;
    if let Some(data) = git_dir(root).and_then(|d| std::fs::read(d.join("index")).ok()) {
        for_each_indexed(&data, |p| found |= p == path.as_bytes());
    }
    found
}

/// The tracked files called `name`, in any folder. None when the index
/// can't be read.
fn tracked_named(root: &Path, name: &str) -> Option<Vec<String>> {
    let data = std::fs::read(git_dir(root)?.join("index")).ok()?;
    let mut out = Vec::new();
    for_each_indexed(&data, |p| {
        let base = p.rsplit(|&c| c == b'/').next().unwrap_or(p);
        if base == name.as_bytes() {
            out.push(String::from_utf8_lossy(p).into_owned());
        }
    })?;
    Some(out)
}

/// Call `f` with the path of every entry of a git index (versions 2 to 4,
/// SHA-1). None if the data is not an index hippo can read.
fn for_each_indexed(d: &[u8], mut f: impl FnMut(&[u8])) -> Option<()> {
    for_each_entry(d, |p, _, _| f(p))
}

/// Call `f` with the path and size of every regular file git tracks at
/// `root` (no links, no submodules).
pub fn for_each_file(root: &Path, mut f: impl FnMut(&str, u64)) {
    let Some(data) = git_dir(root).and_then(|d| std::fs::read(d.join("index")).ok()) else { return };
    for_each_entry(&data, |p, mode, size| {
        if mode & 0o170000 == 0o100000
            && let Ok(p) = std::str::from_utf8(p)
        {
            f(p, size.into());
        }
    });
}

/// `for_each_indexed`, with each entry's mode and size.
fn for_each_entry(d: &[u8], mut f: impl FnMut(&[u8], u32, u32)) -> Option<()> {
    let u32_at = |i: usize| d.get(i..i + 4).map(|b| u32::from_be_bytes([b[0], b[1], b[2], b[3]]));
    if d.get(0..4)? != b"DIRC" {
        return None;
    }
    let version = u32_at(4)?;
    if !(2..=4).contains(&version) {
        return None;
    }
    let n = u32_at(8)? as usize;
    let mut at = 12;
    let mut path: Vec<u8> = Vec::new();
    for _ in 0..n {
        let start = at;
        let (mode, size) = (u32_at(at + 24)?, u32_at(at + 36)?);
        let flags = u16::from_be_bytes([*d.get(at + 60)?, *d.get(at + 61)?]);
        at += 62;
        if version >= 3 && flags & 0x4000 != 0 {
            at += 2;
        }
        if version == 4 {
            // Varint: how many bytes of the previous path to drop.
            let mut b = *d.get(at)?;
            at += 1;
            let mut strip = usize::from(b & 0x7f);
            while b & 0x80 != 0 {
                b = *d.get(at)?;
                at += 1;
                strip = ((strip + 1) << 7) | usize::from(b & 0x7f);
            }
            path.truncate(path.len().checked_sub(strip)?);
            let end = at + d.get(at..)?.iter().position(|&c| c == 0)?;
            path.extend_from_slice(&d[at..end]);
            at = end + 1;
        } else {
            let end = at + d.get(at..)?.iter().position(|&c| c == 0)?;
            path.clear();
            path.extend_from_slice(&d[at..end]);
            // Entries are padded with NULs to a multiple of 8 bytes.
            at = start + (end - start + 8) / 8 * 8;
        }
        f(&path, mode, size);
    }
    Some(())
}

/// Record where and when memory `id` was saved, with the references of its
/// text that hold now. Memories without any reference get no row.
pub fn record(conn: &Connection, id: i64, text: &str, repo: &Repo) -> Result<()> {
    let refs = holding(text, repo);
    if !versions::record(conn, id, text, &repo.root)? && refs.is_empty() {
        return Ok(());
    }
    let enc: Vec<String> = refs.iter().map(Ref::encode).collect();
    conn.execute(
        "INSERT OR REPLACE INTO memory_code (id, root, commit_sha, refs, gone) VALUES (?1, ?2, ?3, ?4, '')",
        params![id, repo.root.to_string_lossy(), head(&repo.root), enc.join("\n")],
    )?;
    Ok(())
}

/// Drop the symbols recorded for memory `id` that `text`, now masked, no
/// longer names: they were copied from the text as it was.
pub fn retain_named(conn: &Connection, id: i64, text: &str) -> Result<()> {
    versions::retain(conn, id, text)?;
    let row = conn
        .query_row("SELECT refs, gone FROM memory_code WHERE id = ?1", [id], |r| {
            Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?))
        })
        .ok();
    let Some((refs, gone)) = row else { return Ok(()) };
    let keep = |l: &&str| match Ref::decode(l) {
        Some(Ref::Symbol(s)) => text.contains(&s),
        _ => true,
    };
    let refs = refs.lines().filter(keep).collect::<Vec<_>>().join("\n");
    let gone = gone.lines().filter(|s| text.contains(s)).collect::<Vec<_>>().join("\n");
    conn.execute("UPDATE memory_code SET refs = ?1, gone = ?2 WHERE id = ?3", params![refs, gone, id])?;
    Ok(())
}

/// Record `new` as saved in the same repository as `old` (an edit made from
/// `hippo-mem ui`), checked against the code as it is now. Nothing if `old` has
/// no provenance.
pub fn carry(conn: &Connection, old: i64, new: i64, text: &str) -> Result<()> {
    let root: Option<String> =
        conn.query_row("SELECT root FROM memory_code WHERE id = ?1", [old], |r| r.get(0)).ok();
    let Some(root) = root.map(PathBuf::from).filter(|r| r.is_dir()) else { return Ok(()) };
    let repo = Repo { cwd: root.clone(), root, ns: String::new() };
    conn.execute("DELETE FROM memory_code WHERE id = ?1", [new])?;
    record(conn, new, text, &repo)
}

/// Keep what `old` recorded for `kept`, the parts of its text that `new` (a
/// new version of the same playbook) has unchanged: a file a step names that
/// was already gone when another step was edited is still gone.
pub fn inherit(conn: &Connection, old: i64, new: i64, kept: &[String]) -> Result<()> {
    let row = |id: i64| -> Option<(String, Option<String>, String, String)> {
        conn.query_row("SELECT root, commit_sha, refs, gone FROM memory_code WHERE id = ?1", [id], |r| {
            Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?))
        })
        .ok()
    };
    let Some((root, commit, refs, gone)) = row(old) else { return Ok(()) };
    let named: Vec<Mentions> = kept.iter().map(|t| mentions(t)).collect();
    let now = row(new);
    let mut out: Vec<Ref> = now.iter().flat_map(|n| n.2.lines()).filter_map(Ref::decode).collect();
    let had = out.len();
    for r in refs.lines().filter_map(Ref::decode) {
        if !out.contains(&r) && named.iter().any(|m| r.named_in(m)) {
            out.push(r);
        }
    }
    if out.len() == had && gone.is_empty() {
        return Ok(());
    }
    let enc: Vec<String> = out.iter().map(Ref::encode).collect();
    conn.execute(
        "INSERT OR REPLACE INTO memory_code (id, root, commit_sha, refs, gone) VALUES (?1, ?2, ?3, ?4, ?5)",
        // The old commit, which has what is gone since.
        params![new, now.map_or(root, |n| n.0), commit, enc.join("\n"), gone],
    )?;
    Ok(())
}

// ------------------------------------------------------------------- checking

/// A memory's recorded provenance.
#[derive(Clone, Debug)]
pub struct Prov {
    pub id: i64,
    pub ns: String,
    pub text: String,
    pub root: PathBuf,
    pub commit: Option<String>,
    pub refs: Vec<Ref>,
    /// Symbols the last full check found gone (a cache for the hooks).
    pub gone: Vec<String>,
}

/// Provenance of the live memories among `ids`, or of every live memory in
/// `nss` when `ids` is None.
pub fn load(conn: &Connection, ids: Option<&[i64]>, nss: &[&str]) -> Result<Vec<Prov>> {
    let base = "SELECT c.id, m.namespace, m.text, c.root, c.commit_sha, c.refs, c.gone
                FROM memory_code c JOIN memories m ON m.id = c.id WHERE m.superseded_by IS NULL";
    let row = |r: &rusqlite::Row| -> rusqlite::Result<Prov> {
        Ok(Prov {
            id: r.get(0)?,
            ns: r.get(1)?,
            text: r.get(2)?,
            root: PathBuf::from(r.get::<_, String>(3)?),
            commit: r.get(4)?,
            refs: r.get::<_, String>(5)?.lines().filter_map(Ref::decode).collect(),
            gone: r.get::<_, String>(6)?.lines().filter(|l| !l.is_empty()).map(str::to_string).collect(),
        })
    };
    let mut out = Vec::new();
    match ids {
        Some(ids) => {
            let mut s = conn.prepare_cached(&format!("{base} AND c.id = ?1"))?;
            for id in ids {
                if let Some(p) = s.query_map([id], row)?.next() {
                    out.push(p?);
                }
            }
        }
        None => {
            let mut s = conn.prepare_cached(&format!("{base} AND m.namespace = ?1 ORDER BY c.id"))?;
            for ns in nss {
                for p in s.query_map([ns], row)? {
                    out.push(p?);
                }
            }
        }
    }
    Ok(out)
}

/// Why a memory may be outdated.
#[derive(Clone, Debug, PartialEq)]
pub struct Reason {
    pub text: String,
    /// A file it names was renamed: (old, new).
    pub renamed: Option<(String, String)>,
}

impl Reason {
    fn plain(text: String) -> Reason {
        Reason { text, renamed: None }
    }
}

/// The checks that cost no more than a few file reads: files, scripts, tools,
/// and symbols the last full check found gone.
pub fn quick(p: &Prov, probe: &mut Probe) -> Vec<Reason> {
    let mut out = Vec::new();
    for r in &p.refs {
        match r {
            Ref::File(f) if !probe.exists(f) => out.push(Reason::plain(format!("{f} no longer exists"))),
            // Moved files keep their name: only gone when no file has it.
            Ref::Name { name, path } if !probe.exists(path) && !probe.has_name(name) => {
                out.push(Reason::plain(format!("{name} ({path}) no longer exists")))
            }
            Ref::Script { runner, file, name } => {
                // A runner switch (npm -> pnpm) is the tool check's to report.
                let defined = probe.scripts(file).is_some_and(|s| s.contains(name));
                if !defined {
                    let what = match runner.as_str() {
                        "make" => "target",
                        "just" => "recipe",
                        _ => "script",
                    };
                    let gone = if probe.exists(file) {
                        format!("is no longer in {file}")
                    } else {
                        format!("is gone ({file} was removed)")
                    };
                    out.push(Reason::plain(format!("{what} \"{name}\" ({runner}) {gone}")));
                }
            }
            Ref::Tool(t) => {
                if let Some(r) = probe.replaced_by(t) {
                    out.push(Reason::plain(format!("the repo now uses {r}, not {t}")));
                }
            }
            _ => {}
        }
    }
    for s in &p.gone {
        out.push(Reason::plain(format!("`{s}` no longer appears in the code")));
    }
    out
}

/// The root to check `p` against: the repository hippo runs in when it is
/// the memory's project, else where it was saved (if still there).
fn root_for<'a>(p: &'a Prov, here: Option<&'a Repo>) -> Option<&'a Path> {
    match here {
        Some(r) if r.ns == p.ns => Some(&r.root),
        _ => p.root.is_dir().then_some(p.root.as_path()),
    }
}

/// What `versions` finds of all of `provs`, by id.
fn version_reasons(
    conn: &Connection,
    provs: &[Prov],
    here: Option<&Repo>,
    full: bool,
) -> HashMap<i64, Vec<String>> {
    let of = provs.iter().filter_map(|p| Some((p.id, p.commit.clone()?, root_for(p, here)?.to_path_buf())));
    versions::reasons(conn, &of.collect::<Vec<_>>(), full)
}

/// Short notes for memories about to be shown to an agent, by id:
/// "may be outdated: src/old.rs no longer exists". Quick checks only.
pub fn notes(conn: &Connection, ids: &[i64], here: Option<&Repo>) -> HashMap<i64, String> {
    let mut out = HashMap::new();
    if ids.is_empty() {
        return out;
    }
    let Ok(provs) = load(conn, Some(ids), &[]) else { return out };
    let mut probes: HashMap<PathBuf, Probe> = HashMap::new();
    let mut versions = version_reasons(conn, &provs, here, false);
    for p in &provs {
        let Some(root) = root_for(p, here) else { continue };
        let probe = probes.entry(root.to_path_buf()).or_insert_with(|| Probe::new(root));
        let mut reasons = quick(p, probe);
        reasons.extend(versions.remove(&p.id).into_iter().flatten().map(Reason::plain));
        if let Some(n) = note(&reasons) {
            out.insert(p.id, n);
        }
    }
    out
}

/// `notes` for the parts of one memory (a playbook's steps): by index, the
/// parts that name something that changed.
pub fn by_step(conn: &Connection, id: i64, parts: &[String], here: Option<&Repo>) -> HashMap<usize, String> {
    let mut out = HashMap::new();
    let Ok(provs) = load(conn, Some(&[id]), &[]) else { return out };
    let Some(p) = provs.first() else { return out };
    let Some(root) = root_for(p, here) else { return out };
    let mut probe = Probe::new(root);
    for (i, text) in parts.iter().enumerate() {
        let m = mentions(text);
        let refs: Vec<Ref> = p.refs.iter().filter(|r| r.named_in(&m)).cloned().collect();
        let gone: Vec<String> = p.gone.iter().filter(|s| m.symbols.contains(s)).cloned().collect();
        if let Some(n) = note(&quick(&Prov { refs, gone, ..p.clone() }, &mut probe)) {
            out.insert(i, n);
        }
    }
    out
}

/// "may be outdated: a; b" from up to two reasons (and a count of the rest).
pub fn note(reasons: &[Reason]) -> Option<String> {
    if reasons.is_empty() {
        return None;
    }
    let mut s = reasons.iter().take(2).map(|r| r.text.as_str()).collect::<Vec<_>>().join("; ");
    if reasons.len() > 2 {
        s.push_str(&format!("; {} more", reasons.len() - 2));
    }
    Some(format!("may be outdated: {s}"))
}

/// A memory the full check found possibly outdated.
#[derive(Clone, Debug)]
pub struct Finding {
    pub id: i64,
    pub ns: String,
    pub text: String,
    pub reasons: Vec<Reason>,
    /// The text with renamed paths replaced, when every reason is a rename.
    pub fix: Option<String>,
}

fn git(root: &Path, args: &[&str]) -> Option<String> {
    let o = Command::new("git")
        .arg("-C")
        .arg(root)
        .args(args)
        .stderr(std::process::Stdio::null())
        .output()
        .ok()?;
    o.status.success().then(|| String::from_utf8_lossy(&o.stdout).into_owned())
}

/// Of `commits`, those that the repository with git directory `git` (the one its
/// worktrees share) has. Looked up in its files: a git that is missing, or refuses a
/// folder of another owner, must not read as "it has none".
pub fn had<'a>(git: &Path, commits: &'a [String]) -> Vec<&'a String> {
    let mut left: Vec<&String> = commits.iter().filter(|c| is_sha(c)).collect();
    let mut found = Vec::new();
    let mut dirs = vec![git.join("objects")];
    let mut i = 0;
    while i < dirs.len() && i < 20 && !left.is_empty() {
        let d = dirs[i].clone();
        i += 1;
        let (here, rest) = left.into_iter().partition(|c| d.join(&c[..2]).join(&c[2..]).is_file());
        left = rest;
        found.extend::<Vec<_>>(here);
        for e in std::fs::read_dir(d.join("pack")).into_iter().flatten().flatten() {
            let p = e.path();
            if left.is_empty() {
                break;
            }
            if p.extension().is_some_and(|x| x == "idx") && p.with_extension("pack").exists() {
                let (here, rest) = left.into_iter().partition(|c| in_pack(&p, c).unwrap_or(false));
                left = rest;
                found.extend::<Vec<_>>(here);
            }
        }
        // A clone that borrows from another folder says which.
        let more = std::fs::read_to_string(d.join("info/alternates")).unwrap_or_default();
        dirs.extend(more.lines().filter(|l| !l.is_empty() && !l.starts_with('#')).map(|l| d.join(l)));
    }
    found
}

/// Whether the pack with this index (version 2) has `sha`: a table of how many names
/// begin with up to each byte, then all names in order.
fn in_pack(idx: &Path, sha: &str) -> Option<bool> {
    use std::io::{Read, Seek, SeekFrom};
    let want: Vec<u8> = (0..sha.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(sha.get(i..i + 2)?, 16).ok())
        .collect::<Option<_>>()?;
    let mut f = std::fs::File::open(idx).ok()?;
    let mut head = [0u8; 8 + 1024];
    f.read_exact(&mut head).ok()?;
    if head[..8] != [0xff, b't', b'O', b'c', 0, 0, 0, 2] {
        return None;
    }
    let upto = |b: usize| {
        let at = 8 + 4 * b;
        u64::from(u32::from_be_bytes([head[at], head[at + 1], head[at + 2], head[at + 3]]))
    };
    let first = usize::from(want[0]);
    let (mut lo, mut hi) = (if first == 0 { 0 } else { upto(first - 1) }, upto(first));
    let mut name = vec![0u8; want.len()];
    while lo < hi {
        let mid = lo + (hi - lo) / 2;
        f.seek(SeekFrom::Start(head.len() as u64 + mid * want.len() as u64)).ok()?;
        f.read_exact(&mut name).ok()?;
        match name.cmp(&want) {
            std::cmp::Ordering::Equal => return Some(true),
            std::cmp::Ordering::Less => lo = mid + 1,
            std::cmp::Ordering::Greater => hi = mid,
        }
    }
    Some(false)
}

/// When the oldest of the first commits that HEAD comes from was made. An error where git
/// cannot say.
pub fn first_commit(root: &Path) -> Result<i64> {
    let out = git(root, &["log", "--max-parents=0", "--format=%ct", "HEAD"]).context("git failed")?;
    out.lines().filter_map(|l| l.trim().parse().ok()).min().context("no commit")
}

/// Renames between `commit` and the working tree: old path -> new path.
fn renames(root: &Path, commit: &str) -> HashMap<String, String> {
    let mut out = HashMap::new();
    let Some(s) = git(root, &["diff", "-M", "--name-status", "-z", "--diff-filter=R", commit]) else {
        return out;
    };
    let f: Vec<&str> = s.split('\0').collect();
    let mut i = 0;
    while i + 2 < f.len() {
        if f[i].starts_with('R') {
            out.insert(f[i + 1].to_string(), f[i + 2].to_string());
            i += 3;
        } else {
            i += 1;
        }
    }
    out
}

/// Which of `words` occur as whole words in the code: at `commit`, or in the
/// working tree (tracked and untracked files) when None.
fn grep_words(root: &Path, words: &[&String], commit: Option<&str>) -> Option<HashSet<String>> {
    if words.is_empty() {
        return Some(HashSet::new());
    }
    let mut args: Vec<&str> = vec!["grep", "-I", "-h", "-o", "-w", "-F"];
    if commit.is_none() {
        args.push("--untracked");
    }
    for w in words {
        args.push("-e");
        args.push(w);
    }
    if let Some(c) = commit {
        args.push(c);
    }
    let o = Command::new("git")
        .arg("-C")
        .arg(root)
        .args(&args)
        .stderr(std::process::Stdio::null())
        .output()
        .ok()?;
    // Exit status 1 means no match at all.
    match o.status.code() {
        Some(0) | Some(1) => {}
        _ => return None,
    }
    let s = String::from_utf8_lossy(&o.stdout);
    Some(s.lines().map(|l| l.rsplit(':').next().unwrap_or(l).to_string()).collect())
}

/// The full check of every memory with provenance in `nss`: the quick checks,
/// renames (git), and symbols present at the memory's commit but nowhere in
/// the code now (git grep). Updates the cache the hooks read.
pub fn scan(conn: &Connection, nss: &[&str], here: Option<&Repo>) -> Result<Vec<Finding>> {
    let provs = load(conn, None, nss)?;
    let mut probes: HashMap<PathBuf, Probe> = HashMap::new();
    let mut renames_at: HashMap<(PathBuf, String), HashMap<String, String>> = HashMap::new();
    // Symbols: one grep per (root, commit) and one per root for now.
    let mut by_commit: HashMap<(PathBuf, String), HashSet<String>> = HashMap::new();
    let mut by_root: HashMap<PathBuf, HashSet<String>> = HashMap::new();
    for p in &provs {
        let (Some(root), Some(c)) = (root_for(p, here), &p.commit) else { continue };
        for r in &p.refs {
            if let Ref::Symbol(s) = r {
                by_commit.entry((root.to_path_buf(), c.clone())).or_default().insert(s.clone());
                by_root.entry(root.to_path_buf()).or_default().insert(s.clone());
            }
        }
    }
    let mut then: HashMap<(PathBuf, String), Option<HashSet<String>>> = HashMap::new();
    for (k, syms) in &by_commit {
        let w: Vec<&String> = syms.iter().collect();
        then.insert(k.clone(), grep_words(&k.0, &w, Some(&k.1)));
    }
    let mut now: HashMap<PathBuf, Option<HashSet<String>>> = HashMap::new();
    for (root, syms) in &by_root {
        let w: Vec<&String> = syms.iter().collect();
        now.insert(root.clone(), grep_words(root, &w, None));
    }

    let mut out = Vec::new();
    let mut versions = version_reasons(conn, &provs, here, true);
    let mut upd = conn.prepare_cached("UPDATE memory_code SET gone = ?1 WHERE id = ?2")?;
    for p in &provs {
        let Some(root) = root_for(p, here) else { continue };
        let probe = probes.entry(root.to_path_buf()).or_insert_with(|| Probe::new(root));
        // Symbols gone since the memory's commit.
        let mut gone: Vec<String> = Vec::new();
        if let Some(c) = &p.commit
            && let (Some(Some(t)), Some(Some(n))) =
                (then.get(&(root.to_path_buf(), c.clone())), now.get(&root.to_path_buf()))
        {
            for r in &p.refs {
                if let Ref::Symbol(s) = r
                    && t.contains(s)
                    && !n.contains(s)
                {
                    gone.push(s.clone());
                }
            }
        }
        if gone != p.gone {
            upd.execute(params![gone.join("\n"), p.id])?;
        }
        let fresh = Prov { gone, ..p.clone() };
        let mut reasons = quick(&fresh, probe);
        reasons.extend(versions.remove(&p.id).into_iter().flatten().map(Reason::plain));
        if reasons.is_empty() {
            continue;
        }
        // Missing files: renamed?
        if let Some(c) = &p.commit {
            // (path, the reason's text, how the text names it, whether by bare name)
            let missing: Vec<(&String, String, &String, bool)> = p
                .refs
                .iter()
                .filter_map(|r| match r {
                    Ref::File(f) => Some((f, format!("{f} no longer exists"), f, false)),
                    Ref::Name { name, path } => {
                        Some((path, format!("{name} ({path}) no longer exists"), name, true))
                    }
                    _ => None,
                })
                .filter(|(f, ..)| !probe.exists(f))
                .collect();
            if !missing.is_empty() {
                let map =
                    renames_at.entry((root.to_path_buf(), c.clone())).or_insert_with(|| renames(root, c));
                for r in reasons.iter_mut() {
                    for (f, text, named, bare) in &missing {
                        if r.text == *text
                            && let Some(new) = renamed_to(map, f)
                            && probe.exists(&new)
                        {
                            let to = if *bare {
                                new.rsplit('/').next().unwrap_or(&new).to_string()
                            } else {
                                new.clone()
                            };
                            r.text = if *bare {
                                format!("{named} was renamed to {new}")
                            } else {
                                format!("{f} was renamed to {new}")
                            };
                            r.renamed = Some(((*named).clone(), to));
                        }
                    }
                }
            }
        }
        let fix = reasons.iter().all(|r| r.renamed.is_some()).then(|| {
            let mut t = p.text.clone();
            for r in &reasons {
                if let Some((old, new)) = &r.renamed {
                    t = t.replace(old.as_str(), new.as_str());
                }
            }
            t
        });
        let fix = fix.filter(|t| *t != p.text);
        out.push(Finding { id: p.id, ns: p.ns.clone(), text: p.text.clone(), reasons, fix });
    }
    Ok(out)
}

/// Where a file went: renamed itself, or inside a renamed directory.
fn renamed_to(map: &HashMap<String, String>, f: &str) -> Option<String> {
    if let Some(n) = map.get(f) {
        return Some(n.clone());
    }
    // A directory: every file under it moved to one place.
    let prefix = format!("{f}/");
    let mut dest: Option<String> = None;
    for (old, new) in map.iter().filter(|(o, _)| o.starts_with(&prefix)) {
        let rest = &old[prefix.len()..];
        let d = new.strip_suffix(rest)?.trim_end_matches('/').to_string();
        if dest.as_ref().is_some_and(|x| *x != d) {
            return None;
        }
        dest = Some(d);
    }
    dest
}

/// Record a memory again against the code as it is now ("still true"):
/// references that no longer hold stop being checked.
pub fn reanchor(conn: &Connection, id: i64) -> Result<bool> {
    let p = load(conn, Some(&[id]), &[])?;
    let Some(p) = p.into_iter().next() else { return Ok(false) };
    if !p.root.is_dir() {
        return Ok(false);
    }
    conn.execute("DELETE FROM memory_code WHERE id = ?1", [id])?;
    let repo = Repo { cwd: p.root.clone(), root: p.root.clone(), ns: p.ns.clone() };
    // Keep only what was recorded before and still holds.
    let before: HashSet<Ref> = p.refs.into_iter().collect();
    let refs: Vec<Ref> = holding(&p.text, &repo).into_iter().filter(|r| before.contains(r)).collect();
    if versions::record(conn, id, &p.text, &p.root)? || !refs.is_empty() {
        let enc: Vec<String> = refs.iter().map(Ref::encode).collect();
        conn.execute(
            "INSERT INTO memory_code (id, root, commit_sha, refs, gone) VALUES (?1, ?2, ?3, ?4, '')",
            params![id, p.root.to_string_lossy(), head(&p.root), enc.join("\n")],
        )?;
    }
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_paths_but_not_urls_products_or_slashed_words() {
        let m = mentions(
            "Deploy with ./scripts/deploy.sh; config in src/config/app.ts and package.json. \
             See https://example.com/docs/a.md, Node.js and Next.js, CI/CD, and/or Fly.io, \
             feature/login, v1.2, e.g. ~/.ssh/config and /etc/hosts.",
        );
        assert_eq!(m.paths, ["scripts/deploy.sh", "src/config/app.ts", "package.json"]);
    }

    #[test]
    fn finds_commands_tools_and_symbols() {
        let m = mentions(
            "Run `pnpm run build` then `make deploy`; tests use Jest. `parseConfig()` and UserService live in src/.",
        );
        assert_eq!(m.commands, [("pnpm".into(), "build".into()), ("make".into(), "deploy".into())]);
        assert_eq!(m.tools, ["pnpm", "jest"]);
        assert_eq!(m.symbols, ["parseConfig", "UserService"]);
        let m = mentions("We moved to GitHub Actions and TypeScript; the load_config helper reads env vars.");
        assert_eq!(m.symbols, ["load_config"]);
    }

    #[test]
    fn reads_makefile_and_justfile_targets() {
        let dir = std::env::temp_dir().join(format!("hippo-stale-mk-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(
            dir.join("Makefile"),
            "VAR := x\nOUT = y\n.PHONY: a\nbuild test: deps\n\tcc\n%.o: %.c\n",
        )
        .unwrap();
        std::fs::write(
            dir.join("justfile"),
            "set shell := [\"bash\"]\nserve port=\"80\": build\n  x\n@lint:\n  y\n",
        )
        .unwrap();
        let mk = read_scripts(&dir.join("Makefile")).unwrap();
        assert!(mk.contains("build") && mk.contains("test") && !mk.contains("VAR") && !mk.contains(".PHONY"));
        let j = read_scripts(&dir.join("justfile")).unwrap();
        assert!(j.contains("serve") && j.contains("lint") && !j.contains("set"), "{j:?}");
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn head_follows_refs_and_worktree_files() {
        let dir = std::env::temp_dir().join(format!("hippo-stale-head-{}", std::process::id()));
        let gd = dir.join("real.git");
        std::fs::create_dir_all(gd.join("refs/heads")).unwrap();
        std::fs::create_dir_all(dir.join("wt")).unwrap();
        let sha = "0123456789abcdef0123456789abcdef01234567";
        std::fs::write(gd.join("HEAD"), "ref: refs/heads/main\n").unwrap();
        std::fs::write(gd.join("packed-refs"), format!("# pack\n{sha} refs/heads/main\n")).unwrap();
        std::fs::write(dir.join("wt/.git"), format!("gitdir: {}\n", gd.display())).unwrap();
        assert_eq!(head(&dir.join("wt")).as_deref(), Some(sha));
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn reads_the_git_index_like_git_does() {
        if Command::new("git").arg("--version").output().is_err() {
            return;
        }
        let dir = std::env::temp_dir().join(format!("hippo-stale-index-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        for f in
            ["a.txt", "src/lib/deep/x.rs", "src/lib/deep/y.rs", "src/lib/z.rs", "docs/a-very-long-name.md"]
        {
            std::fs::create_dir_all(dir.join(f).parent().unwrap()).unwrap();
            std::fs::write(dir.join(f), f).unwrap();
        }
        std::fs::write(dir.join("untracked.txt"), "x").unwrap();
        let git = |args: &[&str]| {
            assert!(Command::new("git").arg("-C").arg(&dir).args(args).output().unwrap().status.success())
        };
        git(&["init", "-q"]);
        git(&["add", "a.txt", "src", "docs"]);
        let want: Vec<String> =
            ["a.txt", "src/lib", "src/lib/deep/y.rs", "docs/a-very-long-name.md", "untracked.txt", "src/li"]
                .map(String::from)
                .to_vec();
        for v in ["2", "3", "4"] {
            git(&["update-index", "--index-version", v]);
            let t = tracked(&dir, &want).unwrap();
            let mut t: Vec<&str> = t.iter().map(String::as_str).collect();
            t.sort_unstable();
            assert_eq!(
                t,
                ["a.txt", "docs/a-very-long-name.md", "src/lib", "src/lib/deep/y.rs"],
                "index v{v}"
            );
        }
        std::fs::remove_dir_all(&dir).unwrap();
    }

    /// A word beside letters that are not ASCII is still found whole: a
    /// quicker pattern with `\b` took them for its own, and `tidy` said of
    /// names in the code that they were gone.
    #[test]
    fn a_name_beside_other_letters_is_found() {
        if Command::new("git").arg("--version").output().is_err() {
            return;
        }
        let dir = std::env::temp_dir().join(format!("hippo-stale-words-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("a.py"), "調用parse_config函数\ncaféother_name\n").unwrap();
        assert!(Command::new("git").arg("-C").arg(&dir).args(["init", "-q"]).status().unwrap().success());
        let words: Vec<String> =
            ["parse_config", "other_name"].into_iter().chain(["a_b"; 12]).map(str::to_string).collect();
        let found = grep_words(&dir, &words.iter().collect::<Vec<_>>(), None);
        // Whether git takes them for part of the word is its locale's to say;
        // what 0.39.0 found is what is found.
        let plain = Command::new("git")
            .arg("-C")
            .arg(&dir)
            .args([
                "grep",
                "-I",
                "-h",
                "-o",
                "-w",
                "-F",
                "--untracked",
                "-e",
                "parse_config",
                "-e",
                "other_name",
            ])
            .output()
            .unwrap();
        let plain: HashSet<String> =
            String::from_utf8_lossy(&plain.stdout).lines().map(str::to_string).collect();
        assert_eq!(found.unwrap(), plain);
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// The staleness benchmark (eval/staleness/scenario.json): repositories
    /// built in a temp folder, memories saved in them, refactors committed,
    /// then every memory's flag compared with its label. Run with
    /// `cargo test staleness_benchmark -- --nocapture` for the report.
    #[test]
    fn staleness_benchmark() {
        if Command::new("git").arg("--version").output().is_err() {
            eprintln!("staleness benchmark skipped: no git");
            return;
        }
        for name in ["scenario", "heldout"] {
            let (n_stale, n_valid, scores) = bench(name);
            assert!(n_stale >= 60 && n_valid >= 60);
            for (p, _) in &scores {
                assert!(*p >= 0.95, "{name}: precision {p}");
            }
            // Recall counts stale memories no code reference reveals (a port,
            // a region): the held-out set, written blind, has more of them.
            let floor = if name == "scenario" { 0.8 } else { 0.65 };
            assert!(scores[1].1 >= floor, "{name}: recall of the full check {}", scores[1].1);
        }
    }

    /// Run eval/staleness/<name>.json; returns the stale and valid counts and
    /// (precision, recall) of: the hook before any full check, the full
    /// check, the hook after it.
    fn bench(name: &str) -> (usize, usize, Vec<(f64, f64)>) {
        use crate::engine::Engine;
        use serde_json::Value;
        let file = Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("eval/staleness/{name}.json"));
        let sc: Value = serde_json::from_str(&std::fs::read_to_string(file).unwrap()).unwrap();
        let base = std::env::temp_dir().join(format!("hippo-stale-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        std::fs::create_dir_all(&base).unwrap();
        let base = dunce::canonicalize(&base).unwrap();
        let run = |root: &Path, args: &[&str]| {
            let o = Command::new("git")
                .arg("-C")
                .arg(root)
                .args(["-c", "user.name=hippo", "-c", "user.email=hippo@example.invalid"])
                .args(["-c", "commit.gpgsign=false", "-c", "core.hooksPath=/dev/null"])
                .args(args)
                .output()
                .unwrap();
            assert!(o.status.success(), "git {args:?}: {}", String::from_utf8_lossy(&o.stderr));
        };
        let write = |root: &Path, rel: &str, content: &str| {
            let p = root.join(rel);
            std::fs::create_dir_all(p.parent().unwrap()).unwrap();
            std::fs::write(p, content).unwrap();
        };
        let mut e = Engine::in_memory(None).unwrap();
        // (id, repo, text, stale, kind)
        let mut labels: Vec<(i64, String, String, bool, String)> = Vec::new();
        let mut nss: Vec<String> = vec![crate::mcp::GLOBAL.to_string()];
        for repo in sc["repos"].as_array().unwrap() {
            let name = repo["name"].as_str().unwrap();
            let root = base.join(name);
            std::fs::create_dir_all(&root).unwrap();
            for (rel, content) in repo["files"].as_object().unwrap() {
                write(&root, rel, content.as_str().unwrap());
            }
            // Build output and local files git ignores.
            for (rel, content) in repo["untracked"].as_object().into_iter().flatten() {
                write(&root, rel, content.as_str().unwrap());
            }
            run(&root, &["init", "-q"]);
            run(&root, &["add", "-A"]);
            run(&root, &["commit", "-q", "--no-verify", "-m", "initial"]);
            nss.push(name.to_string());
            for m in repo["memories"].as_array().unwrap() {
                let text = m["text"].as_str().unwrap();
                let global = m["global"].as_bool().unwrap_or(false);
                let cwd = root.join(m["cwd"].as_str().unwrap_or(""));
                e.code = if global { None } else { Repo::detect(&cwd, name) };
                let ns = if global { crate::mcp::GLOBAL } else { name };
                let o = e.remember(ns, text, None, &[], None).unwrap();
                assert!(o.duplicate_of.is_none(), "{text}");
                let kind = m["kind"].as_str().unwrap().to_string();
                labels.push((o.id, name.to_string(), text.to_string(), m["stale"].as_bool().unwrap(), kind));
            }
            for op in repo["refactor"].as_array().unwrap() {
                let s = |k: &str| op[k].as_str().unwrap();
                match s("op") {
                    "write" => write(&root, s("path"), s("content")),
                    "rm" => run(&root, &["rm", "-r", "-q", s("path")]),
                    // An untracked file or folder removed (a clean build).
                    "delete" => {
                        let p = root.join(s("path"));
                        if p.is_dir() {
                            std::fs::remove_dir_all(p).unwrap()
                        } else {
                            std::fs::remove_file(p).unwrap()
                        }
                    }
                    "mv" => {
                        std::fs::create_dir_all(root.join(s("to")).parent().unwrap()).unwrap();
                        run(&root, &["mv", s("from"), s("to")]);
                    }
                    other => panic!("unknown op {other}"),
                }
            }
            run(&root, &["add", "-A"]);
            run(&root, &["commit", "-q", "--no-verify", "-m", "refactor"]);
        }
        e.code = None;
        let ids: Vec<i64> = labels.iter().map(|l| l.0).collect();
        let nss: Vec<&str> = nss.iter().map(String::as_str).collect();
        let cold: HashSet<i64> = notes(e.conn(), &ids, None).into_keys().collect();
        let found = scan(e.conn(), &nss, None).unwrap();
        let full: HashSet<i64> = found.iter().map(|f| f.id).collect();
        let warm: HashSet<i64> = notes(e.conn(), &ids, None).into_keys().collect();

        let stale_n = labels.iter().filter(|l| l.3).count();
        let valid_n = labels.len() - stale_n;
        println!(
            "\nstaleness benchmark {name}: {} memories ({stale_n} stale, {valid_n} still valid)\n",
            labels.len()
        );
        println!("{:<34} {:>9} {:>7} {:>5} {:>5}", "check", "precision", "recall", "fp", "fn");
        let mut scores = Vec::new();
        for (label, flagged) in [
            ("prompt hook, before any full check", &cold),
            ("full check (tidy, doctor, ui)", &full),
            ("prompt hook, after a full check", &warm),
        ] {
            let tp = labels.iter().filter(|l| l.3 && flagged.contains(&l.0)).count();
            let fp = labels.iter().filter(|l| !l.3 && flagged.contains(&l.0)).count();
            let p = if tp + fp == 0 { 1.0 } else { tp as f64 / (tp + fp) as f64 };
            let r = tp as f64 / stale_n as f64;
            println!("{label:<34} {:>8.1}% {:>6.1}% {fp:>5} {:>5}", 100.0 * p, 100.0 * r, stale_n - tp);
            scores.push((p, r));
        }
        let mut kinds: Vec<&str> = labels.iter().map(|l| l.4.as_str()).collect();
        kinds.sort_unstable();
        kinds.dedup();
        println!("\nper kind (full check): flagged / memories");
        for k in kinds {
            let of: Vec<_> = labels.iter().filter(|l| l.4 == k).collect();
            let st = if of[0].3 { "stale" } else { "valid" };
            println!(
                "  {st} {k:<16} {:>2} / {:>2}",
                of.iter().filter(|l| full.contains(&l.0)).count(),
                of.len()
            );
        }
        println!("\nmistakes (full check):");
        for l in &labels {
            if l.3 != full.contains(&l.0) {
                let why = found.iter().find(|f| f.id == l.0).map(|f| note(&f.reasons).unwrap_or_default());
                println!(
                    "  {} [{}] {} {}",
                    if l.3 { "missed" } else { "false alarm" },
                    l.1,
                    l.2,
                    why.unwrap_or_default()
                );
            }
        }
        println!("\nsample notes:");
        for f in found.iter().take(6) {
            println!("  #{} {}  ({})", f.id, f.text, note(&f.reasons).unwrap_or_default());
        }
        std::fs::remove_dir_all(&base).unwrap();
        (stale_n, valid_n, scores)
    }
}
