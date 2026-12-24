//! Settings a memory states, and where the project sets them, so that hippo
//! notices when they change ("staging Postgres is on 5433").
//!
//! When a memory is saved, each value in it (a port, a limit, a time, a
//! region) is looked for in the files git tracks: a setting with that value
//! whose name, or what it is inside of, has the words of the memory. The file
//! and the name are kept, never the file's text. When the memory is shown
//! later the file is read again: the same value says nothing, another one is
//! shown with its place. In doubt nothing is kept and nothing said: several
//! settings it could be, one that is gone or moved, another branch.
//!
//! Versions have rules of their own, in `versions`.

mod cache;
mod read;

use crate::stale::{self, Repo};
use crate::versions::{self, Limits, calmly, re};
use cache::{Text, Tracked};
use rayon::prelude::*;
use read::{Setting, Unit, Val};
use rusqlite::{Connection, params};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeSet, HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::{Arc, OnceLock};

/// `memory_setting`: one row for each place a value of a memory is set; a
/// row with an empty `place` says it was looked for and not found. `seen` is
/// what the last check said, of which commit and values.
const SCHEMA: &str = "
CREATE TABLE IF NOT EXISTS memory_setting (
    id         INTEGER NOT NULL,
    n          INTEGER NOT NULL,
    root       TEXT    NOT NULL,
    commit_sha TEXT    NOT NULL,
    place      TEXT    NOT NULL,
    seen       TEXT    NOT NULL DEFAULT '',
    PRIMARY KEY (id, n)
);
CREATE TRIGGER IF NOT EXISTS memory_setting_gc AFTER DELETE ON memories BEGIN
    DELETE FROM memory_setting WHERE id = OLD.id;
END;
";

pub fn migrate(conn: &Connection) -> anyhow::Result<()> {
    let has =
        conn.prepare_cached("SELECT 1 FROM sqlite_master WHERE name = 'memory_setting_gc'")?.exists([])?;
    if !has {
        conn.execute_batch(SCHEMA)?;
    }
    Ok(())
}

// ------------------------------------------------------------------ claims

/// A value a memory states.
#[derive(Debug)]
struct Claim {
    val: Val,
    /// As the memory has it: `30 seconds`.
    said: String,
    /// How a file may write it, in lower case; for a plain word only where it
    /// is all of a value.
    needles: Vec<String>,
    whole: bool,
    /// The memory sets it apart as a value: "reports", `reports`.
    quoted: bool,
    /// The words of the memory without the value, as `term` gives them.
    about: HashSet<String>,
    /// The memory in lower case, without anything but letters and digits.
    flat: String,
    lower: String,
}

/// A memory with one of these is about what should be, or what was decided:
/// a setting that is another one now does not make it wrong.
#[rustfmt::skip]
const DECIDED: &[&str] = &[
    "must", "should", "shall", "always", "decided", "decision", "agreed", "convention", "rule", "guideline", "recommend",
    "recommended", "deliberately", "intentionally", "goal", "budget", "aim", "sla", "slo", "ideally", "plan", "plans",
    "planned", "planning", "chose", "chosen", "picked", "settled", "ought", "promised", "want", "someday",
    "maybe", "consider", "considering", "propose", "changed", "raised", "lowered", "increased", "decreased", "reduced",
];

/// Words that make a version one of the past, and are usual where a limit or
/// a time is stated: "a failed job is tried 3 times".
#[rustfmt::skip]
const USUAL: &[&str] = &[
    "failed", "failing", "fails", "tried", "another", "customer", "customers", "partner", "partners", "vendor", "without", "drop", "dropped",
    "removed", "older", "don't", "can't", "cannot", "won't", "never", "crash", "crashes", "crashed", "except", "moved", "ended", "until",
];

/// One word for the same thing in a memory and in a key.
#[rustfmt::skip]
const SAME: &[(&str, &str)] = &[
    ("maximum", "max"), ("most", "max"), ("cap", "max"), ("caps", "max"), ("capped", "max"), ("limit", "max"), ("limits", "max"), ("limited", "max"),
    ("largest", "max"), ("larger", "max"), ("bigger", "max"), ("upper", "max"), ("minimum", "min"), ("least", "min"), ("shortest", "min"),
    ("db", "database"), ("postgresql", "postgres"), ("pg", "postgres"), ("pgsql", "postgres"), ("mongo", "mongodb"), ("k8s", "kubernetes"),
    ("listens", "port"), ("listen", "port"), ("published", "port"), ("ports", "port"), ("reachable", "port"), ("retention", "span"), ("retain", "span"), ("retained", "span"),
    ("kept", "span"), ("keeps", "span"), ("ttl", "span"), ("lifetime", "span"), ("expiry", "span"), ("expires", "span"), ("expiration", "span"),
    ("valid", "span"), ("lasts", "span"), ("last", "span"), ("age", "span"), ("duration", "span"), ("every", "interval"), ("frequency", "interval"), ("schedule", "interval"),
    ("period", "interval"), ("deep", "depth"), ("nested", "depth"), ("uploads", "upload"), ("body", "upload"), ("env", "environment"), ("prod", "production"), ("stage", "staging"),
    ("dev", "development"), ("repeat", "retry"), ("retries", "retry"), ("attempts", "retry"), ("attempt", "retry"), ("attempted", "retry"), ("tries", "retry"), ("tried", "retry"), ("auth", "login"), ("signin", "login"),
    ("session", "session"), ("sessions", "session"), ("replicas", "replica"), ("replicacount", "replica"), ("instances", "instance"), ("parallel", "concurrency"), ("concurrent", "concurrency"),
    ("chars", "length"), ("characters", "length"), ("long", "length"), ("rows", "row"), ("times", "time"), ("give", "span"), ("gives", "span"),
    ("mail", "email"), ("smtp", "email"), ("pics", "image"), ("images", "image"), ("cron", "interval"), ("rate", "throttle"), ("throttled", "throttle"), ("throttling", "throttle"),
    ("timeout", "span"), ("timeouts", "span"), ("expire", "span"), ("keep", "span"), ("expired", "span"), ("timed", "span"), ("ci", "workflow"), ("workflows", "workflow"), ("connections", "connection"), ("conn", "connection"), ("conns", "connection"), ("coverage", "coverage"), ("msg", "message"),
    ("pods", "replica"), ("pod", "replica"), ("up", "max"), ("written", "write"), ("aborts", "span"), ("abandons", "span"), ("abandoned", "span"), ("cancelled", "span"),
    ("killed", "span"), ("drain", "shutdown"), ("grace", "shutdown"), ("held", "span"), ("holds", "span"), ("hold", "span"), ("backups", "backup"), ("s3", "bucket"), ("link", "url"), ("links", "url"), ("urls", "url"), ("storage", "store"), ("stored", "store"), ("stores", "store"), ("storing", "store"),
    ("dir", "directory"), ("folder", "directory"), ("location", "region"), ("hosted", "region"), ("lives", "region"), ("bodies", "upload"), ("payload", "upload"), ("payloads", "upload"), ("purge", "span"), ("purged", "span"), ("prune", "span"), ("pruned", "span"),
    ("deleted", "span"), ("deletes", "span"), ("wait", "span"), ("waits", "span"), ("waiting", "span"), ("shut", "shutdown"), ("termination", "shutdown"), ("sigterm", "shutdown"),
    ("opens", "connection"), ("processes", "process"), ("procs", "process"), ("numprocs", "process"), ("lead", "ahead"), ("before", "ahead"), ("advance", "ahead"),
    ("receives", "receive"), ("mem", "memory"), ("ram", "memory"), ("heap", "memory"),
];

