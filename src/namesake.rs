//! This tool was called `hippo` up to 0.25, a command name another tool also
//! installs (the npm package hippo-memory). Telling its entries in agent
//! configs from ours, old and new, and answering its hooks when they reach
//! this binary through an old `hippo`.

use serde_json::Value;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

/// The command, and the name setup gives our MCP server.
pub const NAME: &str = "hippo-mem";
/// What setup called our server up to 0.25, and, where another tool had that
/// name, `hippo-mcp`, `hippo-mcp-2`, ….
pub const OLD_NAME: &str = "hippo";
pub const OLD_OTHER_NAME: &str = "hippo-mcp";

/// A name setup gives our MCP server, now or in an earlier version. Never by
/// prefix alone: hippo-memory calls its own server `hippo-memory`.
pub fn is_our_name(name: &str) -> bool {
    let numbered = |base: &str| {
        name.strip_prefix(base).is_some_and(|rest| {
            rest.is_empty()
                || rest
                    .strip_prefix('-')
                    .is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
        })
    };
    name == OLD_NAME || numbered(NAME) || numbered(OLD_OTHER_NAME)
}

/// Whether one of our names is of now, not of a version before 0.26.
pub fn is_new_name(name: &str) -> bool {
    is_our_name(name) && name.starts_with(NAME)
}

/// Our hook events, as they appear in `hippo hook <event>`.
const EVENTS: [&str; 7] =
    ["session-start", "prompt", "stop", "pre-compact", "pre-tool", "post-tool", "session-end"];

/// The file name of a program as a config names it, without `.exe`.
fn stem(program: &str) -> String {
    let p = program.trim().trim_matches(['"', '\'']);
    let name = p.rsplit(['/', '\\']).next().unwrap_or_default().to_ascii_lowercase();
    name.strip_suffix(".exe").unwrap_or(&name).to_string()
}

/// Whether a program can be ours by its name, the old one or a version included
/// (`hippo-mem-0.33.0`), or is this one, whatever it is called.
fn is_hippo(program: &str) -> bool {
    let stem = stem(program);
    stem == OLD_NAME || is_release(&stem) || is_me(program)
}

/// `hippo-mem`, or one version of it.
fn is_release(stem: &str) -> bool {
    let version = |v: &str| {
        let v = v.strip_prefix('v').unwrap_or(v);
        v.starts_with(|c: char| c.is_ascii_digit()) && v.bytes().all(|b| b.is_ascii_digit() || b == b'.')
    };
    stem.strip_prefix(NAME).is_some_and(|r| r.is_empty() || r.strip_prefix('-').is_some_and(version))
}

/// Whether `after`, which follows the word `hippo-mem`, makes another name of it: `hippo-memory`,
/// `hippo-mem-proxy`. A version and a tool (`mcp__hippo-mem__recall`) do not.
pub fn goes_on(after: &str) -> bool {
    let mut c = after.chars();
    match (c.next(), c.next()) {
        (Some('-'), Some(n)) => {
            n.is_alphabetic() && !(n == 'v' && c.next().is_some_and(|c| c.is_ascii_digit()))
        }
        (Some('_'), n) => n != Some('_'),
        (Some(n), _) => n.is_alphanumeric(),
        _ => false,
    }
}

fn is_me(program: &str) -> bool {
    static ME: OnceLock<Option<String>> = OnceLock::new();
    let same = |p: &str| p.trim().trim_matches(['"', '\'']).replace('\\', "/");
    let me = ME.get_or_init(|| crate::setup::this_exe().ok().map(|p| same(&p.display().to_string())));
    me.as_deref() == Some(&same(program))
}

/// Whether `word` names us as what is run: also as a package, or a script by our name.
fn is_run(word: &str) -> bool {
    let name = stem(word);
    let name = name.split_once('@').map_or(name.as_str(), |(n, _)| n);
    let script = [".sh", ".cmd", ".bat", ".ps1"].iter().find_map(|e| name.strip_suffix(e));
    let named = |s: &str| s.strip_suffix(NAME).is_some_and(|r| !r.ends_with(char::is_alphanumeric));
    is_release(name) || script.is_some_and(named)
}

