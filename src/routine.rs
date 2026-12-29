//! Whether the user walked the agent through a procedure in a session: a
//! release, a cutover, an import, told step by step over one or more turns.
//!
//! Judged by what the user said against what ran, not by a list of tools:
//! "hold the beta channel, then bump" and `relctl channel hold beta`,
//! `relctl bump 2.4.0` go together whatever `relctl` is. Commands that only
//! look, and those of ordinary development (edits, tests, builds, commits),
//! don't count. A run the agent worked out alone from one line ("release 1.8
//! please") is no such procedure: what it did is only what happened to work.
//!
//! Read from the agent's transcript each time it is needed (`read`): hippo
//! keeps neither the user's words nor the commands. What it shows is
//! clipped, with secrets redacted and without what only holds on this
//! machine (`clean`).

use crate::{off_record, secrets, session, text};
use regex::Regex;
use std::collections::{HashMap, HashSet};
use std::io::{Read, Seek, SeekFrom};
use std::path::Path;
use std::sync::OnceLock;

/// One thing the user said, and the commands that ran for it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Turn {
    pub said: String,
    pub ran: Vec<Run>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Run {
    /// The tool call's id, by which its result is found.
    pub call: String,
    pub cmd: String,
    pub ok: bool,
    /// Ordinary development (`Kind::Dev`).
    pub dev: bool,
}

const SAID_CHARS: usize = 300;
const CMD_CHARS: usize = 200;
/// Turns and commands kept per session (the latest ones).
const MAX_TURNS: usize = 24;
const MAX_RUNS: usize = 200;
/// How much of a transcript is read, from its end.
const TAIL: u64 = 16 << 20;

/// What a command does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// Reads and changes nothing.
    Look,
    /// Ordinary development: edits, builds, tests, commits.
    Dev,
    /// Part of a procedure if one is going on: a restart, a build of an image.
    With,
    /// Changes something beyond the working copy, as far as can be told.
    Act,
}

#[rustfmt::skip]
const LOOK_PROGRAMS: &[&str] = &[
    "ls", "cat", "head", "tail", "less", "more", "grep", "egrep", "rg", "ag", "find", "fd", "wc", "which", "type",
    "pwd", "ps", "top", "htop", "jq", "yq", "stat", "du", "df", "tree", "diff", "cmp", "file", "env", "printenv",
    "whoami", "uname", "date", "test", "sleep", "awk", "sort", "uniq", "cut", "curl", "wget", "dig", "nslookup",
    "host", "ping", "nc", "openssl", "lsof", "netstat", "history", "man", "true", "false", "wait", "xxd", "strings",
    "md5sum", "sha256sum", "shasum", "column", "tr", "seq", "[", "for", "while", "if", "do", "done", "then", "fi",
];
#[rustfmt::skip]
const DEV_PROGRAMS: &[&str] = &[
    "git", "gh", "glab", "npm", "pnpm", "yarn", "bun", "deno", "cargo", "rustc", "rustup", "go", "gofmt", "pip",
    "pip3", "pipx", "uv", "poetry", "pdm", "conda", "pytest", "tox", "nox", "ruff", "black", "mypy", "flake8",
    "pylint", "isort", "eslint", "prettier", "biome", "tsc", "vite", "vitest", "jest", "playwright", "cypress",
    "webpack", "esbuild", "rollup", "turbo", "nx", "lerna", "mvn", "gradle", "gradlew", "javac", "java", "sbt",
    "dotnet", "swift", "xcodebuild", "cmake", "ninja", "gcc", "clang", "g++", "bundle", "gem", "rake", "rails",
    "rspec", "rubocop", "mix", "composer", "phpunit", "brew", "apt", "apt-get", "yum", "dnf", "pacman", "apk",
    "mkdir", "cp", "mv", "rm", "touch", "chmod", "chown", "ln", "tar", "zip", "unzip", "gzip", "sed", "perl", "tee",
    "echo", "printf", "source", ".", "export", "unset", "alias", "kill", "pkill", "killall", "xargs", "code", "vim",
    "nano", "open", "buf", "protoc", "sqlc", "alembic", "prisma", "docker-compose", "pre-commit", "golangci-lint",
    "jupyter", "ipython", "R", "Rscript", "set", "read", "mise", "asdf", "nvm", "direnv", "make", "just", "task",
];
/// What the programs above do beyond the working copy: the program, then a
/// word among its first four.
#[rustfmt::skip]
const DEV_ACTS: &[(&str, &[&str])] = &[
    ("cargo", &["publish", "yank"]), ("npm", &["publish", "deprecate"]), ("pnpm", &["publish"]),
    ("yarn", &["publish"]), ("bun", &["publish"]), ("poetry", &["publish"]), ("uv", &["publish"]),
    ("gem", &["push"]), ("mvn", &["deploy", "release:perform"]), ("dotnet", &["publish"]),
    ("git", &["tag"]), ("gh", &["release", "workflow"]), ("rails", &["db:migrate"]), ("rake", &["db:migrate"]),
    ("prisma", &["deploy"]), ("npm", &["version"]), ("pnpm", &["version"]), ("yarn", &["version"]),
    ("poetry", &["version"]), ("cargo", &["set-version"]),
];
/// Subcommands that only look, whatever the program.
#[rustfmt::skip]
const LOOK_WORDS: &[&str] = &[
    "status", "list", "ls", "ps", "show", "get", "describe", "inspect", "info", "view", "logs", "log", "help",
    "version", "versions", "diff", "plan", "top", "search", "stats", "trace", "history", "whoami", "explain",
    "preview", "print", "cat", "tail", "head", "find", "query", "count", "ping", "doctor", "wait", "watch", "events",
    "current", "outdated", "tree", "exec", "port-forward", "config",
];
const LOOK_FLAGS: &[&str] = &["--help", "--dry-run"];
/// The same, unless a value follows: `-h db.internal`, `--list staff`.
const LOOK_BARE: &[&str] = &["-h", "--version", "--list", "--check"];
/// Words of development in the name of a script or target.
#[rustfmt::skip]
const DEV_WORDS: &[&str] = &[
    "test", "tests", "lint", "fmt", "format", "typecheck", "compile", "gen", "generate", "codegen", "bench",
    "benchmark", "dev", "serve", "watch", "install", "clean", "init", "setup", "scaffold", "compose", "up", "down",
    "play", "debug", "profile", "example",
];
/// Subcommands of running something at hand: beside others, but no step of
/// their own ("start the emulator, send a message, stop it").
#[rustfmt::skip]
const LOCAL_WORDS: &[&str] = &[
    "start", "stop", "restart", "reload", "login", "logout", "auth", "retry", "rerun", "send", "bounce", "kill",
    "reset", "connect", "run", "serve", "watch", "dev", "debug", "play", "bench", "benchmark", "example",
];
/// Subcommands that are a step only when the user named them.
#[rustfmt::skip]
const WITH_WORDS: &[&str] = &[
    "build", "check", "validate", "verify", "smoke", "report", "test", "tests", "lint", "fmt", "format", "compile",
    "gen", "generate", "codegen", "install", "clean", "init", "setup", "scaffold", "up", "down", "profile",
];
/// Folders of scripts written for the work at hand.
#[rustfmt::skip]
const DEV_FOLDERS: &[&str] = &[
    "test", "tests", "spec", "analysis", "notebooks", "examples", "bench", "benches", "benchmarks", "experiments",
    "tmp", "node_modules", ".venv", "scratch", "playground",
];
const RUNNERS: &[&str] =
    &["python", "python3", "node", "ruby", "bash", "sh", "zsh", "tsx", "ts-node", "deno"];
const WRAPPERS: &[&str] = &["sudo", "npx", "pnpx", "bunx", "exec", "time", "command", "nohup", "dlx"];
/// Wrappers that say nothing about the step.
const EMPTY_WRAPPERS: &[&str] = &["exec", "time", "command", "nohup"];
const TARGETS: &[&str] = &["make", "just", "task", "rake"];