/// Words that a great many keys have: on their own they name nothing.
#[rustfmt::skip]
const PLAIN: &[&str] = &[
    "conf", "aws", "gcp", "azure", "cfg", "settings", "max", "min", "default", "size", "count", "num", "number", "time", "name", "type", "valu", "value", "app", "server", "servic", "service", "servi", "config", "set", "setting",
    "option", "param", "total", "main", "length", "environment", "test", "data", "run", "spec", "src", "lib", "index", "resourc", "variabl", "interval", "port", "enabl", "per",
    "user", "item", "job", "step", "with", "a", "the", "in", "of", "to", "is", "id", "key", "new", "base", "limit", "properti", "const", "constant", "core", "common", "util", "api",
    "metadata", "global", "local", "development", "production", "staging", "java", "go", "py", "js", "ts", "resources", "resource", "span", "amount", "make",
];

/// What a plain word can be the value of: "the queue named mail", "debug level".
#[rustfmt::skip]
const KINDS: &[&str] = &[
    "named", "called", "default", "defaults", "level", "mode", "queue", "backend", "provider", "driver", "engine", "strategy", "format", "bucket", "policy", "topic", "channel",
    "algorithm", "adapter", "store", "region", "theme", "database", "schema", "prefix", "dataset", "environment", "index", "set", "logs", "logging", "zone", "profile", "tier", "plan",
];

/// Leaves that are named by what they are in: `variable "x" { default = 1 }`.
#[rustfmt::skip]
const NAMELESS: &[&str] = &["default", "value", "ports", "port", "expose", "published", "defaultvalue", "val", "limit", "size", "command", "cmd", "args", "url"];

/// A word as it is compared.
fn term(w: &str) -> String {
    let of = |w: &str| SAME.iter().find(|(a, _)| *a == w).map(|(_, b)| b.to_string());
    let w = of(w).unwrap_or_else(|| w.to_string());
    let s = crate::text::stem(&w);
    of(&s).unwrap_or(s)
}

/// `list`, as `term` gives it.
fn terms(cell: &'static OnceLock<HashSet<String>>, list: &[&str]) -> &'static HashSet<String> {
    cell.get_or_init(|| list.iter().map(|w| term(w)).collect())
}

fn places() -> &'static HashSet<String> {
    static S: OnceLock<HashSet<String>> = OnceLock::new();
    terms(&S, PLACES)
}

fn plain(term: &str) -> bool {
    static S: OnceLock<HashSet<String>> = OnceLock::new();
    term.len() < 2
        || terms(&S, PLAIN).contains(term)
        || read::unit(term).is_some()
        || term.bytes().all(|b| b.is_ascii_digit())
}

fn flat(s: &str) -> String {
    s.chars().filter(|c| c.is_alphanumeric()).flat_map(char::to_lowercase).collect()
}

/// `two`, `ten`; `a` and `every` only before a unit.
fn spelled(w: &str) -> Option<f64> {
    let all = [
        "zero", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten", "eleven",
        "twelve",
    ];
    all.iter().position(|x| *x == w).map(|n| n as f64)
}

/// The values `text` says the project has.
fn claims(text: &str) -> Vec<Claim> {
    let mut out: Vec<Claim> = Vec::new();
    let whole = text.to_lowercase().replace("picked up", "taken").replace("picks up", "takes");
    let says = |list: &[&str]| versions::words(&whole).any(|w| list.contains(&w));
    // Past, or somebody else's.
    let other = re!(
        r"\b(?:outside (?:of )?(?:this|the|our) repo\w*|separate (?:system|repo\w*|project|codebase|team)|by hand|manually|third[- ]party|elsewhere|their (?:api|side|system|service|servers?|end|own)|theirs|outage|happened|hand-\w+|isn't described|last (?:week|month|year|spring|summer|autumn|fall|winter|quarter|time)|initially|back (?:when|then)|at launch|during the|before (?:we|moving|switching|migrating)|(?:our|company|security) policy|policy is|historically|earlier|at first|not in this repo\w*|own repo\w*)\b"
    )
    .is_match(&whole);
    if text.len() > 1200 || other || says(DECIDED) || text.starts_with(crate::playbook::HEAD) {
        return out;
    }
    for s in
        re!(r"[.!?…](?:\s+|$)|[;\n]|\s(?:because|so that|although|but|whereas|while)\s|\s[—–-]\s").split(text)
    {
        let lower = s.to_lowercase();
        // "is moved to the queue" is what it does, "we moved it" what was done.
        let past =
            re!(r"\b(?:we|i|was|were|been|has|have|had|team|and|then) (?:\w+ )?(?:moved|dropped|removed)\b");
        if s.len() > 600 || past.is_match(&lower) || versions::not_now_but(&lower, USUAL) {
            continue;
        }
        let mut found: Vec<(Val, String)> = Vec::new();
        let number = re!(
            r#"(?:^|[\s`(\["'“‘=:~/])([0-9][0-9_,]*(?:\.[0-9]+)?)[\s-]?(%|[A-Za-z]+\b)?(?:$|[\s`)\]"'”’,:!?/.])"#
        );
        let mut at = 0;
        while let Some(c) = number.captures_at(s, at) {
            let Some(n) = c.get(1) else { break };
            at = n.end();
            let shown = n.as_str().trim_end_matches([',', '_']);
            let Ok(x) = shown.replace([',', '_'], "").parse::<f64>() else { continue };
            let after = &s[n.end()..];
            // Versions, ranges, lists, dates.
            let other = after.starts_with(':') && after[1..].starts_with(|c: char| c.is_ascii_digit())
                || s[..n.start()].ends_with(':')
                    && s[..n.start() - 1].ends_with(|c: char| c.is_ascii_digit())
                || after.starts_with('.') && after[1..].starts_with(|c: char| c.is_ascii_digit())
                || re!(r"^\s*(?:-|–|to|through)\s*[0-9]").is_match(after)
                || re!(r"(?i)(?:\bv|\bversion\s|#)$").is_match(&s[..n.start()])
                || (1990.0..2100.0).contains(&x) && c.get(2).is_none();
            if !other {
                let u = c.get(2).and_then(|u| Some((read::unit(u.as_str())?, u)));
                let (unit, end) = u.map_or((Unit::None, n.start() + shown.len()), |(u, m)| (u, m.end()));
                found.push((Val::Num(x, unit), s[n.start()..end].to_string()));
            }
        }
        for c in
            re!(r"(?i)\b(a|an|one|two|three|four|five|six|seven|eight|nine|ten|twelve|every|each) ([a-z]+)\b")
                .captures_iter(s)
        {
            let (w, u) = (c[1].to_lowercase(), read::unit(&c[2]));
            let n = spelled(&w);
            if let (Some(u), Some(all)) = (u, c.get(0)) {
                found.push((Val::Num(n.unwrap_or(1.0), u), all.as_str().to_string()));
            } else if let (Some(n), Some(w)) = (n.filter(|n| *n > 1.0), c.get(1)) {
                found.push((Val::Num(n, Unit::None), w.as_str().to_string()));
            }
        }
        for c in re!(r"(?:^|[\s(])([0-2]?[0-9]:[0-5][0-9])(?:$|[\s),;.])").captures_iter(s) {
            found.extend(read::value(&c[1]).map(|v| (v, c[1].to_string())));
        }
        // A cron line says one time, not the numbers it is made of.
        if let Some(c) = re!(r#"(?:^|[\s("'`])([0-9*/,-]+(?: [0-9*/,-]+){4})(?:$|[\s)"'`.,;])"#).captures(s) {
            found.retain(|(_, said)| !c[1].contains(said.as_str()));
            found.extend(read::value(&c[1]).map(|v| (v, c[1].to_string())));
        }
        // A region, a machine type; a plain word (`stripe`, `info`) only if
        // the memory says it is a value.
        let near: Vec<(usize, &str)> =
            re!(r"[A-Za-z]+").find_iter(&lower).map(|m| (m.start(), m.as_str())).collect();
        let named = |at: usize| {
            let i = near.partition_point(|(j, _)| *j < at);
            near[i.saturating_sub(3)..near.len().min(i + 4)]
                .iter()
                .any(|(j, w)| *j != at && KINDS.contains(w))
        };
        for m in re!(r"[A-Za-z0-9][A-Za-z0-9._-]*[A-Za-z0-9]").find_iter(s) {
            let w = m.as_str();
            let code =
                w.contains(|c: char| c.is_ascii_digit()) && w.contains(|c: char| c.is_ascii_alphabetic());
            let low = w.to_lowercase();
            let parts = w.matches(['-', '_', '.']).count();
            let quoted = s[..m.start()].ends_with(['"', '`', '\'', '“']);
            let digit = w.contains(|c: char| c.is_ascii_digit());
            // `low` is as long as `s` only if all of it is ASCII.
            let telling = digit || parts > 1 || quoted || lower.len() == s.len() && named(m.start());
            if telling
                && w.len() >= 3
                && w.len() <= 40
                && !["true", "false", "none", "null", "yes", "default"].contains(&low.as_str())
                && !crate::text::is_stopword(&low)
                && (code || w == low || w.len() > 3)
                && read::value(w) == Some(Val::Word(low))
            {
                found.push((Val::Word(w.to_lowercase()), w.to_string()));
            }
        }
        for (val, said) in found {
            let mut about: HashSet<String> =
                read::words(&text.replacen(&said, " ", 1)).iter().map(|w| term(w)).collect();
            // How much the tests cover is not a setting for tests.
            if whole.contains("test coverage") && whole.matches("test").count() == 1 {
                about.remove(&term("test"));
            }
            if out.iter().any(|c| c.val == val) {
                continue;
            }
            let quoted = ["\"", "`", "'", "“"].iter().any(|q| text.contains(&format!("{q}{said}")));
            let (needles, plain) = needles(&val);
            out.push(Claim {
                val,
                said,
                needles,
                whole: plain,
                quoted,
                about,
                flat: flat(text),
                lower: whole.clone(),
            });
        }
    }
    out.truncate(40);
    out
}

