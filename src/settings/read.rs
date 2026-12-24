//! The settings of a project's file: a key, what it is inside of, and its
//! value. Not a parser of each language: an assignment looks much the same
//! in all of them, and what is around it is told by indentation. A value that
//! is not a short number, size, time or name is not read.

use crate::versions::re;
use serde::{Deserialize, Serialize};
use serde_json::Value as Json;
use std::sync::OnceLock;

/// One value set in a file.
#[derive(Clone, Debug, PartialEq)]
pub struct Setting {
    /// What it is in, outermost first, and its own key last: `services`,
    /// `db`, `ports`.
    pub chain: Vec<String>,
    /// The value as the file has it, without quotes.
    pub raw: String,
}

/// What a value measures; the factor is to seconds or bytes.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum Unit {
    None,
    Time(f64),
    Size(f64),
    Percent,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Val {
    Num(f64, Unit),
    /// A time of day, in minutes.
    Clock(u32),
    Word(String),
}

// ------------------------------------------------------------------ values

/// The unit a word means after a number: `ms`, `seconds`, `MiB`, `Hour`.
pub fn unit(word: &str) -> Option<Unit> {
    // `m` is minutes and `M` megabytes, in every config that has both.
    match word {
        "M" | "Mi" => return Some(Unit::Size(1024.0 * 1024.0)),
        "m" => return Some(Unit::Time(60.0)),
        _ => {}
    }
    Some(match word.to_ascii_lowercase().as_str() {
        "ms" | "msec" | "msecs" | "milli" | "millis" | "millisecond" | "milliseconds" => Unit::Time(0.001),
        "s" | "sec" | "secs" | "second" | "seconds" => Unit::Time(1.0),
        "min" | "mins" | "minute" | "minutes" => Unit::Time(60.0),
        "h" | "hr" | "hrs" | "hour" | "hours" => Unit::Time(3600.0),
        "d" | "day" | "days" => Unit::Time(86400.0),
        "w" | "week" | "weeks" => Unit::Time(604800.0),
        "byte" | "bytes" => Unit::Size(1.0),
        "k" | "kb" | "ki" | "kib" | "kilobyte" | "kilobytes" => Unit::Size(1024.0),
        "mb" | "mib" | "megabyte" | "megabytes" => Unit::Size(1024.0 * 1024.0),
        "g" | "gb" | "gi" | "gib" | "gigabyte" | "gigabytes" => Unit::Size(1024.0 * 1024.0 * 1024.0),
        "tb" | "ti" | "tib" | "terabyte" | "terabytes" => Unit::Size(1024f64.powi(4)),
        "%" | "percent" | "percentage" => Unit::Percent,
        _ => return None,
    })
}

/// The unit a key says its number is in: `timeout_ms`, `retention-days`.
pub fn unit_of_key(key: &str) -> Unit {
    let of = |w: &String| match w.as_str() {
        // One letter says nothing in a name.
        w if w.len() < 2 => None,
        w => unit(w),
    };
    words(key).iter().rev().find_map(of).unwrap_or(Unit::None)
}

/// The words of a name: `maxPoolSize`, `MAX_POOL_SIZE` and `max-pool-size`
/// are all `max`, `pool`, `size`.
pub fn words(name: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let c: Vec<char> = name.chars().collect();
    let mut w = String::new();
    for i in 0..c.len() {
        let starts = c[i].is_uppercase()
            && i > 0
            && (c[i - 1].is_lowercase()
                || c.get(i + 1).is_some_and(|n| n.is_lowercase()) && c[i - 1].is_uppercase());
        if (starts || !c[i].is_alphanumeric()) && !w.is_empty() {
            out.push(std::mem::take(&mut w));
        }
        if c[i].is_alphanumeric() {
            w.extend(c[i].to_lowercase());
        }
    }
    if !w.is_empty() {
        out.push(w);
    }
    // `maxmemory`.
    if let Some(i) = out.iter().position(|w| w.len() > 6 && w.starts_with("max") && !w.starts_with("maxim")) {
        let rest = out[i].split_off(3);
        out.insert(i + 1, rest);
    }
    out
}

