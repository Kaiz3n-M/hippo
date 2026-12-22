//! The versions a project pins, read from the few files that are for that:
//! manifests, version files, Dockerfiles, compose, CI, Terraform. Each format
//! has its known keys and nothing else is looked at. Anything not plainly a
//! version (a variable, a range with a choice, a branch) is not there.

use super::squash;
use regex::Regex;
use serde_json::Value as Json;
use std::collections::{HashMap, HashSet};
use toml_edit::{DocumentMut, Item};

/// One version set in a file.
#[derive(Clone, Debug, PartialEq)]
pub struct Pin {
    /// Where, within the file: `dependencies.react`, `FROM node`.
    pub key: String,
    /// What it is the version of, as the file has it: `react`, `node`.
    pub name: String,
    pub version: String,
    /// The lowest one allowed (`>=20`), not the one used.
    pub floor: bool,
    /// A dependency from a registry, not a language, a tool or an image.
    pub lib: bool,
    /// The file has this key with another version as well.
    pub split: bool,
}

#[rustfmt::skip]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Format {
    PackageJson, Composer, DotNetJson, Cargo, Pyproject, Pipfile, Catalog, Toolchain, Mise, Requirements, GoMod, Gemfile, Mix,
    Maven, Gradle, DotNet, Whole, ToolVersions, Docker, Compose, Ci, PreCommit, Makefile, Terraform,
}

/// Folders and files of CI, without the leading dot.
#[rustfmt::skip]
const CI: &[&str] = &[
    "github/workflows/", "github/actions/", "gitlab-ci", "circleci/", "woodpecker", "drone.y", "azure-pipelines",
    "bitbucket-pipelines", "forgejo/workflows/", "gitea/workflows/", "buildkite/",
];

/// What a file is read as, by its path (with `/`); None for all others.
#[rustfmt::skip]
pub fn format(path: &str) -> Option<Format> {
    use Format::*;
    let l = path.rsplit('/').next().unwrap_or(path).to_ascii_lowercase();
    let (name, end) = l.rsplit_once('.').unwrap_or((&l, ""));
    let yaml = ["yml", "yaml"].contains(&end);
    let ci = path.trim_start_matches('.');
    Some(match l.as_str() {
        "package.json" => PackageJson,
        "composer.json" => Composer,
        "global.json" | "dotnet-tools.json" => DotNetJson,
        "cargo.toml" => Cargo,
        "pyproject.toml" => Pyproject,
        "pipfile" => Pipfile,
        "libs.versions.toml" => Catalog,
        "rust-toolchain.toml" => Toolchain,
        "mise.toml" | ".mise.toml" => Mise,
        "go.mod" => GoMod,
        "gemfile" | "gemfile.lock" => Gemfile,
        "mix.exs" => Mix,
        "makefile" => Makefile,
        "pom.xml" => Maven,
        "build.gradle" | "build.gradle.kts" | "settings.gradle" | "settings.gradle.kts" | "gradle.properties"
        | "gradle-wrapper.properties" | "maven-wrapper.properties" => Gradle,
        ".nvmrc" | ".node-version" | ".python-version" | ".ruby-version" | ".java-version" | ".go-version"
        | ".terraform-version" | ".php-version" | "rust-toolchain" | "go_version" | "node_version" => Whole,
        ".tool-versions" => ToolVersions,
        ".pre-commit-config.yaml" => PreCommit,
        _ if name.starts_with("requirements") && ["txt", "in"].contains(&end) => Requirements,
        _ if ["csproj", "fsproj", "props"].contains(&end) => DotNet,
        _ if l.starts_with("dockerfile") || end == "dockerfile" || l.starts_with("containerfile") => Docker,
        _ if yaml && l.contains("compose") => Compose,
        _ if yaml && CI.iter().any(|c| ci.starts_with(c)) => Ci,
        _ if end == "tf" => Terraform,
        _ => return None,
    })
}

/// A version and nothing else: 1 to 4 numbers.
pub fn is_version(s: &str) -> bool {
    s.len() <= 24 && re!(r"^[0-9]{1,4}(?:\.[0-9]{1,6}){0,3}$").is_match(s)
}