/// What a line has to hold to have the value: `30`, or 30 days in seconds.
fn needles(v: &Val) -> (Vec<String>, bool) {
    let (n, k): (f64, Vec<f64>) = match v {
        Val::Clock(t) => {
            // A cron line has them the other way round, in pieces.
            return (vec![format!("{}", t / 60), format!("{:02}", t / 60)], false);
        }
        Val::Word(w) => return (vec![w.clone()], !w.contains(|c: char| c.is_ascii_digit() || c == '-')),
        Val::Num(n, Unit::Time(x)) => {
            (*n, [1.0, 1000.0, 1.0 / 60.0, 1.0 / 3600.0, 1.0 / 86400.0].map(|k| x * k).into())
        }
        Val::Num(n, Unit::Size(x)) => {
            let p = 1000f64.powi((x.log2() / 10.0).round() as i32);
            (*n, vec![*x, p, x / 1024.0, x / 1048576.0, x / 1073741824.0])
        }
        Val::Num(n, Unit::Percent) => (*n, vec![0.01]),
        Val::Num(n, Unit::None) => (*n, vec![]),
    };
    let mut out = vec![n];
    out.extend(k.iter().map(|k| (n * k * 1e6).round() / 1e6).filter(|x| *x >= 0.01 && *x < 1e15));
    out.retain(|x| {
        x.fract() == 0.0 || *x == n || x.fract() == 0.5 || matches!(v, Val::Num(_, Unit::Percent))
    });
    let mut s: Vec<String> = out.iter().map(|x| x.to_string()).collect();
    // `60_000`, `10_485_760`.
    for x in out.iter().filter(|x| **x >= 1000.0 && x.fract() == 0.0) {
        let d = x.to_string();
        let mut t = String::new();
        for (i, c) in d.chars().enumerate() {
            if i > 0 && (d.len() - i) % 3 == 0 {
                t.push('_');
            }
            t.push(c);
        }
        s.push(t);
    }
    // A product has the factors: 14 days are 60 * 60 * 24 * 14.
    s.dedup();
    (s, false)
}

/// Finds the values of `claims` in text in lower case.
struct Finder {
    any: Option<regex::Regex>,
    /// By needle, whether it counts only as all of a value.
    whole: HashMap<String, bool>,
}

impl Finder {
    fn new(claims: &[Claim]) -> Finder {
        let mut whole: HashMap<String, bool> = HashMap::new();
        for c in claims {
            for n in &c.needles {
                whole.entry(n.clone()).and_modify(|w| *w &= c.whole).or_insert(c.whole);
            }
        }
        // The longest first: `30_000` before `30`.
        let mut all: Vec<&String> = whole.keys().collect();
        all.sort_by_key(|n| (std::cmp::Reverse(n.len()), *n));
        let all: Vec<String> = all.into_iter().map(|n| regex::escape(n)).collect();
        let any = (!all.is_empty()).then(|| regex::Regex::new(&all.join("|")).ok()).flatten();
        Finder { any, whole }
    }

    fn is_in(&self, text: &str) -> bool {
        self.any.iter().flat_map(|r| r.find_iter(text)).any(|m| {
            let (before, after) = (&text[..m.start()], &text[m.end()..]);
            if self.whole[m.as_str()] {
                let start = before.trim_end_matches([' ', '"', '\'', '`']);
                return !after.starts_with(|c: char| c.is_ascii_alphanumeric())
                    && start.ends_with([':', '=', '(', ',', '-', '>', '|', '?']);
            }
            let digit = |c: char| c.is_ascii_digit();
            !m.as_str().starts_with(digit) || !before.ends_with(digit) && !after.starts_with(digit)
        })
    }
}

// ---------------------------------------------------------------- comparing

#[derive(Clone, Copy, Debug, PartialEq, PartialOrd)]
enum Fit {
    /// The same after a conversion: `1 day`, 86400.
    Turned,
    Same,
}

/// `10m` is ten minutes, or, for a size, ten megabytes.
fn megabytes(said: Unit, of: Unit) -> Unit {
    match (said, of) {
        (Unit::Size(_), Unit::Time(60.0)) => Unit::Size(1024.0 * 1024.0),
        _ => of,
    }
}

/// Whether a file's value `v`, whose key says it is in `hint`, is `said`.
fn fit(said: &Val, v: &Val, hint: Unit) -> Option<Fit> {
    let near = |a: f64, b: f64| (a - b).abs() <= 1e-9 * a.abs().max(b.abs());
    match (said, v) {
        (Val::Word(a), Val::Word(b)) => (a == b).then_some(Fit::Same),
        (Val::Clock(a), Val::Clock(b)) => (a == b).then_some(Fit::Same),
        (Val::Num(a, ua), Val::Num(b, ub)) => {
            let ub = if *ub == Unit::None { hint } else { *ub };
            let ub = megabytes(*ua, ub);
            match (*ua, ub) {
                (Unit::Time(x), Unit::Time(y)) => {
                    near(a * x, b * y).then_some(if x == y { Fit::Same } else { Fit::Turned })
                }
                (Unit::Size(x), Unit::Size(y)) => {
                    // MB is 1000 to some and 1024 to others.
                    let p = |f: f64| 1000f64.powi((f.log2() / 10.0).round() as i32);
                    let same = near(a * x, b * y) || near(a * p(x), b * p(y)) || near(a * p(x), b * y);
                    same.then_some(if x == y { Fit::Same } else { Fit::Turned })
                }
                (Unit::Percent, Unit::Percent | Unit::None) => {
                    if near(*a, *b) {
                        Some(Fit::Same)
                    } else {
                        near(*a, b * 100.0).then_some(Fit::Turned)
                    }
                }
                (Unit::None, _) => near(*a, *b).then_some(Fit::Same),
                (Unit::Time(x), Unit::None) => {
                    if near(*a, *b) {
                        return Some(Fit::Same);
                    }
                    [1.0, 1000.0].iter().any(|k| near(a * x * k, *b)).then_some(Fit::Turned)
                }
                (Unit::Size(x), Unit::None) => {
                    if near(*a, *b) {
                        return Some(Fit::Same);
                    }
                    let p = 1000f64.powi((x.log2() / 10.0).round() as i32);
                    let k = [a * x, a * p, a * x / 1024.0, a * x / 1048576.0];
                    k.iter().any(|k| near(*k, *b) && *k >= 1.0).then_some(Fit::Turned)
                }
                _ => None,
            }
        }
        _ => None,
    }
}

