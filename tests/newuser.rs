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
