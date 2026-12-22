//! Keys and values of config files and simple source files, read line by
//! line or with the format's parser. Not a full reader of any language: a
//! value it can't read plainly (an expression, a variable) has no entry.

use regex::Regex;
use std::collections::HashMap;
use std::sync::OnceLock;

fn re(cell: &'static OnceLock<Regex>, src: &str) -> &'static Regex {
    cell.get_or_init(|| Regex::new(src).expect("valid pattern"))
}

/// (key, value as written, without its quotes), in file order. A key is a
/// path: `services.api.ports`.
type Pairs = Vec<(String, String)>;

/// The longest value kept: what an anchor holds is short.
const MAX_VALUE: usize = 200;

/// Every key of the file at `rel` with its value; None for a key that is
/// there more than once with different values.
pub fn keys(rel: &str, text: &str) -> HashMap<String, Option<String>> {
    let mut out: HashMap<String, Option<String>> = HashMap::new();
    for (k, v) in pairs(rel, text) {
        match out.get_mut(&k) {
            Some(old) if old.as_ref() != Some(&v) => *old = None,
            Some(_) => {}
            None => {
                out.insert(k, Some(v));
            }
        }
    }
    out
}

fn pairs(rel: &str, text: &str) -> Pairs {
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    let name = rel.rsplit('/').next().unwrap_or(rel);
    let lower = name.to_lowercase();
    let ext = lower.rsplit_once('.').map_or("", |(_, e)| e);
    let commands = matches!(ext, "yml" | "yaml" | "mk") || lower.ends_with("file");
    let mut out = match (lower.as_str(), ext) {
        (
            ".nvmrc" | ".node-version" | ".python-version" | ".ruby-version" | ".java-version"
            | ".terraform-version",
            _,
        ) => whole(name, text),
        (n, _) if n.ends_with("_version") || n.trim_start_matches('.') == "version" => whole(name, text),
        ("rust-toolchain", _) if !text.contains('[') => whole(name, text),
        (".tool-versions", _) => spaced(text),
        ("go.mod", _) => go_mod(text),
        ("package.json" | "composer.json", _) | (_, "json" | "jsonc" | "json5") => json(text),
        (_, "toml") | ("pipfile", _) => toml(text),
        (_, "xml" | "csproj" | "props" | "fsproj") => xml(text),
        (_, "txt") => requirements(text),
        (_, "ini" | "cfg" | "properties") => ini(text),
        _ if lower.starts_with("dockerfile") || lower.starts_with("containerfile") || ext == "dockerfile" => {
            dockerfile(text)
        }
        (_, "yml" | "yaml") => yaml(text),
        _ => source(text),
    };
    // Options inside a command: `next dev -p 3000`, `--port=8000`.
    static FLAG: OnceLock<Regex> = OnceLock::new();
    let flag = re(&FLAG, r"(?:^|\s)(--?[A-Za-z][A-Za-z0-9-]*)[ =](\d[\w.:]*)(?:\s|$)");
    // `uses: actions/setup-go@v5`, `go install github.com/x/y@v1.2.3`.
    static AT: OnceLock<Regex> = OnceLock::new();
    let at = re(&AT, r"(?:^|\s)([A-Za-z@][\w./@-]*[\w-])@(v?\d[\w.]*)(?:\s|$)");
    let mut more = Vec::new();
    for (k, v) in &out {
        if v.contains('-') {
            for c in flag.captures_iter(v) {
                more.push((format!("{k} {}", &c[1]), c[2].to_string()));
            }
        }
        if v.contains('@') {
            more.extend(at.captures_iter(v).map(|c| (c[1].to_string(), c[2].to_string())));
        }
    }
    if commands {
        for l in text.lines().filter(|l| l.contains('@') && l.len() <= 400) {
            more.extend(at.captures_iter(l).map(|c| (c[1].to_string(), c[2].to_string())));
        }
    }
    out.extend(more);
    out.retain(|(k, v)| !v.is_empty() && v.len() <= MAX_VALUE && !k.is_empty() && !v.contains('\n'));
    out
}

fn whole(name: &str, text: &str) -> Pairs {
    let mut l = text.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with('#'));
    match (l.next(), l.next()) {
        (Some(v), None) => vec![(name.to_string(), v.to_string())],
        _ => vec![],
    }
}

