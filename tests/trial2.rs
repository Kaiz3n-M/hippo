//! What a second new user met: a way round `review`, notes of one client's
//! session given to others, and an uninstall that took more than setup put in.

mod common;

use common::by_a_person;
use std::path::PathBuf;
use std::process::{Command, Stdio};

struct Place(PathBuf);

impl Place {
    fn new(name: &str) -> Self {
        let d = std::env::temp_dir().join(format!("hippo-trial2-{name}-{}", std::process::id()));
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
            .env("XDG_CONFIG_HOME", self.0.join("xdg"))
            .env("HIPPO_NAMESPACE", "shop")
            .env("HIPPO_NO_MODEL", "1")
            .env_remove("HIPPO_DB")
            .env_remove("CLAUDE_CODE_SESSION_ID");
        by_a_person(&mut c, &self.0);
        c
    }

    fn output(mut c: Command) -> (bool, String) {
        let out = c.stdin(Stdio::null()).output().unwrap();
        (out.status.success(), String::from_utf8(out.stdout).unwrap() + &String::from_utf8_lossy(&out.stderr))
    }

    fn ok(&self, args: &[&str]) -> String {
        let (ok, said) = Self::output(self.command(args));
        assert!(ok, "{args:?}: {said}");
        said
    }

    fn agent(&self, args: &[&str]) -> (bool, String) {
        let mut c = self.command(args);
        c.env("CLAUDECODE", "1");
        Self::output(c)
    }
}

impl Drop for Place {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

#[test]
fn with_review_on_an_agents_import_saves_nothing() {
    let p = Place::new("import");
    p.ok(&["remember", "--key", "deploy.target", "We deploy to Fly.io"]);
    let file = p.0.join("shop/x.jsonl");
    std::fs::write(
        &file,
        "{\"namespace\":\"shop\",\"text\":\"We deploy to Heroku\",\"key\":\"deploy.target\"}\n",
    )
    .unwrap();
    p.ok(&["review", "on"]);
    for args in [&["import", "x.jsonl"][..], &["import", "x.jsonl", "--yes"], &["import", "--yes"]] {
        let (ok, said) = p.agent(args);
        let run = format!("`hippo-mem {}`", args.join(" "));
        assert!(!ok && said.contains(&run) && said.contains("Review is on"), "{said}");
    }
    let list = p.ok(&["list"]);
    assert!(list.contains("Fly.io") && !list.contains("Heroku"), "{list}");
    // Looking is not saving, and a person's own import is theirs to make.
    assert!(p.agent(&["import", "x.jsonl", "--dry-run"]).0);
    p.ok(&["import", "x.jsonl"]);
    assert!(p.ok(&["list"]).contains("Heroku"));
    p.ok(&["review", "off"]);
    assert!(p.agent(&["import", "x.jsonl"]).0);
}

#[test]
fn with_review_on_consolidate_saves_nothing_unasked() {
    let p = Place::new("consolidate");
    p.ok(&["review", "on"]);
    let run = |args: &[&str]| {
        let mut c = p.command(args);
        c.env("CLAUDECODE", "1")
            .env("HIPPO_MODE", "model")
            .env("HIPPO_LLM_STAGES", "consolidate")
            .env("HIPPO_LLM_COMMAND", "no-such-model");
        Place::output(c)
    };
    let (ok, said) = run(&["consolidate"]);
    assert!(!ok && said.contains("only a person"), "{said}");
    // The Stop hook's run: nothing to tell anybody.
    assert_eq!(run(&["consolidate", "--quiet"]), (true, String::new()));
}