/// Whether two values are of one kind, so that one can take the other's place.
fn alike(said: &Val, v: &Val, hint: Unit) -> bool {
    match (said, v) {
        (Val::Num(_, a), Val::Num(_, b)) => {
            let b = megabytes(*a, if *b == Unit::None { hint } else { *b });
            matches!(
                (a, b),
                (Unit::None, _)
                    | (_, Unit::None)
                    | (Unit::Time(_), Unit::Time(_))
                    | (Unit::Size(_), Unit::Size(_))
                    | (Unit::Percent, Unit::Percent)
            )
        }
        (Val::Clock(_), Val::Clock(_)) => true,
        (Val::Word(a), Val::Word(b)) => {
            a.contains(|c: char| c.is_ascii_digit()) == b.contains(|c: char| c.is_ascii_digit())
                || a.len() > 2 && b.len() > 2
        }
        _ => false,
    }
}

// ------------------------------------------------------------------ finding

/// The most read of one repository: files, bytes, one file.
const MAX_FILES: usize = 1500;
const MAX_BYTES: u64 = 24 * 1024 * 1024;
const MAX_FILE: u64 = 256 * 1024;

/// Environments: one that a memory names is not another's.
const PLACES: &[&str] = &[
    "production",
    "staging",
    "development",
    "test",
    "local",
    "preview",
    "qa",
    "sandbox",
    "demo",
    "workflow",
];

/// The files of `root` that may set something, configuration and those near
/// the root first.
fn candidates(root: &Path) -> Arc<Vec<Tracked>> {
    cache::list(root, |mut all| {
        all.sort_by_cached_key(|(p, k, ..)| (*k, p.matches('/').count()));
        let mut left = MAX_BYTES;
        let within = |f: &Tracked| left.checked_sub(f.2).map(|l| left = l).is_some();
        all.into_iter().take(MAX_FILES).take_while(within).collect()
    })
}

/// A setting that has the claim's value, and how well its name fits.
struct Hit<'a> {
    file: &'a str,
    of: Setting,
    /// Which of the values in `raw`.
    k: usize,
    score: f64,
    enough: bool,
    linked: bool,
}

/// Whether a setting is, by its name, a secret's: only its size or its age
/// is anybody's business.
fn secret(s: &Setting) -> bool {
    #[rustfmt::skip]
    const SECRET: &[&str] = &["password", "passwd", "pwd", "pass", "passphrase", "secret", "secrets", "token", "key", "apikey", "credential", "credentials", "pin", "salt", "private", "signature", "webhook", "dsn"];
    #[rustfmt::skip]
    const ABOUT: &[&str] = &[
        "ttl", "expiry", "expires", "expiration", "expire", "expir", "age", "timeout", "length", "len", "max", "min", "limit", "count", "size", "days", "hours", "minutes", "seconds",
        "lifetime", "duration", "rounds", "interval", "retention", "valid", "attempts", "retries", "per", "rate", "port", "rotation", "rotate", "ms",
    ];
    let w: Vec<String> = s.chain.iter().flat_map(|c| read::words(c)).collect();
    let own = s.chain.last().map(|l| read::words(l)).unwrap_or_default();
    w.iter().any(|w| SECRET.contains(&w.as_str())) && !own.iter().any(|w| ABOUT.contains(&w.as_str()))
        || !crate::secrets::find(&format!("{}: {}", s.chain.last().map_or("", String::as_str), s.raw))
            .is_empty()
}

/// Whether a value says something on its own: a port (1000 and 86400 are
/// anybody's), `eu-west-1`, `shop-media-prod`; not `info`.
fn telling(v: &Val) -> bool {
    match v {
        Val::Num(n, Unit::None) => *n >= 1000.0 && n % 100.0 != 0.0 || *n >= 3000.0 && *n % 1000.0 != 0.0,
        Val::Num(..) | Val::Clock(_) => false,
        Val::Word(w) => {
            w.len() >= 5 && w.contains(|c: char| c.is_ascii_digit() || matches!(c, '-' | '_' | '.'))
        }
    }
}

/// How well a setting's name says what the memory does.
struct Rate {
    score: f64,
    /// It says so whatever else the project has.
    enough: bool,
    /// Something of it is in the memory: enough if nothing else in the
    /// project has the value.
    linked: bool,
}