/// Programs that run what comes after them.
const RUNNERS: [&str; 34] = [
    "env",
    "exec",
    "sh",
    "bash",
    "zsh",
    "dash",
    "fish",
    "cmd",
    "powershell",
    "pwsh",
    "wsl",
    "npx",
    "bunx",
    "uvx",
    "pnpx",
    "pnpm",
    "npm",
    "yarn",
    "bun",
    "dlx",
    "x",
    "run",
    "uv",
    "sudo",
    "doas",
    "nice",
    "nohup",
    "time",
    "command",
    "caffeinate",
    "arch",
    "start",
    "docker",
    "podman",
];

fn is_runner(word: &str) -> bool {
    let name = stem(word);
    RUNNERS.contains(&name.strip_suffix(".cmd").unwrap_or(&name))
}

/// `line` as a shell reads it, roughly: what is in quotes is one word, `;`, `&` and `|` are words.
fn words(line: &str) -> Vec<String> {
    let (mut out, mut word, mut quote) = (Vec::new(), String::new(), None);
    let mut rest = line.chars().peekable();
    while let Some(c) = rest.next() {
        match c {
            _ if quote == Some(c) => quote = None,
            '"' | '\'' if quote.is_none() => quote = Some(c),
            '\\' if quote.is_none() && rest.peek() == Some(&' ') => word.extend(rest.next()),
            ' ' | '\t' | '\n' | ';' | '&' | '|' if quote.is_none() => {
                out.push(std::mem::take(&mut word));
                if !c.is_whitespace() {
                    out.push(c.to_string());
                }
            }
            c => word.push(c),
        }
    }
    out.push(word);
    out.retain(|w| !w.is_empty());
    out
}

/// A path from the root on, of a home or this folder.
fn is_rooted(w: &str) -> bool {
    w.starts_with(['/', '\\', '~', '$', '.', '%']) || w.get(1..2) == Some(":")
}

/// Whether `command` is a line for a shell and not one path that has spaces.
fn is_line(command: &str) -> bool {
    let end = command.split_whitespace().last().unwrap_or_default();
    let path = !command.contains(['"', '\'']) && end.contains(['/', '\\']) && !is_rooted(end);
    command.contains(char::is_whitespace) && !path && !Path::new(command).is_file()
}

/// Whether `command` with `args` runs hippo-mem: itself, by a shell or by a package runner. One of
/// the arguments of another program is only a folder that is called so, unless it is told to serve.
fn runs(command: &str, args: &[&str]) -> bool {
    let told = |w: &String| w == "serve" || w == "hook";
    let line = is_line(command);
    if !line && is_run(command) {
        return true;
    }
    let mut said = if line { words(command) } else { vec![command.to_string()] };
    said.extend(args.iter().map(|a| a.to_string()));
    // `sh -c '…'`: a line of its own.
    let mut all: Vec<String> = Vec::new();
    for w in said {
        if all.iter().any(|c| is_runner(c)) && is_line(&w) {
            all.push(";".into());
            all.extend(words(&w));
        } else {
            all.push(w);
        }
    }
    all.split(|w| [";", "&", "|"].contains(&w.as_str())).any(|part| {
        let skipped = |w: &&String| {
            w.starts_with('-')
                || w.contains('=')
                || w.len() == 2 && w.starts_with('/')
                || w.bytes().all(|b| b.is_ascii_digit())
                || is_runner(w)
        };
        let from = part.iter().take_while(skipped).count();
        let image = part.iter().any(|w| ["docker", "podman"].contains(&stem(w).as_str()));
        let by_itself = part.get(from).is_some_and(|w| is_run(w)) && part[from..].iter().any(told);
        by_itself
            || (1..part.len()).any(|i| {
                let w = &part[i - 1];
                let value = i > 1 && part[i - 2].starts_with('-') && part[i - 2] != "--";
                let program = match w.contains(['/', '\\']) {
                    true => Path::new(w).is_file() || image && !is_rooted(w),
                    false => !value,
                };
                told(&part[i]) && is_run(w) && program
            })
    })
}

/// The texts by which an entry of an agent's settings, a server or a hook, runs a program, each
/// with whether that is hippo-mem.
pub fn programs(entry: &Value) -> Vec<(String, bool)> {
    let list = |v: &Value| -> Vec<String> {
        v.as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_string).collect()
    };
    let mut out = Vec::new();
    // OpenCode names program and arguments in one list, Zed the program as `path`.
    for key in ["command", "path", "bash", "powershell"] {
        let mut all = list(&entry[key]);
        all.extend(entry[key].as_str().map(str::to_string));
        if all.is_empty() || key == "path" && entry["args"].is_null() {
            continue;
        }
        all.extend(list(&entry["args"]));
        let args: Vec<&str> = all[1..].iter().map(String::as_str).collect();
        let ours = runs(&all[0], &args);
        out.extend(all.into_iter().map(|w| (w, ours)));
    }
    out
}