/// The version `raw` asks for, and whether it is only the lowest one.
fn constraint(raw: &str) -> Option<(String, bool)> {
    if raw.len() > 60 {
        return None;
    }
    // `.x`, `.*` and what follows the numbers (-beta.1, +build) are not kept.
    let c = re!(
        r"^\s*(\^|~>|~=|~|===?|=|>=|>)?\s*[vV]?([0-9]+(?:\.[0-9]+)*)(?:\.[xX*])?(?:[-+_][0-9A-Za-z.+-]*)?\s*(.*)$"
    )
    .captures(raw)?;
    let rest = c[3].trim_start_matches([',', ' ']);
    // `>=4.1,<5` starts at 4.1; `^18 || ^19` and `1 - 3` say no one thing.
    if !rest.is_empty() && !rest.starts_with(['<', '!']) || rest.contains('|') {
        return None;
    }
    let floor = c.get(1).is_some_and(|op| op.as_str().starts_with('>')) || rest.starts_with('<');
    is_version(&c[2]).then(|| (c[2].to_string(), floor))
}

/// Names and keys kept: short, of plain letters, so that none carries text.
fn plain(s: &str) -> bool {
    !s.is_empty() && s.len() <= 80 && s.bytes().all(|b| b.is_ascii_alphanumeric() || b"._-/@:".contains(&b))
}

/// The most read of one file.
const MAX_PINS: usize = 2000;
/// A longer line has no plain setting on it.
const MAX_LINE: usize = 1000;

/// Whether a name with what is set for it is worth a look.
pub type Wanted<'a> = &'a (dyn Fn(&str, &str) -> bool + Sync);

struct Out<'a>(Vec<Pin>, Wanted<'a>);

impl Out<'_> {
    fn add(&mut self, section: &str, name: &str, raw: &str, lib: bool) {
        if self.0.len() < MAX_PINS
            && plain(name)
            && self.1(name, raw)
            && let Some((version, floor)) = constraint(raw)
        {
            self.0.push(Pin {
                key: format!("{section}{name}"),
                name: name.to_string(),
                version,
                floor,
                lib,
                split: false,
            });
        }
    }

    /// `registry/owner/name:tag`
    fn image(&mut self, section: &str, raw: &str) {
        let raw = raw.split('@').next().unwrap_or("");
        if let Some((image, tag)) = raw.rsplit_once(':') {
            self.add(section, image, tag, false);
        }
    }
}

/// The versions the file at `path` sets, each key with each version once.
pub fn pins(path: &str, text: &str, wanted: Wanted) -> Vec<Pin> {
    let Some(f) = format(path) else { return vec![] };
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    let mut out = Out(Vec::new(), wanted);
    read(f, path, text, &mut out);
    let mut seen: HashMap<String, HashSet<String>> = HashMap::new();
    out.0.retain(|p| seen.entry(p.key.clone()).or_default().insert(p.version.clone()));
    out.0.iter_mut().for_each(|p| p.split = seen[&p.key].len() > 1);
    out.0
}

/// A pattern of a line with a name and a version (and its upper bound), what
/// to put before the name for its key, and whether it is a library.
type Rule = (&'static Regex, &'static str, bool);

