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

#[test]
fn a_folder_that_cannot_be_made_is_named() {
    let p = Place::new("folder");
    // A file where a folder would have to be: the same on every system.
    std::fs::write(p.0.join("file"), "x").unwrap();
    let db = p.0.join("file/sub/memory.db");
    let (ok, said) = p.run(&["--db", db.to_str().unwrap(), "list"]);
    assert!(!ok && said.contains("can't make the folder") && said.contains(db.to_str().unwrap()), "{said}");
}

#[test]
fn a_model_path_that_is_not_there_is_never_downloaded() {
    let p = Place::new("model");
    let missing = p.0.join("no/such/model");
    for model in [missing.to_str().unwrap(), "./nomodel", "../nomodel", "~/nomodel", "a/b/c"] {
        let mut c = p.command(&["--model", model, "recall", "port"]);
        // Were it taken for a name, the download would fail here, not outside.
        c.env_remove("HIPPO_NO_MODEL").env("HF_HUB_OFFLINE", "1").arg("--no-rerank");
        let (_, said) = Place::output(c, "");
        assert!(said.contains("there is no model folder"), "{model}: {said}");
        assert!(!said.contains("HF_HUB_OFFLINE") && !said.contains("downloading"), "{model}: {said}");
    }
}

/// A server on `p`'s store: the text of the reply to each of `calls`, or of the
/// error. `Err`: it did not start, with what it said.
#[cfg(unix)]
fn served(p: &Place, calls: &[(&str, serde_json::Value)]) -> Result<Vec<String>, String> {
    use serde_json::{Value, json};
    use std::io::{BufRead, BufReader, Read};
    let mut c = p.command(&["serve"]);
    c.stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped());
    let mut child = c.spawn().unwrap();
    let mut stdin = child.stdin.take().unwrap();
    let mut lines = BufReader::new(child.stdout.take().unwrap()).lines();
    let mut ask = |m: Value| -> Option<Value> {
        writeln!(stdin, "{m}").ok()?;
        m.get("id")?;
        serde_json::from_str(&lines.next()?.ok()?).ok()
    };
    let hello = ask(json!({"jsonrpc":"2.0","id":0,"method":"initialize","params":{
        "protocolVersion":"2025-06-18","capabilities":{},"clientInfo":{"name":"t","version":"0"}}}));
    let mut out = vec![];
    if hello.is_some() {
        ask(json!({"jsonrpc":"2.0","method":"notifications/initialized"}));
        for (i, (name, args)) in calls.iter().enumerate() {
            let r = ask(json!({"jsonrpc":"2.0","id":i + 1,"method":"tools/call",
                "params":{"name":name,"arguments":args}}))
            .unwrap();
            let said = r["error"]["message"].as_str().or(r["result"]["content"][0]["text"].as_str());
            out.push(said.unwrap().to_string());
        }
    }
    drop(stdin);
    let status = child.wait().unwrap();
    if hello.is_none() {
        let mut said = String::new();
        child.stderr.take().unwrap().read_to_string(&mut said).unwrap();
        assert!(!status.success(), "{said}");
        return Err(said);
    }
    Ok(out)
}

#[cfg(unix)]
fn mode(path: &std::path::Path, mode: u32) {
    use std::os::unix::fs::PermissionsExt;
    // SQLite's own files may not be there.
    let _ = std::fs::set_permissions(path, std::fs::Permissions::from_mode(mode));
}

/// The database, and what SQLite keeps beside it, read-only or not.
#[cfg(unix)]
fn lock_files(p: &Place, read_only: bool) {
    for f in ["memory.db", "memory.db-wal", "memory.db-shm"] {
        mode(&p.0.join("home").join(f), if read_only { 0o400 } else { 0o600 });
    }
}

#[cfg(unix)]
fn hooked(p: &Place, event: &str, prompt: &str) -> String {
    let mut hook = p.command(&["hook", event]);
    hook.env_remove("HIPPO_NAMESPACE");
    let input = serde_json::json!({"session_id": "s", "cwd": p.0.join("shop"), "source": "startup", "prompt": prompt});
    Place::output(hook, &input.to_string()).1
}