fn spaced(text: &str) -> Pairs {
    text.lines()
        .filter_map(|l| {
            let mut w = l.split('#').next()?.split_whitespace();
            match (w.next(), w.next(), w.next()) {
                (Some(k), Some(v), None) => Some((k.to_string(), v.to_string())),
                _ => None,
            }
        })
        .collect()
}

fn go_mod(text: &str) -> Pairs {
    text.lines()
        .filter_map(|l| {
            let l = l.split("//").next()?.trim();
            let l = l.strip_prefix("require ").unwrap_or(l);
            let mut w = l.split_whitespace();
            match (w.next(), w.next(), w.next()) {
                (Some("go"), Some(v), None) => Some(("go".to_string(), v.to_string())),
                (Some("toolchain"), Some(v), None) => Some(("toolchain".to_string(), v.to_string())),
                (Some(k), Some(v), None) if k.contains('.') && v.starts_with('v') => {
                    Some((k.to_string(), v.to_string()))
                }
                _ => None,
            }
        })
        .collect()
}

fn requirements(text: &str) -> Pairs {
    static REQ: OnceLock<Regex> = OnceLock::new();
    let r = re(
        &REQ,
        r"^([A-Za-z0-9][\w.-]*)(?:\[[^\]]*\])?\s*((?:==|>=|~=|<=|>|<)\s*[\w.*]+(?:\s*,\s*[<>=!~]+\s*[\w.*]+)*)\s*(?:;.*|#.*)?$",
    );
    text.lines().filter_map(|l| r.captures(l.trim()).map(|c| (c[1].to_string(), c[2].to_string()))).collect()
}

/// JSON with comments and trailing commas taken out.
fn plain_json(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut c = text.chars().peekable();
    let mut quoted = false;
    while let Some(ch) = c.next() {
        if quoted {
            out.push(ch);
            if ch == '\\' {
                out.extend(c.next());
            } else if ch == '"' {
                quoted = false;
            }
            continue;
        }
        match ch {
            '"' => {
                quoted = true;
                out.push(ch);
            }
            '/' if c.peek() == Some(&'/') => {
                while c.peek().is_some_and(|x| *x != '\n') {
                    c.next();
                }
            }
            '/' if c.peek() == Some(&'*') => {
                c.next();
                let mut star = false;
                for x in c.by_ref() {
                    if star && x == '/' {
                        break;
                    }
                    star = x == '*';
                }
            }
            '}' | ']' => {
                let keep = out.trim_end().len();
                if out[..keep].ends_with(',') {
                    out.truncate(keep - 1);
                }
                out.push(ch);
            }
            _ => out.push(ch),
        }
    }
    out
}

/// What an item of a list is called in a key, from its `name`: without a tag
/// (`node:20` is node, whatever its version), and only the start of a sentence.
fn label(name: &str) -> String {
    let n = name.split([':', '@']).next().unwrap_or(name);
    n.split_whitespace().take(3).collect::<Vec<_>>().join("-").chars().take(60).collect()
}

fn json(text: &str) -> Pairs {
    use serde_json::Value;
    fn walk(at: &str, v: &Value, out: &mut Pairs) {
        let join = |k: &str| if at.is_empty() { k.to_string() } else { format!("{at}.{k}") };
        match v {
            Value::Object(o) => o.iter().for_each(|(k, v)| walk(&join(k), v, out)),
            Value::Array(a) => {
                for v in a {
                    let id = ["name", "id", "key"].iter().find_map(|k| v.get(k).and_then(Value::as_str));
                    walk(&id.map(label).map_or_else(|| format!("{at}[]"), |k| join(&k)), v, out);
                }
            }
            Value::String(s) => out.push((at.to_string(), s.clone())),
            Value::Number(n) => out.push((at.to_string(), n.to_string())),
            Value::Bool(b) => out.push((at.to_string(), b.to_string())),
            Value::Null => {}
        }
    }
    let v = serde_json::from_str::<Value>(text).or_else(|_| serde_json::from_str(&plain_json(text)));
    let mut out = Vec::new();
    if let Ok(v) = v {
        walk("", &v, &mut out);
    }
    out
}

