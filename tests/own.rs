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

/// Every way of saving refuses what names a listed term, without saying it.
#[test]
fn never_holds_on_every_path() {
    let p = Place::new("never");
    p.run(&["never", "salary"]);
    p.run(&["never", "home address", "--global"]);
    assert!(p.run(&["never"]).contains("salary  (in shop)"));
    let nothing = || {
        let all = p.run(&["export"]);
        assert!(!all.contains("9000") && !all.contains("Elm"), "{all}");
    };
    // The command, by text and by key, to the project and to global.
    for args in [
        &["remember", "The salary is 9000"][..],
        &["remember", "It is 9000", "--key", "user.salary"],
        &["remember", "Salaries are 9000", "--global"],
        &["remember", "My home address is 4 Elm Road", "--global"],
    ] {
        let (ok, s) = p.fed(args, "");
        assert!(!ok && s.contains("never-save") && !s.contains("9000") && !s.contains("Elm"), "{s}");
    }
    assert_eq!(p.json(&["remember", "The salary is 9000", "--json"])["saved"], false);
    nothing();
    // The prompt hook.
    let prompt = json!({"prompt": "Remember that our salary band is 9000 from now on.", "session_id": "s1",
                        "cwd": p.0.join("shop")});
    let (ok, s) = p.fed(&["hook", "prompt"], &prompt.to_string());
    assert!(ok && s.contains("never-save") && !s.contains("9000"), "{s}");
    nothing();
    // The MCP tool.
    let call = |id, method: &str, params: Value| {
        json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params}).to_string() + "\n"
    };
    let asked = call(
        1,
        "initialize",
        json!({"protocolVersion": "2025-06-18", "capabilities": {},
                     "clientInfo": {"name": "t", "version": "1"}}),
    ) + &(json!({"jsonrpc": "2.0", "method": "notifications/initialized"}).to_string() + "\n")
        + &call(2, "tools/call", json!({"name": "remember", "arguments": {"text": "The salary is 9000"}}));
    let mut c = p.hippo(&["serve"]);
    let mut child = c.stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn().unwrap();
    let mut stdin = child.stdin.take().unwrap();
    stdin.write_all(asked.as_bytes()).unwrap();
    let mut replies = std::io::BufReader::new(child.stdout.take().unwrap());
    let mut reply = String::new();
    while !reply.contains("\"id\":2") {
        reply.clear();
        assert!(std::io::BufRead::read_line(&mut replies, &mut reply).unwrap() > 0);
    }
    drop(stdin);
    let _ = child.wait();
    assert!(reply.contains("never-save") && !reply.contains("9000"), "{reply}");
    nothing();
    // Import: hippo's lines, and notes.
    let lines = json!({"namespace": "shop", "text": "The salary is 9000"}).to_string() + "\n";
    let (ok, s) = p.fed(&["import", "-"], &lines);
    assert!(ok && s.contains("never-save") && !s.contains("9000"), "{s}");
    let notes = p.0.join("notes.md");
    std::fs::write(&notes, "- The salary is 9000\n- The shop is painted blue\n").unwrap();
    let s = p.run(&["import", notes.to_str().unwrap()]);
    assert!(s.contains("never-save") && s.contains("imported 1") && !s.contains("9000"), "{s}");
    nothing();
    // Taken off the list, it is stored again; the other stays.
    p.run(&["never", "--remove", "salary"]);
    p.run(&["remember", "The salary is 9000"]);
    assert!(p.run(&["list"]).contains("9000"));
}
