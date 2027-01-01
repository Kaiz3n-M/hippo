//! `hippo-mem pause` and `hippo-mem resume`, typed in a session and in a shell, over
//! the real hooks, server and command line. Keyword-only and offline.

mod common;

use common::by_a_person;
use serde_json::{Value, json};
use std::io::{BufRead, BufReader, Write};
use std::path::PathBuf;
use std::process::{Command, Stdio};

struct Place(PathBuf);

impl Drop for Place {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

impl Place {
    fn new(name: &str) -> Self {
        let p = std::env::temp_dir().join(format!("hippo-pause-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&p);
        std::fs::create_dir_all(p.join("home")).unwrap();
        std::fs::create_dir_all(p.join("shop")).unwrap();
        Place(p)
    }

    fn run(&self, args: &[&str], stdin: &str) -> String {
        let mut c = Command::new(env!("CARGO_BIN_EXE_hippo-mem"));
        c.args(args)
            .current_dir(self.0.join("shop"))
            .env("HOME", &self.0)
            .env("HIPPO_HOME", self.0.join("home"))
            .env("HIPPO_NAMESPACE", "shop")
            .env("HIPPO_NO_MODEL", "1")
            .env_remove("HIPPO_DB")
            .env_remove("CLAUDE_CODE_SESSION_ID")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        let mut c = by_a_person(&mut c, &self.0).spawn().unwrap();
        c.stdin.take().unwrap().write_all(stdin.as_bytes()).unwrap();
        let o = c.wait_with_output().unwrap();
        format!("{}{}", String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr))
    }

    fn hook(&self, event: &str, session: &str, more: Value) -> String {
        self.hook_as("claude", event, session, more)
    }

    fn hook_as(&self, format: &str, event: &str, session: &str, more: Value) -> String {
        let mut v = json!({"session_id": session, "cwd": self.0.join("shop"),
            "transcript_path": self.0.join(format!("{session}.jsonl"))});
        v.as_object_mut().unwrap().extend(more.as_object().unwrap().clone());
        self.run(&["hook", event, "--format", format], &v.to_string())
    }

    fn say(&self, session: &str, text: &str) -> String {
        self.hook("prompt", session, json!({"prompt": text}))
    }

    fn list(&self) -> String {
        self.run(&["list"], "")
    }

    /// `remember`, once for each of these sessions, over one server: the call
    /// is in the transcript of the session that makes it.
    fn remember(&self, calls: &[(&str, &str)]) -> Vec<String> {
        let mut c = Command::new(env!("CARGO_BIN_EXE_hippo-mem"))
            .arg("serve")
            .current_dir(self.0.join("shop"))
            .env("HOME", &self.0)
            .env("HIPPO_HOME", self.0.join("home"))
            .env("HIPPO_NAMESPACE", "shop")
            .env("HIPPO_NO_MODEL", "1")
            .env_remove("HIPPO_DB")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .unwrap();
        let (mut stdin, mut out) = (c.stdin.take().unwrap(), BufReader::new(c.stdout.take().unwrap()));
        let mut ask = |id: usize, method: &str, params: Value| -> Value {
            writeln!(stdin, "{}", json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params}))
                .unwrap();
            let mut l = String::new();
            out.read_line(&mut l).unwrap();
            serde_json::from_str(&l).unwrap()
        };
        let hello = json!({"protocolVersion": "2025-06-18", "capabilities": {}, "clientInfo": {"name": "t", "version": "0"}});
        ask(0, "initialize", hello);
        let answers = calls
            .iter()
            .enumerate()
            .map(|(i, (session, text))| {
                let id = format!("toolu_{session}{i}");
                let line = json!({"type": "assistant", "message": {"content": [{"type": "tool_use", "id": id}]}});
                let file = self.0.join(format!("{session}.jsonl"));
                let mut f = std::fs::OpenOptions::new().create(true).append(true).open(file).unwrap();
                writeln!(f, "{line}").unwrap();
                let call = json!({"name": "remember", "arguments": {"text": text}, "_meta": {"claudecode/toolUseId": id}});
                ask(i + 1, "tools/call", call)["result"]["content"][0]["text"].as_str().unwrap_or("").to_string()
            })
            .collect();
        drop(stdin);
        c.wait().unwrap();
        answers
    }
}

