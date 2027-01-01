//! Which session a running server serves: the real program over stdio, with the
//! hooks Claude Code would run. Keyword search only, so it runs offline.

use serde_json::{Value, json};
use std::io::{BufRead, BufReader, Write};
use std::path::PathBuf;
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};

struct Scratch(PathBuf);

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

impl Scratch {
    fn new(name: &str) -> Self {
        let dir = std::env::temp_dir().join(format!("hippo-server-session-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        for d in ["shop/.git", "hippo"] {
            std::fs::create_dir_all(dir.join(d)).unwrap();
        }
        Scratch(dunce::canonicalize(dir).unwrap())
    }

    fn hippo(&self) -> Command {
        let mut c = Command::new(env!("CARGO_BIN_EXE_hippo-mem"));
        for (k, _) in std::env::vars_os() {
            let k2 = k.to_string_lossy();
            if k2.starts_with("HIPPO_") || k2.starts_with("CLAUDE") {
                c.env_remove(k);
            }
        }
        c.current_dir(self.0.join("shop"))
            .env("HOME", &self.0)
            .env("USERPROFILE", &self.0)
            .env("HIPPO_HOME", self.0.join("hippo"))
            .env("CLAUDE_CONFIG_DIR", self.0.join("claude"))
            .env("HIPPO_NO_MODEL", "1");
        c
    }

    /// The session-start hook of session `id` in Claude Code process `pid`, whose
    /// environment names `env`.
    fn hook(&self, id: &str, source: &str, pid: u32, env: &str) {
        let input = json!({"session_id": id, "source": source, "cwd": self.0.join("shop")});
        let mut child = self
            .hippo()
            .args(["hook", "session-start"])
            .env("CLAUDE_PID", pid.to_string())
            .env("CLAUDE_CODE_SESSION_ID", env)
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .spawn()
            .unwrap();
        child.stdin.take().unwrap().write_all(input.to_string().as_bytes()).unwrap();
        assert!(child.wait().unwrap().success());
    }

    fn starts(&self, id: &str, source: &str, pid: u32) {
        self.hook(id, source, pid, id);
    }

    fn serve(&self, spawned: &str, client: &str) -> Server {
        let mut child = self
            .hippo()
            .arg("serve")
            .env("CLAUDE_CODE_SESSION_ID", spawned)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .unwrap();
        let stdin = child.stdin.take().unwrap();
        let stdout = BufReader::new(child.stdout.take().unwrap());
        let mut s = Server { child, stdin, stdout, id: 0 };
        s.rpc(
            "initialize",
            json!({"protocolVersion": "2025-06-18", "capabilities": {},
                   "clientInfo": {"name": client, "version": "0"}}),
        );
        writeln!(s.stdin, "{}", json!({"jsonrpc": "2.0", "method": "notifications/initialized"})).unwrap();
        s
    }
}

struct Server {
    child: Child,
    stdin: ChildStdin,
    stdout: BufReader<ChildStdout>,
    id: u64,
}

impl Drop for Server {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

impl Server {
    fn rpc(&mut self, method: &str, params: Value) -> Value {
        self.id += 1;
        let msg = json!({"jsonrpc": "2.0", "id": self.id, "method": method, "params": params});
        writeln!(self.stdin, "{msg}").unwrap();
        let mut line = String::new();
        self.stdout.read_line(&mut line).unwrap();
        serde_json::from_str(&line).unwrap()
    }

    fn call(&mut self, name: &str, args: Value) -> String {
        let r = self.rpc("tools/call", json!({"name": name, "arguments": args}));
        r["result"]["content"][0]["text"].as_str().unwrap_or_default().to_string()
    }

    /// Keep `text` for the session only.
    fn keep(&mut self, text: &str) {
        let r = self.call("remember", json!({"text": text, "expires": "session"}));
        assert!(r.starts_with("saved #"), "{r}");
    }

    /// The session-only notes the server shows now.
    fn sees(&mut self) -> Vec<&'static str> {
        let list = self.call("list", json!({}));
        let found = self.call("recall", json!({"query": "quokka numbat wombat port"}));
        let see = |w: &&str| {
            assert_eq!(list.contains(*w), found.contains(*w), "{list}\n{found}");
            list.contains(*w)
        };
        ["quokka", "numbat", "wombat"].into_iter().filter(see).collect()
    }
}

/// Process ids of two Claude Code processes that are not this one.
const ONE: u32 = 4_000_001;
const TWO: u32 = 4_000_002;

#[test]
fn the_server_goes_with_its_claude_code_after_clear_and_resume() {
    let s = Scratch::new("clear");
    s.starts("a1", "startup", ONE);
    let mut one = s.serve("a1", "claude-code");
    one.keep("The quokka port is 8101 today");
    assert_eq!(one.sees(), ["quokka"]);

    // /clear: a new session, which has no note of the old one and keeps its own.
    s.starts("a2", "clear", ONE);
    assert_eq!(one.sees(), [""; 0]);
    one.keep("The numbat port is 8102 today");
    assert_eq!(one.sees(), ["numbat"]);

    // A second Claude Code in the project, with its own server: neither moves.
    s.starts("b1", "startup", TWO);
    let mut two = s.serve("b1", "claude-code");
    assert_eq!(two.sees(), [""; 0]);
    two.keep("The wombat port is 8103 today");
    assert_eq!(one.sees(), ["numbat"]);
    assert_eq!(two.sees(), ["wombat"]);
    // One clears; the other stays where it is.
    s.starts("b2", "clear", TWO);
    assert_eq!(one.sees(), ["numbat"]);
    assert_eq!(two.sees(), [""; 0]);

    // The second resumes the session the first left: the first does not follow it.
    s.starts("a1", "resume", TWO);
    assert_eq!(two.sees(), ["quokka"]);
    assert_eq!(one.sees(), ["numbat"]);
    // /resume in the first: back to the note of that session.
    s.starts("a1", "resume", ONE);
    assert_eq!(one.sees(), ["quokka"]);
}

#[test]
fn only_claude_codes_own_session_moves_a_server() {
    let s = Scratch::new("own");
    s.starts("a1", "startup", ONE);
    let mut claude = s.serve("a1", "claude-code");
    claude.keep("The quokka port is 8101 today");
    // A fork runs beside the session it came from.
    s.starts("f1", "fork", ONE);
    assert_eq!(claude.sees(), ["quokka"]);
    // Another agent started from Claude Code's shell has its variables.
    s.hook("x1", "clear", ONE, "a1");
    assert_eq!(claude.sees(), ["quokka"]);
    // And so may its server.
    s.starts("a2", "clear", ONE);
    let mut other = s.serve("a1", "codex");
    assert_eq!(other.sees(), [""; 0]);
    assert_eq!(claude.sees(), [""; 0]);
}

/// After `claude --continue` a server may get an id that no hook hears of. On Unix it
/// still knows its Claude Code, which is its parent: here this test.
#[cfg(unix)]
#[test]
fn a_server_given_an_unheard_id_goes_by_its_parent() {
    let s = Scratch::new("parent");
    let me = std::process::id();
    s.starts("a1", "resume", me);
    let mut one = s.serve("never-heard-of", "claude-code");
    one.keep("The quokka port is 8101 today");
    s.starts("a2", "clear", me);
    assert_eq!(one.sees(), [""; 0]);
    s.starts("a1", "resume", me);
    assert_eq!(one.sees(), ["quokka"]);
}