fn number(s: &str) -> Option<f64> {
    let s: String = s.strip_suffix('L').unwrap_or(s).chars().filter(|c| *c != '_').collect();
    let n: f64 = s.parse().ok()?;
    (n.is_finite() && n.abs() < 1e15).then_some(n)
}

/// A time of day: `03:00`, `0 3 * * *`, `crontab(hour=3, minute=0)`.
fn clock(s: &str) -> Option<Val> {
    let of = |h: &str, m: &str| {
        let (h, m): (u32, u32) = (h.parse().ok()?, m.parse().ok()?);
        (h < 24 && m < 60).then_some(Val::Clock(h * 60 + m))
    };
    if let Some(c) = re!(r"^([0-9]{1,2}):([0-9]{2})$").captures(s) {
        return of(&c[1], &c[2]);
    }
    if let Some(c) = re!(r"^([0-9]{1,2}) ([0-9]{1,2})(?: [\w*/,-]+){3}$").captures(s) {
        return of(&c[2], &c[1]);
    }
    // With seconds first.
    if let Some(c) = re!(r"^0 ([0-9]{1,2}) ([0-9]{1,2})(?: [\w*/,?-]+){3}$").captures(s) {
        return of(&c[2], &c[1]);
    }
    if let Some(c) = re!(r"^\*/([0-9]{1,2})(?: \*){4}$").captures(s) {
        return Some(Val::Num(number(&c[1])?, Unit::Time(60.0)));
    }
    // `0 0/30 * * * ?`, with seconds first.
    if let Some(c) = re!(r"^0 0/([0-9]{1,2})(?: [*?]){4}$").captures(s) {
        return Some(Val::Num(number(&c[1])?, Unit::Time(60.0)));
    }
    let c = re!(
        r"^crontab\((?:hour=([0-9]{1,2}), ?minute=([0-9]{1,2})|minute=([0-9]{1,2}), ?hour=([0-9]{1,2}))\)$"
    )
    .captures(s)?;
    match (c.get(1), c.get(2), c.get(3), c.get(4)) {
        (Some(h), Some(m), ..) | (_, _, Some(m), Some(h)) => of(h.as_str(), m.as_str()),
        _ => None,
    }
}