fn toml(text: &str) -> Pairs {
    use toml_edit::{Item, Value};
    fn value(at: &str, v: &Value, out: &mut Pairs) {
        match v {
            Value::String(s) => out.push((at.to_string(), s.value().clone())),
            Value::Integer(i) => out.push((at.to_string(), i.value().to_string())),
            Value::Float(f) => out.push((at.to_string(), f.value().to_string())),
            Value::Boolean(b) => out.push((at.to_string(), b.value().to_string())),
            Value::InlineTable(t) => t.iter().for_each(|(k, v)| value(&format!("{at}.{k}"), v, out)),
            Value::Array(a) => {
                for v in a.iter() {
                    // `dependencies = ["fastapi>=0.110"]` (PEP 621).
                    match v.as_str().map(requirements).as_deref() {
                        Some([(k, v)]) => out.push((format!("{at}.{k}"), v.clone())),
                        _ => value(&format!("{at}[]"), v, out),
                    }
                }
            }
            Value::Datetime(_) => {}
        }
    }
    fn table(at: &str, t: &dyn toml_edit::TableLike, out: &mut Pairs) {
        for (k, i) in t.iter() {
            let at = if at.is_empty() { k.to_string() } else { format!("{at}.{k}") };
            match i {
                Item::Value(v) => value(&at, v, out),
                Item::Table(t) => table(&at, t, out),
                Item::ArrayOfTables(a) => {
                    for t in a.iter() {
                        let id = ["name", "id"].iter().find_map(|k| t.get(k).and_then(Item::as_str));
                        table(
                            &id.map_or_else(|| format!("{at}[]"), |n| format!("{at}.{}", label(n))),
                            t,
                            out,
                        );
                    }
                }
                Item::None => {}
            }
        }
    }
    let mut out = Vec::new();
    if let Ok(d) = text.parse::<toml_edit::Document<String>>() {
        table("", d.as_table(), &mut out);
    }
    out
}

