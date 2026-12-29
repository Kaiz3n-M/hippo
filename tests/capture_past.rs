//! `hippo-mem capture past` from the outside: made-up transcripts in a scratch
//! CLAUDE_CONFIG_DIR, and a script in place of the model.
#![cfg(unix)]

use serde_json::json;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

struct Scratch(PathBuf);

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// Keeps what it is sent in `sent/N` and answers with the port it reads there.
/// The call after `die` says so ends hippo, as a crash would.
const MODEL: &str = r#"#!/bin/sh
d=$(dirname "$0")
n=$(ls "$d/sent" | wc -l | tr -d ' ')
cat > "$d/sent/$n"
if [ -f "$d/die" ] && [ "$n" = "$(cat "$d/die")" ]; then rm "$d/die"; kill -9 $PPID; exit 1; fi
p=$(sed -n '/<session/,$p' "$d/sent/$n" | sed -n 's/.*till listens on \([0-9]*\).*/\1/p' | head -1)
printf '%s\n' "{\"type\":\"result\",\"result\":\"{\\\"facts\\\":[{\\\"n\\\":1,\\\"quote\\\":\\\"till listens on $p\\\",\\\"text\\\":\\\"The till listens on port $p.\\\",\\\"about\\\":\\\"project\\\",\\\"kind\\\":\\\"fact\\\"}]}\",\"usage\":{}}"
"#;