/// Root writes where nobody may: nothing to see then.
#[cfg(unix)]
#[test]
fn a_read_only_store_is_read_and_says_that_nothing_is_saved() {
    use serde_json::json;
    let p = Place::new("readonly");
    // The hooks here go by the folder's project: a global one is in both.
    p.ok(&["remember", "--global", "The atlas API listens on port 8080"]);
    let home = p.0.join("home");
    let db = home.join("memory.db");
    lock_files(&p, true);
    mode(&home, 0o500);
    if std::fs::write(home.join("probe"), "").is_ok() {
        mode(&home, 0o700);
        return;
    }
    let server = served(&p, &[]);
    let start = hooked(&p, "session-start", "");
    let prompted = hooked(&p, "prompt", "which port does the atlas api listen on");
    let recalled = p.run(&["recall", "atlas api port"]);
    let doctor = p.run(&["doctor"]);
    mode(&home, 0o700);
    lock_files(&p, false);
    let said = |s: &str| s.contains("writable") && s.contains(db.to_str().unwrap());
    let server = server.unwrap_err();
    assert!(said(&server), "{server}");
    assert!(said(&start) && start.contains("8080"), "{start}");
    assert!(prompted.contains("8080"), "{prompted}");
    assert!(
        recalled.0 && recalled.1.contains("8080") && recalled.1.contains("nothing is saved"),
        "{recalled:?}"
    );
    assert!(!doctor.0 && said(&doctor.1) && !doctor.1.contains("8080"), "{doctor:?}");
    let got = served(
        &p,
        &[
            ("remember", json!({"text":"The shop closes at six"})),
            ("recall", json!({"query":"atlas api port"})),
        ],
    );
    let got = got.unwrap();
    assert!(got[0].starts_with("saved #") && got[1].contains("8080"), "{got:?}");
}

/// Only the file: it opens, as before, and every write says what to do.
#[cfg(unix)]
#[test]
fn a_write_that_a_read_only_file_refuses_names_it() {
    use serde_json::json;
    let p = Place::new("readonly-file");
    p.ok(&["remember", "The atlas API listens on port 8080"]);
    let db = p.0.join("home/memory.db");
    mode(&db, 0o400);
    if std::fs::OpenOptions::new().append(true).open(&db).is_ok() {
        return;
    }
    let got =
        served(&p, &[("remember", json!({"text":"The shop closes at six"})), ("forget", json!({"id": 1}))]);
    let doctor = p.run(&["doctor"]);
    let saved = p.run(&["remember", "The shop closes at six"]);
    lock_files(&p, false);
    let said = |s: &str| s.contains("writable") && s.contains(db.to_str().unwrap());
    let got = got.unwrap();
    assert!(got.iter().all(|s| said(s)), "{got:?}");
    assert!(!doctor.0 && said(&doctor.1) && !doctor.1.contains("ok  database"), "{doctor:?}");
    assert!(!saved.0 && said(&saved.1), "{saved:?}");
}

/// A sandbox that forbids writing, as agents run their commands in.
#[cfg(target_os = "macos")]
#[test]
fn a_store_a_sandbox_shuts_is_named() {
    let p = Place::new("sandbox");
    p.ok(&["remember", "The atlas API listens on port 8080"]);
    let home = p.0.join("home");
    let shut = format!("(version 1)(allow default)(deny file-write* (subpath {:?}))", home.to_str().unwrap());
    let run = |args: &[&str]| {
        let inner = p.command(args);
        let mut c = Command::new("/usr/bin/sandbox-exec");
        c.args(["-p", &shut]).arg(inner.get_program()).args(inner.get_args()).current_dir(p.0.join("shop"));
        for (k, v) in inner.get_envs() {
            match v {
                Some(v) => c.env(k, v),
                None => c.env_remove(k),
            };
        }
        Place::output(c, "")
    };
    let (ok, said) = run(&["recall", "atlas api port"]);
    // Inside a sandbox already, no other one starts.
    if said.contains("sandbox_apply") {
        return;
    }
    let db = home.join("memory.db");
    assert!(ok && said.contains("8080") && said.contains("nothing is saved"), "{said}");
    let (ok, said) = run(&["remember", "The shop closes at six"]);
    assert!(!ok && said.contains("could not be opened") && said.contains(db.to_str().unwrap()), "{said}");
    assert!(said.contains("if permissions or a sandbox forbid that"), "{said}");
}

#[test]
fn where_all_that_is_close_has_ended_one_heading_says_so() {
    let p = Place::new("ended");
    p.ok(&["remember", "The atlas API listens on port 8080", "--expires", "1d"]);
    let db = rusqlite::Connection::open(p.0.join("home/memory.db")).unwrap();
    db.execute("UPDATE memories SET expires_at = 1", []).unwrap();
    let said = p.ok(&["recall", "atlas api port"]);
    assert!(said.starts_with("no memory matches; ended, not so any more:\n#1 The atlas API"), "{said}");
    assert!(!said.contains("\nno memory"), "{said}");
}