fn xml(text: &str) -> Pairs {
    static TAG: OnceLock<Regex> = OnceLock::new();
    let tag = re(&TAG, r"<(/?)([A-Za-z][\w.:-]*)((?:\s[^<>]*?)?)(/?)>([^<]*)");
    static ATTR: OnceLock<Regex> = OnceLock::new();
    let attr = re(&ATTR, r#"([A-Za-z]\w*)="([^"]*)""#);
    static COMMENT: OnceLock<Regex> = OnceLock::new();
    let text = re(&COMMENT, r"(?s)<!--.*?-->").replace_all(text, "");
    let mut at: Vec<String> = Vec::new();
    let mut out = Vec::new();
    for c in tag.captures_iter(&text) {
        if &c[1] == "/" {
            at.pop();
            continue;
        }
        // `<PackageReference Include="Npgsql" Version="8.0.3" />`
        let attrs: Vec<(String, String)> =
            attr.captures_iter(&c[3]).map(|a| (a[1].to_string(), a[2].to_string())).collect();
        let named = attrs.iter().find(|(k, _)| matches!(k.as_str(), "Include" | "name" | "id" | "key"));
        let seg = named.map_or_else(|| c[2].to_string(), |(_, v)| format!("{}.{v}", &c[2]));
        let base = at.iter().map(String::as_str).chain([seg.as_str()]).collect::<Vec<_>>().join(".");
        out.extend(attrs.iter().map(|(k, v)| (format!("{base}.{k}"), v.clone())));
        if &c[4] == "/" {
            continue;
        }
        let v = c[5].trim();
        if !v.is_empty() {
            out.push((base, v.to_string()));
            // A dependency's version, by the dependency's name.
            if &c[2] == "artifactId"
                && let Some(last) = at.last_mut()
                && !last.contains(':')
                && last != "project"
            {
                *last = format!("{last}:{v}");
            }
        }
        at.push(seg);
    }
    out
}

fn ini(text: &str) -> Pairs {
    let mut section = String::new();
    let mut out = Vec::new();
    for l in text.lines() {
        let l = l.trim();
        if l.is_empty() || l.starts_with(['#', ';', '!']) {
            continue;
        }
        if let Some(s) = l.strip_prefix('[').and_then(|s| s.strip_suffix(']')) {
            section = format!("{}.", s.trim());
            continue;
        }
        if let Some(i) = l.find(['=', ':']) {
            let (k, v) = (l[..i].trim(), l[i + 1..].trim());
            if !k.contains(char::is_whitespace) {
                out.push((format!("{section}{k}"), unquote(v).to_string()));
            }
        }
    }
    out
}

fn dockerfile(text: &str) -> Pairs {
    let mut out: Pairs = Vec::new();
    for l in text.lines() {
        let l = l.trim();
        let Some((word, rest)) = l.split_once(char::is_whitespace) else { continue };
        let rest = rest.trim();
        match word.to_ascii_uppercase().as_str() {
            "FROM" => {
                let image = rest.split_whitespace().find(|w| !w.starts_with("--")).unwrap_or("");
                let image = image.split('@').next().unwrap_or("");
                if let Some((name, tag)) = image.rsplit_once(':')
                    && !tag.contains(['/', '$'])
                    && !name.contains('$')
                {
                    out.push((format!("FROM {name}"), tag.to_string()));
                }
            }
            "ARG" | "ENV" if rest.contains('=') => {
                for w in rest.split_whitespace() {
                    if let Some((k, v)) = w.split_once('=') {
                        out.push((k.to_string(), unquote(v).to_string()));
                    }
                }
            }
            "ENV" => {
                if let Some((k, v)) = rest.split_once(char::is_whitespace) {
                    out.push((k.to_string(), unquote(v.trim()).to_string()));
                }
            }
            "EXPOSE" => out.push(("EXPOSE".into(), rest.trim_end_matches("/tcp").to_string())),
            w @ ("CMD" | "ENTRYPOINT") => {
                out.push((w.to_string(), rest.replace(['[', ']', '"', '\''], "").replace(',', " ")));
            }
            _ => {}
        }
    }
    for (_, v) in out.iter_mut() {
        *v = v.split_whitespace().collect::<Vec<_>>().join(" ");
    }
    out
}

fn unquote(v: &str) -> &str {
    for q in ['"', '\'', '`'] {
        if let Some(s) = v.strip_prefix(q).and_then(|s| s.strip_suffix(q)) {
            return if s.contains(q) { v } else { s };
        }
    }
    v
}

/// `line` without a trailing comment that starts with one of `marks` after a space.
fn uncomment<'a>(line: &'a str, marks: &[&str]) -> &'a str {
    let mut quote: Option<char> = None;
    let mut prev = ' ';
    for (i, c) in line.char_indices() {
        match quote {
            Some(q) if c == q => quote = None,
            Some(_) => {}
            None if matches!(c, '"' | '\'' | '`') && !prev.is_alphanumeric() => quote = Some(c),
            None if prev.is_whitespace() && marks.iter().any(|m| line[i..].starts_with(m)) => {
                return line[..i].trim_end();
            }
            None => {}
        }
        prev = c;
    }
    line.trim_end()
}

/// The enclosing blocks of a line, by indentation.
#[derive(Default)]
struct Nest(Vec<(usize, String)>);

impl Nest {
    fn close(&mut self, indent: usize) {
        while self.0.last().is_some_and(|(i, _)| *i >= indent) {
            self.0.pop();
        }
    }

    fn open(&mut self, indent: usize, name: String) {
        self.0.push((indent, name));
    }

    fn key(&self, k: &str) -> String {
        let mut s = String::new();
        for (_, n) in self.0.iter().filter(|(_, n)| !n.is_empty()) {
            s.push_str(n);
            s.push('.');
        }
        s + k
    }
}

fn indent(l: &str) -> usize {
    l.chars().take_while(|c| c.is_whitespace()).map(|c| if c == '\t' { 4 } else { 1 }).sum()
}