/// None if it cannot be the setting meant.
fn rate(c: &Claim, file: &str, s: &Setting, v: &Val, fit: Fit) -> Option<Rate> {
    let leaf = s.chain.last()?;
    let own = read::words(leaf);
    if own
        .iter()
        .any(|w| ["version", "image", "tag", "sha", "digest", "uses", "revision"].contains(&w.as_str()))
    {
        return None;
    }
    let nameless = own.iter().all(|w| NAMELESS.contains(&w.as_str()) || plain(&term(w)));
    let up = if nameless { 2 } else { 1 }.min(s.chain.len());
    let leaf: Vec<String> = s.chain[s.chain.len() - up..]
        .iter()
        .flat_map(|c| read::words(c))
        .filter(|w| read::unit(w).is_none())
        .map(|w| term(&w))
        .collect();
    let up: HashSet<String> = s.chain[..s.chain.len() - up]
        .iter()
        .rev()
        .take(4)
        .flat_map(|c| read::words(c))
        .map(|w| term(&w))
        .collect();
    let path: HashSet<String> = read::words(file).iter().map(|w| term(w)).collect();
    // Versions have their own rules; a value that is in its own name says
    // nothing (`WEB_DIR = "web"`).
    let of_versions = [
        "dependencies",
        "devdependencies",
        "peerdependencies",
        "engines",
        "require",
        "require-dev",
        "overrides",
        "resolutions",
    ];
    // What a manifest lists are packages and their parts.
    #[rustfmt::skip]
    const MANIFESTS: &[&str] = &["Cargo.toml", "package.json", "pyproject.toml", "composer.json", "Pipfile", "tsconfig.json", "app.json"];
    if s.chain.iter().any(|k| of_versions.contains(&k.to_ascii_lowercase().as_str()))
        || matches!(v, Val::Word(w) if leaf.contains(&term(w)) || MANIFESTS.iter().any(|m| file.ends_with(m)))
    {
        return None;
    }
    // The memory has the very name.
    let named = |n: &str| n.len() >= 5 && !NAMELESS.contains(&n) && c.flat.contains(n);
    // A time or a size has a name that says so, or a unit of its own.
    if let (Val::Num(_, a @ (Unit::Time(_) | Unit::Size(_))), Val::Num(_, Unit::None)) = (&c.val, v)
        && hint(&s.chain) == Unit::None
        && !named(&flat(s.chain.last().map_or("", String::as_str)))
    {
        let (time, size) = (
            ["span", "interval", "time", "delay", "wait", "sleep", "refresh", "window"],
            ["size", "memory", "upload", "store", "length", "bytes", "max", "storage", "disk", "quota"],
        );
        let of: &[&str] = if matches!(a, Unit::Time(_)) { &time } else { &size };
        if !leaf.iter().any(|t| of.iter().any(|w| term(w) == *t))
            || leaf.iter().any(|t| ["number", "count", "num"].iter().any(|w| term(w) == *t))
        {
            return None;
        }
    }
    let named = named(&flat(s.chain.last().map_or("", String::as_str)));
    let mut seen: HashSet<&str> = HashSet::new();
    let (mut sure, mut weak, mut missed) = (0.0, 0.0f64, 0.0);
    for t in &leaf {
        if !seen.insert(t) {
            continue;
        }
        match (c.about.contains(t), plain(t)) {
            (true, false) => sure += 1.0,
            (true, true) => weak += 0.35,
            (false, false) => missed += 0.35,
            (false, true) => {}
        }
    }
    let (mut around, mut own_file) = (0.0f64, 0.0f64);
    for t in up.iter().filter(|t| !seen.contains(t.as_str()) && c.about.contains(*t)) {
        around += if plain(t) { 0.2 } else { 0.7 };
    }
    for t in path.iter().filter(|t| !seen.contains(t.as_str()) && !up.contains(*t) && c.about.contains(*t)) {
        own_file += if plain(t) { 0.15 } else { 0.5 };
    }
    // "Python 3.9" is a version, for `versions` to follow.
    if !named && matches!(&c.val, Val::Num(n, Unit::None) if n.fract() != 0.0 && (*n >= 1.0 || sure < 1.0)) {
        return None;
    }
    let score =
        sure + weak.min(0.7) + around.min(1.4) + own_file.min(1.0) - missed + if named { 2.0 } else { 0.0 };
    let telling = fit == Fit::Same && telling(v);
    let unit = matches!((&c.val, v), (Val::Num(_, a), Val::Num(_, b)) if *a != Unit::None && (*b != Unit::None || hint(&s.chain) != Unit::None));
    let enough = match v {
        _ if telling => 0.7,
        Val::Word(_) if c.quoted => 1.0,
        Val::Word(_) => 1.7,
        _ if unit && weak >= 0.7 => 1.1,
        _ if unit => 1.3,
        _ => 1.5,
    };
    // Something of the name itself, or for a telling value of what it is in.
    let named = named
        || sure >= 1.0
        || unit && weak >= 0.7
        || telling && (around >= 0.7 || own_file >= 0.5 || weak > 0.0 && score >= 0.7);
    // The words the memory and the setting share, without how it is measured.
    let mut env = 0.0;
    if up.iter().chain(&path).any(|t| places().contains(t) && c.about.contains(t)) {
        env = 0.5;
    }
    // "A slot hold lasts 600 seconds" and `HOLD_TTL_SECONDS`: `hold` is as
    // good as any word for a time, but here both have that one.
    let told = |w: &String| {
        w.len() >= 4
            && !PLAIN.contains(&w.as_str())
            && !["timeout", "limit", "limits", "attempts", "retries", "ports"].contains(&w.as_str())
            && read::unit(w).is_none()
            && plain(&term(w))
            && versions::words(&c.lower).any(|x| x == w)
    };
    let literal = if own.iter().any(told) { 0.5 } else { 0.0 };
    let link = sure + around + own_file + env + literal;
    let few = matches!(c.val, Val::Num(n, Unit::None) if n < 20.0 || n % 100.0 == 0.0);
    // "Three instances" are not `3s`.
    let other = matches!((&c.val, v), (Val::Num(_, Unit::None), Val::Num(_, u)) if *u != Unit::None);
    let linked = !other
        && match &c.val {
            Val::Word(_) => telling && link >= 0.5,
            Val::Num(..) if few => link >= 1.0,
            _ => link >= 0.5 || link + weak >= 0.7,
        }
        && missed < 1.0;
    Some(Rate { score, enough: named && score >= enough, linked })
}

/// One place where a value of a memory is set.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
struct Place {
    /// Which of the memory's values.
    n: usize,
    /// As the memory has it, and what that is.
    said: String,
    val: Val,
    file: String,
    chain: Vec<String>,
}

/// Whether the environment a setting is for is another than the memory's.
fn elsewhere(c: &Claim, file: &str, s: &Setting) -> bool {
    let of = |ws: Vec<String>| -> HashSet<String> {
        ws.iter().map(|w| term(w)).filter(|t| places().contains(t)).collect()
    };
    let mut here = of(read::words(file));
    here.extend(of(s.chain.iter().flat_map(|c| read::words(c)).collect()));
    let said: HashSet<&str> = places().iter().filter(|p| c.about.contains(*p)).map(String::as_str).collect();
    let (test, ci, live) = (term("test"), term("ci"), term("production"));
    if here.is_empty() {
        // What a file for no environment says may be overridden elsewhere,
        // and a compose file is for a developer's machine.
        return !said.is_empty()
            && (!telling(&c.val) || said.contains(live.as_str()) && file.contains("compose"));
    }
    if said.is_empty() {
        // Tests and CI are meant only by a memory that says so.
        return here.contains(&test) || here.contains(&ci) && !c.lower.contains("stale");
    }
    !here.iter().any(|h| said.contains(h.as_str()))
}

/// Read the project's files once, on a thread of its own when a server
/// starts, so that the session's first save finds them read.
pub fn warm(root: PathBuf) {
    std::thread::spawn(move || {
        calmly(|| {
            let said = claims("The staging API waits 30 seconds, retries 3 times and listens on port 8080.");
            find(&said, &load(&root, &candidates(&root)))
        })
    });
}

fn load(root: &Path, files: &[Tracked]) -> Vec<Text> {
    cache::texts(root, &files.iter().map(|f| f.0.as_str()).collect::<Vec<_>>())
}

