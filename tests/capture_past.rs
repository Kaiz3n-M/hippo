//! `hippo-mem capture past` from the outside: made-up transcripts in a scratch
//! CLAUDE_CONFIG_DIR, and a script in place of the model.
#![cfg(unix)]

mod common;

use common::by_a_person;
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
/// The memory that `replaces` names is given as what that stands in for.
/// The call after `die` says so ends hippo, as a crash would.
const MODEL: &str = r#"#!/bin/sh
d=$(dirname "$0")
n=$(ls "$d/sent" | wc -l | tr -d ' ')
cat > "$d/sent/$n"
if [ -f "$d/die" ] && [ "$n" = "$(cat "$d/die")" ]; then rm "$d/die"; kill -9 $PPID; exit 1; fi
p=$(sed -n '/<session/,$p' "$d/sent/$n" | sed -n 's/.*till listens on \([0-9]*\).*/\1/p' | head -1)
r=$(cat "$d/replaces" 2>/dev/null || echo null)
printf '%s\n' "{\"type\":\"result\",\"result\":\"{\\\"facts\\\":[{\\\"n\\\":1,\\\"quote\\\":\\\"till listens on $p\\\",\\\"text\\\":\\\"The till listens on port $p.\\\",\\\"about\\\":\\\"project\\\",\\\"kind\\\":\\\"fact\\\",\\\"replaces\\\":$r}]}\",\"usage\":{}}"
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
        by_a_person(&mut c, &self.0);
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
fn a_teammates_value_that_it_replaced_is_back_for_the_team() {
    for undo in [["capture", "past", "--undo"], ["capture", "undo", "1"]] {
        let s = Scratch::new(&format!("team-{}", undo[1]));
        std::fs::create_dir(s.0.join("shop/.hippo")).unwrap();
        let file = s.0.join("shop/.hippo/memories.jsonl");
        let line =
            json!({"id": "695aff00-303eac807c03", "at": 1767571200, "text": "The till listens on port 7000"});
        std::fs::write(&file, format!("{line}\n")).unwrap();
        s.ok("shop", &["team", "init"]);
        s.ok("shop", &["team", "sync"]);
        has(&s.ok("shop", &["list"]), &["#1", "7000"]);
        std::fs::write(s.0.join("replaces"), "1").unwrap();
        s.till("a", "shop", "2026-03-03", 8003);
        s.ok("shop", &["capture", "past", "--yes"]);
        s.ok("shop", &["team", "sync"]);
        let live = || {
            let f = std::fs::read_to_string(&file).unwrap();
            let lines = f.lines().filter_map(|l| serde_json::from_str::<serde_json::Value>(l).ok());
            let live = lines.filter(|l| l["superseded_by"].is_null() && l["deleted"].is_null());
            live.map(|l| l["text"].as_str().unwrap().to_string()).collect::<Vec<_>>()
        };
        assert_eq!(live(), ["The till listens on port 8003."]);
        has(&s.ok("shop", &undo), &["olds again", "#1 The till listens on port 7000"]);
        assert_eq!(live(), ["The till listens on port 7000"]);
        let list = s.ok("shop", &["list"]);
        assert!(list.contains("7000") && !list.contains("8003"), "{list}");
    }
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

#[test]
fn it_says_how_much_the_never_save_list_leaves_out() {
    let s = Scratch::new("never");
    has(&s.ok("shop", &["never", "customer"]), &["leaves out each message that names it", "capture status"]);
    s.session("a", "shop", "2026-01-10", "the customer pays by card, and wants a receipt for it");
    // Of what is left out not even the time is read: the file has it.
    let day_ago = std::time::SystemTime::now() - Duration::from_secs(86_400);
    let f = std::fs::File::options().append(true).open(s.0.join("claude/projects/p/a.jsonl")).unwrap();
    f.set_modified(day_ago).unwrap();
    has(
        &s.ok("shop", &["capture", "past"]),
        &["1 past session of which your never-save list leaves nothing", "no other past sessions"],
    );
    s.till("b", "shop", "2026-01-20", 8002);
    let f = s.0.join("claude/projects/p/b.jsonl");
    let one = std::fs::read_to_string(&f).unwrap();
    let two = one.replace("fix the export please", "each customer gets a receipt by mail from now on");
    std::fs::write(&f, format!("{two}{one}")).unwrap();
    let out = s.ok("shop", &["capture", "past", "--yes"]);
    has(&out, &["1 message is left out, as it names a word on your never-save list"]);
    assert!(!s.sent().concat().contains("customer gets"));
    has(
        &s.ok("shop", &["capture", "status"]),
        &["Of your 2 messages in the session read last, 1 was left out", "1 word on your"],
    );
}

/// `capture on` that could not put its hook in had switched it on all the same: the hooks that
/// were there went on to start the model after an error.
#[test]
fn capture_on_changes_nothing_where_its_hook_has_no_place() {
    let s = Scratch::new("on");
    let (settings, choice) = (s.0.join("claude/settings.json"), s.0.join("hippo/capture.json"));
    let ours = |arg: &str| json!([{"hooks": [{"type": "command", "command": format!("{} hook {arg}", env!("CARGO_BIN_EXE_hippo-mem"))}]}]);
    let good = json!({"model": "x", "hooks": {"SessionStart": ours("session-start"), "PreCompact": ours("pre-compact")}});
    let mut wrong = good.clone();
    wrong["hooks"]["SessionEnd"] = json!("x");
    let hook = |event: &str, id: &str| {
        let mut c = s.command(env!("CARGO_BIN_EXE_hippo-mem"), "shop");
        c.args(["hook", event]).stdin(std::process::Stdio::piped()).stdout(std::process::Stdio::null());
        let mut c = c.spawn().unwrap();
        let input = json!({"session_id": id, "cwd": s.0.join("shop"), "source": "startup",
            "transcript_path": s.0.join(format!("claude/projects/p/{id}.jsonl"))});
        std::io::Write::write_all(&mut c.stdin.take().unwrap(), input.to_string().as_bytes()).unwrap();
        assert!(c.wait().unwrap().success());
    };
    let calls = |least: usize| {
        for _ in 0..if least == 0 { 30 } else { 400 } {
            std::thread::sleep(Duration::from_millis(50));
            if least > 0 && s.sent().len() >= least {
                break;
            }
        }
        s.sent().len()
    };
    // A session as Claude Code runs it: noted at its start, then something is said in it.
    let talk = |id: &str| {
        let file = s.0.join(format!("claude/projects/p/{id}.jsonl"));
        s.session(id, "shop", "2099-01-01", "hello");
        hook("session-start", id);
        let before = std::fs::read_to_string(&file).unwrap();
        s.till(id, "shop", "2099-01-01", 4141);
        let said = std::fs::read_to_string(&file).unwrap();
        std::fs::write(&file, before + &said).unwrap();
        hook("pre-compact", id);
    };
    for (text, why) in
        [(wrong.to_string(), "`hooks.SessionEnd` is not a list"), ("{".into(), "is not valid JSON")]
    {
        std::fs::write(&settings, &text).unwrap();
        let (ok, said) = s.run("shop", &["capture", "on"]);
        talk("aaaa");
        hook("session-start", "bbbb");
        assert_eq!(calls(0), 0, "a model was started");
        assert!(!ok && said.contains(why) && said.contains(&settings.display().to_string()), "{said}");
        assert!(said.contains("Capture stays off") && !said.contains("What is sent"), "{said}");
        assert!(!choice.exists(), "{said}");
        assert_eq!(std::fs::read_to_string(&settings).unwrap(), text);
    }
    // A settings file that can't be written: nothing is switched on either.
    std::fs::write(&settings, good.to_string()).unwrap();
    let dir = settings.parent().unwrap();
    std::fs::set_permissions(dir, std::fs::Permissions::from_mode(0o555)).unwrap();
    let (ok, said) = s.run("shop", &["capture", "on"]);
    std::fs::set_permissions(dir, std::fs::Permissions::from_mode(0o755)).unwrap();
    assert!(!ok && said.contains("Capture stays off") && !choice.exists(), "{said}");
    // Mended: one hook, and the model is called.
    let read = || -> serde_json::Value {
        serde_json::from_str(&std::fs::read_to_string(&settings).unwrap()).unwrap()
    };
    for _ in 0..2 {
        let said = s.ok("shop", &["--llm-model", "sonnet", "capture", "on"]);
        assert!(said.contains("What is sent") && choice.exists(), "{said}");
        assert_eq!(read()["hooks"]["SessionEnd"].as_array().unwrap().len(), 1);
        assert_eq!(read()["hooks"]["SessionEnd"].to_string().matches("hook session-end").count(), 1);
    }
    assert!(!s.ok("shop", &["capture", "status"]).contains("end of a session"));
    talk("cccc");
    assert!(calls(1) >= 1, "with capture on the hook starts it");
    // On before: it stays as it was, and that is said. `status` names the missing hook.
    let before = std::fs::read_to_string(&choice).unwrap();
    std::fs::write(&settings, wrong.to_string()).unwrap();
    let (ok, said) = s.run("shop", &["--llm-model", "opus", "capture", "on"]);
    assert!(!ok && said.contains("stays on as it was") && said.contains("hippo-mem capture off"), "{said}");
    assert_eq!(std::fs::read_to_string(&choice).unwrap(), before);
    let said = s.ok("shop", &["capture", "status"]);
    assert!(said.contains("end of a session") && said.contains("`hooks.SessionEnd` is not a list"), "{said}");
    std::fs::write(&settings, good.to_string()).unwrap();
    let said = s.ok("shop", &["capture", "status"]);
    assert!(said.contains("end of a session") && said.contains("hippo-mem setup claude-code"), "{said}");
    s.ok("shop", &["capture", "on"]);
    s.ok("shop", &["capture", "off"]);
    assert!(!choice.exists());
    assert_eq!(read(), good);
    // Off is off where the settings can't be read, and that is said before the error.
    s.ok("shop", &["capture", "on"]);
    std::fs::write(&settings, "{").unwrap();
    let (ok, said) = s.run("shop", &["capture", "off"]);
    assert!(
        !ok && said.contains("Off: no session is read any more") && said.contains("not valid JSON"),
        "{said}"
    );
    assert!(!choice.exists());
    // Named by the environment too, it is not off: no sentence says so.
    let named = ["--mode", "model", "--llm-stages", "capture", "capture", "off"];
    let (ok, said) = s.run("shop", &named);
    assert!(!ok && said.contains("sessions are still read wherever HIPPO_LLM_STAGES names"), "{said}");
    assert!(!said.contains("Off") && !said.contains("is off") && !said.contains("any more"), "{said}");
    // A damaged choice: nothing is read, and `doctor` and `status` say the same.
    std::fs::write(&settings, good.to_string()).unwrap();
    std::fs::write(&choice, "{").unwrap();
    let said = s.ok("shop", &["capture", "status"]);
    let why =
        said.lines().find(|l| l.contains("capture.json is damaged")).unwrap_or_else(|| panic!("{said}"));
    assert!(why.starts_with("Off: ") && why.contains("no session is read"), "{said}");
    let said = s.run("shop", &["doctor"]).1;
    assert!(said.contains(&format!("!!  capture is off: {}", &why[5..why.len() - 1])), "{said}");
    assert!(!said.contains("a model reads the sessions"), "{said}");
}