/// `key: value` split at the first ": " (or a final ":").
fn yaml_pair(l: &str) -> Option<(&str, &str)> {
    let i = if l.starts_with(['"', '\'']) {
        let q = l.chars().next()?;
        let close = 1 + l[1..].find(q)?;
        l[close + 1..].starts_with(':').then_some(close + 1)?
    } else {
        l.find(": ").or_else(|| l.ends_with(':').then(|| l.len() - 1))?
    };
    let k = unquote(l[..i].trim());
    (!k.is_empty() && !k.starts_with(['{', '[', '&', '*'])).then(|| (k, l[i + 1..].trim()))
}

fn yaml(text: &str) -> Pairs {
    let lines: Vec<&str> = text.lines().collect();
    // What a list item or a document is called: the `name:` beside its other keys.
    let named = |from: usize, col: usize| -> Option<String> {
        for (n, l) in lines[from..].iter().enumerate() {
            let t = l.trim_start();
            if t.is_empty() || t.starts_with('#') {
                continue;
            }
            let (mut at, mut t) = (indent(l), t);
            if n == 0 && t.starts_with("- ") {
                at += t.len() - t[1..].trim_start().len();
                t = t[1..].trim_start();
            }
            if at < col || t.starts_with("---") {
                return None;
            }
            if at == col
                && let Some((k @ ("name" | "id" | "repo" | "alias"), v)) = yaml_pair(uncomment(t, &["#"]))
                && !v.is_empty()
            {
                let _ = k;
                return Some(label(unquote(v)));
            }
        }
        None
    };
    // Kubernetes: `metadata.name` says which object a document is.
    let object = |from: usize| -> Option<String> {
        let mut kind = "";
        let mut meta = false;
        for l in &lines[from..] {
            if l.starts_with("---") {
                break;
            }
            if let Some(k) = l.strip_prefix("kind:") {
                kind = k.trim();
            } else if l.starts_with("metadata:") {
                meta = true;
            } else if meta && let Some(n) = l.trim_start().strip_prefix("name:") {
                return Some(format!("{kind}/{}", unquote(n.trim())));
            }
        }
        None
    };
    let mut out = Vec::new();
    let mut nest = Nest::default();
    let mut doc = object(0);
    let mut skip: Option<usize> = None;
    for (n, l) in lines.iter().enumerate() {
        let t = l.trim_start();
        if t.is_empty() || t.starts_with('#') {
            continue;
        }
        let mut at = indent(l);
        if let Some(s) = skip {
            if at > s {
                continue;
            }
            skip = None;
        }
        if t.starts_with("---") {
            nest = Nest::default();
            doc = object(n + 1);
            continue;
        }
        let mut t = uncomment(t, &["#"]);
        nest.close(2 * at + usize::from(t.starts_with("- ")));
        while let Some(rest) = t.strip_prefix("- ") {
            let r = rest.trim_start();
            let col = at + t.len() - r.len();
            let name = if yaml_pair(r).is_some() { named(n, col).unwrap_or("[]".into()) } else { "".into() };
            nest.open(2 * at + 1, name);
            (at, t) = (col, r);
        }
        let key = |nest: &Nest, k: &str| match &doc {
            Some(d) => format!("{d}.{}", nest.key(k)),
            None => nest.key(k),
        };
        match yaml_pair(t) {
            Some((k, v)) => {
                let v = if v.starts_with('&') { v.split_once(' ').map_or("", |(_, r)| r.trim()) } else { v };
                if v.is_empty() {
                    nest.open(2 * at, k.to_string());
                } else if v.starts_with(['|', '>']) {
                    skip = Some(at);
                } else if !v.starts_with(['{', '[', '*', '!']) {
                    out.push((key(&nest, k), unquote(v).to_string()));
                }
            }
            // A plain list item: "8080:80", `PORT=8000`, `--port=8000`.
            None => {
                let v = unquote(t);
                match v.split_once('=') {
                    Some((k, x)) if !k.contains(char::is_whitespace) && !k.is_empty() => {
                        out.push((key(&nest, k), unquote(x).to_string()))
                    }
                    _ => out.push((key(&nest, "[]"), v.to_string())),
                }
            }
        }
    }
    out
}

/// Words that open a block without naming it.
#[rustfmt::skip]
const KEYWORDS: &[&str] = &[
    "export", "default", "const", "let", "var", "def", "class", "struct", "func", "fn", "function", "public",
    "private", "protected", "static", "final", "pub", "type", "interface", "async", "new", "return", "if",
    "else", "for", "while", "try", "switch", "match", "impl", "enum", "val", "readonly", "internal", "abstract",
    "sealed", "override", "module", "do", "end", "crate", "mut", "ref", "object", "data", "in", "is", "not",
];

