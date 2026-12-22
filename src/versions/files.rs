//! The versions a project pins, read from the few files that are for that:
//! manifests, version files, Dockerfiles, compose, CI, Terraform. Each format
//! has its known keys and nothing else is looked at. Anything not plainly a
//! version (a variable, a range with a choice, a branch) is not there.

use super::re;
use serde_json::Value as Json;
use std::collections::HashMap;
use std::sync::OnceLock;
use toml_edit::{DocumentMut, Item};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// A dependency: a library, a framework, a tool from a registry.
    Library,
    /// A language or its tool chain.
    Runtime,
    /// A container image.
    Image,
}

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
    pub kind: Kind,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Format {
    PackageJson,
    Composer,
    GlobalJson,
    Devcontainer,
    Cargo,
    Pyproject,
    Pipfile,
    Catalog,
    Toolchain,
    Mise,
    Requirements,
    GoMod,
    Gemfile,
    Mix,
    Maven,
    Gradle,
    DotNet,
    Whole,
    ToolVersions,
    Docker,
    Compose,
    Ci,
    Terraform,
}

/// What a file is read as, by its path (with `/`); None for all others.
pub fn format(path: &str) -> Option<Format> {
    use Format::*;
    let (dir, name) = path.rsplit_once('/').unwrap_or(("", path));
    let l = name.to_ascii_lowercase();
    let yaml = l.ends_with(".yml") || l.ends_with(".yaml");
    Some(match l.as_str() {
        "package.json" => PackageJson,
        "composer.json" => Composer,
        "global.json" => GlobalJson,
        "devcontainer.json" | ".devcontainer.json" => Devcontainer,
        "cargo.toml" => Cargo,
        "pyproject.toml" => Pyproject,
        "pipfile" => Pipfile,
        "libs.versions.toml" => Catalog,
        "rust-toolchain.toml" => Toolchain,
        "mise.toml" | ".mise.toml" => Mise,
        "go.mod" => GoMod,
        "gemfile" => Gemfile,
        "mix.exs" => Mix,
        "pom.xml" => Maven,
        "build.gradle"
        | "build.gradle.kts"
        | "settings.gradle"
        | "settings.gradle.kts"
        | "gradle.properties"
        | "gradle-wrapper.properties"
        | "maven-wrapper.properties" => Gradle,
        ".nvmrc" | ".node-version" | ".python-version" | ".ruby-version" | ".java-version"
        | ".go-version" | ".terraform-version" | ".php-version" | "rust-toolchain" | "go_version"
        | "node_version" => Whole,
        ".tool-versions" => ToolVersions,
        ".gitlab-ci.yml" => Ci,
        _ if l.starts_with("requirements") && l.ends_with(".txt") => Requirements,
        _ if l.ends_with(".csproj") || l.ends_with(".fsproj") || l.ends_with(".props") => DotNet,
        _ if l.starts_with("dockerfile") || l.ends_with(".dockerfile") || l.starts_with("containerfile") => {
            Docker
        }
        _ if yaml && l.contains("compose") => Compose,
        _ if yaml && (dir.ends_with(".github/workflows") || dir.ends_with(".circleci")) => Ci,
        _ if l.ends_with(".tf") => Terraform,
        _ => return None,
    })
}

/// A version and nothing else: 1 to 4 numbers.
pub fn is_version(s: &str) -> bool {
    static V: OnceLock<regex::Regex> = OnceLock::new();
    s.len() <= 24 && re(&V, r"^[0-9]{1,4}(?:\.[0-9]{1,6}){0,3}$").is_match(s)
}