pub fn runs_us(entry: &Value) -> bool {
    programs(entry).iter().any(|p| p.1)
}

/// A hook command our setup wrote, by any version from any path:
/// `<path to hippo> hook <one of our events> …`.
pub fn is_our_hook(command: &str) -> bool {
    command.rsplit_once(" hook ").is_some_and(|(program, rest)| {
        is_hippo(program) && rest.split_whitespace().next().is_some_and(|e| EVENTS.contains(&e))
    })
}

/// A hook command that runs some other tool's `hippo`: the word is the
/// program (`hippo context …`), and the rest is not ours.
fn is_their_hook(command: &str) -> bool {
    let first = command.split_whitespace().next().unwrap_or_default();
    stem(first) == OLD_NAME && !is_our_hook(command)
}

/// An MCP server entry that runs `hippo serve`.
pub fn is_our_server(command: Option<&str>, args: &[&str]) -> bool {
    command.is_some_and(is_hippo) && args.contains(&"serve")
}

pub fn is_our_server_json(entry: &Value) -> bool {
    fn strings(v: &Value) -> impl Iterator<Item = &str> {
        v.as_array().into_iter().flatten().filter_map(Value::as_str)
    }
    // OpenCode names program and arguments in one list.
    let mut command = strings(&entry["command"]);
    let program = entry["command"].as_str().or_else(|| command.next());
    let args: Vec<&str> = command.chain(strings(&entry["args"])).collect();
    is_our_server(program, &args)
}

/// The commands under `hooks` in an agent's config that run another tool's
/// `hippo`, whatever the agent's layout.
pub fn their_hooks(config: &Value) -> Vec<String> {
    fn walk(v: &Value, out: &mut Vec<String>) {
        match v {
            Value::Object(m) => {
                for (k, v) in m {
                    match v.as_str() {
                        Some(c) if ["command", "bash", "powershell"].contains(&k.as_str()) => {
                            if is_their_hook(c) && !out.iter().any(|o| o == c) {
                                out.push(c.to_string());
                            }
                        }
                        _ => walk(v, out),
                    }
                }
            }
            Value::Array(a) => a.iter().for_each(|v| walk(v, out)),
            _ => {}
        }
    }
    let mut out = Vec::new();
    walk(&config["hooks"], &mut out);
    out
}

/// What to do with a command line clap refused.
pub struct Refusal {
    pub code: i32,
    /// One line for stderr; None: clap's own message.
    pub line: Option<String>,
}

/// Agents read exit code 2 from a hook as "block this": Claude Code, Codex
/// and Gemini CLI then drop the user's prompt. Any other failure is reported
/// and the prompt goes on. So 2, the usual code for a mistyped command, is
/// kept for a person at a terminal: agents give a hook its input on stdin
/// through a pipe, never a terminal. `args` are those after the program;
/// `unknown`: clap knows no such command.
pub fn refuse(args: &[String], unknown: bool, terminal: bool) -> Refusal {
    // Another tool has a `hippo capture --stdin` for its hooks. Ours names what
    // to do, and what it can read never comes here.
    let theirs = |w: Option<&String>| w.is_none_or(|w| w.starts_with('-'));
    let unknown = unknown || args.first().is_some_and(|a| a == "capture") && theirs(args.get(1));
    let mut from_hook = args.iter().skip_while(|a| *a != "hook");
    let hook = !unknown && from_hook.next().is_some();
    let foreign = unknown || hook && from_hook.next().is_some_and(|e| !EVENTS.contains(&e.as_str()));
    let code = if terminal && !hook { 2 } else { 1 };
    if terminal || !foreign {
        return Refusal { code, line: None };
    }
    // Only the command: what follows can hold the user's words.
    let said = args.iter().take(if hook { 2 } else { 1 }).map(String::as_str).collect::<Vec<_>>().join(" ");
    let said: String = said.chars().filter(|c| !c.is_control()).take(60).collect();
    Refusal {
        code,
        line: Some(format!(
            "hippo-mem: no command `{said}` here. This is hippo-mem (github.com/Kaiz3n-M/hippo-mem), once \
             called hippo; if a hook or agent config ran it as `hippo`, another tool of that name probably \
             wrote that. `hippo-mem doctor` says what to do."
        )),
    }
}

