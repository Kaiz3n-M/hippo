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
pub fn stem(program: &str) -> String {
    let p = program.trim().trim_matches(['"', '\'']);
    let name = p.rsplit(['/', '\\']).next().unwrap_or_default().to_ascii_lowercase();
    name.strip_suffix(".exe").unwrap_or(&name).to_string()
}

/// Whether a program can be ours by its name, the old one included, or is this one, whatever
/// it is called.
fn is_hippo(program: &str) -> bool {
    [NAME, OLD_NAME].contains(&stem(program).as_str()) || is_me(program)
}

fn is_me(program: &str) -> bool {
    static ME: OnceLock<Option<String>> = OnceLock::new();
    let same = |p: &str| p.trim().trim_matches(['"', '\'']).replace('\\', "/");
    let me = ME.get_or_init(|| crate::setup::this_exe().ok().map(|p| same(&p.display().to_string())));
    me.as_deref() == Some(&same(program))
}

/// `hippo-mem`, or a release of it by name: `hippo-mem-0.32.2`, `hippo-mem@0.32`.
pub fn is_release(program: &str) -> bool {
    let name = stem(program);
    let digit = |r: &str| r.starts_with(|c: char| c.is_ascii_digit());
    name.strip_prefix(NAME).is_some_and(|r| {
        r.is_empty() || r.strip_prefix(['-', '@', 'v']).is_some_and(|r| digit(r.trim_start_matches('v')))
    })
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
        for c in ["/opt/bin/hippo-mem hook prompt", "\"C:/a b/hippo-mem.exe\" hook stop"] {
            assert!(is_our_hook(c) && !is_their_hook(c), "{c}");
        }
        for c in ["/opt/hippocampus/run hook prompt", "/x/hippo-memory hook prompt", "echo hippo", ""] {
            assert!(!is_our_hook(c) && !is_their_hook(c), "{c}");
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