impl Scratch {
    fn new(name: &str) -> Self {
        let dir = std::env::temp_dir().join(format!("hippo-cli-past-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        for d in ["shop/.git", "blog/.git", "claude/projects/p", "hippo", "sent"] {
            std::fs::create_dir_all(dir.join(d)).unwrap();
        }
        let dir = dunce::canonicalize(dir).unwrap();
        std::fs::write(dir.join("model"), MODEL).unwrap();
        std::fs::set_permissions(dir.join("model"), std::fs::Permissions::from_mode(0o755)).unwrap();
        Scratch(dir)
    }

    fn session(&self, id: &str, project: &str, day: &str, text: &str) {
        let l = json!({"type": "user", "sessionId": id, "cwd": self.0.join(project), "timestamp": format!("{day}T10:00:00.000Z"),
                       "message": {"role": "user", "content": text}});
        std::fs::write(self.0.join(format!("claude/projects/p/{id}.jsonl")), format!("{l}\n")).unwrap();
    }

    fn till(&self, id: &str, project: &str, day: &str, port: u32) {
        self.session(id, project, day, &format!("fix the export please, the till listens on {port} there"));
    }

    fn command(&self, program: &str, project: &str) -> Command {
        let mut c = Command::new(program);
        for (k, _) in std::env::vars_os() {
            let k = k.to_string_lossy().into_owned();
            if ["HIPPO_", "CLAUDE", "CODEX", "GEMINI", "CURSOR", "OPENCODE", "AI_AGENT"]
                .iter()
                .any(|p| k.starts_with(p))
            {
                c.env_remove(&k);
            }
        }
        c.current_dir(self.0.join(project))
            .env("HOME", &self.0)
            .env("USERPROFILE", &self.0)
            .env("HIPPO_HOME", self.0.join("hippo"))
            .env("CLAUDE_CONFIG_DIR", self.0.join("claude"))
            .env("HIPPO_LLM_COMMAND", self.0.join("model"))
            .env("HIPPO_NO_MODEL", "1");
        c
    }

    /// What it prints, and whether it went well. Started so that no agent is
    /// above it, as from a terminal of the user's own: the tests may run in one.
    fn run(&self, project: &str, args: &[&str]) -> (bool, String) {
        let (out, code) = (self.0.join("out"), self.0.join("code"));
        let _ = std::fs::remove_file(&code);
        let inner =
            r#"o=$1; c=$2; shift 2; "$@" > "$o" 2>&1 < /dev/null; echo $? > "$c.new"; mv "$c.new" "$c""#;
        let outer = r#"sh -c "$0" sh "$@" > /dev/null 2>&1 &"#;
        let mut c = self.command("sh", project);
        c.args(["-c", outer, inner]).arg(&out).arg(&code).arg(env!("CARGO_BIN_EXE_hippo-mem")).args(args);
        assert!(c.status().unwrap().success());
        for _ in 0..1200 {
            if let Ok(s) = std::fs::read_to_string(&code) {
                return (s.trim() == "0", std::fs::read_to_string(&out).unwrap());
            }
            std::thread::sleep(Duration::from_millis(50));
        }
        panic!("{args:?} did not end");
    }

    fn ok(&self, project: &str, args: &[&str]) -> String {
        let (ok, out) = self.run(project, args);
        assert!(ok, "{args:?}: {out}");
        out
    }

    /// What was sent, call by call.
    fn sent(&self) -> Vec<String> {
        let n = std::fs::read_dir(self.0.join("sent")).unwrap().count();
        (0..n).map(|i| std::fs::read_to_string(self.0.join(format!("sent/{i}"))).unwrap()).collect()
    }

    fn die_at(&self, call: usize) {
        std::fs::write(self.0.join("die"), call.to_string()).unwrap();
    }
}

fn has(s: &str, all: &[&str]) {
    all.iter().for_each(|x| assert!(s.contains(x), "no {x:?} in: {s}"));
}

#[test]
fn nothing_is_sent_before_a_yes_and_never_from_an_agents_shell() {
    let s = Scratch::new("ask");
    s.till("a", "shop", "2026-01-10", 8001);
    s.till("b", "shop", "2026-02-10", 8002);
    s.till("c", "blog", "2026-02-11", 8003);
    let out = s.ok("shop", &["capture", "past"]);
    has(
        &out,
        &[
            "To be read: 2 past sessions of shop, from 2026-01-10 to 2026-02-10",
            "2 calls",
            "$0.0",
            "counts against your plan",
        ],
    );
    has(&out, &["Nothing was sent. To go ahead: hippo-mem capture past --yes"]);
    has(&s.ok("shop", &["capture", "past", "--all-projects"]), &["3 past sessions of all projects"]);
    has(
        &s.ok("shop", &["capture", "past", "--since", "2026-02-01"]),
        &["1 past session of shop, of 2026-02-10"],
    );
    has(
        &s.ok("shop", &["capture", "past", "--limit", "1"]),
        &["1 past session of shop, of 2026-02-10", "1 more"],
    );
    assert!(!s.run("shop", &["capture", "past", "--since", "soon"]).0);
    // In an agent's shell, `--yes` is refused.
    let agent = |args: &[&str]| {
        let mut c = s.command(env!("CARGO_BIN_EXE_hippo-mem"), "shop");
        let o = c.env("CLAUDECODE", "1").args(args).output().unwrap();
        (o.status.success(), String::from_utf8_lossy(&[o.stdout, o.stderr].concat()).into_owned())
    };
    let (ok, out) = agent(&["capture", "past", "--yes"]);
    assert!(!ok);
    has(&out, &["only a person starts this", "Nothing was sent"]);
    let (ok, out) = agent(&["capture", "past"]);
    assert!(ok && !out.contains("--yes"), "{out}");
    has(&out, &["Nothing was sent. This shell is an agent's"]);
    assert!(s.sent().is_empty());
    assert!(!Path::new(&s.0.join("hippo/capture.json")).exists());
}

#[test]
fn it_reads_goes_on_after_a_crash_and_is_taken_back() {
    let s = Scratch::new("read");
    s.till("a", "shop", "2026-01-10", 8001);
    s.till("b", "shop", "2026-01-20", 8002);
    s.till("c", "blog", "2026-02-10", 8003);
    s.die_at(1);
    assert!(!s.run("shop", &["capture", "past", "--all-projects", "--yes"]).0);
    has(&s.ok("shop", &["capture", "status"]), &["Off.", "2 past sessions not read yet"]);
    // A run of the hooks' leaves them alone.
    s.ok("shop", &["--mode", "model", "--llm-stages", "capture", "capture", "run"]);
    assert_eq!(s.sent().len(), 2);
    let out = s.ok("shop", &["capture", "past", "--all-projects", "--yes"]);
    has(
        &out,
        &[
            "Still to be read since the last time: 2 past sessions",
            "1 of 2  2026-01-20  shop: 1 memory (reading 2)",
        ],
    );
    has(
        &out,
        &["2 of 2  2026-02-10  blog: 1 memory", "Read 2 of 2 sessions in 2 model calls: 2 memories saved"],
    );
    has(&out, &["hippo-mem list", "hippo-mem ui", "hippo-mem capture past --undo"]);
    let sent = s.sent();
    assert_eq!(sent.len(), 4);
    let read = |i: usize, port: &str| sent[i].split("<session").nth(1).unwrap().contains(port);
    assert!(read(0, "8001") && read(1, "8002") && read(2, "8002") && read(3, "8003"));
    has(&s.ok("shop", &["list"]), &["8001", "8002"]);
    has(&s.ok("blog", &["list"]), &["8003", "2026-02-10"]);
    has(
        &s.ok("shop", &["capture", "past", "--all-projects", "--yes"]),
        &["There are no past sessions here that hippo has not read"],
    );
    assert_eq!(s.sent().len(), 4);
    has(&s.ok("shop", &["capture", "undo", "2"]), &["Took back reading 2: 1 memory is"]);
    has(&s.ok("shop", &["capture", "past", "--undo"]), &["from 2 sessions. Memories gone: 2"]);
    assert!(!s.ok("shop", &["list"]).contains("800") && !s.ok("blog", &["list"]).contains("800"));
}

#[test]
fn ignored_and_paused_projects_and_the_days_calls_are_kept_to() {
    let s = Scratch::new("kept");
    s.till("a", "shop", "2026-01-10", 8001);
    s.till("b", "shop", "2026-01-20", 8002);
    s.till("c", "blog", "2026-02-10", 8003);
    s.session("d", "gone", "2026-02-10", "a folder that is no longer there, and what was said in it");
    s.ok("blog", &["sessions", "ignore"]);
    has(
        &s.ok("shop", &["capture", "past", "--all-projects"]),
        &["2 past sessions of all projects", "1 that ran in a folder that is gone"],
    );
    s.ok("shop", &["pause"]);
    assert!(!s.run("shop", &["capture", "past", "--yes"]).0);
    s.ok("shop", &["resume"]);
    // As if it had been paused while the first was said.
    let db = rusqlite::Connection::open(s.0.join("hippo/memory.db")).unwrap();
    let day = |n: i64| n * 86_400; // 2026-01-10 is day 20463.
    assert_eq!(
        db.execute("UPDATE paused SET since = ?1, until = ?2", [day(20_463), day(20_464)]).unwrap(),
        1
    );
    has(&s.ok("shop", &["capture", "past"]), &["1 past session of shop, of 2026-01-20"]);
    s.till("a", "shop", "2026-01-12", 8001);
    let out = s.ok("shop", &["--llm-max-calls", "1", "capture", "past", "--yes"]);
    has(
        &out,
        &[
            "1 of today's calls are left",
            "Read 1 of 2 sessions",
            "Stopped: the 1 model calls of today",
            "1 left. To go on",
        ],
    );
    assert_eq!(s.sent().len(), 1);
}