fn rules(f: Format) -> Vec<Rule> {
    match f {
        // `django[argon2]>=4.2,<5 ; python_version > "3.8"`
        Format::Requirements => vec![(requirement(), "", true)],
        Format::GoMod => vec![
            (re!(r"^(go) ([0-9.]+)$"), "", false),
            (re!(r"^toolchain (go)([0-9.]+)$"), "toolchain ", false),
            (re!(r"^(?:require\s+)?([\w.-]+\.[\w-]+/\S+?)(?:/v[0-9]+)?\s+(v\S+)$"), "", true),
        ],
        Format::Gemfile => vec![
            (re!(r#"^(ruby)\s+["']([^"']+)["']"#), "", false),
            (re!(r#"^gem\s+["']([\w-]+)["']\s*,\s*["']([^"']+)["'](?:\s*,\s*["']([^"']+)["'])?"#), "", true),
            (re!(r"^([\w-]+) \(([0-9][0-9.]*)\)$"), "", true),
        ],
        Format::Mix => vec![
            (re!(r#"^(elixir):\s*"([^"]+)""#), "", false),
            (re!(r#"^(?:\[\s*)?\{:(\w+),\s*"([^"]+)""#), "", true),
        ],
        Format::Gradle => vec![
            (re!(r"^distributionUrl=.*/(?:apache-)?(gradle|maven)-([0-9.]+)-"), "distributionUrl ", false),
            (re!(r#"^(kotlin)\s*\(["'][\w.-]+["']\)\s+version\s+["']([^"']+)["']"#), "plugin ", true),
            (re!(r#"^id\s*\(?\s*["']([\w.-]+)["']\s*\)?\s+version\s+["']([^"']+)["']"#), "plugin ", true),
            (re!(r"\b(Java)LanguageVersion\.of\(([0-9]+)\)"), "jvm ", false),
            (re!(r"\b(sourceCompatibility|jvmTarget)\s*=\s*\D{0,24}(1\.8|[0-9]{1,2})\b"), "jvm ", false),
            (re!(r#"["'][\w.-]+:([\w.-]+):([0-9][^"':]*)["']"#), "", true),
            (
                re!(
                    r#"^(?:val\s+|def\s+|set\()?["']?(node|java|python)[._-]?[vV]ersion["']?\s*[=,]\s*["']?([0-9][^"')\s]*)"#
                ),
                "",
                false,
            ),
            (
                re!(
                    r#"^(?:val\s+|def\s+|set\()?["']?(\w+?)[._-]?[vV]ersion["']?\s*[=,]\s*["']?([0-9][^"')\s]*)"#
                ),
                "",
                true,
            ),
        ],
        Format::DotNet => vec![
            (
                re!(r#"<Package(?:Reference|Version)\s+(?:Include|Update)="([\w.-]+)"\s+Version="([^"]+)""#),
                "",
                true,
            ),
            (re!(r"^<(TargetFramework)>net(\d+\.\d+)</"), "", false),
            (re!(r"^<(\w+?)(?:Package)?Version>([^<]+)</"), "", true),
        ],
        Format::ToolVersions => vec![(re!(r"^([\w-]+)\s+(\S+)(?:\s*#.*)?$"), "", false)],
        Format::Docker => vec![(variable(), "ARG ", false)],
        Format::Makefile => vec![(variable(), "", false)],
        _ => vec![],
    }
}

fn requirement() -> &'static Regex {
    re!(r"^([A-Za-z0-9][\w.-]*)\s*(?:\[[^\]]*\])?\s*\(?((?:[=~]=|>=|>)[^;#)\\]*)")
}

/// `ARG NODE_VERSION=20`, `POETRY_VERSION ?= 1.8.2`
fn variable() -> &'static Regex {
    re!(r#"^(?:(?:ARG|ENV|export)\s+)?(\w+?)(?:_MAJOR)?_VER(?:SION)?(?:\s*[:?]?=\s*|\s+)["']?([^\s"']+)"#)
}

fn read(f: Format, path: &str, text: &str, out: &mut Out) {
    let lines = || text.lines().filter(|l| l.len() <= MAX_LINE).map(str::trim);
    let rules = rules(f);
    for l in lines().filter(|_| !rules.is_empty()) {
        if let Some((c, section, lib)) = rules.iter().find_map(|(r, s, lib)| Some((r.captures(l)?, s, lib))) {
            let name = match &c[1] {
                "TargetFramework" => "dotnet",
                "Java" | "sourceCompatibility" | "jvmTarget" => "java",
                n => n,
            };
            // The Go in go.mod is the oldest that builds it.
            let least = if f == Format::GoMod && !lib && section.is_empty() { ">=" } else { "" };
            let raw = format!("{least}{} {}", &c[2], c.get(3).map_or("", |m| m.as_str()));
            out.add(section, name, &raw, *lib);
        }
    }
    match f {
        Format::PackageJson | Format::Composer | Format::DotNetJson => json(f, text, out),
        Format::Whole => {
            let name = squash(path.rsplit('/').next().unwrap_or(path));
            let name = match name.trim_end_matches("version") {
                "nvmrc" => "node",
                "rusttoolchain" => "rust",
                n => n,
            };
            let mut l = lines().filter(|l| !l.is_empty() && !l.starts_with('#'));
            if let (Some(v), None) = (l.next(), l.next()) {
                out.add("", name, v.trim_start_matches(name).trim_start_matches('-'), false);
            }
        }
        Format::Docker => {
            let from = re!(r"(?i)^(FROM|ARG)\s+(?:--\S+\s+)*(?:\w+=)?[\x22']?([\w./-]+:[\w.-]+)");
            for c in lines().filter_map(|l| from.captures(l)) {
                out.image(if c[1].len() == 4 { "FROM " } else { "ARG " }, &c[2]);
            }
        }
        Format::Maven => maven(lines(), out),
        Format::Compose | Format::Ci | Format::PreCommit => yaml(lines(), out),
        Format::Terraform => terraform(lines(), out),
        _ if path.ends_with(".toml") || f == Format::Pipfile => toml(f, text, out),
        _ => {}
    }
}

fn json(f: Format, text: &str, out: &mut Out) {
    let Ok(j) = serde_json::from_str::<Json>(text) else { return };
    let sections: &[&str] = match f {
        Format::PackageJson => &[
            "dependencies",
            "devDependencies",
            "optionalDependencies",
            "resolutions",
            "overrides",
            "engines",
            "volta",
        ],
        Format::Composer => &["require", "require-dev"],
        _ => &["tools"],
    };
    for s in sections {
        for (k, v) in j[s].as_object().into_iter().flatten() {
            if let Some(v) = v.as_str().or_else(|| v["version"].as_str()) {
                out.add(&format!("{s}."), k, v, !["engines", "volta"].contains(s) && k != "php");
            }
        }
    }
    if let Some((n, v)) = j["packageManager"].as_str().and_then(|p| p.split_once('@')) {
        out.add("packageManager ", n, v.split('+').next().unwrap_or(v), true);
    }
    out.add("sdk ", "dotnet", j["sdk"]["version"].as_str().unwrap_or(""), false);
}

fn toml(f: Format, text: &str, out: &mut Out) {
    // Every dot can be a table of about 1 KB in memory.
    if text.len() > 64 * 1024 || text.matches('.').count() > 3000 {
        return;
    }
    let Ok(doc) = text.parse::<DocumentMut>() else { return };
    let at = |path: &str| path.split('.').try_fold(doc.as_item(), |i, k| i.get(k));
    let keys = |path: &str| -> Vec<String> {
        let t = at(path).and_then(Item::as_table_like).into_iter();
        t.flat_map(|t| t.iter().map(|(k, _)| k.to_string())).filter(|k| plain(k)).take(50).collect()
    };
    let under = |path: &str, end: &str| -> Vec<String> {
        keys(path).iter().map(|g| format!("{path}.{g}{end}")).collect()
    };
    let mut tables: Vec<String> = match f {
        Format::Cargo => ["", "workspace."]
            .iter()
            .flat_map(|w| ["", "dev-", "build-"].map(|d| format!("{w}{d}dependencies")))
            .collect(),
        Format::Pipfile => vec!["packages".into(), "dev-packages".into()],
        Format::Catalog => vec!["versions".into()],
        Format::Mise => vec!["tools".into()],
        Format::Pyproject => vec!["tool.poetry.dependencies".into(), "tool.poetry.dev-dependencies".into()],
        _ => vec![],
    };
    tables.extend(under("tool.poetry.group", ".dependencies"));
    for path in tables {
        for (k, v) in at(&path).and_then(Item::as_table_like).into_iter().flat_map(|t| t.iter()) {
            if let Some(v) = v.as_str().or_else(|| v.get("version").and_then(Item::as_str)) {
                out.add(&format!("{path}."), k, v, k != "python" && f != Format::Mise);
            }
        }
    }
    let lists = under("project.optional-dependencies", "").into_iter().chain(under("dependency-groups", ""));
    for l in std::iter::once("project.dependencies".to_string()).chain(lists) {
        for v in at(&l).and_then(Item::as_array).into_iter().flat_map(|a| a.iter()) {
            if let Some(c) =
                v.as_str().filter(|v| v.len() <= MAX_LINE).and_then(|v| requirement().captures(v))
            {
                out.add(&format!("{l}."), &c[1], &c[2], true);
            }
        }
    }
    for (path, name, op) in [
        ("package.rust-version", "rust", ">="),
        ("workspace.package.rust-version", "rust", ">="),
        ("toolchain.channel", "rust", ""),
        ("requires.python_version", "python", ""),
        ("project.requires-python", "python", ""),
    ] {
        if let Some(v) = at(path).and_then(Item::as_str) {
            out.add(&format!("{path} "), name, &format!("{op}{v}"), false);
        }
    }
}

/// Properties named for a version, and dependencies with their own.
fn maven<'a>(lines: impl Iterator<Item = &'a str>, out: &mut Out) {
    let (mut inside, mut artifact) = (false, String::new());
    for l in lines {
        if ["<parent>", "<dependency>", "<plugin>"].contains(&l) {
            (inside, artifact) = (true, String::new());
        } else if ["</parent>", "</dependency>", "</plugin>"].contains(&l) {
            inside = false;
        } else if let Some(c) = re!(r"^<([\w.-]{1,80})>([^<]{1,80})</").captures(l) {
            let (tag, v) = (&c[1], &c[2]);
            let of = |t: &'a str| tag.strip_suffix(t);
            match tag {
                "artifactId" if inside => artifact = v.to_string(),
                "version" if inside => out.add("", &artifact, v, true),
                "maven.compiler.release" | "maven.compiler.source" => {
                    out.add("maven.compiler ", "java", v, false)
                }
                "java.version" => out.add("", "java", v, false),
                _ => {
                    let name =
                        of(".version").or_else(|| of("Version")).or_else(|| tag.strip_prefix("version."));
                    out.add("", name.unwrap_or(""), v, true);
                }
            }
        }
    }
}

/// Compose, CI and pre-commit: images, `node-version: 20`, `GO_VERSION: 1.22`,
/// the version given to an action, and of the action.
fn yaml<'a>(lines: impl Iterator<Item = &'a str>, out: &mut Out) {
    let set = re!(r#"^(?:-\s+)?["']?([\w-]{1,60})["']?\s*:\s+["']?([^\s"'#\[{]+)["']?\s*(?:#.*)?$"#);
    // `- &node_image 'node:22-alpine'`
    let anchor = re!(r#"^(?:-\s+|[\w-]+:\s+)?&\w+\s+["']?([\w./-]+:[\w.-]+)["']?$"#);
    let mut of = String::new();
    for l in lines {
        if let Some(c) = anchor.captures(l) {
            out.image("image ", &c[1]);
        }
        if l.starts_with("- ") {
            of.clear();
        }
        let Some(c) = set.captures(l) else { continue };
        let (k, v) = (&c[1], &c[2]);
        match k {
            "image" => out.image("image ", v),
            "uses" => {
                if let Some((name, v)) = v.split_once('@') {
                    out.add("uses ", name, v, true);
                    of = name.to_string();
                }
            }
            "repo" => {
                let name = v.rsplit('/').next().unwrap_or("").trim_start_matches("mirrors-");
                of = name.trim_end_matches("-pre-commit").to_string();
            }
            "rev" => out.add("rev of ", &of, v, true),
            "version" => out.add("version of ", &of, v, true),
            _ => {
                let l = k.to_ascii_lowercase();
                let name = l.strip_suffix("version").map(|n| n.trim_end_matches(['-', '_']));
                out.add("version ", name.unwrap_or(""), v, false);
            }
        }
    }
}

fn terraform<'a>(lines: impl Iterator<Item = &'a str>, out: &mut Out) {
    let open = re!(r#"^(?:(variable|module|resource)\s+(?:"[\w-]+"\s+)?"([\w-]+)"|([\w-]+)\s*=)\s*\{"#);
    let set = re!(r#"\b(\w+)\s*=\s*"([^"$]+)""#);
    // The block begun last: a variable, a module, a Helm release, a provider.
    let (mut kind, mut block) = (String::new(), String::new());
    for l in lines {
        if let Some(c) = open.captures(l) {
            kind = c.get(1).map_or("required_providers", |m| m.as_str()).to_string();
            block = c.get(2).or(c.get(3)).map_or("", |m| m.as_str()).to_string();
        } else if l == "}" {
            block.clear();
        }
        for c in set.captures_iter(l) {
            match (&c[1], kind.as_str()) {
                ("required_version", _) => out.add("required_version ", "terraform", &c[2], false),
                ("default", "variable") => {
                    out.add("variable ", block.strip_suffix("_version").unwrap_or(""), &c[2], true);
                }
                ("version", k) if k != "variable" => out.add(&format!("{kind}."), &block, &c[2], true),
                _ => {}
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn all(path: &str, text: &str) -> Vec<String> {
        pins(path, text, &|_, _| true)
            .iter()
            .filter(|p| !p.split)
            .map(|p| format!("{} {}{}", p.key, if p.floor { ">=" } else { "" }, p.version))
            .collect()
    }

    #[test]
    fn each_format_gives_its_versions() {
        let has = |path: &str, text: &str, want: &[&str]| assert_eq!(all(path, text), want, "{path}");
        has(
            "web/package.json",
            r#"{"version":"1.2.3","dependencies":{"react":"^18.2.0","a":"npm:b@19.0.0","c":"catalog:x","d":"github:e/f#1","g":"^1 || ^2"},
               "devDependencies":{"vite":"5.x"},"engines":{"node":">=20"},"packageManager":"pnpm@9.1.0+sha512.ab"}"#,
            &[
                "dependencies.react 18.2.0",
                "devDependencies.vite 5",
                "engines.node >=20",
                "packageManager pnpm 9.1.0",
            ],
        );
        has(
            "composer.json",
            r#"{"require":{"php":"^8.2","laravel/framework":"^11.0"}}"#,
            &["require.php 8.2", "require.laravel/framework 11.0"],
        );
        has("global.json", r#"{"sdk":{"version":"8.0.200"}}"#, &["sdk dotnet 8.0.200"]);
        has(
            ".config/dotnet-tools.json",
            r#"{"tools":{"dotnet-ef":{"version":"8.0.2","commands":["x"]}}}"#,
            &["tools.dotnet-ef 8.0.2"],
        );
        has(
            "Cargo.toml",
            "[package]\nversion = \"0.1.0\"\nrust-version = \"1.80\"\n[dependencies]\naxum = { version = \"0.7.5\", features = [] }\nserde = \"1\"\nx = { path = \"x\" }\n",
            &["dependencies.axum 0.7.5", "dependencies.serde 1", "package.rust-version rust >=1.80"],
        );
        has(
            "pyproject.toml",
            "[project]\nrequires-python = \">=3.11\"\ndependencies = [\"django[argon2]>=4.2,<5\", \"ruff==0.4.4 ; python_version > '3'\"]\n[tool.poetry.group.dev.dependencies]\npytest = \"^8.0\"\n",
            &[
                "tool.poetry.group.dev.dependencies.pytest 8.0",
                "project.dependencies.django >=4.2",
                "project.dependencies.ruff 0.4.4",
                "project.requires-python python >=3.11",
            ],
        );
        has(
            "requirements-dev.txt",
            "Django==5.0.4\n# x==1\ncelery[redis]>=5.3 # y\nfoo<3\n-r base.txt\n",
            &["Django 5.0.4", "celery >=5.3"],
        );
        has(
            "go.mod",
            "module x\n\ngo 1.22\n\ntoolchain go1.22.2\nrequire (\n\tgithub.com/labstack/echo/v4 v4.12.0\n\tgolang.org/x/net v0.1.0 // indirect\n)\n",
            &["go >=1.22", "toolchain go 1.22.2", "github.com/labstack/echo 4.12.0"],
        );
        has(
            "Gemfile",
            "ruby '3.3.2'\ngem 'rails', '~> 7.1.1'\ngem 'sidekiq', '< 9'\ngem \"puma\", \">= 6\", \"< 7\"\n",
            &["ruby 3.3.2", "rails 7.1.1", "puma >=6"],
        );
        has(
            "mix.exs",
            "      elixir: \"~> 1.16\",\n      {:phoenix, \"~> 1.7.0\"},\n      {:x, git: \"https://x/y\"},\n",
            &["elixir 1.16", "phoenix 1.7.0"],
        );
        has(
            "pom.xml",
            "<artifactId>app</artifactId>\n<version>9.9</version>\n<parent>\n<artifactId>spring-boot-starter-parent</artifactId>\n<version>3.2.4</version>\n</parent>\n<java.version>17</java.version>\n<jolokia-core.version>1.7.1</jolokia-core.version>\n",
            &["spring-boot-starter-parent 3.2.4", "java 17", "jolokia-core 1.7.1"],
        );
        has(
            "build.gradle.kts",
            "id(\"org.springframework.boot\") version \"3.2.5\"\nkotlin(\"jvm\") version \"1.9.24\"\nval ktorVersion = \"2.3.11\"\nimplementation(\"io.ktor:ktor-server-core:2.3.11\")\nlanguageVersion = JavaLanguageVersion.of(21)\n",
            &[
                "plugin org.springframework.boot 3.2.5",
                "plugin kotlin 1.9.24",
                "ktor 2.3.11",
                "ktor-server-core 2.3.11",
                "jvm java 21",
            ],
        );
        has(
            "gradle/wrapper/gradle-wrapper.properties",
            "distributionUrl=https\\://services.gradle.org/distributions/gradle-8.7-bin.zip\n",
            &["distributionUrl gradle 8.7"],
        );
        has(
            "Directory.Packages.props",
            "<AspireVersion>8.0.0</AspireVersion>\n<PackageVersion Include=\"MediatR\" Version=\"12.2.0\" />\n<TargetFramework>net8.0</TargetFramework>\n",
            &["Aspire 8.0.0", "MediatR 12.2.0", "dotnet 8.0"],
        );
        has(".nvmrc", "v20.11.1\n", &["node 20.11.1"]);
        has(".ruby-version", "ruby-3.3.2", &["ruby 3.3.2"]);
        has(".tool-versions", "erlang 26.2.1\nelixir 1.16.0-otp-26\n", &["erlang 26.2.1", "elixir 1.16.0"]);
        has(
            "Dockerfile",
            "ARG NODE_MAJOR_VERSION=\"20\"\nFROM --platform=$X node:20-alpine AS b\nFROM ghcr.io/a/b:latest\nFROM python:${V}\n",
            &["ARG NODE 20", "FROM node 20"],
        );
        // Two versions of one thing: which is meant is not clear.
        has("Dockerfile", "FROM node:20 AS a\nFROM node:22 AS b\n", &[]);
        has(
            "compose.yaml",
            "services:\n  db:\n    image: \"postgres:16-alpine\" # db\n    ports: [\"5432:5432\"]\n",
            &["image postgres 16"],
        );
        has(
            ".github/workflows/ci.yml",
            "env:\n  GO_VERSION: '1.22'\njobs:\n  t:\n    steps:\n      - uses: golangci/golangci-lint-action@v4\n        with:\n          version: v1.55\n      - uses: actions/setup-node@v4\n        with:\n          node-version: 20\n      - run: x\n        version: 3\n",
            &[
                "version go 1.22",
                "uses golangci/golangci-lint-action 4",
                "version of golangci/golangci-lint-action 1.55",
                "uses actions/setup-node 4",
                "version node 20",
            ],
        );
        has(
            "main.tf",
            "terraform {\n  required_version = \">= 1.5.0\"\n  required_providers {\n    google = {\n      source  = \"hashicorp/google\"\n      version = \"5.29.1\"\n    }\n  }\n}\nvariable \"cilium_version\" {\n  type = string\n  default = \"1.15.1\"\n}\n",
            &[
                "required_version terraform >=1.5.0",
                "required_providers.google 5.29.1",
                "variable cilium 1.15.1",
            ],
        );
        has(
            "infra/argo.tf",
            "resource \"helm_release\" \"argo_cd\" {\n  chart = \"argo-cd\"\n  version = \"6.8.0\"\n}\nmodule \"eks\" {\n  version = \"~> 20.1\"\n}\n",
            &["resource.argo_cd 6.8.0", "module.eks 20.1"],
        );
        has("Makefile", "POETRY_VERSION ?= 1.8.2\nX = 3\n", &["POETRY 1.8.2"]);
        has("Gemfile.lock", "GEM\n  specs:\n    puma (6.4.2)\n      nio4r (~> 2.0)\n", &["puma 6.4.2"]);
        has("gradle/libs.versions.toml", "[versions]\nktor = \"2.3.11\"\n", &["versions.ktor 2.3.11"]);
        has(
            ".pre-commit-config.yaml",
            "repos:\n  - repo: https://github.com/astral-sh/ruff-pre-commit\n    rev: v0.4.1\n",
            &["rev of ruff 0.4.1"],
        );
        has(
            ".woodpecker/web.yaml",
            "  - &node_image 'docker.io/node:22-alpine'\n",
            &["image docker.io/node 22"],
        );
        for f in
            ["config/api.toml", "values.yaml", "src/config.ts", ".env", "secrets.json", "package-lock.json"]
        {
            assert_eq!(format(f), None, "{f}");
        }
    }
}