#[test]
fn typed_in_a_session_it_holds_there_and_is_told() {
    let p = Place::new("session");
    p.say("a", "We use Go for the backend.");
    p.say("b", "hello there");
    let o: Value = serde_json::from_str(&p.say("a", "Hippo pause.")).unwrap();
    assert!(o["systemMessage"].as_str().unwrap().contains("paused for this session"), "{o}");
    assert_eq!(o["hookSpecificOutput"]["hookEventName"], "UserPromptSubmit");
    p.say("a", "We use Redis for the queue.");
    p.say("a", "Nope, the kiosk job is wrong, we never do that here.");
    let state = std::fs::read_to_string(p.0.join("home/sessions/a.json")).unwrap();
    assert!(!state.contains("kiosk"), "{state}");
    assert_eq!(p.hook("pre-compact", "a", json!({})), "");
    assert!(!p.hook("pre-compact", "b", json!({})).is_empty());
    let r = p.remember(&[("a", "The lamp is red"), ("b", "The lamp is blue")]);
    assert!(r[0].contains("paused saving for this session") && r[0].contains("hippo-mem resume"), "{}", r[0]);
    assert!(r[1].starts_with("saved"), "{}", r[1]);
    // A shell does not say whose it is.
    let r = p.run(&["remember", "The lamp is green"], "");
    assert!(r.contains("typed in session a") && r.contains("run `hippo-mem resume` here"), "{r}");
    assert!(p.hook("session-start", "a", json!({"source": "resume"})).contains("systemMessage"));
    assert!(p.run(&["doctor"], "").contains("PAUSED in session a"));
    let l = p.list();
    assert!(l.contains("We use Go") && l.contains("blue"), "{l}");
    assert!(!l.contains("Redis") && !l.contains("red ") && !l.contains("green"), "{l}");
    assert!(p.say("a", "hippo-mem resume").contains("on again for this session"));
    p.say("a", "We use Kafka for the queue.");
    assert!(p.list().contains("Kafka"));
}

#[test]
fn a_cleared_context_stays_paused_once() {
    let p = Place::new("clear");
    p.say("a", "hippo-mem pause");
    let start = |id: &str, source: &str| p.hook("session-start", id, json!({"source": source}));
    assert!(!start("new", "startup").contains("paused"));
    assert!(start("b", "clear").contains("systemMessage"));
    p.say("b", "hippo-mem resume");
    assert!(!start("c", "clear").contains("paused"));
    // a itself is not resumed by that; heard of again, it passes it on again.
    p.say("a", "and now the next file please");
    assert!(start("d", "fork").contains("systemMessage"));
}

#[test]
fn a_shell_pauses_the_project_and_resumes_all_of_it() {
    let p = Place::new("shell");
    p.say("a", "hello there");
    assert!(p.run(&["pause"], "").contains("paused for project \"shop\""));
    assert!(p.run(&["remember", "The lamp is red"], "").contains("`hippo-mem resume` turns it on again"));
    assert!(p.run(&["-n", "other", "remember", "The lamp is blue"], "").contains("saved"));
    // A running session hears of it at its next prompt, and only once.
    assert!(p.say("a", "We use Redis for the queue.").contains("paused for this project"));
    assert!(!p.say("a", "I prefer tabs over spaces.").contains("systemMessage"));
    let l = p.list() + &p.run(&["-n", "global", "list"], "");
    assert!(!l.contains("Redis") && !l.contains("tabs"), "{l}");
    p.say("b", "hippo-mem pause");
    assert!(p.run(&["resume"], "").contains("One session had it paused"));
    assert!(p.say("a", "go on with it").contains("saving is on again"));
    assert!(p.remember(&[("b", "The lamp is red")])[0].starts_with("saved"));
    let d = p.run(&["doctor"], "");
    assert!(d.contains("saving is on") && !d.contains("PAUSED"), "{d}");
}