/// The version `raw` asks for, and whether it is only the lowest one.
fn constraint(raw: &str) -> Option<(String, bool)> {
    static C: OnceLock<regex::Regex> = OnceLock::new();
    if raw.len() > 60 {
        return None;
    }
    // `.x`, `.*` and what follows the numbers (-beta.1, +build) are not kept.
    let c = re(
        &C,
        r#"^\s*(?:(\^|~>|~=|~|===?|=|>=|>)\s*)?[vV]?([0-9]+(?:\.[0-9]+)*)(?:\.[xX*])?(?:[-+][0-9A-Za-z.+-]*)?\s*(.*)$"#,
    )
    .captures(raw)?;
    let rest = c[3].trim_start_matches([',', ' ']);
    // `>=4.1,<5` starts at 4.1; `^18 || ^19` and `1 - 3` say no one thing.
    if !rest.is_empty() && !rest.starts_with(['<', '!']) || rest.contains('|') {
        return None;
    }
    let op = c.get(1).map_or("", |m| m.as_str());
    is_version(&c[2]).then(|| (c[2].to_string(), op.starts_with('>') || rest.starts_with('<')))
}

/// Names and keys kept: short, of plain letters, so that none carries text.
fn plain(s: &str) -> bool {
    !s.is_empty() && s.len() <= 80 && s.bytes().all(|b| b.is_ascii_alphanumeric() || b"._-/@:".contains(&b))
}

/// The most read of one file.
const MAX_PINS: usize = 2000;
/// A longer line has no plain setting on it.
const MAX_LINE: usize = 1000;

struct Out(Vec<Pin>);

impl Out {
    fn add(&mut self, section: &str, name: &str, raw: &str, kind: Kind) {
        if self.0.len() < MAX_PINS
            && plain(name)
            && let Some((version, floor)) = constraint(raw)
        {
            let key = if section.is_empty() { name.to_string() } else { format!("{section}{name}") };
            self.0.push(Pin { key, name: name.to_string(), version, floor, kind });
        }
    }

    /// `registry/owner/name:tag`
    fn image(&mut self, section: &str, raw: &str) {
        let raw = raw.split('@').next().unwrap_or("").trim_matches(['"', '\'']);
        if let Some((image, tag)) = raw.rsplit_once(':')
            && !tag.contains('/')
        {
            let kind = if super::runtime(&super::names(image)) { Kind::Runtime } else { Kind::Image };
            self.add(section, image, tag, kind);
        }
    }
}

/// The versions the file at `path` sets, each key once: one that is there
/// with two versions is left out.
pub fn pins(path: &str, text: &str) -> Vec<Pin> {
    let Some(f) = format(path) else { return vec![] };
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    let mut out = Out(Vec::new());
    read(f, path, text, &mut out);
    let mut seen: HashMap<&str, Option<&str>> = HashMap::new();
    for p in &out.0 {
        seen.entry(&p.key).and_modify(|v| *v = v.filter(|v| *v == p.version)).or_insert(Some(&p.version));
    }
    let clear: Vec<bool> = out.0.iter().map(|p| seen[p.key.as_str()].is_some()).collect();
    let mut keep = clear.into_iter();
    out.0.retain(|_| keep.next().unwrap_or(false));
    out.0.dedup_by(|a, b| a.key == b.key);
    out.0
}

