//! `hippo-mem setup` on files people wrote by hand, comments and all, and the
//! Claude Code plugin in `plugin/`, both with the real binary in a throwaway
//! home.

use serde_json::{Value, json};
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

const HIPPO: &str = env!("CARGO_BIN_EXE_hippo-mem");

struct Home(PathBuf);

impl Home {
    fn new(name: &str) -> Home {
        let dir = std::env::temp_dir().join(format!("hippo-agents-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("work").join(".git")).unwrap();
        Home(dunce::canonicalize(dir).unwrap())
    }

    fn env(&self, c: &mut Command) {
        for (k, _) in std::env::vars_os() {
            let k = k.to_string_lossy().to_string();
            let theirs = ["CLAUDE_", "XDG_", "OPENCODE_", "QWEN_", "KIRO_", "HIPPO_"];
            if theirs.iter().any(|p| k.to_ascii_uppercase().starts_with(p)) {
                c.env_remove(k);
            }
        }
        c.current_dir(self.0.join("work"))
            .env("HOME", &self.0)
            .env("USERPROFILE", &self.0)
            .env("APPDATA", self.0.join("AppData"))
            .env("HIPPO_HOME", self.0.join("hippo-home"))
            .env("HIPPO_NO_MODEL", "1")
            .env("HIPPO_TEST_CLAUDE_AT_HOME", "1");
    }

    fn hippo(&self, args: &[&str]) -> String {
        let mut c = Command::new(HIPPO);
        c.args(args);
        self.env(&mut c);
        let out = c.output().unwrap();
        let text = String::from_utf8_lossy(&out.stdout).to_string() + &String::from_utf8_lossy(&out.stderr);
        assert!(out.status.success(), "hippo {args:?}:\n{text}");
        text
    }

    fn write(&self, path: &str, text: &str) -> PathBuf {
        let p = self.0.join(path);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(&p, text).unwrap();
        p
    }
}

impl Drop for Home {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn read(p: &Path) -> String {
    std::fs::read_to_string(p).unwrap()
}

/// Every line of `before` is in `after`, in the same order.
fn keeps_lines(before: &str, after: &str) -> bool {
    let mut after = after.lines();
    before.lines().all(|l| after.any(|a| a == l))
}

#[test]
fn hand_written_files_keep_every_line() {
    let home = Home::new("comments");
    let opencode = "// my OpenCode\n{\n  \"model\": \"a/b\", // cheap\n  \"mcp\": {\n    \"gh\": {\n      \
                    \"type\": \"local\",\n      \"command\": [\"gh-mcp\"],\n    },\n  },\n}\n";
    let qwen = "{\n  // keys\n  \"mcpServers\": {\n    \"gh\": {\"command\": \"gh-mcp\"}\n  },\n  \"hooks\": \
                {\n    \"UserPromptSubmit\": [\n      // mine\n      {\"hooks\": [{\"type\": \"command\", \
                \"command\": \"echo mine\"}]}\n    ]\n  }\n}\n";
    for (agent, path, mine) in [
        ("opencode", ".config/opencode/opencode.jsonc", opencode),
        ("qwen", ".qwen/settings.json", qwen),
        ("windsurf", ".config/devin/mcp_config.json", "{\n  /* none yet */\n  \"mcpServers\": {}\n}\n"),
        ("amp", ".config/amp/settings.jsonc", "{\n  \"amp.url\": \"x\" // here\n}\n"),
    ] {
        if cfg!(windows) && agent == "windsurf" {
            continue;
        }
        let file = home.write(path, mine);
        let dry = home.hippo(&["setup", agent, "--dry-run"]);
        assert!(dry.contains("would write") && read(&file) == mine, "{agent}: {dry}");
        home.hippo(&["setup", agent]);
        let set_up = read(&file);
        assert!(keeps_lines(mine, &set_up) || mine.contains("{}"), "{agent}:\n{set_up}");
        assert!(set_up.contains("serve"), "{agent}:\n{set_up}");
        let again = home.hippo(&["setup", agent]);
        assert!(read(&file) == set_up && !again.contains("written"), "{agent} twice: {again}");
        let doctor = home.hippo(&["doctor"]);
        let name = if agent == "qwen" { "Qwen Code hooks" } else { "MCP server" };
        assert!(doctor.lines().any(|l| l.starts_with("ok") && l.contains(name)), "{doctor}");
        home.hippo(&["setup", agent, "--remove"]);
        assert_eq!(read(&file), mine, "{agent}: --remove gives the file back");
    }
}

#[test]
fn an_entry_that_is_there_and_a_config_that_is_broken() {
    let home = Home::new("entries");
    // Another tool's `hippo`, in the 2.x shape: ours goes in beside it.
    let theirs = "{\n  \"mcp\": {\n    \"servers\": {\n      \"hippo\": {\"type\": \"local\", \"command\": \
                  [\"npx\", \"hippo-memory\"]}\n    }\n  }\n}\n";
    let file = home.write(".config/opencode/opencode.json", theirs);
    home.hippo(&["setup", "opencode"]);
    let v: Value = serde_json::from_str(&read(&file)).unwrap();
    assert_eq!(v["mcp"]["servers"]["hippo-mem"]["command"][1], "serve", "{v}");
    home.hippo(&["setup", "opencode", "--remove"]);
    assert_eq!(read(&file), theirs);
    // Our own entry from an old path, with a field the user added.
    let old = "{\n  \"mcp\": {\n    \"hippo\": {\"type\": \"local\", \"command\": [\"/old/hippo\", \"serve\"], \
               \"enabled\": false}\n  }\n}\n";
    std::fs::write(&file, old).unwrap();
    home.hippo(&["setup", "opencode"]);
    let v: Value = serde_json::from_str(&read(&file)).unwrap();
    assert!(v["mcp"]["hippo"].is_null(), "{v}");
    assert_eq!(v["mcp"]["hippo-mem"]["command"][1], "serve");
    assert_eq!(v["mcp"]["hippo-mem"]["enabled"], false, "the user's own field stays");
    // What cannot be read is left alone.
    std::fs::write(&file, "{ \"mcp\": ").unwrap();
    let mut c = Command::new(HIPPO);
    c.args(["setup", "opencode"]);
    home.env(&mut c);
    let out = c.output().unwrap();
    assert!(!out.status.success(), "{out:?}");
    assert_eq!(read(&file), "{ \"mcp\": ");
}

#[test]
fn opencode_keeps_reading_claude_md() {
    let home = Home::new("claude-md");
    home.write(".claude/CLAUDE.md", "be brief\n");
    let out = home.hippo(&["setup", "opencode"]);
    assert!(out.contains("no AGENTS.md made"), "{out}");
    assert!(!home.0.join(".config/opencode/AGENTS.md").exists());
}

/// The plugin's hooks as Claude Code runs them: through `sh`, `hippo-mem` found on
/// PATH, `HIPPO_PLUGIN` set by the command itself.
#[cfg(unix)]
#[test]
fn the_plugin_gives_way_to_setup_and_says_when_hippo_is_missing() {
    let home = Home::new("plugin");
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let plugin: Value = serde_json::from_str(&read(&root.join("plugin/hooks/hooks.json"))).unwrap();
    let line = |event: &str| plugin["hooks"][event][0]["hooks"][0]["command"].as_str().unwrap().to_string();
    let run = |event: &str, path: &str, input: Value| {
        let mut c = Command::new("/bin/sh");
        c.arg("-c").arg(line(event)).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped());
        home.env(&mut c);
        c.env("PATH", path);
        let mut child = c.spawn().unwrap();
        // A hook that does nothing may be gone before it is written to.
        let _ = child.stdin.take().unwrap().write_all(input.to_string().as_bytes());
        let out = child.wait_with_output().unwrap();
        assert!(out.status.success(), "{event}: {out:?}");
        String::from_utf8_lossy(&out.stdout).to_string()
    };
    let nowhere = home.0.join("nowhere").display().to_string();
    let missing: Value = serde_json::from_str(&run("SessionStart", &nowhere, json!({}))).unwrap();
    assert!(missing["systemMessage"].as_str().unwrap().contains("not installed"), "{missing}");
    for event in ["UserPromptSubmit", "Stop", "PreToolUse", "SessionEnd"] {
        assert_eq!(run(event, &nowhere, json!({})), "", "{event}");
    }

    let path = Path::new(HIPPO).parent().unwrap().display().to_string();
    let say = |p: &str| json!({"session_id": "s", "cwd": home.0.join("work"), "prompt": p});
    let saved = run("UserPromptSubmit", &path, say("remember that I prefer pnpm"));
    assert!(saved.contains("pnpm"), "{saved}");
    let ask = say("which package manager should I use to add a dependency?");
    assert!(run("UserPromptSubmit", &path, ask.clone()).contains("pnpm"));
    // With `hippo-mem setup claude-code` beside the plugin, the settings' hook is
    // the one that runs.
    let settings = json!({"hooks": {"UserPromptSubmit": [{"hooks": [{"type": "command",
        "command": format!("{HIPPO} hook prompt")}]}]}});
    let file = home.write(".claude/settings.json", &settings.to_string());
    assert_eq!(run("UserPromptSubmit", &path, ask.clone()), "");
    assert!(run("SessionStart", &path, say("")).contains("pnpm"), "no settings hook for this event");
    std::fs::remove_file(file).unwrap();
    home.write("work/.claude/settings.local.json", &settings.to_string());
    assert_eq!(run("UserPromptSubmit", &path, ask), "");
}

#[test]
fn the_plugins_server_has_no_tools_beside_the_users_own() {
    let home = Home::new("server");
    let tools = |plugin: bool| {
        let mut c = Command::new(HIPPO);
        c.arg("serve").stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null());
        home.env(&mut c);
        if plugin {
            c.env("HIPPO_PLUGIN", "claude");
        }
        let mut child = c.spawn().unwrap();
        let mut stdin = child.stdin.take().unwrap();
        let mut out = BufReader::new(child.stdout.take().unwrap());
        let init = json!({"jsonrpc": "2.0", "id": 1, "method": "initialize", "params": {
            "protocolVersion": "2025-06-18", "capabilities": {}, "clientInfo": {"name": "t", "version": "0"}}});
        writeln!(stdin, "{init}").unwrap();
        let mut line = String::new();
        out.read_line(&mut line).unwrap();
        writeln!(stdin, "{}", json!({"jsonrpc": "2.0", "method": "notifications/initialized"})).unwrap();
        writeln!(stdin, "{}", json!({"jsonrpc": "2.0", "id": 2, "method": "tools/list"})).unwrap();
        line.clear();
        out.read_line(&mut line).unwrap();
        drop(stdin);
        let _ = child.wait();
        let v: Value = serde_json::from_str(&line).unwrap_or_else(|e| panic!("{e}: {line}"));
        v["result"]["tools"].as_array().unwrap().len()
    };
    assert_eq!(tools(true), 4, "nothing else: the plugin's server is the hippo");
    let mine = json!({"mcpServers": {"hippo": {"command": "/opt/hippo", "args": ["serve"]}}});
    home.write(".claude.json", &mine.to_string());
    assert_eq!(tools(true), 0);
    let new = json!({"mcpServers": {"hippo-mem": {"command": "/opt/hippo-mem", "args": ["serve"]}}});
    home.write(".claude.json", &new.to_string());
    assert_eq!(tools(true), 0);
    let other = json!({"mcpServers": {"hippo-memory": {"command": "hippo", "args": ["mcp"]}}});
    home.write(".claude.json", &other.to_string());
    assert_eq!(tools(true), 4, "another tool's server is not ours");
    home.write(".claude.json", &mine.to_string());
    assert_eq!(tools(false), 4, "the user's own server is as ever");
}