#[test]
fn each_agent_is_told_in_its_own_way() {
    let p = Place::new("formats");
    let ask = |f: &str| p.hook_as(f, "prompt", f, json!({"prompt": "hippo-mem pause"}));
    let v: Value = serde_json::from_str(&ask("cursor")).unwrap();
    assert!(v["continue"] == false && v["user_message"].as_str().unwrap().contains("paused"), "{v}");
    let v: Value = serde_json::from_str(&ask("gemini")).unwrap();
    assert!(
        v["systemMessage"].is_string() && v["hookSpecificOutput"]["hookEventName"] == "BeforeAgent",
        "{v}"
    );
    let v: Value = serde_json::from_str(&ask("cline")).unwrap();
    assert!(v["contextModification"].as_str().unwrap().contains("paused"), "{v}");
    // Copilot shows nothing there, but does what it is told.
    assert_eq!(ask("copilot").trim(), "{}");
    p.hook_as("copilot", "prompt", "copilot", json!({"prompt": "We use Redis for the queue."}));
    assert!(!p.list().contains("Redis"));
    assert!(p.hook_as("copilot", "session-start", "copilot", json!({})).contains("paused"));
    let v: Value =
        serde_json::from_str(&p.hook_as("cursor", "prompt", "cursor", json!({"prompt": "go on"}))).unwrap();
    assert_eq!(v["continue"], true);
}

/// Where no hook hears the switch, the model must not say that it worked.
#[test]
fn only_agents_whose_hooks_may_not_hear_it_are_told_so() {
    let p = Place::new("unheard");
    let told = |name: &str| {
        let params = json!({"protocolVersion": "2025-06-18", "capabilities": {},
            "clientInfo": {"name": name, "version": "0"}});
        let ask = json!({"jsonrpc": "2.0", "id": 0, "method": "initialize", "params": params});
        let done = json!({"jsonrpc": "2.0", "method": "notifications/initialized"});
        p.run(&["serve"], &format!("{ask}\n{done}\n")).contains("no message from hippo confirms it")
    };
    assert!(told("Visual Studio Code") && told("Zed"));
    assert!(!told("claude-code") && !told("codex-mcp-client"));
}

/// What happened meanwhile stays in the agent's transcript. The stop hook
/// reads that, and would ask to save it.
#[test]
fn what_was_said_meanwhile_is_not_read_later() {
    let p = Place::new("later");
    let log = |v: Value| {
        let mut f = std::fs::OpenOptions::new().create(true).append(true).open(p.0.join("a.jsonl")).unwrap();
        let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap();
        let day = now.as_secs() % 86_400;
        let date = date(now.as_secs());
        let at = format!(
            "{date}T{:02}:{:02}:{:02}.{:03}Z",
            day / 3600,
            day / 60 % 60,
            day % 60,
            now.subsec_millis()
        );
        let mut v = v;
        v["timestamp"] = at.into();
        writeln!(f, "{v}").unwrap();
    };
    let turn = |text: &str, cmds: &[&str]| {
        p.say("a", text);
        log(json!({"type": "user", "sessionId": "a", "message": {"role": "user", "content": text}}));
        for (i, c) in cmds.iter().enumerate() {
            let use_ = json!({"type": "tool_use", "id": format!("{text}{i}"), "name": "Bash", "input": {"command": c}});
            log(json!({"type": "assistant", "message": {"content": [use_]}}));
        }
        p.hook("stop", "a", json!({}))
    };
    let steps =
        ["./relctl channel hold beta", "./relctl bump 2.4.0", "./relctl publish 2.4.0", "./relctl tag 2.4.0"];
    let said = "Hold the beta channel first, then bump, publish and tag";
    p.say("a", "hippo-mem pause");
    assert_eq!(turn(said, &steps).trim(), "{}");
    p.say("a", "hippo-mem resume");
    assert_eq!(turn("thanks, what is next?", &["ls"]).trim(), "{}");
    // Said again with saving on, it is asked for.
    assert!(turn(said, &steps).contains("walked you through"));
}

/// The UTC date of a unix time.
fn date(secs: u64) -> String {
    let z = secs as i64 / 86_400 + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    format!("{:04}-{m:02}-{:02}", yoe + era * 400 + i64::from(m <= 2), doy - (153 * mp + 2) / 5 + 1)
}
