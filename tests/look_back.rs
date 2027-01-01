//! What the Stop hook asks for after the fourth message, with `hippo-mem capture`
//! on and off. The real binary, keyword-only, in a home of its own.

mod common;

use common::by_a_person;
use serde_json::{Value, json};
use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Stdio};

const WORK: [&str; 4] = [
    "fix the exporter and run its tests",
    "now add a column for the region",
    "sort the rows by date as well",
    "and write the header in capitals",
];

struct Session {
    dir: PathBuf,
    transcript: PathBuf,
    env: Vec<(&'static str, &'static str)>,
}

impl Session {
    fn new(name: &str, reads: bool) -> Session {
        let dir = std::env::temp_dir().join(format!("hippo-look-back-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("claude")).unwrap();
        let s = Session { transcript: dir.join("s1.jsonl"), dir, env: vec![] };
        s.capture(reads);
        s
    }

    fn capture(&self, on: bool) {
        let f = self.dir.join("capture.json");
        if on {
            std::fs::write(f, r#"{"provider": "claude-cli", "max_calls": 0}"#).unwrap();
        } else {
            let _ = std::fs::remove_file(f);
        }
    }

    fn run(&self, args: &[&str], input: &Value) -> String {
        let mut c = Command::new(env!("CARGO_BIN_EXE_hippo-mem"));
        c.args(args).current_dir(&self.dir).env("HIPPO_HOME", &self.dir).env("HOME", &self.dir);
        c.env("CLAUDE_CONFIG_DIR", self.dir.join("claude")).env("HIPPO_NO_MODEL", "1");
        c.env_remove("HIPPO_DB").env_remove("HIPPO_CHILD").env_remove("HIPPO_NO_LOOK_BACK");
        c.env_remove("CLAUDE_CODE_SESSION_ID");
        by_a_person(&mut c, &self.dir).envs(self.env.iter().copied());
        let mut p = c.stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn().unwrap();
        write!(p.stdin.take().unwrap(), "{input}").unwrap();
        String::from_utf8(p.wait_with_output().unwrap().stdout).unwrap()
    }

    fn hook(&self, event: &str, prompt: &str) -> String {
        let t = &self.transcript;
        self.run(
            &["hook", event],
            &json!({"session_id": "s1", "cwd": self.dir, "transcript_path": t, "prompt": prompt}),
        )
    }

    fn line(&self, v: &Value) {
        let mut f = std::fs::OpenOptions::new().create(true).append(true).open(&self.transcript).unwrap();
        writeln!(f, "{v}").unwrap();
    }

    /// The messages, after the first of which a file is opened; then what the
    /// Stop hook says after the last.
    fn works(&self, says: &[&str], opens: bool) -> String {
        self.hook("session-start", "");
        for (i, p) in says.iter().enumerate() {
            self.line(&json!({"type": "user", "sessionId": "s1", "message": {"role": "user", "content": p}}));
            self.hook("prompt", p);
            if opens && i == 0 {
                let read =
                    json!({"type": "tool_use", "id": "t1", "name": "Read", "input": {"file_path": "a.toml"}});
                self.line(&json!({"type": "assistant", "sessionId": "s1", "message": {"role": "assistant", "content": [read]}}));
            }
        }
        self.hook("stop", "")
    }
}

impl Drop for Session {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

const FILES: &str = "what you only read";
const ALL: &str = "asides included";

#[test]
fn with_capture_on_only_what_was_read_is_asked_for() {
    let out = Session::new("on", true).works(&WORK, true);
    assert!(out.contains(FILES) && !out.contains(ALL), "{out}");
    let out = Session::new("nothing-opened", true).works(&WORK, false);
    assert_eq!(out.trim(), "{}", "nothing was opened");
    let out = Session::new("off", false).works(&WORK, true);
    assert!(out.contains(ALL) && !out.contains(FILES), "{out}");
}

#[test]
fn turned_off_in_the_middle_everything_is_asked_for() {
    let s = Session::new("middle", true);
    s.works(&WORK[..3], true);
    s.capture(false);
    s.hook("prompt", WORK[3]);
    let out = s.hook("stop", "");
    assert!(out.contains(ALL) && out.contains("from its start"), "{out}");
}

#[test]
fn the_sessions_of_other_agents_are_asked_as_without_capture() {
    let mut s = Session::new("codex", true);
    s.transcript = s.dir.join("rollout-s1.jsonl");
    s.line(&json!({"type": "session_meta", "payload": {"id": "s1"}}));
    s.hook("session-start", "");
    WORK.iter().for_each(|p| drop(s.hook("prompt", p)));
    let out = s.hook("stop", "");
    assert!(out.contains(ALL) && !out.contains(FILES), "{out}");
}

#[test]
fn nothing_is_asked_for_when_the_user_does_not_want_it() {
    for reads in [true, false] {
        let mut s = Session::new("env", reads);
        s.env = vec![("HIPPO_NO_LOOK_BACK", "1")];
        assert_eq!(s.works(&WORK, true).trim(), "{}");
        let mut says = WORK;
        says[1] = "Please don't save this, but my sister is ill. Now add a column for the region.";
        assert_eq!(Session::new("asked", reads).works(&says, true).trim(), "{}");
        let s = Session::new("paused", reads);
        s.works(&WORK[..2], true);
        s.run(&["pause"], &json!(null));
        s.hook("prompt", WORK[2]);
        s.hook("prompt", WORK[3]);
        assert_eq!(s.hook("stop", "").trim(), "{}");
        // Nor afterwards: it would go over what was said meanwhile.
        s.run(&["resume"], &json!(null));
        s.hook("prompt", WORK[1]);
        assert_eq!(s.hook("stop", "").trim(), "{}");
    }
}