/// The places the values in `text` are set in the project at `root`.
fn find(claims: &[Claim], texts: &[Text]) -> Vec<Place> {
    let mut hits: Vec<Vec<Hit>> = (0..claims.len()).map(|_| Vec::new()).collect();
    let finder = Finder::new(claims);
    let any = |l: &str, _: &str| finder.is_in(l);
    let all: Vec<(&str, Vec<Setting>)> = texts
        .par_iter()
        .filter(|(.., low)| any(low, ""))
        .map(|(f, t, _)| (f.as_str(), read::settings(f, t, &any)))
        .filter(|(_, s)| !s.is_empty())
        .collect();
    let found: Vec<(usize, Hit)> = all
        .par_iter()
        .flat_map_iter(|(f, ss)| {
            let mut out = Vec::new();
            for s in ss {
                let hint = s.chain.last().map_or(Unit::None, |l| read::unit_of_key(l));
                let vals = read::values(&s.raw);
                for (n, c) in claims.iter().enumerate() {
                    for (k, (v, _)) in vals.iter().enumerate() {
                        if let Some(x) = fit(&c.val, v, hint)
                            && let Some(r) = rate(c, f, s, v, x)
                            && !elsewhere(c, f, s)
                            && !secret(s)
                        {
                            let Rate { score, enough, linked } = r;
                            out.push((n, Hit { file: f, of: s.clone(), k, score, enough, linked }));
                        }
                    }
                }
            }
            out
        })
        .collect();
    for (n, h) in found {
        hits[n].push(h);
    }
    let leaf = |s: &Setting| {
        s.chain.last().map_or(String::new(), |l| l.rsplit('.').next().unwrap_or(l).to_ascii_lowercase())
    };
    let mut kept: Vec<(usize, f64, Vec<Hit>)> = Vec::new();
    for (n, mut at) in hits.into_iter().enumerate() {
        if at.iter().any(|h| h.enough) {
            at.retain(|h| h.enough);
        } else {
            // Nothing says it by name. If one setting alone in the project
            // has the value, a word in common will do.
            let names: HashSet<String> = at.iter().map(|h| leaf(&h.of)).collect();
            if names.len() != 1 || !at.iter().any(|h| h.linked) {
                continue;
            }
            at.retain(|h| h.linked);
        }
        let best = at.iter().map(|h| h.score).fold(0.0, f64::max);
        at.retain(|h| h.score >= best * 0.8);
        at.sort_by(|a, b| b.score.total_cmp(&a.score).then_with(|| a.file.cmp(b.file)));
        if !at.is_empty() && at.len() <= 4 {
            kept.push((n, best, at));
        }
    }
    if kept.is_empty() {
        return Vec::new();
    }
    // Every setting with one of their names, wherever it is.
    let names: BTreeSet<String> = kept.iter().flat_map(|(.., at)| at).map(|h| leaf(&h.of)).collect();
    let named =
        |l: &str, open: &str| names.iter().any(|n| l.contains(n.as_str()) || open.eq_ignore_ascii_case(n));
    let rivals: Vec<(&str, Vec<Setting>)> = texts
        .par_iter()
        .filter(|(.., low)| named(low, ""))
        .map(|(f, t, _)| (f.as_str(), read::settings(f, t, &named)))
        .collect();
    let mut out = Vec::new();
    let mut taken: HashSet<(String, Vec<String>)> = HashSet::new();
    for (n, best, at) in kept {
        let c = &claims[n];
        // Another setting that the memory's words fit as well, with another
        // value: which one is meant is not clear.
        // One for the memory's environment is not in doubt because of one that
        // is for none, or another's.
        let env = |f: &str, s: &Setting| {
            let mut w = read::words(f);
            w.extend(s.chain.iter().flat_map(|c| read::words(c)));
            w.iter().map(|w| term(w)).any(|t| places().contains(&t) && c.about.contains(&t))
        };
        let ours = at.iter().all(|h| env(h.file, &h.of));
        let rival = rivals.iter().any(|(f, ss)| {
            ss.iter().any(|s| {
                if ours && !env(f, s) {
                    return false;
                }
                let own = s.chain.last();
                let same =
                    at.iter().any(|h| h.of.chain.last() == own && (h.file != *f || h.of.chain != s.chain));
                let hint = own.map_or(Unit::None, |l| read::unit_of_key(l));
                let vals = read::values(&s.raw);
                same && vals.iter().any(|(v, _)| alike(&c.val, v, hint))
                    && !vals.iter().any(|(v, _)| fit(&c.val, v, hint).is_some())
                    && !elsewhere(c, f, s)
                    && vals.iter().any(|(v, _)| {
                        let x = rate(c, f, s, v, Fit::Same).map_or(f64::MIN, |r| r.score);
                        x >= best * 0.95 && x > best - 0.15
                    })
            })
        });
        if rival {
            continue;
        }
        for h in at {
            if taken.insert((h.file.to_string(), h.of.chain.clone())) || h.k > 0 {
                out.push(Place {
                    n,
                    said: c.said.clone(),
                    val: c.val.clone(),
                    file: h.file.to_string(),
                    chain: h.of.chain,
                });
            }
        }
    }
    out
}

// ----------------------------------------------------------------- storing

/// Record where the settings in `text`, memory `id`, are in `root`; replaces
/// what was recorded before.
pub fn record(conn: &Connection, id: i64, text: &str, root: &Path) -> anyhow::Result<()> {
    forget(conn, id)?;
    record_all(conn, &[(id, text.to_string())], root)
}

fn record_all(conn: &Connection, of: &[(i64, String)], root: &Path) -> anyhow::Result<()> {
    let said: Vec<(i64, Vec<Claim>)> =
        of.iter().map(|(id, t)| (*id, calmly(|| claims(t)))).filter(|(_, c)| !c.is_empty()).collect();
    if said.is_empty() {
        return Ok(());
    }
    let Some(commit) = stale::head(root) else { return Ok(()) };
    let files = candidates(root);
    let texts = load(root, &files);
    let mut add = conn.prepare_cached(
        "INSERT OR REPLACE INTO memory_setting (id, n, root, commit_sha, place) VALUES (?1, ?2, ?3, ?4, ?5)",
    )?;
    for (id, claims) in said {
        let places = calmly(|| find(&claims, &texts));
        let mut rows: Vec<String> = Vec::new();
        for p in &places {
            rows.push(serde_json::to_string(p)?);
        }
        if rows.is_empty() {
            rows.push(String::new());
        }
        for (n, p) in rows.iter().enumerate() {
            add.execute(params![id, n as i64, root.to_string_lossy(), commit, p])?;
        }
    }
    Ok(())
}

/// The live memories in `nss` with a place: id, namespace and text.
pub fn kept(conn: &Connection, nss: &[&str]) -> anyhow::Result<Vec<(i64, String, String)>> {
    let mut s = conn.prepare(
        "SELECT id, namespace, text FROM memories WHERE namespace = ?1 AND superseded_by IS NULL
         AND id IN (SELECT id FROM memory_setting WHERE place != '') ORDER BY id",
    )?;
    let mut out = Vec::new();
    for ns in nss {
        for r in s.query_map([ns], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))? {
            out.push(r?);
        }
    }
    Ok(out)
}

/// Look for the places of `id` again, whose text still holds: a place that
/// has another value by now is not one of them. False if it had none.
pub fn again(conn: &Connection, id: i64) -> anyhow::Result<bool> {
    let Some(row) = rows(conn, id).filter(|r| !r.places.is_empty() && r.root.is_dir()) else {
        return Ok(false);
    };
    let text: String = conn.query_row("SELECT text FROM memories WHERE id = ?1", [id], |r| r.get(0))?;
    record(conn, id, &text, &row.root)?;
    Ok(true)
}

/// Forget what was recorded for `id`, whose text is another one now.
pub fn forget(conn: &Connection, id: i64) -> anyhow::Result<()> {
    conn.prepare_cached("DELETE FROM memory_setting WHERE id = ?1")?.execute([id])?;
    Ok(())
}

// ---------------------------------------------------------------- checking

struct Row {
    id: i64,
    root: PathBuf,
    commit: String,
    places: Vec<Place>,
    seen: String,
}

fn rows(conn: &Connection, id: i64) -> Option<Row> {
    let mut s = conn
        .prepare_cached("SELECT root, commit_sha, place, seen FROM memory_setting WHERE id = ?1 ORDER BY n")
        .ok()?;
    let all = s.query_map([id], |r| {
        Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?, r.get::<_, String>(2)?, r.get::<_, String>(3)?))
    });
    let mut out: Option<Row> = None;
    for (root, commit, place, seen) in all.ok()?.flatten() {
        let r = out.get_or_insert_with(|| Row { id, root: root.into(), commit, places: vec![], seen });
        r.places.extend(serde_json::from_str::<Place>(&place).ok());
    }
    out
}

/// At most this many old memories get their places in one reply.
const LAZY: usize = 8;

/// Why the settings in the memories `ids` may be outdated, by id:
/// "db.ports in docker-compose.yml is now 5434, was 5433". A memory saved
/// before there were places gets them now, if its values still stand.
pub fn reasons(conn: &Connection, ids: &[i64], here: Option<&Repo>, full: bool) -> HashMap<i64, Vec<String>> {
    calmly(|| {
        let _ = lazily(conn, ids, here);
        changed(conn, ids, here, if full || cfg!(test) { versions::FULL } else { versions::QUICK })
    })
}

fn lazily(conn: &Connection, ids: &[i64], here: Option<&Repo>) -> anyhow::Result<()> {
    let Some(here) = here else { return Ok(()) };
    let mut s = conn.prepare_cached(
        "SELECT text FROM memories WHERE id = ?1 AND namespace = ?2 AND superseded_by IS NULL
         AND NOT EXISTS (SELECT 1 FROM memory_setting WHERE id = ?1)",
    )?;
    let mut of = Vec::new();
    for id in ids {
        if of.len() < LAZY
            && let Ok(t) = s.query_row(params![id, here.ns], |r| r.get::<_, String>(0))
        {
            of.push((*id, t));
        }
    }
    if of.is_empty() {
        return Ok(());
    }
    record_all(conn, &of, &here.root)?;
    // One that states nothing is not looked at again.
    let commit = stale::head(&here.root).unwrap_or_default();
    let mut none = conn.prepare_cached(
        "INSERT OR IGNORE INTO memory_setting (id, n, root, commit_sha, place) VALUES (?1, 0, ?2, ?3, '')",
    )?;
    for (id, _) in &of {
        none.execute(params![id, here.root.to_string_lossy(), commit])?;
    }
    Ok(())
}