/// A value written plainly in source code: a string, a number (with a
/// multiplication or a duration around it), true or false.
fn literal(v: &str) -> Option<String> {
    static LIT: OnceLock<Regex> = OnceLock::new();
    let lit = re(
        &LIT,
        r"(?x)^(?:
            -?\d[\d_]*(?:\.\d+)?(?:_?[iuf](?:8|16|32|64|size)|[LlFfn])?
              (?:\s*\*\s*(?:\d[\d_]*|time\.(?:Millisecond|Second|Minute|Hour)))*
          | time\.(?:Second|Minute|Hour)(?:\s*\*\s*\d[\d_]*)*
          | \d+\.(?:milliseconds?|seconds?|minutes?|hours?|days?|megabytes?|kilobytes?|gigabytes?)
          | (?:std::time::)?Duration::from_(?:secs|millis)\(\d[\d_]*\)
          | Duration\.of(?:Seconds|Millis|Minutes|Hours|Days)\(\d[\d_]*L?\)
          | (?:datetime\.)?timedelta\((?:milliseconds|seconds|minutes|hours|days)=\d[\d_]*\)
          | JavaVersion\.VERSION_[\d_]+ | JavaLanguageVersion\.of\(\d+\)
          | [Tt]rue | [Ff]alse
        )$",
    );
    let v = v.trim();
    let u = unquote(v);
    if u.len() != v.len() {
        return (!u.contains("${") && !u.contains("#{") && !u.contains('{')).then(|| u.to_string());
    }
    lit.is_match(v).then(|| v.to_string())
}

/// `provider "aws" { region = "eu-west-1" }` on several lines.
fn unfold(line: &str) -> Vec<String> {
    let t = line.trim_end().trim_end_matches([',', ';', ')']);
    let Some(open) = t.find("{ ").filter(|_| t.ends_with(" }")) else { return vec![line.to_string()] };
    let (head, inner) = (&t[..open + 1], &t[open + 2..t.len() - 1]);
    if open == 0 || inner.contains(['{', '(', '[']) || !inner.contains(['=', ':']) {
        return vec![line.to_string()];
    }
    let pad = " ".repeat(indent(line));
    let inner = inner.split([',', ';']).map(|p| format!("{pad} {}", p.trim()));
    [format!("{pad}{}", head.trim_start())].into_iter().chain(inner).collect()
}