fn read(f: Format, path: &str, text: &str, out: &mut Out) {
    use Kind::*;
    let lines = || text.lines().filter(|l| l.len() <= MAX_LINE).map(str::trim);
    match f {
        Format::PackageJson | Format::Composer | Format::GlobalJson => json(f, text, out),
        Format::Cargo
        | Format::Pyproject
        | Format::Pipfile
        | Format::Catalog
        | Format::Toolchain
        | Format::Mise => toml(f, text, out),
        Format::Devcontainer => {
            static R: OnceLock<regex::Regex> = OnceLock::new();
            let r = re(&R, r#"^"image"\s*:\s*"([^"]+)""#);
            lines()
                .filter_map(|l| r.captures(l))
                .for_each(|c| out.image("image ", c.get(1).map_or("", |m| m.as_str())));
        }
        Format::Requirements => lines().for_each(|l| requirement("", l, out)),
        Format::GoMod => {
            static R: OnceLock<regex::Regex> = OnceLock::new();
            let r = re(&R, r"^(?:require\s+)?([\w.-]+\.[\w-]+/\S+)\s+(v\S+)$");
            for l in lines() {
                if let Some(v) = l.strip_prefix("go ") {
                    // The oldest Go that builds it.
                    out.add("", "go", &format!(">={}", v.trim()), Runtime);
                } else if let Some(v) = l.strip_prefix("toolchain go") {
                    out.add("toolchain ", "go", v, Runtime);
                } else if let Some(c) = r.captures(l) {
                    out.add("", &c[1], &c[2], Library);
                }
            }
        }
        Format::Gemfile => {
            static R: OnceLock<regex::Regex> = OnceLock::new();
            let r = re(
                &R,
                r#"^(?:gem\s+["']([\w-]+)["']\s*,|(ruby))\s+["']([^"']+)["'](?:\s*,\s*["']([^"']+)["'])?"#,
            );
            for c in lines().filter_map(|l| r.captures(l)) {
                let raw = format!("{} {}", &c[3], c.get(4).map_or("", |m| m.as_str()));
                match c.get(1) {
                    Some(g) => out.add("", g.as_str(), &raw, Library),
                    None => out.add("", "ruby", &raw, Runtime),
                }
            }
        }
        Format::Mix => {
            static R: OnceLock<regex::Regex> = OnceLock::new();
            let r = re(&R, r#"^(?:\[\s*)?(?:\{:(\w+),|(elixir):)\s*"([^"]+)""#);
            for c in lines().filter_map(|l| r.captures(l)) {
                match c.get(1) {
                    Some(d) => out.add("", d.as_str(), &c[3], Library),
                    None => out.add("", "elixir", &c[3], Runtime),
                }
            }
        }
        Format::Maven => maven(lines(), out),
        Format::Gradle => gradle(lines(), out),
        Format::DotNet => {
            static P: OnceLock<regex::Regex> = OnceLock::new();
            static V: OnceLock<regex::Regex> = OnceLock::new();
            static T: OnceLock<regex::Regex> = OnceLock::new();
            let p = re(
                &P,
                r#"<Package(?:Reference|Version)\s+(?:Include|Update)="([\w.-]+)"\s+Version="([^"]+)""#,
            );
            let v = re(&V, r"^<(\w+?)(?:Package)?Version>([^<]+)</");
            let t = re(&T, r"^<TargetFramework>net(\d+\.\d+)</");
            for l in lines() {
                if let Some(c) = p.captures(l) {
                    out.add("", &c[1], &c[2], Library);
                } else if let Some(c) = t.captures(l) {
                    out.add("TargetFramework ", "dotnet", &c[1], Runtime);
                } else if let Some(c) = v.captures(l) {
                    out.add("", &c[1], &c[2], Library);
                }
            }
        }
        Format::Whole => {
            let name = path.rsplit('/').next().unwrap_or(path).trim_start_matches('.').to_ascii_lowercase();
            let name = name.trim_end_matches("version").trim_end_matches(['-', '_']);
            let name = match name {
                "nvmrc" => "node",
                "rust-toolchain" => "rust",
                n => n,
            };
            let mut l = lines().filter(|l| !l.is_empty() && !l.starts_with('#'));
            if let (Some(v), None) = (l.next(), l.next()) {
                out.add("", name, v.trim_start_matches(name).trim_start_matches('-'), Runtime);
            }
        }
        Format::ToolVersions => {
            for l in lines() {
                let mut w = l.split_whitespace();
                if let (Some(n), Some(v), None) =
                    (w.next(), w.next(), w.next().filter(|x| !x.starts_with('#')))
                {
                    out.add("", n, v, Runtime);
                }
            }
        }
        Format::Docker => {
            static F: OnceLock<regex::Regex> = OnceLock::new();
            static A: OnceLock<regex::Regex> = OnceLock::new();
            let from = re(&F, r"(?i)^FROM\s+(?:--\S+\s+)*(\S+)");
            let arg = re(&A, r#"^(?:ARG|ENV)\s+(\w+?)(?:_MAJOR)?_VERSION[= ]\s*["']?([^\s"']+)"#);
            for l in lines() {
                if let Some(c) = from.captures(l) {
                    out.image("FROM ", &c[1]);
                } else if let Some(c) = arg.captures(l) {
                    out.add("ARG ", &c[1], &c[2], Runtime);
                }
            }
        }
        Format::Compose | Format::Ci => yaml(lines(), out),
        Format::Terraform => terraform(lines(), out),
    }
}

/// `django[argon2]>=4.2,<5 ; python_version > "3.8"`
fn requirement(section: &str, l: &str, out: &mut Out) {
    static R: OnceLock<regex::Regex> = OnceLock::new();
    let r = re(&R, r"^([A-Za-z0-9][\w.-]*)\s*(?:\[[^\]]*\])?\s*\(?((?:[=~]=|>=|>)[^;#)]*)");
    if let Some(c) = r.captures(l) {
        out.add(section, &c[1], c[2].trim_end_matches([' ', '\\']), Kind::Library);
    }
}

fn json(f: Format, text: &str, out: &mut Out) {
    let Ok(j) = serde_json::from_str::<Json>(text) else { return };
    let mut table = |section: &str, kind: Kind| {
        for (k, v) in j[section].as_object().into_iter().flatten() {
            let v = v.as_str().or_else(|| v["version"].as_str());
            if let Some(v) = v {
                let kind = if k == "php" { Kind::Runtime } else { kind };
                out.add(&format!("{section}."), k, v, kind);
            }
        }
    };
    match f {
        Format::PackageJson => {
            for s in ["dependencies", "devDependencies", "optionalDependencies"] {
                table(s, Kind::Library);
            }
            table("engines", Kind::Runtime);
            table("volta", Kind::Runtime);
            if let Some((n, v)) = j["packageManager"].as_str().and_then(|p| p.split_once('@')) {
                out.add("packageManager ", n, v, Kind::Library);
            }
        }
        Format::Composer => {
            table("require", Kind::Library);
            table("require-dev", Kind::Library);
        }
        _ => {
            if let Some(v) = j["sdk"]["version"].as_str() {
                out.add("sdk ", "dotnet", v, Kind::Runtime);
            }
        }
    }
}

fn toml(f: Format, text: &str, out: &mut Out) {
    let Ok(doc) = text.parse::<DocumentMut>() else { return };
    let at = |path: &str| path.split('.').try_fold(doc.as_item(), |i, k| i.get(k));
    let table = |out: &mut Out, path: &str, kind: Kind| {
        for (k, v) in at(path).and_then(Item::as_table_like).into_iter().flat_map(|t| t.iter()) {
            let v = v.as_str().or_else(|| v.get("version").and_then(Item::as_str));
            if let Some(v) = v {
                let kind = if k == "python" { Kind::Runtime } else { kind };
                out.add(&format!("{path}."), k, v, kind);
            }
        }
    };
    match f {
        Format::Cargo => {
            for s in ["", "workspace."] {
                for t in ["dependencies", "dev-dependencies", "build-dependencies"] {
                    table(out, &format!("{s}{t}"), Kind::Library);
                }
                if let Some(v) = at(&format!("{s}package.rust-version")).and_then(Item::as_str) {
                    out.add("rust-version ", "rust", &format!(">={v}"), Kind::Runtime);
                }
            }
        }
        Format::Pipfile => {
            table(out, "packages", Kind::Library);
            table(out, "dev-packages", Kind::Library);
            if let Some(v) = at("requires.python_version").and_then(Item::as_str) {
                out.add("requires ", "python", v, Kind::Runtime);
            }
        }
        Format::Catalog => table(out, "versions", Kind::Library),
        Format::Mise => table(out, "tools", Kind::Runtime),
        Format::Toolchain => {
            if let Some(v) = at("toolchain.channel").and_then(Item::as_str) {
                out.add("channel ", "rust", v, Kind::Runtime);
            }
        }
        _ => {
            table(out, "tool.poetry.dependencies", Kind::Library);
            table(out, "tool.poetry.dev-dependencies", Kind::Library);
            let keys = |path: &str| -> Vec<String> {
                let t = at(path).and_then(Item::as_table_like).into_iter();
                t.flat_map(|t| t.iter().map(|(k, _)| k.to_string())).take(50).collect()
            };
            for g in keys("tool.poetry.group").iter().filter(|g| plain(g)) {
                table(out, &format!("tool.poetry.group.{g}.dependencies"), Kind::Library);
            }
            let mut lists = vec!["project.dependencies".to_string()];
            for t in ["project.optional-dependencies", "dependency-groups"] {
                lists.extend(keys(t).iter().filter(|g| plain(g)).map(|g| format!("{t}.{g}")));
            }
            for l in lists {
                for v in at(&l).and_then(Item::as_array).into_iter().flat_map(|a| a.iter()) {
                    requirement(&format!("{l}."), v.as_str().unwrap_or(""), out);
                }
            }
            if let Some(v) = at("project.requires-python").and_then(Item::as_str) {
                out.add("requires-python ", "python", v, Kind::Runtime);
            }
        }
    }
}

/// Properties named for a version, and dependencies with their own.
fn maven<'a>(lines: impl Iterator<Item = &'a str>, out: &mut Out) {
    static R: OnceLock<regex::Regex> = OnceLock::new();
    let r = re(&R, r"^<([\w.-]{1,80})>([^<]{1,80})</");
    let (mut inside, mut artifact) = (false, String::new());
    for l in lines {
        if ["<parent>", "<dependency>", "<plugin>"].contains(&l) {
            (inside, artifact) = (true, String::new());
        } else if ["</parent>", "</dependency>", "</plugin>"].contains(&l) {
            inside = false;
        } else if let Some(c) = r.captures(l) {
            let (tag, v) = (&c[1], &c[2]);
            match tag {
                "artifactId" if inside => artifact = v.to_string(),
                "version" if inside && !artifact.is_empty() => out.add("", &artifact, v, Kind::Library),
                "maven.compiler.release" | "maven.compiler.source" => {
                    out.add("maven.compiler ", "java", v, Kind::Runtime);
                }
                "java.version" => out.add("", "java", v, Kind::Runtime),
                _ => {
                    let name = tag.strip_suffix(".version").or_else(|| tag.strip_prefix("version."));
                    let name = name.or_else(|| tag.strip_suffix("Version"));
                    if let Some(n) = name {
                        out.add("", n, v, Kind::Library);
                    }
                }
            }
        }
    }
}

fn gradle<'a>(lines: impl Iterator<Item = &'a str>, out: &mut Out) {
    static ID: OnceLock<regex::Regex> = OnceLock::new();
    static DEP: OnceLock<regex::Regex> = OnceLock::new();
    static VAR: OnceLock<regex::Regex> = OnceLock::new();
    static JAVA: OnceLock<regex::Regex> = OnceLock::new();
    static ZIP: OnceLock<regex::Regex> = OnceLock::new();
    let id = re(&ID, r#"^(?:id|(kotlin))\s*\(?\s*["']([\w.-]+)["']\s*\)?\s+version\s+["']([^"']+)["']"#);
    let dep = re(&DEP, r#"["'][\w.-]+:([\w.-]+):([0-9][^"':]*)["']"#);
    let var = re(
        &VAR,
        r#"^(?:val\s+|def\s+|set\()?["']?(\w+?)(?:[._-]?[vV]ersion)["']?\s*[=,]\s*["']?([0-9][^"')\s]*)"#,
    );
    let java = re(
        &JAVA,
        r"(?:JavaLanguageVersion\.of\(|(?:sourceCompatibility|jvmTarget)\s*=\s*\D{0,24})(1\.8|[0-9]{1,2})\b",
    );
    let zip = re(&ZIP, r"^distributionUrl=.*/(?:apache-)?(gradle|maven)-([0-9.]+)-");
    for l in lines {
        if let Some(c) = id.captures(l) {
            let name = if c.get(1).is_some() { "kotlin" } else { c.get(2).map_or("", |m| m.as_str()) };
            out.add("plugin ", name, &c[3], Kind::Library);
        } else if let Some(c) = zip.captures(l) {
            out.add("distributionUrl ", &c[1], &c[2], Kind::Runtime);
        } else if let Some(c) = java.captures(l) {
            out.add("jvm ", "java", &c[1], Kind::Runtime);
        } else if let Some(c) = dep.captures(l) {
            out.add("", &c[1], &c[2], Kind::Library);
        } else if let Some(c) = var.captures(l) {
            out.add("", &c[1], &c[2], Kind::Library);
        }
    }
}

/// Compose and CI: images, `node-version: 20`, `GO_VERSION: 1.22`, the
/// version given to an action, and of the action.
fn yaml<'a>(lines: impl Iterator<Item = &'a str>, out: &mut Out) {
    static R: OnceLock<regex::Regex> = OnceLock::new();
    let r = re(&R, r#"^(?:-\s+)?["']?([\w-]{1,60})["']?\s*:\s+["']?([^\s"'#\[{]+)["']?\s*(?:#.*)?$"#);
    let mut action = String::new();
    for l in lines {
        if l.starts_with("- ") {
            action.clear();
        }
        let Some(c) = r.captures(l) else { continue };
        let (k, v) = (&c[1], &c[2]);
        match k {
            "image" => out.image("image ", v),
            "uses" => {
                if let Some((name, v)) = v.split_once('@') {
                    out.add("uses ", name, v, Kind::Library);
                    action = name.to_string();
                }
            }
            "version" if !action.is_empty() => out.add("version of ", &action, v, Kind::Library),
            _ => {
                let l = k.to_ascii_lowercase();
                if let Some(n) = l.strip_suffix("version").map(|n| n.trim_end_matches(['-', '_'])) {
                    out.add("version ", n, v, Kind::Runtime);
                }
            }
        }
    }
}

fn terraform<'a>(lines: impl Iterator<Item = &'a str>, out: &mut Out) {
    static OPEN: OnceLock<regex::Regex> = OnceLock::new();
    static SET: OnceLock<regex::Regex> = OnceLock::new();
    let open = re(&OPEN, r#"^(?:(variable)\s+"([\w-]+)"|([\w-]+)\s*=)\s*\{"#);
    let set = re(&SET, r#"\b(\w+)\s*=\s*"([^"$]+)""#);
    // What the block begun last is: a variable, or a provider.
    let (mut block, mut variable) = (String::new(), false);
    for l in lines {
        if let Some(c) = open.captures(l) {
            variable = c.get(1).is_some();
            block = c.get(2).or(c.get(3)).map_or("", |m| m.as_str()).to_string();
        } else if l == "}" {
            block.clear();
        }
        for c in set.captures_iter(l) {
            match &c[1] {
                "required_version" => out.add("required_version ", "terraform", &c[2], Kind::Runtime),
                "version" if !block.is_empty() && !variable => {
                    out.add("required_providers.", &block, &c[2], Kind::Library);
                }
                "default" if variable => {
                    if let Some(n) = block.strip_suffix("_version") {
                        out.add("variable ", n, &c[2], Kind::Library);
                    }
                }
                _ => {}
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn all(path: &str, text: &str) -> Vec<String> {
        pins(path, text)
            .iter()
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
            "Cargo.toml",
            "[package]\nversion = \"0.1.0\"\nrust-version = \"1.80\"\n[dependencies]\naxum = { version = \"0.7.5\", features = [] }\nserde = \"1\"\nx = { path = \"x\" }\n",
            &["dependencies.axum 0.7.5", "dependencies.serde 1", "rust-version rust >=1.80"],
        );
        has(
            "pyproject.toml",
            "[project]\nrequires-python = \">=3.11\"\ndependencies = [\"django[argon2]>=4.2,<5\", \"ruff==0.4.4 ; python_version > '3'\"]\n[tool.poetry.group.dev.dependencies]\npytest = \"^8.0\"\n",
            &[
                "tool.poetry.group.dev.dependencies.pytest 8.0",
                "project.dependencies.django >=4.2",
                "project.dependencies.ruff 0.4.4",
                "requires-python python >=3.11",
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
            &["go >=1.22", "toolchain go 1.22.2", "github.com/labstack/echo/v4 4.12.0"],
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
            &["Aspire 8.0.0", "MediatR 12.2.0", "TargetFramework dotnet 8.0"],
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
        for f in
            ["config/api.toml", "values.yaml", "src/config.ts", ".env", "secrets.json", "package-lock.json"]
        {
            assert_eq!(format(f), None, "{f}");
        }
    }
}