fn digest(s: &str) -> String {
    use sha2::{Digest, Sha256};
    Sha256::digest(s.as_bytes()).iter().take(8).map(|b| format!("{b:02x}")).collect()
}

type Files<'a> = HashMap<&'a str, Vec<Setting>>;

/// The settings of `file` under `chain`, in order.
fn under<'a>(files: &'a Files, file: &str, chain: &[String]) -> Vec<&'a Setting> {
    files.get(file).into_iter().flatten().filter(|s| s.chain == chain).collect()
}

/// What is set at `p` now.
fn raws(files: &Files, p: &Place) -> Vec<String> {
    under(files, &p.file, &p.chain).iter().map(|s| s.raw.clone()).collect()
}

fn hint(chain: &[String]) -> Unit {
    chain.last().map_or(Unit::None, |l| read::unit_of_key(l))
}

/// Which of `of`, and which value in each, is `v`.
fn at(of: &[&Setting], v: &Val, hint: Unit) -> Vec<(usize, usize)> {
    let mut out = Vec::new();
    for (i, s) in of.iter().enumerate() {
        let vals = read::values(&s.raw);
        out.extend((0..vals.len()).filter(|k| fit(v, &vals[*k].0, hint).is_some()).map(|k| (i, k)));
    }
    out
}

fn holds(of: &[&Setting], v: &Val, hint: Unit) -> bool {
    of.iter().any(|s| read::values(&s.raw).iter().any(|(x, _)| fit(v, x, hint).is_some()))
}

/// The last part of a name, in lower case: `size` of `pool.size`.
fn end(chain: &[String]) -> String {
    end_of(chain.last().map_or("", String::as_str)).to_ascii_lowercase()
}

fn end_of(name: &str) -> &str {
    name.rsplit('.').next().unwrap_or(name)
}

/// Where a setting is now: its file and its chain.
type Spot = (String, Vec<String>);

/// Where the settings of `gone` are now: the one place of the project with
/// the same name, if that says enough, or in a file that moved.
fn follow<'a>(root: &Path, gone: &[&'a Place]) -> HashMap<(&'a str, &'a [String]), Spot> {
    let name = |chain: &[String]| {
        let l = chain.last().map_or("", String::as_str);
        l.rsplit('.').next().unwrap_or(l).to_ascii_lowercase()
    };
    let mut names: Vec<String> = gone.iter().map(|p| name(&p.chain)).collect();
    names.sort_unstable();
    names.dedup();
    let wanted =
        |l: &str, open: &str| names.iter().any(|n| l.contains(n.as_str()) || open.eq_ignore_ascii_case(n));
    let texts = load(root, &candidates(root));
    let all: Vec<(&str, Vec<Setting>)> = texts
        .par_iter()
        .filter(|(.., low)| wanted(low, ""))
        .map(|(f, t, _)| (f.as_str(), read::settings(f, t, &wanted)))
        .collect();
    let base = |f: &str| f.rsplit('/').next().unwrap_or(f).to_string();
    let ext = |f: &str| base(f).rsplit_once('.').map(|(_, e)| e.to_string());
    let dir = |f: &str| f.rsplit_once('/').map(|(d, _)| d.to_string());
    let env = |f: &str| -> BTreeSet<String> {
        read::words(f).iter().map(|w| term(w)).filter(|t| places().contains(t)).collect()
    };
    let mut out = HashMap::new();
    for p in gone {
        // A file with another name now: the same way in, in a file alike.
        let left = !root.join(&p.file).exists();
        let deep = p.chain.len() > 1 || p.chain.last().is_some_and(|l| read::words(l).len() > 1);
        let telling = p.chain.last().is_some_and(|l| l.len() >= 8 && read::words(l).len() > 1);
        let mut spots: BTreeSet<Spot> = BTreeSet::new();
        for (f, ss) in &all {
            let moved = base(f) == base(&p.file);
            let same = |s: &&Setting| {
                let renamed = left
                    && ext(f) == ext(&p.file)
                    && env(f) == env(&p.file)
                    && (deep || dir(f) == dir(&p.file));
                (moved || renamed) && s.chain == p.chain
                    || telling && s.chain.last() == p.chain.last() && !aside(f)
            };
            spots.extend(ss.iter().filter(same).map(|s| (f.to_string(), s.chain.clone())));
        }
        if let (Some(at), 1) = (spots.pop_first(), spots.len() + 1) {
            out.insert((p.file.as_str(), &p.chain[..]), at);
        }
    }
    out
}

/// Whether a file is for tests or an example of something.
fn aside(file: &str) -> bool {
    #[rustfmt::skip]
    const ASIDE: &[&str] = &["test", "tests", "__tests__", "spec", "specs", "e2e", "integration", "benches", "bench", "performance", "mock", "mocks", "docs", "doc"];
    file.split(['/', '.']).any(|d| ASIDE.contains(&d.to_ascii_lowercase().as_str()))
}

/// A value that is another one now, or may be.
struct Moved<'a> {
    was: &'a Place,
    at: Spot,
}