/// Words that put things in order.
#[rustfmt::skip]
const ORDER: &[&str] = &[
    "first", "then", "next", "after", "afterwards", "before", "once", "last", "lastly", "finally", "now", "followed",
    "until", "second", "third",
];

fn plain(w: &str) -> bool {
    !w.is_empty() && w.bytes().all(|b| b.is_ascii_lowercase() || b"-:_".contains(&b)) && !w.starts_with('-')
}

/// The commands of one shell line, split at `&&`, `||`, `;` and line breaks
/// outside quotes; of a pipe, the first. A `cd` stays with what follows it.
fn split(cmd: &str) -> Vec<String> {
    let cmd = cmd.replace("\\\n", " ");
    if cmd.contains("<<") {
        return vec![];
    }
    let (mut out, mut cur) = (Vec::new(), String::new());
    let (mut quote, mut piped) = (None, false);
    let mut chars = cmd.chars().peekable();
    while let Some(c) = chars.next() {
        match (quote, c) {
            (Some(q), _) if c == q => quote = None,
            (Some(_), _) => {}
            (None, '"' | '\'' | '`') => quote = Some(c),
            (None, '&') if cur.ends_with('>') || cur.ends_with('<') => {}
            (None, '\n' | ';' | '&' | '|') => {
                let two = chars.next_if_eq(&c).is_some();
                if !piped {
                    out.push(std::mem::take(&mut cur));
                }
                cur.clear();
                piped = c == '|' && !two;
                continue;
            }
            _ => {}
        }
        cur.push(c);
    }
    if !piped {
        out.push(cur);
    }
    let mut cd = String::new();
    let mut done = Vec::new();
    for s in out.iter().map(|s| s.trim()).filter(|s| !s.is_empty() && !s.starts_with('#')) {
        if s.starts_with("cd ") {
            cd = format!("{s} && ");
        } else {
            done.push(format!("{cd}{s}"));
        }
    }
    done
}

