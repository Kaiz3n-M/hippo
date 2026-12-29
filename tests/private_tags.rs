//! `<private>…</private>`: whatever way the text comes in, that part is in
//! none of hippo's files and in none of its replies. Each test has a home of
//! its own.

use serde_json::{Value, json};
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

const SECRET: &str = "zorblax";

struct Home(PathBuf);

impl Home {
    fn new(name: &str) -> Self {
        let d = std::env::temp_dir().join(format!("hippo-tags-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(d.join("shop/.git")).unwrap();
        std::fs::write(d.join("shop/.git/HEAD"), "ref: refs/heads/main\n").unwrap();
        Home(dunce::canonicalize(&d).unwrap())
    }

    /// `hippo-mem <args>` in the project; what it printed, both streams.
    fn run(&self, args: &[&str], stdin: &str) -> String {
        let mut c = self.command(args).stderr(Stdio::piped()).spawn().unwrap();
        c.stdin.take().unwrap().write_all(stdin.as_bytes()).unwrap();
        let o = c.wait_with_output().unwrap();
        String::from_utf8_lossy(&[o.stdout, o.stderr].concat()).into_owned()
    }

    fn command(&self, args: &[&str]) -> Command {
        let mut c = Command::new(env!("CARGO_BIN_EXE_hippo-mem"));
        c.args(args)
            .current_dir(self.0.join("shop"))
            .env("HOME", &self.0)
            .env("USERPROFILE", &self.0)
            .env("CLAUDE_CONFIG_DIR", self.0.join("claude"))
            .env("HIPPO_HOME", self.0.join("hippo"))
            .env("HIPPO_NO_MODEL", "1")
            .env_remove("CLAUDE_CODE_SESSION_ID")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped());
        c
    }

    fn hook(&self, event: &str, session: &str, prompt: &str, transcript: &Path) -> String {
        let v = json!({"session_id": session, "cwd": self.0.join("shop"), "prompt": prompt,
            "transcript_path": transcript});
        self.run(&["hook", event], &v.to_string())
    }

    /// Nothing hippo wrote holds the private word.
    fn clean(&self) {
        let mut dirs = vec![self.0.join("hippo")];
        let mut files = 0;
        while let Some(d) = dirs.pop() {
            for p in std::fs::read_dir(d).unwrap().map(|e| e.unwrap().path()) {
                if p.is_dir() {
                    dirs.push(p);
                } else {
                    let bytes = std::fs::read(&p).unwrap();
                    let found = String::from_utf8_lossy(&bytes).to_lowercase().contains(SECRET);
                    assert!(!found, "{} holds it", p.display());
                    files += 1;
                }
            }
        }
        assert!(files > 0);
    }
}

impl Drop for Home {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn typed(text: &str) -> String {
    json!({"type": "user", "message": {"content": text}}).to_string() + "\n"
}

#[test]
fn a_prompt_saves_and_searches_without_the_private_part() {
    let h = Home::new("prompt");
    let none = h.0.join("none.jsonl");
    let said = "I prefer pnpm over npm. <Private >Remember that my cat is called zorblax.</ private>";
    let out = h.hook("prompt", "s1", said, &none);
    assert!(out.contains("hippo saved") && out.contains("marked private") && !out.contains(SECRET), "{out}");
    // Not closed: the rest of the message.
    let out = h.hook("prompt", "s1", "what do I prefer, pnpm or npm? <private>zorblax", &none);
    assert!(out.contains("pnpm") && out.contains("marked private") && !out.contains(SECRET), "{out}");
    // Without a tag not a word about it.
    let out = h.hook("prompt", "s1", "what do I prefer, pnpm or npm?", &none);
    assert!(out.contains("pnpm") && !out.contains("private"), "{out}");
    h.clean();
}

#[test]
fn remember_and_recall_leave_it_out() {
    let h = Home::new("remember");
    let out = h.run(&["remember", "The till runs on port 9 <private>pin zorblax</private>"], "");
    assert!(out.contains("saved #1"), "{out}");
    let out = h.run(&["remember", "<private>zorblax"], "");
    assert!(out.contains("nothing saved"), "{out}");
    let out = h.run(&["recall", "which port does the till use <private>zorblax</private>"], "");
    assert!(out.contains("port 9") && !out.contains(SECRET), "{out}");
    h.clean();
}

#[test]
fn the_agents_tools_leave_it_out() {
    let h = Home::new("mcp");
    let call = |id: u32, name: &str, args: Value| {
        json!({"jsonrpc": "2.0", "id": id, "method": "tools/call", "params": {"name": name, "arguments": args}})
            .to_string()
    };
    let hello = json!({"jsonrpc": "2.0", "id": 0, "method": "initialize", "params": {"protocolVersion": "2025-06-18", "capabilities": {}, "clientInfo": {"name": "t", "version": "1"}}});
    let lines = [
        hello.to_string(),
        json!({"jsonrpc": "2.0", "method": "notifications/initialized"}).to_string(),
        call(1, "remember", json!({"text": "The till runs on port 9 <private>zorblax</private>"})),
        call(2, "remember", json!({"text": "<private>zorblax</private>"})),
        call(3, "recall", json!({"query": "till port <private>zorblax"})),
    ];
    // One at a time: a server answers requests as they are done.
    let mut c = h.command(&["serve"]).stderr(Stdio::null()).spawn().unwrap();
    let (mut to, mut from) = (c.stdin.take().unwrap(), BufReader::new(c.stdout.take().unwrap()));
    let mut out = String::new();
    for line in lines {
        writeln!(to, "{line}").unwrap();
        if line.contains("\"id\"") {
            from.read_line(&mut out).unwrap();
        }
    }
    drop(to);
    c.wait().unwrap();
    assert!(out.contains("saved #1") && out.contains("marked private") && out.contains("port 9"), "{out}");
    assert!(!out.contains(SECRET), "{out}");
    h.clean();
}

#[test]
fn the_look_back_quotes_nothing_private() {
    let h = Home::new("back");
    let t = h.0.join("s.jsonl");
    std::fs::write(&t, "").unwrap();
    h.hook("prompt", "s1", "add a health endpoint to the shop", &t);
    let said = "no, the proxy needs port 8080 <private>because zorblax</private>, that is the reason";
    h.hook("prompt", "s1", said, &t);
    let out = h.hook("stop", "s1", "", &t);
    assert!(out.contains("port 8080") && !out.contains(SECRET), "{out}");
    h.clean();
}

#[test]
fn an_import_leaves_it_out() {
    let h = Home::new("import");
    let notes = h.0.join("shop/notes.md");
    std::fs::write(
        &notes,
        "- The till runs on port 9.\n<private>\n- The pin is zorblax.\n</private>\n- The van is blue.\n",
    )
    .unwrap();
    let lines = h.0.join("shop/old.jsonl");
    std::fs::write(
        &lines,
        "{\"namespace\":\"shop\",\"text\":\"Osei looks after the kiosk <private>zorblax</private>\"}\n{\"text\":\"<private>zorblax\"}\n",
    )
    .unwrap();
    let out = h.run(&["import", "notes.md", "old.jsonl", "--yes"], "");
    assert!(!out.contains(SECRET), "{out}");
    let out = h.run(&["list"], "");
    assert!(out.contains("port 9") && out.contains("van is blue") && out.contains("Osei"), "{out}");
    assert!(!out.contains(SECRET), "{out}");
    h.clean();
}

/// A CLAUDE.md that tells how the tag works loses nothing by it.
#[test]
fn notes_that_only_mention_the_tag_are_whole() {
    let h = Home::new("mention");
    std::fs::write(
        h.0.join("shop/CLAUDE.md"),
        "- What stands after `<private>` is not stored.\n- The till runs on port 9.\n- Osei looks after the kiosk <private>since zorblax</private>.\n- The van is blue.\n<private>\n- The pin is zorblax.\n",
    )
    .unwrap();
    let out = h.run(&["import", "CLAUDE.md", "--yes"], "");
    assert!(!out.contains(SECRET), "{out}");
    let out = h.run(&["list"], "");
    for kept in ["`<private>` is not stored", "port 9", "Osei looks after", "van is blue"] {
        assert!(out.contains(kept), "{kept}: {out}");
    }
    let out = h.run(&["remember", "Our notes use the <private> tag for what stays out"], "");
    assert!(out.contains("saved"), "{out}");
    assert!(h.run(&["list"], "").contains("<private> tag for what stays out"));
    h.clean();
}

#[test]
fn lets_carry_on_quotes_nothing_private() {
    let h = Home::new("carry");
    let t = h.0.join("one.jsonl");
    let said = "rename the price field in every serializer <private>for zorblax</private>";
    let reply = json!({"type": "assistant", "message": {"stop_reason": "end_turn",
        "content": [{"type": "text", "text": "Renamed two, for zorblax."}]}});
    std::fs::write(&t, typed(said) + &reply.to_string() + "\n").unwrap();
    h.hook("prompt", "one", said, &t);
    let out = h.hook("prompt", "two", "ok, let's carry on", &h.0.join("none.jsonl"));
    assert!(out.contains("The last session here ended") && out.contains("serializer"), "{out}");
    assert!(!out.contains(SECRET), "{out}");
    // The same where it was typed while the agent worked.
    let t = h.0.join("three.jsonl");
    let said = "rename the price field in every serializer";
    let queued = json!({"type": "attachment", "attachment":
        {"type": "queued_command", "commandMode": "prompt",
         "prompt": "<private>for zorblax</private> the docs of the kiosk too"}});
    std::fs::write(&t, typed(said) + &format!("{queued}\n{reply}\n")).unwrap();
    h.hook("prompt", "three", said, &t);
    let out = h.hook("prompt", "four", "ok, let's carry on", &h.0.join("none.jsonl"));
    assert!(out.contains("The last session here ended") && out.contains("serializer"), "{out}");
    assert!(out.contains("docs of the kiosk") && !out.contains(SECRET), "{out}");
    h.clean();
}