fn changed(
    conn: &Connection,
    ids: &[i64],
    here: Option<&Repo>,
    mut left: Limits,
) -> HashMap<i64, Vec<String>> {
    let mut out: HashMap<i64, Vec<String>> = HashMap::new();
    let mut by_root: HashMap<PathBuf, Vec<Row>> = HashMap::new();
    let mut ns_of = conn.prepare_cached("SELECT namespace FROM memories WHERE id = ?1").ok();
    for id in ids {
        let Some(row) = rows(conn, *id).filter(|r| !r.places.is_empty()) else { continue };
        let ns: Option<String> = ns_of.as_mut().and_then(|s| s.query_row([id], |r| r.get(0)).ok());
        let root = match here {
            Some(h) if Some(&h.ns) == ns.as_ref() => h.root.clone(),
            _ => row.root.clone(),
        };
        by_root.entry(root).or_default().push(row);
    }
    for (root, rows) in by_root {
        // Only the lines that may have one of the names looked for.
        let leafs: BTreeSet<String> = rows.iter().flat_map(|r| &r.places).map(|p| end(&p.chain)).collect();
        let wanted = |l: &str, open: &str| {
            leafs.iter().any(|n| l.contains(n.as_str()) || end_of(open).eq_ignore_ascii_case(n))
        };
        let read_all = |names: BTreeSet<&str>| -> HashMap<String, Vec<Setting>> {
            let ok = |f: &&str| read::kind(f).is_some() && versions::plain_path(f);
            let names: Vec<&str> = names.into_iter().filter(ok).collect();
            let texts = cache::texts(&root, &names);
            texts.into_iter().map(|(f, t, _)| (f.clone(), read::settings(&f, &t, &wanted))).collect()
        };
        let names: BTreeSet<&str> =
            rows.iter().flat_map(|r| &r.places).map(|p| p.file.as_str()).take(left.files).collect();
        let now = read_all(names);
        let now: Files = now.iter().map(|(f, s)| (f.as_str(), s.clone())).collect();
        let Some(head) = stale::head(&root) else { continue };
        // What each memory's places say now, to know it when it comes again.
        let first = now.clone();
        let key = |r: &Row| {
            let all: Vec<String> = r.places.iter().map(|p| raws(&first, p).join(" ")).collect();
            digest(&format!("{head}\n{}", all.join("\n")))
        };
        let mut open: Vec<&Row> = Vec::new();
        for r in &rows {
            let still = |p: &Place| holds(&under(&now, &p.file, &p.chain), &p.val, hint(&p.chain));
            if r.places.iter().all(still) {
                if r.commit != head {
                    // It holds here and now: later changes count from here.
                    let _ = conn.execute(
                        "UPDATE memory_setting SET commit_sha = ?1, seen = '' WHERE id = ?2",
                        params![head, r.id],
                    );
                }
            } else {
                match r.seen.split_once('\n') {
                    Some((k, said)) if k == key(r) => {
                        if !said.is_empty() {
                            out.insert(r.id, said.lines().map(str::to_string).collect());
                        }
                    }
                    _ => open.push(r),
                }
            }
        }
        if open.is_empty() {
            continue;
        }
        let gone: Vec<&Place> = open
            .iter()
            .flat_map(|r| &r.places)
            .filter(|p| under(&now, &p.file, &p.chain).is_empty())
            .collect();
        let found = if gone.is_empty() { HashMap::new() } else { follow(&root, &gone) };
        let more =
            read_all(found.values().map(|(f, _)| f.as_str()).filter(|f| !now.contains_key(f)).collect());
        let mut now = now;
        now.extend(more.iter().map(|(f, s)| (f.as_str(), s.clone())));
        // Each value of a memory whose places all have another one now.
        let mut moved: Vec<(&Row, Vec<Vec<Moved>>)> = Vec::new();
        for r in &open {
            let spot = |p: &Place| match found.get(&(p.file.as_str(), &p.chain[..])) {
                Some(at) => at.clone(),
                None => (p.file.clone(), p.chain.clone()),
            };
            let each = r.places.chunk_by(|a, b| a.n == b.n).filter_map(|ps| {
                let all: Vec<Moved> = ps.iter().map(|p| Moved { was: p, at: spot(p) }).collect();
                let n = all.len();
                let of = |m: &Moved| under(&now, &m.at.0, &m.at.1);
                if of(&all[0]).is_empty() || all.iter().any(|m| holds(&of(m), &m.was.val, hint(&m.at.1))) {
                    return None;
                }
                // If most of its places are gone, something else happened.
                let all: Vec<Moved> = all.into_iter().filter(|m| !of(m).is_empty()).collect();
                (2 * all.len() >= n).then_some(all)
            });
            moved.push((r, each.collect()));
        }
        let every = |(r, m): &(&'_ Row, Vec<Vec<Moved>>)| -> Vec<(String, String)> {
            let files = m.iter().flatten().flat_map(|m| [m.was.file.clone(), m.at.0.clone()]);
            files.map(|f| (r.commit.clone(), f)).collect()
        };
        let ask: BTreeSet<(String, String)> = moved.iter().flat_map(every).collect();
        let ask: BTreeSet<(&str, &str)> = ask.iter().map(|(c, f)| (c.as_str(), f.as_str())).collect();
        let (texts, beside) = if ask.is_empty() {
            Default::default()
        } else {
            let Some(then) = versions::texts_at_parting(&root, &ask, &mut left) else { continue };
            (then.texts, then.beside)
        };
        for (r, m) in &moved {
            let then: Files = texts
                .iter()
                .filter(|((c, _), _)| *c == r.commit)
                .map(|((_, f), t)| (*f, read::settings(f, t, &wanted)))
                .collect();
            let aside = beside.contains(r.commit.as_str());
            let mut said: Vec<String> = Vec::new();
            for places in m {
                let new: Option<Vec<(String, Val)>> =
                    places.iter().map(|m| since(m, &then, &now, aside)).collect();
                // All of them say the same new value.
                if let Some(new) = new
                    && let Some((raw, v)) = new.first()
                    && new.iter().all(|(_, x)| fit(v, x, Unit::None).is_some())
                {
                    said.extend(line(&places[0], raw));
                }
            }
            said.dedup();
            let _ = conn.execute(
                "UPDATE memory_setting SET seen = ?1 WHERE id = ?2 AND n = 0",
                params![format!("{}\n{}", key(r), said.join("\n")), r.id],
            );
            if !said.is_empty() {
                out.insert(r.id, said);
            }
        }
    }
    out
}

/// The value a setting has now, if it changed after the memory was saved, on
/// the way to the commit checked out here: its file had the memory's value
/// then, and nothing else under that name is another one now. Or it had a
/// third value: the memory was saved before its change was committed.
fn since(m: &Moved, then: &Files, now: &Files, aside: bool) -> Option<(String, Val)> {
    let v = &m.was.val;
    let (h, k) = (hint(&m.was.chain), hint(&m.at.1));
    let old = under(then, &m.was.file, &m.was.chain);
    let new = under(now, &m.at.0, &m.at.1);
    let followed = m.at.0 != m.was.file || m.at.1 != m.was.chain;
    // The place it is in now was there beside the old one.
    if old.len() != new.len() || followed && !under(then, &m.at.0, &m.at.1).is_empty() {
        return None;
    }
    let mut had = at(&old, v, h);
    if had.is_empty() {
        if aside || old.len() != 1 {
            return None;
        }
        had = vec![(0, 0)];
    }
    let same = |i: usize| had.iter().any(|(j, _)| *j == i) || old[i].raw == new[i].raw;
    if !(0..old.len()).all(same) {
        return None;
    }
    let mut out: Option<(String, Val)> = None;
    for (i, n) in had {
        let (a, b) = (read::values(&old[i].raw), read::values(&new[i].raw));
        let (x, raw) = b.get(n)?;
        // Back at what it was before the memory's change: another branch, or
        // the change was dropped.
        let back = fit(&a.get(n)?.0, x, k).is_some();
        let agrees = out.as_ref().is_none_or(|(_, y)| y == x);
        if a.len() != b.len() || back || !alike(v, x, k) || !agrees {
            return None;
        }
        out.get_or_insert((raw.clone(), x.clone()));
    }
    out
}

/// The longest mark, in characters.
const MARK: usize = 103;

/// "db.ports in docker-compose.yml is now 5434, was 5433".
fn line(m: &Moved, now: &str) -> Option<String> {
    let wordy = |s: &str| {
        s.split(|c: char| !c.is_alphanumeric())
            .filter(|w| w.len() > 1 && w.chars().all(char::is_alphabetic))
            .count()
    };
    let (file, chain) = &m.at;
    let set = Setting { chain: chain.clone(), raw: now.to_string() };
    // A run of letters and digits this long is no name.
    let odd = now
        .split(|c: char| !c.is_ascii_alphanumeric())
        .any(|w| w.len() > 16 && w.contains(|c: char| c.is_ascii_digit()));
    if odd || !re!(r"^[\w.%*<()=:, -]{1,40}$").is_match(now) || wordy(now) > 3 || secret(&set) {
        return None;
    }
    let own = chain.last()?;
    let nameless =
        chain.len() > 1 && read::words(own).iter().all(|w| NAMELESS.contains(&w.as_str()) || plain(&term(w)));
    let name = if nameless { chain[chain.len() - 2..].join(".") } else { own.clone() };
    // A long name could say anything.
    let short = re!(r"^[\w./-]{1,48}$").is_match(&name) && read::words(&name).len() <= 8;
    let name = if short { format!("{name} in ") } else { String::new() };
    let say = |name: &str, file: &str| format!("{name}{file} is now {now}, was {}", m.was.said);
    let mut l = say(&name, versions::shown(file));
    // At most 30 tokens with "may be outdated: ": the file, then the end of
    // the name, then neither.
    let base = file.rsplit('/').next().unwrap_or(file);
    let end = own.rsplit('.').next().unwrap_or(own);
    for (name, file) in [(name.as_str(), base), (&*format!("{end} in "), base), ("", base)] {
        if l.len() > MARK {
            l = say(name, file);
        }
    }
    if l.len() > MARK {
        return None;
    }
    crate::inject::flag(&l).is_none().then_some(l)
}

#[cfg(test)]
mod tests;