/// What a short piece of a file says: `30s`, `24 * time.Hour`,
/// `Duration::from_secs(10)`, `eu-west-1`.
pub fn value(raw: &str) -> Option<Val> {
    let s = raw.trim().trim_matches(['"', '\'', '`']).trim();
    if s.is_empty() || s.len() > 60 || !s.is_ascii() {
        return None;
    }
    if let Some(v) = clock(s) {
        return Some(v);
    }
    if let Some(c) = re!(r"^(-?[0-9][0-9_]*(?:\.[0-9]+)?)\s*([A-Za-z%]*)$").captures(s) {
        let n = number(&c[1])?;
        // `50u32`, `10L`, `300_000n`.
        let typed = re!(r"^(?:[iu](?:8|16|32|64|size)|f32|f64|L|l|n|U|UL|F)$").is_match(&c[2]);
        if c[2].is_empty() || typed {
            return Some(Val::Num(n, Unit::None));
        }
        return unit(&c[2]).map(|u| Val::Num(n, u)).or_else(|| word(s));
    }
    // `20r/s`, as nginx has it.
    if let Some(c) = re!(r"^([0-9]+)r/[sm]$").captures(s) {
        return Some(Val::Num(number(&c[1])?, Unit::None));
    }
    // `2 * 1024 ** 3`.
    if let Some((a, b)) = s.split_once("**") {
        let (left, base) = a.rsplit_once('*').map_or(("1", a), |(l, b)| (l, b));
        let n = number(base.trim())?.powf(number(b.trim()).filter(|x| *x <= 60.0)?);
        return product(left).and_then(|v| match v {
            Val::Num(x, Unit::None) if (n * x).abs() < 1e18 => Some(Val::Num(n * x, Unit::None)),
            _ => None,
        });
    }
    // `5 * time.Minute`, `60 * 60 * 24`, `100 << 20`.
    if re!(r"^[\w. ]+(?:(?:\*|<<)[\w. ()]+)+$").is_match(s) && s.contains(|c: char| c.is_ascii_digit()) {
        return product(s);
    }
    let call = re!(
        r"(?i)^(?:[a-z_:.]*(?:duration|time|timedelta|timespan|bytes|period|size|datasize)[a-z_]*(?:::|\.)?)?(?:from|of|in)?_?([a-z]+)[(]\s*(?:([a-z]+)\s*=\s*)?([0-9][0-9_]*)[lL]?\s*[)]$"
    );
    if let Some(c) = call.captures(s) {
        let u = c.get(2).and_then(|u| unit(u.as_str())).or_else(|| unit(&c[1]).filter(|_| c[1].len() > 1))?;
        return Some(Val::Num(number(&c[3])?, u));
    }
    // `time.Minute`.
    if let Some(c) = re!(r"^(?:time|TimeUnit)\.([A-Za-z]+)$").captures(s) {
        return Some(Val::Num(1.0, unit(&c[1])?));
    }
    // `30.days`, `10.megabytes`, `15.seconds`.
    if let Some(c) = re!(r"^([0-9][0-9_]*)\.([a-z]{2,})(?:\(\))?$").captures(s) {
        return Some(Val::Num(number(&c[1])?, unit(&c[2])?));
    }
    if let Some(c) = re!(r"^P(?:([0-9]+)D|T([0-9]+)([HMS]))$").captures(s) {
        return Some(match c.get(1) {
            Some(d) => Val::Num(number(d.as_str())?, Unit::Time(86400.0)),
            None => {
                let f = [("H", 3600.0), ("M", 60.0), ("S", 1.0)].iter().find(|(u, _)| *u == &c[3])?.1;
                Val::Num(number(&c[2])?, Unit::Time(f))
            }
        });
    }
    if let Some(c) = re!(r"^@every ([0-9]+)([a-z]+)$").captures(s) {
        return Some(Val::Num(number(&c[1])?, unit(&c[2])?));
    }
    word(s)
}

fn product(s: &str) -> Option<Val> {
    let (mut n, mut u) = (1.0, Unit::None);
    let mut shift = false;
    for f in s.split_inclusive(['*', '<']) {
        let t = f.trim_end_matches(['*', '<']).trim().trim_matches(['(', ')']);
        if !t.is_empty() {
            if let Some(x) = number(t) {
                n *= if shift { 2f64.powf(x.min(60.0)) } else { x };
            } else {
                let last = t.rsplit(['.', ':']).next()?;
                // `ONE_DAY`, `time.Hour`.
                let of = unit(last).filter(|_| last.len() > 1).or_else(|| {
                    let w = words(last);
                    (w.len() == 2 && ["one", "per"].contains(&w[0].as_str())).then(|| unit(&w[1])).flatten()
                })?;
                if u != Unit::None {
                    return None;
                }
                u = of;
            }
        }
        shift = f.ends_with('<');
    }
    (n.is_finite() && n.abs() < 1e18).then_some(Val::Num(n, u))
}

fn word(s: &str) -> Option<Val> {
    let ok = re!(r"^[A-Za-z0-9][A-Za-z0-9._-]{1,39}$").is_match(s)
        && s.contains(|c: char| c.is_ascii_alphabetic());
    ok.then(|| Val::Word(s.to_ascii_lowercase()))
}