/// A `hippo` on PATH that is not this binary.
pub struct OnPath {
    pub path: PathBuf,
    /// It comes before any link called `hippo` to this binary.
    pub first: bool,
    /// A script or npm shim: not a copy of ours, which is a compiled binary.
    pub script: bool,
}

/// Every other `hippo` on PATH, in order. Nothing is run to find out what it is.
pub fn on_path(ours: &Path) -> Vec<OnPath> {
    // Only a file called `hippo`: the name both tools had.
    let names: &[&str] = if cfg!(windows) { &["hippo.exe", "hippo.cmd", "hippo.bat"] } else { &["hippo"] };
    let mut seen_ours = false;
    let mut out: Vec<OnPath> = Vec::new();
    let mut real_seen = Vec::new();
    for dir in std::env::split_paths(&std::env::var_os("PATH").unwrap_or_default()) {
        for name in names {
            let path = dir.join(name);
            let Ok(real) = dunce::canonicalize(&path) else { continue };
            if !real.is_file() || real_seen.contains(&real) {
                continue;
            }
            real_seen.push(real.clone());
            if real == ours {
                seen_ours = true;
                continue;
            }
            let script = !name.ends_with(".exe") && (name.contains('.') || starts_with_shebang(&real));
            out.push(OnPath { path, first: !seen_ours, script });
        }
    }
    out
}

