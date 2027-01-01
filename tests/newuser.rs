//! What somebody new met: switches an agent could flip, values that were taken
//! without meaning anything, and errors that did not say what to do.

mod common;

use common::by_a_person;
use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Stdio};

struct Place(PathBuf);

impl Place {
    fn new(name: &str) -> Self {
        let d = std::env::temp_dir().join(format!("hippo-newuser-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(d.join("shop")).unwrap();
        Place(dunce::canonicalize(d).unwrap())
    }

    fn command(&self, args: &[&str]) -> Command {
        let mut c = Command::new(env!("CARGO_BIN_EXE_hippo-mem"));
        c.args(args)
            .current_dir(self.0.join("shop"))
            .env("HOME", &self.0)
            .env("USERPROFILE", &self.0)
            .env("HIPPO_HOME", self.0.join("home"))
            .env("CLAUDE_CONFIG_DIR", self.0.join("claude"))
            .env("HIPPO_NAMESPACE", "shop")
            .env("HIPPO_NO_MODEL", "1")
            .env_remove("HIPPO_DB")
            .env_remove("HIPPO_STRICT")
            .env_remove("CLAUDE_CODE_SESSION_ID");
        by_a_person(&mut c, &self.0);
        c
    }

    fn output(mut c: Command, stdin: &str) -> (bool, String) {
        c.stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped());
        let mut child = c.spawn().unwrap();
        // One that is refused may not read at all.
        let _ = child.stdin.take().unwrap().write_all(stdin.as_bytes());
        let out = child.wait_with_output().unwrap();
        (out.status.success(), String::from_utf8(out.stdout).unwrap() + &String::from_utf8_lossy(&out.stderr))
    }

    fn run(&self, args: &[&str]) -> (bool, String) {
        Self::output(self.command(args), "")
    }

    fn ok(&self, args: &[&str]) -> String {
        let (ok, said) = self.run(args);
        assert!(ok, "{args:?}: {said}");
        said
    }
}

impl Drop for Place {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

#[test]
fn an_agents_shell_cannot_widen_what_is_saved_or_sent() {
    let p = Place::new("agent");
    let agent = |args: &[&str]| {
        let mut c = p.command(args);
        c.env("CLAUDECODE", "1");
        Place::output(c, "")
    };
    p.ok(&["never", "salary"]);
    p.ok(&["pause"]);
    for (args, run) in [
        (&["capture", "on"][..], "`hippo-mem capture on`"),
        (&["--llm-model", "sonnet", "capture", "on"], "`hippo-mem --llm-model sonnet capture on`"),
        (&["resume"], "`hippo-mem resume`"),
        (&["never", "--remove", "salary"], "`hippo-mem never --remove salary`"),
        (&["never", "remove", "salary"], "`hippo-mem never remove salary`"),
    ] {
        let (ok, said) = agent(args);
        assert!(!ok && said.contains("only a person") && said.contains(run), "{args:?}: {said}");
    }
    assert!(!p.0.join("home/capture.json").exists());
    assert!(p.ok(&["never"]).contains("salary"));
    assert!(p.run(&["remember", "The lamp is red"]).1.contains("paused"));
    // What narrows, and what only tells, stays open to it.
    for args in [&["capture", "off"][..], &["capture", "status"], &["never", "bonus"], &["never"], &["pause"]]
    {
        let (ok, said) = agent(args);
        assert!(ok, "{args:?}: {said}");
    }
    assert!(p.ok(&["resume"]).contains("on again"));
    assert!(p.ok(&["never", "--remove", "salary"]).contains("removed"));
}

#[test]
fn an_ended_expiry_and_an_empty_key_are_refused() {
    let p = Place::new("values");
    for (args, why) in [
        (["--expires", "2020-01-01"], "has already ended"),
        (["--key", ""], "--key is empty"),
        (["--key", "  "], "--key is empty"),
    ] {
        let (ok, said) = p.run(&["remember", "The lamp is red", args[0], args[1]]);
        assert!(!ok && said.contains(why), "{args:?}: {said}");
    }
    assert!(p.ok(&["list"]).trim().is_empty() || !p.ok(&["list"]).contains("lamp"));
    p.ok(&["remember", "The lamp is blue", "--expires", "2999-01-01"]);
    // An import with an empty key keeps the note, without one.
    let file = p.0.join("notes.jsonl");
    std::fs::write(&file, "{\"text\": \"The chair is green\", \"key\": \"\", \"namespace\": \"shop\"}\n")
        .unwrap();
    p.ok(&["import", file.to_str().unwrap()]);
    let all = p.ok(&["list", "--json"]);
    let v: serde_json::Value = serde_json::from_str(&all).unwrap();
    let chair = v["memories"].as_array().unwrap().iter().find(|m| m["text"] == "The chair is green");
    assert!(chair.unwrap()["key"].is_null(), "{all}");
}

#[test]
fn recall_shows_the_closest_to_a_person_too() {
    let p = Place::new("close");
    assert_eq!(p.ok(&["recall", "which port"]).trim(), "no memory");
    p.ok(&["remember", "The atlas API listens on port 8080"]);
    let said = p.ok(&["recall", "staging database password"]);
    assert!(said.starts_with("no memory matches; the closest:\n#1 The atlas API"), "{said}");
    let v: serde_json::Value =
        serde_json::from_str(&p.ok(&["recall", "staging database password", "--json"])).unwrap();
    assert_eq!(v["memories"], serde_json::json!([]));
    let mut strict = p.command(&["recall", "staging database password"]);
    strict.env("HIPPO_STRICT", "1");
    assert_eq!(Place::output(strict, "").1.trim(), "no memory");
}
