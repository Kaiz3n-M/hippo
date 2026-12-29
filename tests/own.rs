//! `history`, `show`, `--as-of`, `--json`, the Markdown export and the
//! never-save list, as a user or a script meets them.

use serde_json::{Value, json};
use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Stdio};

struct Place(PathBuf);

impl Place {
    fn new(name: &str) -> Self {
        let d = std::env::temp_dir().join(format!("hippo-own-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(d.join("shop")).unwrap();
        Place(d)
    }

    fn hippo(&self, args: &[&str]) -> Command {
        let mut c = Command::new(env!("CARGO_BIN_EXE_hippo"));
        c.args(["--namespace", "shop"])
            .args(args)
            .current_dir(self.0.join("shop"))
            .env("HOME", &self.0)
            .env("HIPPO_HOME", self.0.join("home"))
            .env("CLAUDE_CONFIG_DIR", self.0.join("claude"))
            .env("HIPPO_NO_MODEL", "1")
            .env_remove("HIPPO_DB")
            .env_remove("CLAUDE_CODE_SESSION_ID");
        c
    }

    /// Success, and stdout with stderr after it.
    fn fed(&self, args: &[&str], stdin: &str) -> (bool, String) {
        let mut c = self.hippo(args);
        c.stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped());
        let mut child = c.spawn().unwrap();
        child.stdin.take().unwrap().write_all(stdin.as_bytes()).unwrap();
        let out = child.wait_with_output().unwrap();
        (out.status.success(), String::from_utf8(out.stdout).unwrap() + &String::from_utf8_lossy(&out.stderr))
    }

    fn run(&self, args: &[&str]) -> String {
        let (ok, s) = self.fed(args, "");
        assert!(ok, "{args:?}: {s}");
        s
    }

    fn json(&self, args: &[&str]) -> Value {
        let out = self.hippo(args).stdin(Stdio::null()).output().unwrap();
        let s = String::from_utf8(out.stdout).unwrap();
        let v: Value = serde_json::from_str(&s).unwrap_or_else(|e| panic!("{args:?}: {e}: {s}"));
        assert_eq!(v["version"], 1, "{s}");
        v
    }
}

impl Drop for Place {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

#[test]
fn each_command_gives_one_object() {
    let p = Place::new("json");
    let saved = p.json(&["remember", "The shop deploys to Heroku", "--key", "deploy.target", "--json"]);
    assert_eq!((&saved["saved"], &saved["id"]), (&json!(true), &json!(1)));
    let saved = p.json(&["remember", "The shop deploys to Fly.io", "--key", "deploy.target", "--json"]);
    assert_eq!(saved["replaced"], json!([1]));
    let r = p.json(&["recall", "where does the shop deploy", "--json"]);
    assert_eq!((r["command"].as_str(), r["memories"][0]["id"].as_i64()), (Some("recall"), Some(2)));
    assert_eq!(p.json(&["list", "--json"])["memories"][0]["key"], "deploy.target");
    assert_eq!(p.json(&["show", "2", "--json"])["memory"]["replaced"][0]["id"], 1);
    let h = p.json(&["history", "deploy.target", "--json"]);
    assert_eq!(h["lines"][0]["values"].as_array().unwrap().len(), 2);
    assert_eq!(p.json(&["stats", "--json"])["projects"][0]["superseded"], 1);
    assert!(p.json(&["doctor", "--json"])["checks"].as_array().unwrap().len() > 3);
    let today = p.json(&["list", "--json"])["memories"][0]["saved"].as_str().unwrap().to_string();
    assert!(p.run(&["list", "--as-of", &today]).contains("Fly.io"));
    assert_eq!(p.run(&["list", "--as-of", "2001-01-01"]), "");
    assert!(p.run(&["recall", "--as-of", &today, "where does the shop deploy"]).contains("Fly.io"));
    assert!(p.run(&["history", "Heroku"]).contains("Fly.io"));
}

#[test]
fn markdown_and_back() {
    let (a, b) = (Place::new("md-a"), Place::new("md-b"));
    a.run(&["remember", "The shop deploys to Fly.io", "--key", "deploy.target"]);
    a.run(&["remember", "User prefers pnpm over npm", "--global"]);
    let md = a.run(&["export", "--format", "markdown"]);
    assert!(md.starts_with("<!-- hippo export 1 -->"), "{md}");
    let out = a.0.join("out");
    a.run(&["export", "--format", "markdown", "--to", out.to_str().unwrap()]);
    let dir = out.to_str().unwrap();
    assert!(b.run(&["import", dir, "--dry-run"]).contains("would save 2"));
    assert!(b.run(&["import", dir]).contains("imported 2"));
    assert!(b.run(&["import", dir]).contains("imported 0 memories (2 already known"));
    assert!(b.run(&["list"]).contains("[deploy.target]"));
    let (ok, s) = b.fed(&["import", "-"], md.split_once("exported").map_or(&md, |x| x.0));
    assert!(ok && s.contains("imported 0 memories (2 already known"), "{s}");
}