fn starts_with_shebang(p: &Path) -> bool {
    use std::io::Read;
    let mut b = [0u8; 2];
    std::fs::File::open(p).and_then(|mut f| f.read_exact(&mut b)).is_ok() && &b == b"#!"
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn our_hooks_are_known_by_their_content() {
        for c in [
            "/opt/bin/hippo hook prompt",
            "\"/Users/John Smith/bin/hippo\" hook session-start --format copilot",
            r"'/home/o'\''brien/$x/hippo' hook stop",
            "C:/Users/ci/bin/hippo.exe hook pre-compact",
            "hippo hook prompt",
            "HIPPO_HOME=/data /opt/hippo hook prompt 2>/dev/null",
        ] {
            assert!(is_our_hook(c) && !is_their_hook(c), "{c}");
        }
        for c in [
            "hippo context --pinned-only",
            "hippo hook install codex",
            "hippo pre-compact --log-file \"/a/hippo hook/x\"",
        ] {
            assert!(!is_our_hook(c) && is_their_hook(c), "{c}");
        }
        for c in [
            "/opt/bin/hippo-mem hook prompt",
            "\"/a b/hippo-mem-0.33.0.exe\" hook stop",
            "\"C:/a b/hippo-mem.exe\" hook stop",
        ] {
            assert!(is_our_hook(c) && !is_their_hook(c), "{c}");
        }
        for c in [
            "/opt/hippocampus/run hook prompt",
            "/x/hippo-memory hook prompt",
            "/x/hippo-mem-proxy hook stop",
            "echo hippo",
            "",
        ] {
            assert!(!is_our_hook(c) && !is_their_hook(c), "{c}");
        }
    }

    #[test]
    fn what_runs_us_is_told_from_a_folder_called_so() {
        let of = |c: &str, a: &[&str]| runs_us(&json!({"command": c, "args": a}));
        for (c, a) in [
            ("/gone dir/hippo-mem", &["-n", "x", "serve"][..]),
            ("C:\\Program Files\\hippo-mem.exe", &["-n", "x", "serve"]),
            ("env", &["A=1", "/gone/hippo-mem", "serve"]),
            ("sh", &["-c", "exec /gone/hippo-mem serve"]),
            ("/bin/sh", &["-c", "cd /x && exec '/gone dir/hippo-mem' --db y serve"]),
            ("npx", &["-y", "hippo-mem@latest", "serve"]),
            ("npx.cmd", &["-y", "hippo-mem", "--db", "/x/y.db", "serve"]),
            ("cmd", &["/c", "npx", "hippo-mem@0.33", "serve"]),
            ("mcp-proxy", &["--", "hippo-mem", "serve"]),
            ("docker", &["run", "-i", "ghcr.io/x/hippo-mem", "serve"]),
            ("/x/hippo-mem-0.33.0.exe", &["serve"]),
            ("~/bin/start-hippo-mem.sh", &[]),
            ("A=1 /gone/hippo-mem hook stop", &[]),
            ("npx -y hippo-mem serve", &[]),
            ("sh -c 'hippo-mem hook session-start'", &[]),
            ("A=1 bash -lc \"cd /x; '/gone dir/hippo-mem' hook stop\"", &[]),
        ] {
            assert!(of(c, a), "{c} {a:?}");
        }
        for (c, a) in [
            ("npx", &["-y", "fs", "/gone/hippo-mem", "/x"][..]),
            ("npx", &["-y", "fs", "/gone/hippo-mem", "serve"]),
            ("mkdocs", &["-C", "hippo-mem", "serve"]),
            ("mkdocs", &["-C", "/gone/hippo-mem", "serve"]),
            ("/usr/bin/fs /gone/hippo-mem", &[]),
            ("sh", &["-c", "cd /gone/hippo-mem && npm run serve"]),
            ("cargo", &["run", "--manifest-path", "/gone/hippo-mem/Cargo.toml"]),
            ("/x/hippo-membrane", &["serve"]),
            ("/x/hippo-mem-proxy", &["serve"]),
            ("npx", &["hippo-mem-proxy", "serve"]),
            ("npx", &["-y", "hippo-memory", "serve"]),
        ] {
            assert!(!of(c, a), "{c} {a:?}");
        }
        assert!(runs_us(&json!({"command": ["npx", "-y", "hippo-mem", "serve"]})));
        assert!(runs_us(&json!({"path": "/gone dir/hippo-mem", "args": ["serve"]})));
        for (after, other) in [
            ("ory", true),
            ("brane", true),
            ("-proxy", true),
            ("_x", true),
            ("-0.33.0", false),
            ("-2", false),
            ("__recall", false),
            ("@latest", false),
            (".exe", false),
            ("\"", false),
            ("", false),
            ("-v1", false),
        ] {
            assert_eq!(goes_on(after), other, "{after}");
        }
    }

    #[test]
    fn hippo_memorys_server_name_is_not_ours() {
        for n in ["hippo", "hippo-mcp", "hippo-mcp-2", "hippo-mem", "hippo-mem-3"] {
            assert!(is_our_name(n), "{n}");
        }
        for n in ["hippo-memory", "hippo-mem-", "hippo-mem-x", "hippo-2", "hippocampus", ""] {
            assert!(!is_our_name(n), "{n}");
        }
    }

    #[test]
    fn our_server_is_the_one_that_serves() {
        let ours = |v: Value| is_our_server_json(&v);
        assert!(ours(json!({"command": "/opt/bin/hippo", "args": ["serve"]})));
        assert!(ours(
            json!({"command": r"C:\bin\hippo.exe", "args": ["--namespace", "x", "serve"], "env": {}})
        ));
        assert!(!ours(json!({"command": "hippo", "args": ["mcp"]})));
        assert!(!ours(json!({"command": "npx", "args": ["-y", "hippo-memory", "mcp"]})));
        assert!(!ours(json!({"url": "http://127.0.0.1:1/mcp"})));
        assert!(!ours(json!("hippo")));
    }

    #[test]
    fn only_a_person_at_a_terminal_gets_exit_2() {
        let r = |line: &str, terminal| {
            let args: Vec<String> = line.split_whitespace().map(String::from).collect();
            let unknown = !args.is_empty() && !["recall", "hook", "capture"].contains(&args[0].as_str());
            let r = refuse(&args, unknown, terminal);
            (r.code, r.line.is_some())
        };
        assert_eq!(r("recal x", true), (2, false));
        assert_eq!(r("recall --bogus", true), (2, false));
        assert_eq!(r("recall --bogus", false), (1, false));
        assert_eq!(r("", false), (1, false));
        assert_eq!(r("context --auto", false), (1, true));
        assert_eq!(r("capture --stdin", false), (1, true));
        assert_eq!(r("hook install codex", false), (1, true));
        assert_eq!(r("hook prompt --format later", true), (1, false));
        // A value never makes the line two lines.
        let args = ["con\ntext".to_string()];
        assert!(!refuse(&args, true, false).line.unwrap().contains('\n'));
    }
}