/// The values in `raw`, each with its text: the whole of it, or for
/// `127.0.0.1:5433:5432` and `gunicorn -b :8000 -t 30s` the parts that say
/// something on their own.
pub fn values(raw: &str) -> Vec<(Val, String)> {
    if let Some(v) = value(raw) {
        return vec![(v, raw.trim().to_string())];
    }
    let mut out = Vec::new();
    if raw.len() > 200 || raw.contains('(') {
        return out;
    }
    for t in raw.split(|c: char| !(c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-' | '%'))) {
        let v = if t.starts_with('-') { None } else { value(t) };
        if let Some(Val::Num(n, u)) = v
            && (u != Unit::None || n >= 1000.0 && n.fract() == 0.0)
        {
            out.push((Val::Num(n, u), t.to_string()));
        }
    }
    out
}

// ------------------------------------------------------------------- files

/// Files that are for secrets, or often have some.
#[rustfmt::skip]
const PRIVATE: &[&str] = &[
    ".env", "secret", "credential", "password", "passwd", "vault", "token", "id_rsa", "id_ed25519", ".tfvars", ".npmrc", ".netrc",
    ".pypirc", ".htpasswd", "keystore", "service-account", "service_account", "serviceaccount", "kubeconfig", ".pgpass", "private",
];
#[rustfmt::skip]
const CONFIG: &[&str] = &[
    "yaml", "yml", "toml", "json", "jsonc", "json5", "ini", "cfg", "conf", "config", "properties", "tf", "hcl", "hocon", "hjson", "gradle", "mk",
    "service", "nomad", "bicep",
];
#[rustfmt::skip]
const CODE: &[&str] = &[
    "py", "js", "mjs", "cjs", "ts", "mts", "cts", "jsx", "tsx", "go", "rs", "rb", "php", "java", "kt", "kts", "cs", "ex", "exs", "swift",
    "scala", "sh", "bash", "c", "h", "cc", "cpp", "hpp", "dart", "lua", "zig", "groovy", "clj",
];
/// Files a tool writes, by a part of their name.
#[rustfmt::skip]
const MADE: &[&str] = &[
    "package-lock", "pnpm-lock", "npm-shrinkwrap", "composer.lock", ".min.", ".generated.", "_generated", ".gen.", ".pb.", "_pb2",
    ".snap", ".g.dart", "openapi.", "swagger.", ".bundle.", "schema.json", ".lock.",
];

/// How sure a file is to hold settings: 0 for configuration, 1 for code;
/// None if it is not read.
pub fn kind(path: &str) -> Option<u8> {
    let (dirs, name) = path.rsplit_once('/').unwrap_or(("", path));
    let l = name.to_ascii_lowercase();
    let ext = l.rsplit_once('.').map_or("", |(_, e)| e);
    let named = [
        "dockerfile",
        "containerfile",
        "makefile",
        "justfile",
        "procfile",
        "caddyfile",
        "vagrantfile",
        "crontab",
    ];
    let config = CONFIG.contains(&ext) || named.iter().any(|n| l.starts_with(n) || ext == *n);
    if !config && !CODE.contains(&ext) {
        return None;
    }
    let dirs = dirs.to_ascii_lowercase();
    let hidden = |d: &str| {
        ["private", "keys", "certs", "vault"].contains(&d) || d.contains("secret") || d.contains("credential")
    };
    static NOT: OnceLock<regex::Regex> = OnceLock::new();
    let not = NOT.get_or_init(|| {
        let all: Vec<String> = PRIVATE.iter().chain(MADE).map(|p| regex::escape(p)).collect();
        regex::Regex::new(&all.join("|")).unwrap()
    });
    if not.is_match(&l) || dirs.split('/').any(hidden) {
        return None;
    }
    Some(u8::from(!config))
}

/// More settings than this in one file are not looked at.
const MAX_SETTINGS: usize = 20_000;

/// Which lines are read closely: one in lower case, and the name of what it
/// is in.
pub type Wanted<'a> = &'a (dyn Fn(&str, &str) -> bool + Sync);

/// The settings of a file, on the lines that are `wanted` (of a JSON file,
/// all).
pub fn settings(path: &str, text: &str, wanted: Wanted) -> Vec<Setting> {
    let l = path.rsplit('/').next().unwrap_or(path).to_ascii_lowercase();
    // What a program wrote says so at the top.
    let top: String = text.lines().take(6).collect::<Vec<_>>().join("\n").to_ascii_lowercase();
    if top.contains("do not edit") || top.contains("@generated") {
        return vec![];
    }
    if l.ends_with(".json")
        && let Ok(j) = serde_json::from_str::<Json>(text)
    {
        let mut out = Vec::new();
        json(&j, &mut Vec::new(), &mut out);
        return out;
    }
    lines(&l, text, wanted)
}

fn json(j: &Json, at: &mut Vec<String>, out: &mut Vec<Setting>) {
    if out.len() >= MAX_SETTINGS || at.len() > 24 {
        return;
    }
    let mut push = |raw: String| out.push(Setting { chain: at.clone(), raw });
    match j {
        Json::Number(n) => push(n.to_string()),
        Json::String(s) if s.len() <= 200 => push(s.clone()),
        Json::Object(o) => {
            for (k, v) in o {
                at.push(k.clone());
                json(v, at, out);
                at.pop();
            }
        }
        Json::Array(a) => {
            for v in a {
                let name = ["name", "id", "key"].iter().find_map(|k| v.get(k)?.as_str());
                if let Some(n) = name {
                    at.push(n.to_string());
                }
                json(v, at, out);
                if name.is_some() {
                    at.pop();
                }
            }
        }
        _ => {}
    }
}

/// `text` up to where a value that starts it ends.
fn cut(text: &str, comma: bool) -> &str {
    let t = text.trim_start();
    if let Some(q) = t.chars().next().filter(|c| matches!(c, '"' | '\'' | '`')) {
        return t[1..].find(q).map_or("", |i| &t[1..=i]);
    }
    let mut depth = 0i32;
    let b = t.as_bytes();
    for (i, c) in b.iter().enumerate() {
        match c {
            b'(' | b'[' | b'{' => depth += 1,
            b')' | b']' | b'}' => {
                depth -= 1;
                if depth < 0 {
                    return t[..i].trim_end();
                }
            }
            b',' if comma && depth == 0 => return t[..i].trim_end(),
            b';' => return t[..i].trim_end(),
            b'#' | b'/' if i > 0 && b[i - 1] == b' ' && (*c == b'#' || b.get(i + 1) == Some(&b'/')) => {
                return t[..i].trim_end();
            }
            _ => {}
        }
    }
    t.trim_end()
}

/// The name a line that opens a block gives it.
fn header(line: &str) -> String {
    // `resource "aws_instance" "web" {`, `variable "max" {`.
    let quoted: Vec<&str> =
        re!(r#""([\w.-]+)""#).captures_iter(line).filter_map(|c| c.get(1)).map(|m| m.as_str()).collect();
    if !quoted.is_empty()
        && line.starts_with(|c: char| c.is_ascii_lowercase())
        && !line.contains(['=', '(', ':'])
    {
        return quoted.join(".");
    }
    let end = line.find(['(', '=', '{', '[', '<']).unwrap_or(line.len());
    let head = line[..end].trim_end_matches([':', ' ']);
    let head = head.split(": ").next().unwrap_or(head).split(" for ").last().unwrap_or(head);
    let last =
        head.rsplit(|c: char| !(c.is_alphanumeric() || matches!(c, '_' | '-' | '.'))).find(|w| !w.is_empty());
    last.unwrap_or("").chars().take(80).collect()
}

fn lines(name: &str, text: &str, wanted: Wanted) -> Vec<Setting> {
    let lower = text.to_ascii_lowercase();
    let ext = name.rsplit_once('.').map_or("", |(_, e)| e);
    let yaml = ["yml", "yaml"].contains(&ext);
    let docker = name.contains("dockerfile") || name.contains("containerfile");
    let sections = ["toml", "ini", "cfg", "conf", "config", "service"].contains(&ext);
    let hash = yaml
        || docker
        || sections
        || ["py", "rb", "sh", "bash", "tf", "hcl", "ex", "exs", "properties", "mk", "nomad"].contains(&ext)
        || name.contains("makefile");
    let mut out: Vec<Setting> = Vec::new();
    // What the line is in: its indent, its name.
    let mut open: Vec<(usize, String)> = Vec::new();
    let mut comment = false;
    for (line, low) in text.lines().zip(lower.lines()) {
        if out.len() >= MAX_SETTINGS {
            break;
        }
        let mut t = line.trim_start();
        if comment {
            comment = !t.contains("*/");
            continue;
        }
        if t.is_empty() || line.len() > 1000 {
            continue;
        }
        if t.starts_with("//")
            || t.starts_with('*')
            || t.starts_with("--") && !yaml
            || hash && t.starts_with('#')
            || t.starts_with(';')
        {
            continue;
        }
        if t.starts_with("/*") {
            comment = !t.contains("*/");
            continue;
        }
        if docker && t.starts_with("FROM ") {
            continue;
        }
        let mut indent = line.len() - t.len();
        if sections
            && t.starts_with('[')
            && let Some(end) = t.find(']')
        {
            let s = t[1..end].trim_matches(['[', ']', ' ', '"']);
            open = vec![(0, s.to_string())];
            continue;
        }
        let base = usize::from(sections && open.first().is_some_and(|(i, _)| *i == 0));
        while open.len() > base && open.last().is_some_and(|(i, _)| *i >= indent) {
            open.pop();
        }
        if yaml {
            while let Some(rest) = t.strip_prefix("- ") {
                let r = rest.trim_start();
                indent += t.len() - r.len();
                t = r;
                // `- name: PORT` names what follows it.
                if let Some(c) = re!(r#"^(?:name|id|key):\s*["']?([\w./-]+)["']?\s*$"#).captures(t) {
                    open.push((indent - 1, c[1].to_string()));
                    t = "";
                }
            }
            if t.is_empty() {
                continue;
            }
            if let Some(c) = re!(r#"^["']?([\w./-]+)["']?:\s*(?:[&!]\S+\s*)?(?:#.*)?$"#).captures(t) {
                open.push((indent, c[1].to_string()));
                continue;
            }
        }
        // `:concurrency: 10`.
        if yaml
            && let Some(k) = t.strip_prefix(':').filter(|k| k.starts_with(|c: char| c.is_ascii_alphabetic()))
        {
            t = k;
        }
        // `aws:region: eu-west-1`: the name goes on to the colon before a space.
        if yaml && let Some(c) = re!(r"^[\w./-]+(?::[\w./-]+)*:([\w./-]*[A-Za-z][\w./-]*):\s").captures(t) {
            let at = c.get(1).map_or(0, |k| k.start());
            t = &t[at..];
        }
        let end = t.trim_end();
        let code = end.split(" //").next().unwrap_or(end).trim_end();
        let opens = !yaml && (code.ends_with(['{', '(', '[', ':']) || code.ends_with(" do"));
        if !wanted(low, open.last().map_or("", |(_, n)| n)) {
            if opens {
                open.push((indent, header(t)));
            }
            continue;
        }
        let chain: Vec<String> = open.iter().map(|(_, n)| n.clone()).filter(|n| !n.is_empty()).collect();
        let had = out.len();
        let mut add = |key: Option<&str>, raw: &str| {
            let raw = raw.trim();
            if raw.is_empty() || raw.len() > 200 || values(raw).is_empty() {
                return false;
            }
            let mut chain = chain.clone();
            chain.extend(key.map(str::to_string));
            let new = Setting { chain, raw: raw.to_string() };
            if !new.chain.is_empty() && !out[had..].contains(&new) {
                out.push(new);
            }
            true
        };
        if docker {
            if let Some(c) = re!(r"^(?:ENV|ARG)\s+(\w+)(?:=|\s+)(.*)$").captures(t) {
                add(Some(&c[1]), cut(&c[2], false));
            }
            if let Some(c) = re!(r"^EXPOSE\s+([0-9]+)").captures(t) {
                add(Some("EXPOSE"), &c[1]);
            }
        }
        // A plain item of a list: `- "5433:5432"`.
        if yaml && !re!(r#"^["']?[\w./-]+["']?:\s"#).is_match(t) {
            add(None, cut(t, false));
        }
        let mut at = 0;
        let mut within: Vec<String> = Vec::new();
        let assign = re!(
            r#"(?:^|[\s,({\[&|;$@.])["'`]?([A-Za-z_][\w./-]*)["'`]?(?:\]|\))?\??(?:\s*:\s*[A-Za-z_][\w<>\[\]|?:. ]*?)?\s*(?::=|\?=|=>|=|:)\s*"#
        );
        while let Some(c) = assign.captures_at(t, at) {
            let (Some(all), Some(key)) = (c.get(0), c.get(1)) else { break };
            at = all.end().max(at + 1);
            if !t.is_char_boundary(at) || at >= t.len() || within.len() > 8 {
                break;
            }
            let rest = &t[at..];
            // `==`, `://`.
            if rest.starts_with(['=', '/']) || t[..all.end()].ends_with("==") {
                continue;
            }
            let raw = cut(rest, !yaml || !within.is_empty() || t.starts_with('{'));
            let key: String =
                within.iter().map(String::as_str).chain([key.as_str()]).collect::<Vec<_>>().join(".");
            if !add(Some(&key), raw) {
                within = vec![key];
            }
        }
        // `getenv("POOL", 10)`, `env.PORT || 3000`, `${PORT:-3000}`,
        // `--workers 4`, `.default(600)`.
        let mut each = |sign: &[&str], r: &regex::Regex| {
            if !sign.iter().any(|s| t.contains(s)) {
                return;
            }
            for c in r.captures_iter(t) {
                add(Some(&c[1]), c[2].trim().trim_matches(['"', '\'', '`']));
            }
        };
        each(
            &["("],
            re!(
                r#"\(\s*["'`]([A-Za-z_][\w.-]+)["'`]\s*,\s*("[^"]{1,60}"|'[^']{1,60}'|[\w][\w.* :()]{0,50}?)\s*[,)]"#
            ),
        );
        each(
            &["||", "??", "or", "?:"],
            re!(
                r#"([A-Za-z_]\w+)["'\])]*\s*(?:\|\||\?\?|\bor\b|\?:)\s*("[^"]{1,60}"|'[^']{1,60}'|[0-9][\w.* ]*)"#
            ),
        );
        each(&["${"], re!(r"\$\{(\w+):?[-=]([^}$]{1,60})\}"));
        each(&["\"-", "'-"], re!(r#"["']--?([a-z][\w-]+)["'],\s*("[^"]{1,60}"|'[^']{1,60}')"#));
        each(&["-"], re!(r#"--?([a-z][\w-]+)[= ]["']?([\w.:%-]+)"#));
        if let Some(d) = re!(r"\.default\(\s*([^()]{1,40}(?:\([^()]*\))?)\s*\)").captures(t)
            && let Some(key) =
                within.first().map(String::as_str).or_else(|| t.split(':').next().filter(|k| k.len() < 60))
        {
            let key = key.trim().to_string();
            add(Some(&key), &d[1]);
        }
        // `@max_members 500`, `def page_size, do: 50`.
        if ["ex", "exs"].contains(&ext)
            && let Some(c) =
                re!(r#"^(?:@|def )(\w+)(?:(?:\(\))?, do:)?\s+("[^"]{1,60}"|[\w.* :()]{1,60})$"#).captures(t)
        {
            add(Some(&c[1]), &c[2]);
        }
        // `set :keep_releases, 5`.
        if ext == "rb"
            && let Some(c) = re!(r"^set\s+:(\w+),\s*(.+)$").captures(t)
        {
            add(Some(&c[1]), cut(&c[2], false));
        }
        // `0 3 * * * cd /srv && python -m worker.jobs purge`.
        if name.contains("crontab")
            && let Some(c) =
                re!(r"^((?:[0-9*/,-]+ ){4}[0-9*/,-]+)\s+(?:\S+ )*?([\w./:-]*[A-Za-z][\w./:-]*)\s*(?:>.*)?$")
                    .captures(t)
        {
            add(Some(&c[2]), &c[1]);
        }
        if ["conf", "config", ""].contains(&ext)
            && !docker
            && let Some(c) = re!(r"^([a-z][\w-]+)\s+([\w.:%/-]+)\s*;?\s*$").captures(t)
        {
            add(Some(&c[1]), &c[2]);
        }
        if opens {
            open.push((indent, header(t)));
        }
    }
    out
}