/// Source code, HCL, Gradle, Makefiles, nginx and the like, line by line.
fn source(text: &str) -> Pairs {
    static ASSIGN: OnceLock<Regex> = OnceLock::new();
    let assign = re(
        &ASSIGN,
        r"^(?:[A-Za-z_][\w():]*\s+)*?([A-Za-z_@$][\w.\-]*)\s*(?::\s*[^=]{1,60}?|\s([\w.\[\]*]{1,40}))?\s*(?::=|\?=|=)\s*([^=>~].*)$",
    );
    static FIELD: OnceLock<Regex> = OnceLock::new();
    let field = re(&FIELD, r#"^["']?([A-Za-z_$][\w.\-]*)["']?\s*(?::|=>)()\s*([^:].*)$"#);
    static ENV: OnceLock<Regex> = OnceLock::new();
    let env = re(
        &ENV,
        r#"(?:env|Env|ENV|environ)\w*!?[\w.:]*(?:\.|\[|\(|\.fetch\(|\.get\()\s*["']?([A-Z][A-Z0-9_]+)["']?\s*[\])]*\s*(?:,\s*(?:default\s*=\s*)?|\?\?|\|\||\)?\s*\{|\)?\s*or\s|\.unwrap_or(?:_else)?\((?:\|_\|\s*)?)\s*("[^"$]*"|'[^'$]*'|\d[\d_.]*)"#,
    );
    static DEP: OnceLock<Regex> = OnceLock::new();
    let dep = re(
        &DEP,
        r#"^(?:gem|id|kotlin|\{:|ruby)\s*\(?["']?([\w./-]*)["']?\)?\s*(?:,|version|\s)\s*["']([^"']+)["']"#,
    );
    static COORD: OnceLock<Regex> = OnceLock::new();
    let coord = re(&COORD, r#"["']([\w.-]+:[\w.-]+):(\d[\w.-]*)["']"#);
    static WORDS: OnceLock<Regex> = OnceLock::new();
    let bare = re(&WORDS, r"^([a-z_]+)\s+([\w.:/-]+);$");
    let mut out = Vec::new();
    let mut nest = Nest::default();
    let mut comment = false;
    for l in text.lines().filter(|l| l.len() <= 400).flat_map(unfold) {
        let l = l.as_str();
        let t = l.trim_start();
        if comment {
            comment = !t.contains("*/");
            continue;
        }
        if t.starts_with("/*") {
            comment = !t.contains("*/");
            continue;
        }
        if t.is_empty() || t.starts_with(['#', '*', '%']) || t.starts_with("//") || t.starts_with("--") {
            continue;
        }
        let at = indent(l);
        nest.close(at);
        let t = uncomment(t, &["//", "# "]);
        let has_digit = t.bytes().any(|b| b.is_ascii_digit());
        if has_digit {
            for c in env.captures_iter(t) {
                out.push((c[1].to_string(), unquote(&c[2]).to_string()));
            }
            for c in coord.captures_iter(t) {
                out.push((c[1].to_string(), c[2].to_string()));
            }
            if let Some(c) = dep.captures(t) {
                let k = if c[1].is_empty() { "ruby" } else { &c[1] };
                out.push((k.to_string(), c[2].to_string()));
                continue;
            }
            if let Some(c) = bare.captures(t) {
                out.push((nest.key(&c[1]), c[2].to_string()));
                continue;
            }
        }
        let v = t.trim_end_matches([',', ';']);
        for r in [assign, field] {
            if let Some(c) = r.captures(v) {
                if let Some(x) = literal(&c[3]) {
                    // `Name Type = 1` in Go, `def name = 1` elsewhere.
                    let k = match c.get(2) {
                        Some(n) if KEYWORDS.contains(&&c[1]) => n.as_str(),
                        _ => &c[1],
                    };
                    out.push((nest.key(k), x));
                }
                break;
            }
        }
        if t.ends_with(['{', '[', '(', ':']) || t.ends_with("=>") || t.ends_with(" do") {
            let stop = if t.starts_with('"') { t.len() } else { t.find(['=', '(', '<']).unwrap_or(t.len()) };
            let name: Vec<&str> = t[..stop]
                .split(|c: char| !(c.is_alphanumeric() || matches!(c, '_' | '-' | '.' | '/')))
                .filter(|w| !w.is_empty() && !KEYWORDS.contains(w))
                .collect();
            nest.open(at, name.join(".").chars().take(60).collect());
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn get(rel: &str, text: &str, key: &str) -> Option<String> {
        let k = keys(rel, text);
        k.get(key).cloned().unwrap_or_else(|| panic!("{key} not in {k:?}"))
    }

    #[test]
    fn reads_config_formats() {
        let s = |x: &str| Some(x.to_string());
        assert_eq!(get("a.toml", "[server]\nport = 8000 # x\n", "server.port"), s("8000"));
        assert_eq!(
            get(
                "p/pyproject.toml",
                "[project]\ndependencies = ['fastapi>=0.110']",
                "project.dependencies.fastapi"
            ),
            s(">=0.110")
        );
        assert_eq!(get("a.json", "{// c\n \"a\": {\"b\": 3,},}", "a.b"), s("3"));
        let y = "version: '3'\nservices:\n  api:\n    image: node:20 # x\n    ports:\n    - \"8080:80\"\n    environment:\n      - PORT=80\n  db:\n    image: postgres:15\n";
        assert_eq!(get("c.yml", y, "services.api.ports.[]"), s("8080:80"));
        assert_eq!(get("c.yml", y, "services.api.environment.PORT"), s("80"));
        assert_eq!(get("c.yml", y, "services.db.image"), s("postgres:15"));
        let k = "kind: Deployment\nmetadata:\n  name: ad\nspec:\n  containers:\n  - image: x:1\n    name: server\n    env:\n    - name: PORT\n      value: \"9555\"\n---\nkind: Service\nmetadata:\n  name: ad\nspec:\n  port: 9555\n";
        assert_eq!(get("k.yaml", k, "Deployment/ad.spec.containers.server.env.PORT.value"), s("9555"));
        assert_eq!(get("k.yaml", k, "Service/ad.spec.port"), s("9555"));
        let d = "FROM node:18-alpine AS a\nFROM node:18-alpine\nENV PORT 3000\nEXPOSE 3000\nCMD [\"x\", \"--port\", \"3000\"]\n";
        assert_eq!(get("Dockerfile", d, "FROM node"), s("18-alpine"));
        assert_eq!(get("Dockerfile", d, "CMD --port"), s("3000"));
        assert_eq!(
            get("go.mod", "module x\ngo 1.22\nrequire (\n\tgithub.com/a/b v1.2.3\n)\n", "github.com/a/b"),
            s("v1.2.3")
        );
        assert_eq!(
            get("package.json", r#"{"scripts":{"dev":"next dev -p 3000"}}"#, "scripts.dev -p"),
            s("3000")
        );
        let p = "<project><parent><groupId>g</groupId><artifactId>boot</artifactId><version>3.2</version></parent><properties><java.version>17</java.version></properties></project>";
        assert_eq!(get("pom.xml", p, "project.parent:boot.version"), s("3.2"));
        assert_eq!(get("pom.xml", p, "project.properties.java.version"), s("17"));
        assert_eq!(get("a.properties", "server.port=8080\n", "server.port"), s("8080"));
    }

    #[test]
    fn reads_source_and_leaves_expressions_alone() {
        let s = |x: &str| Some(x.to_string());
        let py = "class Settings(BaseSettings):\n    PORT: int = 8000\n    X = os.environ.get('LIMIT', 5)\nTTL = timedelta(minutes=15)\nY = f(3)\n";
        assert_eq!(get("s.py", py, "Settings.PORT"), s("8000"));
        assert_eq!(get("s.py", py, "LIMIT"), s("5"));
        assert_eq!(get("s.py", py, "TTL"), s("timedelta(minutes=15)"));
        assert!(!keys("s.py", py).contains_key("Y"));
        let ts = "export const PAGE_SIZE = 10;\nconst port = process.env.PORT ?? 3000;\nexport default {\n  server: { port: 1 },\n  test: {\n    timeout: 5_000,\n  },\n};\n";
        assert_eq!(get("c.ts", ts, "PAGE_SIZE"), s("10"));
        assert_eq!(get("c.ts", ts, "PORT"), s("3000"));
        assert_eq!(get("c.ts", ts, "test.timeout"), s("5_000"));
        let go = "const (\n\tdefaultPoll = 60\n\tdefaultMax  = 24 * 60\n)\n";
        assert_eq!(get("o.go", go, "defaultMax"), s("24 * 60"));
        let rs = "pub const MAX: usize = 1_000;\nconst T: Duration = Duration::from_secs(30);\n";
        assert_eq!(get("c.rs", rs, "MAX"), s("1_000"));
        assert_eq!(get("c.rs", rs, "T"), s("Duration::from_secs(30)"));
        let tf = "provider \"aws\" {\n  region = \"eu-west-1\"\n}\nvariable \"n\" {\n  default = 3\n}\n";
        assert_eq!(get("m.tf", tf, "provider.aws.region"), s("eu-west-1"));
        assert_eq!(get("m.tf", tf, "variable.n.default"), s("3"));
        let one = "provider \"aws\" { region = \"eu-west-1\" }\nserver: { host: 'a', port: 3000 },\n";
        assert_eq!(get("m.tf", one, "provider.aws.region"), s("eu-west-1"));
        assert_eq!(get("m.tf", one, "server.port"), s("3000"));
        assert_eq!(get("build.gradle", "id 'org.x' version '3.2.1'\n", "org.x"), s("3.2.1"));
        // The same key with two values is no key.
        assert_eq!(keys("a.py", "A = 1\nA = 2\n")["A"], None);
    }
}