/// Steps without what only holds on this machine or in this shell: the
/// commands of a shell line, a tool in a variable by its name
/// (`B=/home/x/bin/rel; $B tag` is `rel tag`), paths in the project (`root`)
/// from there, others of the user or in a temporary folder shortened, no
/// `cd` into such a folder, no redirections, no `command -v`.
pub fn clean(line: &str, root: &str) -> Vec<String> {
    // On a Windows drive, `C:\x`, `C:/x` and Git Bash's `/c/x` are read as
    // `/C:/x`, and what stays absolute is written `C:/x`.
    static DRIVE: OnceLock<Regex> = OnceLock::new();
    static SLASHED: OnceLock<Regex> = OnceLock::new();
    let drive = DRIVE.get_or_init(|| {
        Regex::new(r#"(^|[\s='"(])(?:([A-Za-z]):[\\/]|/([A-Za-z])/)([^\s'"`;)]*)"#).expect("a valid pattern")
    });
    let slashed = SLASHED.get_or_init(|| Regex::new(r#"(^|[\s='"(])/([A-Z]:/)"#).expect("a valid pattern"));
    let on_drive = matches!(root.as_bytes(), [l, b':', b'\\' | b'/', ..] if l.is_ascii_alphabetic());
    if !on_drive {
        return clean_unix(line, root);
    }
    let unix = |s: &str| {
        let to = |c: &regex::Captures| {
            let letter = c.get(2).or(c.get(3)).map_or("", |l| l.as_str()).to_ascii_uppercase();
            format!("{}/{letter}:/{}", &c[1], c[4].replace('\\', "/"))
        };
        drive.replace_all(s, to).into_owned()
    };
    let steps = clean_unix(&unix(line), &unix(root));
    steps.iter().map(|s| slashed.replace_all(s, "$1$2").into_owned()).collect()
}

fn clean_unix(line: &str, root: &str) -> Vec<String> {
    static QUIET: OnceLock<Regex> = OnceLock::new();
    static PATHS: OnceLock<Regex> = OnceLock::new();
    let quiet = QUIET
        .get_or_init(|| Regex::new(r"\s*(?:\d?>&\d|(?:\d|&)?>>?\s*/dev/null)").expect("a valid pattern"));
    let paths =
        PATHS.get_or_init(|| Regex::new(r#"(^|[\s='"(:])((?:~|/)[^\s'"`;)]*)"#).expect("a valid pattern"));
    let root = root.trim_end_matches('/');
    let root = root.strip_prefix("/private").unwrap_or(root);
    let short = |p: &str| -> String {
        let q = p.strip_prefix("/private").filter(|q| q.starts_with('/')).unwrap_or(p);
        if !root.is_empty() && (q == root || q.starts_with(&format!("{root}/"))) {
            let rest = q[root.len()..].trim_start_matches('/');
            return if rest.is_empty() { ".".into() } else { rest.into() };
        }
        let last = || q.trim_end_matches('/').rsplit('/').next().unwrap_or(q).to_string();
        if ["/tmp/", "/var/folders/", "/var/tmp/"].iter().any(|t| q.starts_with(t))
            || q.contains(":/Users/") && q.contains("/AppData/Local/Temp/")
        {
            return last();
        }
        // `/C:/Users/` on a Windows drive.
        let home = q.get(3..).filter(|_| q.as_bytes().get(2) == Some(&b':')).unwrap_or(q);
        for h in ["/Users/", "/home/"] {
            if let Some((_, rest)) = home.strip_prefix(h).and_then(|r| r.split_once('/')) {
                return format!("~/{rest}");
            }
        }
        p.to_string()
    };
    let mut vars: HashMap<String, String> = HashMap::new();
    let mut out = Vec::new();
    for c in split(line) {
        let c = quiet.replace_all(&c, "").trim().to_string();
        let (cd, rest) = match c.rsplit_once(" && ") {
            Some((cd, rest)) => (cd.strip_prefix("cd ").unwrap_or(cd).trim_matches(['"', '\'']), rest),
            None => ("", c.as_str()),
        };
        let mut words: Vec<&str> = rest.split_whitespace().collect();
        if words.first() == Some(&"export") {
            words.remove(0);
        }
        let set = |w: &str| -> Option<(String, String)> {
            let (k, v) = w.split_once('=')?;
            let name = !k.is_empty() && k.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_');
            name.then(|| (k.to_string(), v.trim_matches(['"', '\'']).to_string()))
        };
        if !words.is_empty() && words.iter().all(|w| set(w).is_some()) {
            vars.extend(words.iter().filter_map(|w| set(w)));
            continue;
        }
        if words.first() == Some(&"command") && words.get(1).is_some_and(|w| w.starts_with('-')) {
            continue;
        }
        while words.first().is_some_and(|w| EMPTY_WRAPPERS.contains(w) || *w == "timeout") {
            let timed = words.remove(0) == "timeout";
            while timed
                && words
                    .first()
                    .is_some_and(|w| w.starts_with('-') || w.starts_with(|c: char| c.is_ascii_digit()))
            {
                words.remove(0);
            }
        }
        // The program: its place on this machine says nothing.
        let at = words.iter().take_while(|w| **w == "sudo" || set(w).is_some()).count();
        let mut words: Vec<String> = words.into_iter().map(str::to_string).collect();
        if let Some(w) = words.get_mut(at) {
            let bare = w.trim_matches('"').to_string();
            let var = bare.strip_prefix('$').map(|v| v.trim_matches(['{', '}']));
            let known = var.and_then(|v| vars.get(v));
            let from_var = known.is_some();
            let whole = known.unwrap_or(&bare).clone();
            if whole.starts_with(['/', '~']) {
                let s = short(&whole);
                let inside = !s.starts_with(['/', '~']) && s.contains('/');
                *w = if inside { format!("./{s}") } else { s.rsplit('/').next().unwrap_or(&s).to_string() };
            } else if from_var {
                *w = whole;
            }
        }
        let text = words.join(" ");
        let text = paths.replace_all(&text, |c: &regex::Captures| format!("{}{}", &c[1], short(&c[2])));
        let cd = short(cd);
        // A folder of the project is part of the step.
        let keep = !cd.is_empty()
            && cd != "."
            && cd != "-"
            && !cd.starts_with(['/', '~', '$'])
            && !matches!(c.strip_prefix("cd "), Some(d) if d.trim_start_matches(['"', '\'']).starts_with("/tmp/")
                || d.starts_with("/private/tmp/") || d.starts_with("/var/folders/"));
        if !text.is_empty() {
            out.push(if keep { format!("cd {cd} && {text}") } else { text.into_owned() });
        }
    }
    out
}

/// The words of a command without `cd x &&`, variables and wrappers.
fn words_of(cmd: &str) -> Vec<&str> {
    let cmd = cmd.rsplit_once(" && ").map_or(cmd, |(_, c)| c);
    let words: Vec<&str> = cmd.split_whitespace().map(|w| w.trim_matches(['"', '\'', '(', ')'])).collect();
    let skip = words
        .iter()
        .take_while(|w| WRAPPERS.contains(*w) || (w.contains('=') && !w.starts_with(['-', '.', '/'])))
        .count();
    match &words[skip..] {
        ["bundle", "exec", rest @ ..] => rest.to_vec(),
        rest => rest.to_vec(),
    }
}

/// The program by the name that tells it apart, and its arguments: a script
/// for `python ops/idx.py swap`, a target for `make deploy`.
fn program<'a>(words: &[&'a str]) -> Option<(&'a str, Vec<&'a str>)> {
    let base = |w: &'a str| w.rsplit('/').next().unwrap_or(w);
    let (first, rest) = words.split_first()?;
    let prog = base(first);
    if RUNNERS.contains(&prog) {
        let at = rest.iter().position(|w| !w.starts_with('-'))?;
        if rest[..at].iter().any(|f| matches!(*f, "-c" | "-e" | "-m")) {
            return None;
        }
        return Some((rest[at], rest[at + 1..].to_vec()));
    }
    Some((if first.contains('/') { *first } else { prog }, rest.to_vec()))
}

/// What `cmd` (one command) does; `wrote` are the files the agent wrote in
/// the session, whose scripts are the work itself.
pub fn kind(cmd: &str, wrote: &[String]) -> Kind {
    let words = words_of(cmd);
    let Some((prog, args)) = program(&words) else { return Kind::Dev };
    let base = prog.rsplit('/').next().unwrap_or(prog);
    let bare =
        |(i, a): (usize, &&str)| LOOK_BARE.contains(a) && args.get(i + 1).is_none_or(|n| n.starts_with('-'));
    // `curl -X DELETE ...`
    let sends = args
        .windows(2)
        .any(|w| matches!(w[0], "-X" | "--request") && matches!(w[1], "DELETE" | "PUT" | "PATCH"));
    if base == "curl" && sends {
        // An emulator at hand is no step unless the user names it.
        let here = args.iter().any(|a| a.contains("localhost") || a.contains("127.0.0.1"));
        return if here { Kind::With } else { Kind::Act };
    }
    if LOOK_PROGRAMS.contains(&base)
        || args.iter().any(|a| LOOK_FLAGS.contains(a))
        || args.iter().enumerate().any(bare)
    {
        return Kind::Look;
    }
    let near = |ws: &[&str]| args.iter().take(4).any(|a| ws.contains(a));
    if DEV_PROGRAMS.contains(&base) {
        if base == "git" && args.first() == Some(&"tag") {
            let lists = args.len() == 1 || args.iter().any(|a| matches!(*a, "-l" | "-d"));
            return if lists { Kind::Look } else { Kind::Act };
        }
        // A pushed tag is a release; a pushed branch is a day's work.
        let tag = |a: &&str| matches!(*a, "--tags" | "--follow-tags") || version(a);
        if base == "git" && args.first() == Some(&"push") && args.iter().any(tag) {
            return Kind::Act;
        }
        if base == "gh" && near(LOOK_WORDS) {
            return Kind::Look;
        }
        if DEV_ACTS.iter().any(|(p, v)| *p == base && near(v)) {
            return Kind::Act;
        }
        // A target or script by its own name: `make deploy`, `npm run ship`.
        let target = if TARGETS.contains(&base) {
            args.iter().find(|a| !a.starts_with('-') && !a.contains('='))
        } else if args.first() == Some(&"run") {
            args.get(1)
        } else {
            None
        };
        return target.map_or(Kind::Dev, |t| by_name(t).unwrap_or(Kind::With));
    }
    if prog.split('/').any(|f| DEV_FOLDERS.contains(&f)) || wrote.iter().any(|w| w == base) {
        return Kind::Dev;
    }
    if matches!(base, "docker" | "podman") {
        return match args.first() {
            Some(&"compose")
                if args.iter().any(|a| matches!(*a, "start" | "stop" | "restart" | "up" | "down")) =>
            {
                Kind::With
            }
            Some(&("push" | "tag" | "stack" | "service")) => Kind::Act,
            Some(&"build") => Kind::With,
            _ => Kind::Dev,
        };
    }
    let mut verbs: Vec<&str> = args.iter().copied().filter(|a| plain(a)).take(3).collect();
    // `fastlane run upload_symbols`: what is run, not "run".
    if verbs.len() > 1 && verbs[0] == "run" {
        verbs.remove(0);
    }
    // `quill version set 2.7.0`.
    if verbs.len() > 1 && matches!(verbs[0], "version" | "config") && !LOOK_WORDS.contains(&verbs[1]) {
        verbs.remove(0);
    }
    // A plan kept in a file is what the next step applies.
    if verbs.first() == Some(&"plan") && args.iter().any(|a| a.starts_with("-out") || a.starts_with("--out"))
    {
        return Kind::With;
    }
    // `fleet show n7`, `kubectl rollout status`, not `books pack send --list x`.
    if verbs.first().is_some_and(|v| LOOK_WORDS.contains(v))
        || verbs
            .get(1)
            .is_some_and(|v| matches!(*v, "status" | "list" | "ls" | "show" | "get" | "logs" | "history"))
    {
        return Kind::Look;
    }
    match verbs.first() {
        Some(v) if WITH_WORDS.contains(v) || LOCAL_WORDS.contains(v) => Kind::With,
        Some(_) => Kind::Act,
        // A script that is its own verb.
        None => by_name(base).unwrap_or(if prog.contains('/') { Kind::Act } else { Kind::With }),
    }
}

/// What a script or target does by its name; None when it doesn't say.
fn by_name(name: &str) -> Option<Kind> {
    let base = name.rsplit('/').next().unwrap_or(name);
    let base = base.split_once('.').map_or(base, |(b, _)| b);
    let parts: Vec<String> = base.split(['-', '_', ':']).map(str::to_lowercase).collect();
    let any = |l: &[&str]| parts.iter().any(|p| l.contains(&p.as_str()));
    #[rustfmt::skip]
    const ACTS: &[&str] = &[
        "deploy", "release", "publish", "migrate", "migration", "migrations", "rollback", "promote", "ship",
        "backfill", "restore", "rotate", "failover", "provision", "rollout", "cutover", "bump", "purge", "seed",
    ];
    if any(LOOK_WORDS) {
        Some(Kind::Look)
    } else if any(DEV_WORDS) || any(&["build", "all"]) {
        Some(Kind::Dev)
    } else if any(ACTS) {
        Some(Kind::Act)
    } else {
        None
    }
}

/// "v1.2.0"
fn version(w: &str) -> bool {
    let w = w.rsplit('/').next().unwrap_or(w).trim_start_matches('v');
    w.contains('.') && w.starts_with(|c: char| c.is_ascii_digit())
}

/// Whether a `With` command is a step once the user has named it.
fn can_be_step(cmd: &str) -> bool {
    let words = words_of(cmd);
    let local = program(&words)
        .and_then(|(_, args)| args.into_iter().find(|a| plain(a)))
        .is_some_and(|v| LOCAL_WORDS.contains(&v) && v != "run");
    !local
}

/// The program and up to two plain words after it: `relctl channel hold`.
/// Commands with one label are one step ("fleet drain n7", "fleet drain n8").
pub fn label(cmd: &str) -> String {
    let words = words_of(cmd);
    let Some((prog, args)) = program(&words) else { return String::new() };
    let mut l = prog.rsplit('/').next().unwrap_or(prog).to_string();
    for a in args.iter().take_while(|a| !a.starts_with('-')).filter(|a| plain(a)).take(2) {
        l.push(' ');
        l.push_str(a);
    }
    l
}

// ----------------------------------------------------------------- recording

fn clip(s: &str, n: usize) -> String {
    let s = s.split_whitespace().collect::<Vec<_>>().join(" ");
    if s.chars().count() <= n { s } else { s.chars().take(n - 1).chain(['…']).collect() }
}

/// The user typed `said`.
pub fn on_said(turns: &mut Vec<Turn>, said: &str) {
    // What led to nothing is only kept while it is the latest.
    if turns.last().is_some_and(|t| t.ran.is_empty()) && turns.len() > 1 {
        let t = turns.pop().expect("not empty");
        // "Here is how we do it: ..." and then "go ahead": the words count.
        if let Some(p) = turns.last_mut()
            && p.said.chars().count() + t.said.chars().count() < SAID_CHARS
        {
            p.said = format!("{} / {}", p.said, t.said);
        }
    }
    turns.push(Turn { said: clip(&secrets::redact(said).0, SAID_CHARS), ran: vec![] });
    let n = turns.len();
    turns.drain(..n.saturating_sub(MAX_TURNS));
}

/// The agent ran `cmd` (a whole shell line) in tool call `call`.
pub fn on_ran(turns: &mut Vec<Turn>, call: &str, cmd: &str, wrote: &[String], root: &str) {
    if turns.is_empty() {
        turns.push(Turn::default());
    }
    let last = turns.last_mut().expect("pushed above");
    // Masked before it is split, and again after: a variable's value may
    // only then stand where it is recognised.
    for c in clean(&secrets::redact(cmd).0, root) {
        let kind = kind(&c, wrote);
        if kind != Kind::Look {
            let cmd = clip(&secrets::redact(&c).0, CMD_CHARS);
            last.ran.push(Run { call: call.into(), cmd, ok: true, dev: kind == Kind::Dev });
        }
    }
    // The oldest go, tests and builds before anything that may be a step.
    for _ in MAX_RUNS..turns.iter().map(|t| t.ran.len()).sum() {
        let old = |dev: bool| {
            turns.iter().enumerate().find_map(|(i, t)| Some((i, t.ran.iter().position(|r| r.dev || !dev)?)))
        };
        if let Some((t, r)) = old(true).or_else(|| old(false)) {
            turns[t].ran.remove(r);
        }
    }
}

pub fn on_failed(turns: &mut [Turn], call: &str) {
    for r in turns.iter_mut().flat_map(|t| &mut t.ran).filter(|r| r.call == call) {
        r.ok = false;
    }
}

/// What was said and what ran in a session, from its Claude Code transcript
/// (JSON Lines). Other formats give nothing.
pub fn read(path: &Path) -> Vec<Turn> {
    let mut turns = Vec::new();
    let Ok(mut f) = std::fs::File::open(path) else { return turns };
    let start = f.metadata().map_or(0, |m| m.len().saturating_sub(TAIL));
    let mut buf = Vec::new();
    if f.seek(SeekFrom::Start(start)).is_err() || f.take(TAIL).read_to_end(&mut buf).is_err() {
        return turns;
    }
    let text = String::from_utf8_lossy(&buf);
    let (mut wrote, mut root): (Vec<String>, Option<String>) = (Vec::new(), None);
    // What ran in answer to a part marked private may repeat it.
    let mut hushed = false;
    let mut queued = off_record::Queued::default();
    for line in text.lines().skip(usize::from(start > 0)) {
        // Cheap filters before parsing: most lines are neither.
        let call = line.contains("\"tool_use\"");
        let failed = line.contains("\"is_error\":true");
        let typed = off_record::Queued::may_be(line)
            || line.contains("\"type\":\"user\"") && !line.contains("\"tool_result\"");
        let marked = off_record::marked(line);
        if !call && !failed && !typed && !marked && !queued.waits() || !crate::pause::heard(path, line) {
            continue;
        }
        let Ok(mut v) = serde_json::from_str::<serde_json::Value>(line) else { continue };
        queued.take(&mut v);
        if v["isSidechain"] == true {
            continue;
        }
        hushed = off_record::hushed(&v, hushed);
        if root.is_none() {
            root = v["cwd"].as_str().map(str::to_string);
        }
        if typed && v["type"] == "user" && v["isMeta"] != true {
            if let Some(said) = session::typed_text(&v["message"]["content"]) {
                on_said(&mut turns, &said);
            }
            continue;
        }
        for it in v["message"]["content"].as_array().into_iter().flatten() {
            match it["type"].as_str() {
                Some("tool_use") if v["type"] == "assistant" && !hushed => {
                    if let Some(cmd) = it["input"]["command"].as_str() {
                        let call = it["id"].as_str().unwrap_or_default();
                        on_ran(&mut turns, call, cmd, &wrote, root.as_deref().unwrap_or_default());
                    } else if let Some(f) = it["input"]["file_path"].as_str()
                        && it["name"].as_str().is_some_and(|n| n.contains("Edit") || n.contains("Write"))
                    {
                        wrote.push(f.rsplit(['/', '\\']).next().unwrap_or(f).to_string());
                    }
                }
                Some("tool_result") if it["is_error"] == true => {
                    on_failed(&mut turns, it["tool_use_id"].as_str().unwrap_or_default());
                }
                _ => {}
            }
        }
    }
    turns
}

// ------------------------------------------------------------------ judging

/// A procedure the user directed.
#[derive(Clone, Debug, PartialEq)]
pub struct Taught {
    /// What was said and what then ran, each step once, in order.
    pub turns: Vec<(String, Vec<String>)>,
}

impl Taught {
    pub fn steps(&self) -> Vec<String> {
        self.turns.iter().flat_map(|(_, c)| c.iter().cloned()).collect()
    }

    /// The steps that `text` (a playbook) has no command for.
    pub fn missing(&self, text: &str) -> Vec<String> {
        let (steps, has) = (self.steps(), covered(&self.steps(), text));
        steps.into_iter().zip(has).filter(|(_, h)| !h).map(|(s, _)| s).collect()
    }

    /// The steps after the last one that `text` has: how the run went on.
    pub fn after(&self, text: &str) -> Vec<String> {
        after(&self.steps(), text)
    }

    /// The steps after the last one that `text` has among its own: what a
    /// playbook must own up to.
    pub fn went_on(&self, text: &str) -> Vec<String> {
        let steps = self.steps();
        let has = saved(&steps, text);
        has.iter().rposition(|h| *h).map_or(vec![], |i| steps[i + 1..].to_vec())
    }

    /// Whether `text` is about this procedure: it has half of its steps, or
    /// half of its own commands are steps of this one, begun alike.
    pub fn is_in(&self, text: &str) -> bool {
        let steps = self.steps();
        let has = covered(&steps, text);
        let n = has.iter().filter(|h| **h).count();
        2 * n >= steps.len() || (n >= 2 && has[0] && 2 * n >= commands_in(text).len())
    }
}

/// The steps after the last of `steps` that `text` has; none if it has none.
pub fn after(steps: &[String], text: &str) -> Vec<String> {
    let has = covered(steps, text);
    has.iter().rposition(|h| *h).map_or(vec![], |i| steps[i + 1..].to_vec())
}

/// What ran in these turns after the last step of the playbook `text`,
/// whatever the user called it ("let customers in" for `lbctl promote`):
/// with a tool the playbook uses, or in the turn right after it. It may be
/// the rest of the procedure or other work; nothing here says which.
pub fn past(turns: &[Turn], text: &str) -> Vec<String> {
    let mut ran: Vec<(usize, String)> = Vec::new();
    for (i, t) in turns.iter().enumerate() {
        for r in t.ran.iter().filter(|r| r.ok && !r.dev) {
            if !ran.iter().any(|(_, c)| *c == r.cmd) {
                ran.push((i, r.cmd.clone()));
            }
        }
    }
    let cmds: Vec<String> = ran.iter().map(|(_, c)| c.clone()).collect();
    let has = saved(&cmds, text);
    let own = commands_in(&steps_of(text));
    let n = has.iter().filter(|h| **h).count();
    let Some(last) = has.iter().rposition(|h| *h).filter(|_| n >= 2 && 2 * n >= own.len()) else {
        return vec![];
    };
    let tool = |c: &str| program(&words_of(c)).map(|(p, _)| p.rsplit('/').next().unwrap_or(p).to_string());
    let tools: HashSet<String> = own.iter().filter_map(|c| tool(c)).collect();
    let at = ran[last].0;
    let next = ran[last + 1..].iter().map(|(i, _)| *i).find(|i| *i > at).unwrap_or(at);
    ran.drain(..=last);
    ran.retain(|(i, c)| {
        let same = tool(c).is_some_and(|t| tools.contains(&t));
        match kind(c, &[]) {
            Kind::Act => same || *i <= next,
            _ => same,
        }
    });
    ran.into_iter().map(|(_, c)| c).collect()
}

/// Of `steps`, known to follow a playbook, those `text` (a later version of
/// it) still has no command for.
pub fn after_known(steps: &[String], text: &str) -> Vec<String> {
    steps.iter().zip(saved(steps, text)).filter(|(_, h)| !h).map(|(s, _)| s.clone()).collect()
}

/// Whether `step`, a line of a playbook, has one of the commands `asked` and
/// no other: word for word, but for a placeholder where a value was. What
/// can't be told from a second command counts as one.
pub fn only_asked(step: &str, asked: &[String]) -> bool {
    static BLANK: OnceLock<Regex> = OnceLock::new();
    static SHELL: OnceLock<Regex> = OnceLock::new();
    static SPACED: OnceLock<Regex> = OnceLock::new();
    let blank = BLANK.get_or_init(|| {
        Regex::new(r"^(?:<[\w.-]+>|\{\{?[\w.-]+\}?\}|\$\w+|\$\{\w+\}|[A-Z][A-Z0-9_-]*)$")
            .expect("a valid pattern")
    });
    // An option, a path, or what joins commands.
    let shell = SHELL.get_or_init(|| Regex::new(r"(?:^|\s)--?\w|[|&$<>/\\=]").expect("a valid pattern"));
    let spaced = SPACED.get_or_init(|| Regex::new(r"<[\w. -]+>").expect("a valid pattern"));
    let step = spaced.replace_all(step.trim(), |c: &regex::Captures| c[0].replace(' ', "-"));
    let bare = |w: &str| w.trim_matches(['"', '\'']).to_string();
    let words = |c: &str| -> Vec<String> { c.split_whitespace().map(bare).collect() };
    let is = |c: &str, ran: &str| -> bool {
        let (c, ran) = (words(c), words(ran));
        let (Some((p, args)), Some((q, was))) = (c.split_first(), ran.split_first()) else { return false };
        // `bin/tool` and `./tool` are the tool of the project.
        let same = p == q || Some(p.as_str()) == q.rsplit('/').next();
        let value = |i: usize, w: &str, r: &str| {
            // `--server=ns1`
            let (w, r) = match (w.split_once('='), r.split_once('=')) {
                (Some((a, w)), Some((b, r))) if a == b => (w, r),
                (None, None) => (w, r),
                _ => return false,
            };
            // What the tool is told to do is no value, nor is an option.
            let verb = r.starts_with('-') || (i == 0 && plain(r));
            // `--type TXT`: another such word may be another value.
            let loud = !r.contains(|c: char| c.is_ascii_lowercase() || c.is_ascii_digit());
            !verb && blank.is_match(w) && !(loud && w.starts_with(|c: char| c.is_ascii_uppercase()))
        };
        same && args.len() == was.len()
            && args.iter().zip(was).enumerate().all(|(i, (w, r))| w == r || value(i, w, r))
    };
    let does = |c: &str| asked.iter().any(|a| is(c, a));
    let parts: Vec<&str> = step.split('`').collect();
    if parts.len() == 1 {
        return does(&step);
    }
    // Not closed: what is a command and what isn't can't be told.
    if parts.len().is_multiple_of(2) {
        return false;
    }
    let (said, quoted): (Vec<_>, Vec<_>) = parts.iter().enumerate().partition(|(i, _)| i % 2 == 0);
    quoted.iter().any(|(_, c)| does(c))
        && quoted.iter().all(|(_, c)| does(c) || blank.is_match(c.trim()))
        && !said.iter().any(|(_, t)| shell.is_match(&spaced.replace_all(t, "")))
}

/// A playbook without the text under its steps ("Check: …", "Reason: …").
fn steps_of(text: &str) -> String {
    let lines: Vec<&str> = text.lines().collect();
    let numbered = |l: &&str| {
        let l = l.trim_start();
        let n = l.trim_start_matches(|c: char| c.is_ascii_digit());
        n.len() < l.len() && n.starts_with(['.', ')'])
    };
    let Some(last) = lines.iter().rposition(numbered) else { return text.to_string() };
    let headed = |l: &&str| {
        l.split_once(':').is_some_and(|(h, _)| {
            h.starts_with(|c: char| c.is_uppercase()) && h.split(' ').count() <= 3 && !h.contains('`')
        })
    };
    let end = lines[last + 1..].iter().position(headed).map_or(lines.len(), |i| last + 1 + i);
    lines[..end].join("\n")
}

/// As `covered`, but a command that changes something has to be in one of the
/// steps: "Check: the job stays paused until `jobsctl resume JOB`" names it
/// and doesn't do it. How to look may well stand below them.
fn saved(steps: &[String], text: &str) -> Vec<bool> {
    let own = covered(steps, &steps_of(text));
    let anywhere = covered(steps, text);
    steps.iter().zip(own).zip(anywhere).map(|((s, o), a)| o || (a && kind(s, &[]) != Kind::Act)).collect()
}

/// The commands in a playbook.
fn commands_in(text: &str) -> Vec<String> {
    text.lines()
        .filter(|l| !["Playbook:", "When:", "Not when:"].iter().any(|h| l.starts_with(h)))
        .flat_map(|l| {
            // "3. relctl publish", without backticks.
            let l = l
                .trim_start()
                .trim_start_matches(|c: char| c.is_ascii_digit())
                .trim_start_matches(['.', ')', ' ']);
            if l.contains('`') {
                l.split('`').skip(1).step_by(2).map(|c| (c, true)).collect()
            } else {
                vec![(l, false)]
            }
        })
        .flat_map(|(c, quoted)| clean(c, "").into_iter().map(move |c| (c, quoted)))
        .filter(|(c, quoted)| *quoted || label(c).contains([' ', '.', '-', '_']))
        .map(|(c, _)| c)
        .collect()
}

/// A value to fill in: `<version>`, `$TAG`, `X.Y.Z`, `{name}`.
fn blank(w: &str) -> bool {
    let v = w.rsplit('=').next().unwrap_or(w).trim_matches(['"', '\'']);
    let v = v.strip_prefix('v').unwrap_or(v);
    v.contains(['<', '{', '$', '…', '[']) || v.contains("...") || {
        v.contains(|c: char| c.is_ascii_uppercase()) && !v.contains(|c: char| c.is_ascii_lowercase())
    }
}

/// The words in one argument that can tell two commands apart: letters
/// (`041_expand.sql`: expand, sql), and the number of an option.
fn parts(word: &str, option: bool) -> Vec<String> {
    let l = word.trim_matches(['"', '\'']).to_lowercase();
    // `--ttl 60`, `--state on`, `--replicas=0`
    let value = if option {
        Some(l.as_str())
    } else {
        l.strip_prefix("--").and_then(|o| o.split_once('=')).map(|o| o.1)
    };
    if let Some(v) = value.filter(|v| v.len() < 3 || v.starts_with(|c: char| c.is_ascii_digit())) {
        return vec![v.to_string()];
    }
    let of = |f: fn(char) -> bool| l.split(move |c: char| !f(c)).filter(|p| p.len() >= 3).map(str::to_string);
    let mut out: Vec<String> = of(char::is_alphabetic).collect();
    if l.contains('/') {
        out.extend(of(char::is_alphanumeric));
    }
    out
}

/// For each step, whether a command in `text` does it. Commands that differ
/// in an option or a file only (`run --phase expand`, `apply 2_contract.sql`)
/// are told apart by the words that differ, or a blank in their place.
fn covered(steps: &[String], text: &str) -> Vec<bool> {
    type Command = (String, Vec<String>);
    let read = |c: &str| -> Command {
        let words = words_of(c);
        let Some((prog, args)) = program(&words) else { return Default::default() };
        let args = args.iter().map(|a| a.to_string()).collect();
        (prog.rsplit('/').next().unwrap_or(prog).to_string(), args)
    };
    let option = |args: &[String], i: usize| i > 0 && args[i - 1].starts_with("--");
    let all = |c: &Command| -> HashSet<String> {
        c.1.iter().enumerate().flat_map(|(i, a)| parts(a, option(&c.1, i))).collect()
    };
    let known: Vec<Command> = commands_in(text).iter().map(|c| read(c)).collect();
    let steps: Vec<Command> = steps.iter().map(|c| read(c)).collect();
    // `--type CNAME` is no blank if that is what ran.
    let literal: HashSet<&String> = steps.iter().flat_map(|s| &s.1).collect();
    let blank = |w: &String| blank(w) && !literal.contains(w);
    let does = |c: &Command, k: &Command| -> bool {
        if c.0 != k.0 {
            return false;
        }
        // What it is told to do: the first plain words.
        let verbs =
            c.1.iter().enumerate().take_while(|(_, a)| !a.starts_with('-')).filter(|(_, a)| plain(a)).take(2);
        let same = |i: usize, a: &String| k.1.contains(a) || (i > 0 && k.1.get(i).is_some_and(blank));
        if !verbs.clone().all(|(i, a)| same(i, a)) {
            return false;
        }
        let have = all(k);
        // Each like it, by one word that is not in that one.
        steps.iter().filter(|s| s.0 == c.0 && *s != c).all(|s| {
            let other = all(s);
            let mut own = c.1.iter().enumerate().flat_map(|(i, a)| {
                parts(a, option(&c.1, i)).into_iter().filter(|p| !other.contains(p)).map(move |p| (i, p))
            });
            let mut any = false;
            let told = own.any(|(i, p)| {
                any = true;
                have.contains(&p) || k.1.get(i).is_some_and(blank)
            });
            told || !any
        })
    };
    steps.iter().map(|c| c.0.is_empty() || known.iter().any(|k| does(c, k))).collect()
}

fn stems(s: &str) -> HashSet<String> {
    // "reopen the channel" and `channel open`.
    text::terms(s)
        .into_iter()
        .flat_map(|t| match t.strip_prefix("re").filter(|r| r.len() > 3) {
            Some(r) => vec![r.to_string(), t],
            None => vec![t],
        })
        .collect()
}

/// The words of each command that tell it from the others: not the
/// program, nor what most of them share (the version, the customer).
fn telling(cmds: &[&str]) -> Vec<HashSet<String>> {
    let sets: Vec<HashSet<String>> = cmds
        .iter()
        .map(|c| {
            let words = words_of(c);
            let Some((prog, args)) = program(&words) else { return HashSet::new() };
            let mut s = stems(&args.join(" "));
            // A script with no verb after it is its own: `./ops/warm-cache`.
            if !args.iter().any(|a| plain(a)) {
                s.extend(stems(&prog.replace(['/', '.', '_', '-'], " ")));
            }
            s
        })
        .collect();
    let share = |w: &String| sets.iter().filter(|s| s.contains(w)).count();
    sets.iter()
        .map(|s| s.iter().filter(|w| cmds.len() < 3 || 3 * share(w) <= 2 * cmds.len()).cloned().collect())
        .collect()
}

fn ordered(said: &str) -> bool {
    said.to_lowercase().split(|c: char| !c.is_alphanumeric()).any(|w| ORDER.contains(&w))
}

/// The procedure the user directed in these turns, if they did.
pub fn taught(turns: &[Turn]) -> Option<Taught> {
    let mut seen: HashSet<String> = HashSet::new();
    let mut out: Vec<(String, Vec<String>)> = Vec::new();
    for t in turns {
        // The same command again in a later turn is a step of its own (a
        // check before and after); the same for another node is not.
        let again = |c: &String| {
            out.iter().any(|(_, o)| o.contains(c)) && out.last().is_some_and(|(_, o)| o.last() != Some(c))
        };
        let mut cmds: Vec<String> = Vec::new();
        for r in t.ran.iter().filter(|r| r.ok && !r.dev) {
            if seen.insert(key(&r.cmd)) || (again(&r.cmd) && !cmds.contains(&r.cmd)) {
                cmds.push(r.cmd.clone());
            }
        }
        if !cmds.is_empty() {
            out.push((t.said.clone(), cmds));
        }
    }
    let all: Vec<&str> = out.iter().flat_map(|(_, c)| c).map(String::as_str).collect();
    let words = telling(&all);
    // The user's words up to each command: a plan said at the start counts
    // for what runs later.
    let (mut said, mut i) = (HashSet::new(), 0);
    let (mut acts, mut named) = (HashSet::new(), HashSet::new());
    let (mut turns_named, mut turns_acted) = (0, 0);
    let mut ordering = false;
    let mut next = 0;
    for (s, cmds) in &out {
        while next < turns.len() {
            said.extend(stems(&turns[next].said));
            next += 1;
            if turns[next - 1].said == *s {
                break;
            }
        }
        ordering |= ordered(s);
        let (mut any, mut acted) = (false, false);
        for c in cmds {
            let told = words[i].iter().any(|w| said.contains(w));
            if kind(c, &[]) == Kind::Act || (told && can_be_step(c)) {
                acted = true;
                acts.insert(key(c));
                if told {
                    named.insert(key(c));
                    any = true;
                }
            }
            i += 1;
        }
        turns_named += usize::from(any);
        turns_acted += usize::from(acted && !s.trim_end().ends_with('?'));
    }
    let in_their_words = named.len() >= 2
        && 2 * named.len() >= acts.len()
        && (turns_named >= 2 || (ordering && named.len() >= 3));
    // One step at a time, whatever each was called.
    let turn_by_turn = turns_acted >= 3 && named.len() >= 2;
    let directed = acts.len() >= 3 && (in_their_words || turn_by_turn);
    directed.then(|| Taught { turns: with_named(turns, out) })
}

/// The steps `out` with the ordinary development between the first and the
/// last of them that the user named in its turn ("cherry-pick the fix, then
/// tag"). What comes after may be other work.
fn with_named(turns: &[Turn], out: Vec<(String, Vec<String>)>) -> Vec<(String, Vec<String>)> {
    let first = out.first().and_then(|(_, c)| c.first()).cloned();
    let last = out.last().and_then(|(_, c)| c.last()).cloned();
    let mut left: Vec<String> = out.iter().flat_map(|(_, c)| c.iter().cloned()).collect();
    left.reverse();
    let (mut on, mut all) = (false, Vec::new());
    for t in turns {
        let said = stems(&t.said);
        let mut cmds: Vec<String> = Vec::new();
        for r in t.ran.iter().filter(|r| r.ok) {
            if r.dev {
                let named =
                    || stems(&r.cmd.replace(['-', ':', '/', '.'], " ")).iter().any(|w| said.contains(w));
                if on && !left.is_empty() && !cmds.contains(&r.cmd) && named() {
                    cmds.push(r.cmd.clone());
                }
            } else if left.last() == Some(&r.cmd) {
                on |= Some(&r.cmd) == first.as_ref();
                cmds.extend(left.pop());
            }
        }
        if !cmds.is_empty() {
            all.push((t.said.clone(), cmds));
        }
    }
    debug_assert!(left.is_empty() && last.is_some());
    all
}

/// A command with numbers and names of single things left out, so that the
/// same step for the next node is the same step.
fn key(cmd: &str) -> String {
    let words: Vec<&str> = cmd.split_whitespace().collect();
    let kept = words.iter().enumerate().flat_map(|(i, w)| {
        // The number of an option is part of the step: `--percent 50`; of
        // other words with one, the letters: `041_expand.sql`. A file in
        // a folder is itself: `dns/ttl60.json`, `dns/ttl3600.json`.
        if !w.contains(|c: char| c.is_ascii_digit())
            || (i > 0 && words[i - 1].starts_with("--"))
            || (w.starts_with("--") && w.contains('='))
            || (i > 0 && w.contains('/'))
        {
            return vec![w.to_string()];
        }
        w.split(|c: char| !c.is_alphabetic()).filter(|p| p.len() >= 4).map(str::to_string).collect()
    });
    kept.collect::<Vec<_>>().join(" ")
}

/// Whether the user's own words in the session cover these steps: over half
/// of them have a word of their own that the user said.
pub fn said_by_user(turns: &[Turn], steps: &[String]) -> bool {
    let said: HashSet<String> = turns.iter().flat_map(|t| stems(&t.said)).collect();
    let texts: Vec<&str> = steps.iter().map(String::as_str).collect();
    let sets: Vec<HashSet<String>> = texts.iter().map(|t| stems(t)).collect();
    let share = |w: &String| sets.iter().filter(|s| s.contains(w)).count();
    let named = sets
        .iter()
        .filter(|s| s.iter().any(|w| said.contains(w) && (sets.len() < 3 || 2 * share(w) <= sets.len())))
        .count();
    !steps.is_empty() && 2 * named > steps.len()
}

/// The procedure as the agent is shown it: what was said, what ran; with
/// `only`, the turns with one of these steps.
pub fn show(t: &Taught, only: Option<&[String]>) -> String {
    let mut s = String::new();
    for (said, cmds) in &t.turns {
        let cmds: Vec<&String> = cmds.iter().filter(|c| only.is_none_or(|o| o.contains(c))).collect();
        if cmds.is_empty() {
            continue;
        }
        if !said.is_empty() {
            s.push_str(&format!("\"{}\"\n", clip(said, 200)));
        }
        for c in cmds {
            s.push_str(&format!("  `{c}`\n"));
        }
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn turns(t: &[(&str, &[&str])]) -> Vec<Turn> {
        let mut out = Vec::new();
        for (i, (said, cmds)) in t.iter().enumerate() {
            on_said(&mut out, said);
            for (j, c) in cmds.iter().enumerate() {
                let call = format!("{i}-{j}");
                on_ran(&mut out, &call, c.trim_start_matches('!'), &[], "/home/x/repo");
                if c.starts_with('!') {
                    on_failed(&mut out, &call);
                }
            }
        }
        out
    }

    #[test]
    fn what_ran_in_answer_to_a_private_part_is_no_step() {
        let user = |t: &str| json!({"type": "user", "message": {"content": t}});
        let ran = |c: &str| {
            let call = json!({"type": "tool_use", "id": c, "name": "Bash", "input": {"command": c}});
            json!({"type": "assistant", "message": {"content": [call]}})
        };
        let queued = json!({"type": "attachment", "attachment":
            {"type": "queued_command", "commandMode": "prompt", "prompt": "<private>for zorblax</private> tag it too"}});
        let lines = [
            user("bump it"),
            ran("relctl bump"),
            queued,
            ran("relctl tag zorblax"),
            user("now publish"),
            ran("relctl publish"),
        ];
        let f = std::env::temp_dir().join(format!("hippo-routine-{}.jsonl", std::process::id()));
        std::fs::write(&f, lines.map(|l| format!("{l}\n")).concat()).unwrap();
        let turns = read(&f);
        std::fs::remove_file(&f).unwrap();
        // What led to nothing is told with the turn before it.
        assert_eq!(
            turns.iter().map(|t| t.said.as_str()).collect::<Vec<_>>(),
            ["bump it / tag it too", "now publish"]
        );
        let all: Vec<String> = turns.into_iter().flat_map(|t| t.ran).map(|r| r.cmd).collect();
        assert_eq!(all, ["relctl bump", "relctl publish"]);
    }

    #[test]
    fn steps_are_portable_from_a_windows_drive_too() {
        let root = r"C:\Users\dev\repo";
        let one = |l: &str| clean(l, root).join(" | ");
        assert_eq!(one(r"C:\Users\dev\repo/tools/relctl bump 2.4.0"), "./tools/relctl bump 2.4.0");
        assert_eq!(one(r"B=C:\Users\dev\repo\tools\relctl; $B tag"), "./tools/relctl tag");
        assert_eq!(
            one("cd /c/Users/dev/repo && relctl publish --notes c:/Users/dev/repo/docs/n.md"),
            "relctl publish --notes docs/n.md"
        );
        assert_eq!(one(r"relctl tag --key C:\Users\dev\keys\k.txt"), "relctl tag --key ~/keys/k.txt");
        assert_eq!(
            one(r"relctl tag --out C:\Users\dev\AppData\Local\Temp\x\o.txt"),
            "relctl tag --out o.txt"
        );
        assert_eq!(one(r"relctl tag --in D:\data\in.txt"), "relctl tag --in D:/data/in.txt");
        assert_eq!(one(r"C:\tools\relctl.exe tag"), "relctl.exe tag");
        assert_eq!(one(r"relctl tag C:\Users\dev\repo2\a"), "relctl tag ~/repo2/a");
        assert_eq!(one("curl https://x.io/c/a"), "curl https://x.io/c/a");
        // Elsewhere a letter and a colon are what they say.
        assert_eq!(clean("docker run -v d:/data img", "/src/app"), ["docker run -v d:/data img"]);
    }

    #[test]
    fn a_procedure_told_over_turns_with_an_unknown_tool() {
        let t = turns(&[
            (
                "Hold the beta channel first, then bump",
                &["ls", "relctl channel hold beta", "relctl bump 2.4.0"],
            ),
            ("publish, then tag", &["!relctl publish", "relctl publish 2.4.0", "relctl tag 2.4.0"]),
        ]);
        let p = taught(&t).unwrap();
        let steps = p.steps();
        assert_eq!(
            steps,
            ["relctl channel hold beta", "relctl bump 2.4.0", "relctl publish 2.4.0", "relctl tag 2.4.0"]
        );
        assert_eq!(
            p.missing("1. `relctl channel hold beta`\n2. `relctl bump X`\n3. relctl publish X").len(),
            1
        );
        assert!(taught(&t[..1]).is_none(), "two steps are not one yet");
    }

    #[test]
    fn a_long_session_keeps_the_latest_commands() {
        let mut t = turns(&[("fix the tests", &["cargo test a"; 205])]);
        t.extend(turns(&[
            ("Hold the beta channel first, then bump", &["relctl channel hold beta", "relctl bump 2.4.0"]),
            ("good. publish it, then tag", &["relctl publish 2.4.0", "relctl tag 2.4.0"]),
        ]));
        // As one session, command by command.
        let mut all = Vec::new();
        for x in &t {
            on_said(&mut all, &x.said);
            for (i, r) in x.ran.iter().enumerate() {
                on_ran(&mut all, &i.to_string(), &r.cmd, &[], "/r");
            }
        }
        assert_eq!(all.iter().map(|t| t.ran.len()).sum::<usize>(), MAX_RUNS);
        assert_eq!(taught(&all).expect("the release at the end").steps().len(), 4);
        // Steps outlive tests: many more of these push no step out.
        on_said(&mut all, "run them again");
        for i in 0..MAX_RUNS {
            on_ran(&mut all, &format!("x{i}"), "cargo test b", &[], "/r");
        }
        assert_eq!(taught(&all).expect("still there").steps().len(), 4);
    }

    #[test]
    fn a_command_named_below_the_steps_is_not_saved() {
        let own = |v: &[&str]| v.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        let head = "Playbook: x\nWhen: y\n1. `dbctl widen 7`\n2. `dbctl fill 7`\n";
        let ran = own(&["dbctl widen 7", "dbctl fill 7", "dbctl narrow 7", "jobs wake sync"]);
        let has = |tail: &str| saved(&ran, &format!("{head}{tail}"));
        // Named, but none of the steps.
        for tail in [
            "Check: `dbctl list` says filled. Later: `dbctl narrow ID`, then `jobs wake NAME`.",
            "Check: filled\nNot included: `dbctl narrow ID` and `jobs wake NAME`",
            "Reason: the job writes there; `jobs wake NAME` only when the team says so.\nand `dbctl narrow ID` too",
        ] {
            assert_eq!(has(tail), [true, true, false, false], "{tail}");
        }
        // Steps, however they are written.
        for tail in [
            "3. `dbctl narrow ID`\n4. `jobs wake NAME`\nCheck: `jobs list`",
            "   then `dbctl narrow ID`\n   and `jobs wake NAME`",
            "Check: all rows filled\n3. `dbctl narrow ID` && `jobs wake NAME`",
        ] {
            assert_eq!(has(tail), [true; 4], "{tail}");
        }
        // Looking may stand below them, and without numbers all of it counts.
        let look = own(&["dbctl fill 7", "dbctl status 7"]);
        assert_eq!(saved(&look, &format!("{head}Check: `dbctl status ID` says ok")), [true, true]);
        assert_eq!(saved(&ran[2..3], "Playbook: x\nCheck: run `dbctl narrow ID`"), [true]);
    }

    #[test]
    fn what_ran_past_a_playbook() {
        let book =
            "Playbook: x\nWhen: moving\n1. `lbctl pool create green`\n2. `lbctl settings copy --to green`";
        let first = (
            "Create the green pool and copy the settings",
            &["lbctl pool create green", "lbctl settings copy --to green"][..],
        );
        let on = |more: &[(&str, &[&str])]| past(&turns(&[&[first], more].concat()), book);
        assert_eq!(on(&[("shut the old side down", &["lbctl stop blue"])]), ["lbctl stop blue"]);
        assert!(on(&[]).is_empty());
        assert_eq!(
            on(&[("let customers in", &["lbctl status", "lbctl promote green"])]),
            ["lbctl promote green"]
        );
        assert_eq!(
            on(&[("tell them", &["hermes notify all"])]),
            ["hermes notify all"],
            "another tool, right after"
        );
        // Ordinary work, and another tool later on, are something else.
        assert!(on(&[("fix the test", &["cargo test", "git push"])]).is_empty());
        assert_eq!(
            on(&[("ok", &["lbctl drain blue"]), ("book the lab", &["labbook reserve"])]),
            ["lbctl drain blue"]
        );
        assert!(past(&turns(&[("hi", &["other run a", "lbctl promote green"])]), book).is_empty());
    }

    #[test]
    fn a_step_with_only_what_was_asked_for() {
        let asked = ["bin/kioskctl wake museum", "dns set --type TXT --ttl=60 a.example", "./ship 2.4.0"]
            .map(str::to_string);
        for yes in [
            "`bin/kioskctl wake museum`",
            "`kioskctl wake SITE` (`SITE` is the place; they stay dark until then)",
            "Only if all is well: `bin/kioskctl wake <site name>`",
            "kioskctl wake {site}",
            "`dns set --type TXT --ttl=60 ${NAME}`",
            "`dns set --type TXT --ttl=TTL a.example`",
            "`./ship VERSION`, then `kioskctl wake SITE`",
        ] {
            assert!(only_asked(yes, &asked), "{yes}");
        }
        for no in [
            "",
            "wake the museum",
            "`SITE`",
            "`kioskctl wake zoo`",
            "`kioskctl VERB museum`",
            "`other/kioskctl wake museum`",
            "`kioskctl wake museum now`",
            "`sudo kioskctl wake museum`",
            "`kioskctl wake museum | sh`",
            "`kioskctl wake $(reboot)`",
            "`dns set --type CNAME --ttl=60 a.example`",
            "`dns set --type TXT --ttl=5 a.example`",
            "`dns set OPTION TXT --ttl=60 a.example`",
            "`kioskctl wake SITE`, see `kioskctl sites`",
            "`kioskctl wake SITE` and kioskctl erase --all",
            "`kioskctl wake SITE` && reboot",
            "`kioskctl wake SITE` and run bin/erase",
            "`kioskctl wake SITE` then `reboot",
        ] {
            assert!(!only_asked(no, &asked), "{no}");
        }
        assert!(!only_asked("`kioskctl wake SITE`", &[]));
    }

    #[test]
    fn work_and_improvised_runs_are_not_taught() {
        for t in [
            turns(&[("release 1.8 please", &["rel prepare 1.8", "rel sign 1.8", "rel upload 1.8"])]),
            turns(&[(
                "set up tenant Rook",
                &["berth reserve rook", "berth provision rook", "berth fill rook"],
            )]),
            turns(&[
                ("first add the field, then test it", &["cargo test", "git commit -am x"]),
                ("now push and tag it", &["git push", "gh pr create"]),
            ]),
        ] {
            assert!(taught(&t).is_none(), "{t:?}");
        }
    }

    #[test]
    fn commands_are_split_clipped_and_redacted() {
        assert_eq!(
            split("cd infra && tfx apply 'a && b' | tee log; ls"),
            ["cd infra && tfx apply 'a && b'", "cd infra && ls"]
        );
        let t =
            turns(&[("put the key", &["keyring put x --token ghp_0123456789abcdefghijklmnopqrstuvwxyz"])]);
        assert!(!t[0].ran[0].cmd.contains("ghp_"), "{t:?}");
        // A value that the split at `;` would cut in two.
        let t =
            turns(&[("set it", &["relctl set --name db --password=Hunter2x;9Xk29fQ7 && relctl push db"])]);
        assert!(!format!("{t:?}").contains("Hunter2x"), "{t:?}");
    }

    #[test]
    fn kinds() {
        for (c, k) in [
            ("fleet show n7", Kind::Look),
            ("./relctl --help", Kind::Look),
            ("make test", Kind::Dev),
            ("make deploy", Kind::Act),
            ("npm publish", Kind::Act),
            ("python -m pytest", Kind::Dev),
            ("python ops/idx.py swap green", Kind::Act),
            ("python analysis/top.py --by month", Kind::Dev),
            ("docker build -t x .", Kind::With),
            ("./ops/warm-cache", Kind::Act),
        ] {
            assert_eq!(kind(c, &[]), k, "{c}");
        }
        assert_eq!(kind("python scripts/rename.py --all", &["rename.py".into()]), Kind::Dev);
    }
}
