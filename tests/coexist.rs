//! hippo beside another tool that also installs a command called `hippo`
//! (hippo-memory on npm is one). The configs here are synthetic, shaped like
//! those that tool writes. Everything runs in a throwaway home.

use serde_json::{Value, json};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::sync::{Mutex, MutexGuard};

/// One test at a time: each writes programs and runs them. Were another test
/// to start a process while one is being written, that process would hold the
/// file open and Linux refuse to run it ("Text file busy").
static ONE: Mutex<()> = Mutex::new(());

struct Home {
    root: PathBuf,
    exe: PathBuf,
    _one: MutexGuard<'static, ()>,
}

impl Home {
    fn new(name: &str) -> Self {
        let one = ONE.lock().unwrap_or_else(|e| e.into_inner());
        let root = std::env::temp_dir().join(format!("hippo-coexist-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        for d in ["home", "bin", "ours", "appdata"] {
            std::fs::create_dir_all(root.join(d)).unwrap();
        }
        let root = dunce::canonicalize(&root).unwrap();
        let exe = root.join("ours").join(Path::new(env!("CARGO_BIN_EXE_hippo-mem")).file_name().unwrap());
        std::fs::copy(env!("CARGO_BIN_EXE_hippo-mem"), &exe).unwrap();
        Home { root, exe, _one: one }
    }

    fn at(&self, rel: &str) -> PathBuf {
        self.root.join("home").join(rel)
    }

    fn app(&self) -> PathBuf {
        if cfg!(windows) {
            self.root.join("appdata")
        } else if cfg!(target_os = "macos") {
            self.at("Library/Application Support")
        } else {
            self.at(".config")
        }
    }

    fn write(&self, path: &Path, v: &Value) {
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, serde_json::to_string_pretty(v).unwrap() + "\n").unwrap();
    }

    fn json(&self, path: &Path) -> Value {
        let s = std::fs::read_to_string(path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        serde_json::from_str(&s).unwrap()
    }

    /// `hippo <args>` with nothing of the real home in reach; `path` is all of PATH.
    fn run_on(&self, path: &[&str], args: &[&str], stdin: &str) -> Output {
        self.run_with(path, args, stdin, &[])
    }

    fn run_with(&self, path: &[&str], args: &[&str], stdin: &str, env: &[(&str, &str)]) -> Output {
        let mut c = Command::new(&self.exe);
        for (k, _) in std::env::vars_os() {
            let name = k.to_string_lossy().to_ascii_uppercase();
            if name.starts_with("HIPPO_") || name.starts_with("CLINE_") || name.starts_with("XDG_") {
                c.env_remove(&k);
            }
        }
        let home = self.root.join("home");
        c.args(args)
            .current_dir(&self.root)
            .env("HOME", &home)
            .env("USERPROFILE", &home)
            .env("APPDATA", self.root.join("appdata"))
            .env("CLAUDE_CONFIG_DIR", home.join("claude"))
            .env("CODEX_HOME", home.join(".codex"))
            .env("COPILOT_HOME", home.join(".copilot"))
            .env("HIPPO_HOME", self.root.join("hippo-home"))
            .env("HIPPO_NO_MODEL", "1")
            .env("PATH", std::env::join_paths(path.iter().map(|p| self.root.join(p))).unwrap())
            .env("HIPPO_TEST_CLAUDE_AT_HOME", "1")
            .env_remove("HF_HUB_OFFLINE")
            .envs(env.iter().copied())
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        let mut child = c.spawn().unwrap();
        let _ = child.stdin.take().unwrap().write_all(stdin.as_bytes());
        child.wait_with_output().unwrap()
    }

    fn ok(&self, args: &[&str]) -> String {
        let out = self.run_on(&["bin"], args, "");
        let text = String::from_utf8_lossy(&out.stdout).to_string() + &String::from_utf8_lossy(&out.stderr);
        assert!(out.status.success(), "hippo {args:?}:\n{text}");
        text
    }

    /// A `claude` that does what it is told: setup is not done without one.
    fn claude(&self) {
        let p = self.root.join("bin").join(if cfg!(windows) { "claude.cmd" } else { "claude" });
        std::fs::write(&p, if cfg!(windows) { "@exit /b 0\r\n" } else { "#!/bin/sh\nexit 0\n" }).unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&p, std::fs::Permissions::from_mode(0o755)).unwrap();
        }
    }

    /// Another `hippo`, as npm links one: a script.
    fn other_hippo(&self) {
        let p = self.root.join("bin").join(if cfg!(windows) { "hippo.cmd" } else { "hippo" });
        std::fs::write(&p, "#!/usr/bin/env node\nimport './hippo-memory.js'\n").unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&p, std::fs::Permissions::from_mode(0o755)).unwrap();
        }
    }
}

impl Drop for Home {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.root);
    }
}

const PROMPT_HOOK: &str = "hippo context --pinned-only --include-recent 5 --format additional-context";

/// The other tool's hooks in a Claude-style settings file.
fn their_settings() -> Value {
    let h = |c: &str| json!([{"hooks": [{"type": "command", "command": c, "timeout": 10}]}]);
    json!({"hooks": {
        "UserPromptSubmit": h(PROMPT_HOOK),
        "SessionStart": h("hippo session-rules"),
        "PreCompact": h("hippo pre-compact --log-file \"/tmp/x/pre-compact.log\""),
        "SessionEnd": h("hippo session-end --log-file \"/tmp/x/sleep.log\"")
    }})
}

fn their_copilot_hooks() -> Value {
    json!({"version": 1, "hooks": {
        "userPromptSubmitted": [{"type": "command", "bash": "hippo context --pinned-only --include-recent 5 --format copilot"}],
        "sessionEnd": [{"type": "command", "bash": "hippo session-end --runtime copilot"}]
    }})
}

fn their_server() -> Value {
    json!({"command": "hippo", "args": ["mcp"]})
}

#[test]
fn another_tools_hook_commands_never_exit_2() {
    let h = Home::new("hooks");
    let input =
        json!({"session_id": "s", "prompt": "hello", "hook_event_name": "UserPromptSubmit"}).to_string();
    for line in [
        PROMPT_HOOK,
        "hippo context --auto --budget 1500",
        "hippo last-sleep --path x",
        "hippo session-rules",
        "hippo compact-resume",
        "hippo pre-compact --log-file x",
        "hippo post-compact --log-file x",
        "hippo capture-error",
        "hippo capture-error --runtime copilot",
        "hippo note-written --log-file x",
        "hippo session-end --runtime copilot --turn",
        "hippo capture --stdin",
        "hippo mcp",
        "hippo sleep",
        "hippo daily-runner",
        "hippo hook install codex",
        "hippo some-later-command --flag",
    ] {
        let args: Vec<&str> = line.split(' ').skip(1).collect();
        let out = h.run_on(&["bin"], &args, &input);
        let err = String::from_utf8_lossy(&out.stderr);
        assert_eq!(out.status.code(), Some(1), "`{line}`: {err}");
        assert_eq!(String::from_utf8_lossy(&out.stdout), "", "`{line}` prints nothing on stdout");
        assert_eq!(err.trim_end().lines().count(), 1, "`{line}`: one line:\n{err}");
        assert!(err.contains("Kaiz3n-M") && err.contains("another tool"), "`{line}`: {err}");
    }
    // Our own hooks and commands with arguments or settings this version
    // cannot read do not block a prompt either.
    for args in [&["hook", "prompt", "--format", "later"][..], &["recall", "x", "--budget", "5"]] {
        let out = h.run_on(&["bin"], args, &input);
        assert_eq!(out.status.code(), Some(1), "{args:?}");
        assert!(out.stdout.is_empty() && !out.stderr.is_empty(), "{args:?}");
    }
    assert_eq!(h.run_on(&["bin"], &["--help"], "").status.code(), Some(0));
    assert_eq!(h.run_on(&["bin"], &["--version"], "").status.code(), Some(0));
}

#[test]
fn remove_leaves_the_other_tools_entries() {
    let h = Home::new("remove");
    h.claude();
    let app = h.app();
    let zed = if cfg!(windows) { app.join("Zed") } else { h.at(".config/zed") };
    let servers = |key: &str| json!({ key: {"hippo": their_server()} });
    let files = [
        (h.at("claude/settings.json"), their_settings()),
        (h.at("claude/.claude.json"), servers("mcpServers")),
        (app.join("Claude/claude_desktop_config.json"), servers("mcpServers")),
        (h.at(".cursor/mcp.json"), servers("mcpServers")),
        (
            h.at(".cursor/hooks.json"),
            json!({"version": 1, "hooks": {"sessionStart": [{"command": "hippo hook install cursor"}]}}),
        ),
        (h.at(".gemini/settings.json"), servers("mcpServers")),
        (h.at(".codex/hooks.json"), their_settings()),
        (app.join("Code/User/mcp.json"), servers("servers")),
        (zed.join("settings.json"), servers("context_servers")),
        (h.at(".copilot/mcp-config.json"), servers("mcpServers")),
        (h.at(".copilot/hooks/hippo.json"), their_copilot_hooks()),
        (h.at(".factory/mcp.json"), servers("mcpServers")),
        (h.at(".factory/settings.json"), their_settings()),
        (h.at(".cline/data/settings/cline_mcp_settings.json"), servers("mcpServers")),
    ];
    for (p, v) in &files {
        h.write(p, v);
    }
    let toml = h.at(".codex/config.toml");
    let their_toml = "[mcp_servers.hippo]\ncommand = \"hippo\"\nargs = [\"mcp\"]\n";
    std::fs::write(&toml, their_toml).unwrap();
    let md = h.at(".copilot/instructions/hippo.instructions.md");
    std::fs::create_dir_all(md.parent().unwrap()).unwrap();
    std::fs::write(&md, "Run `hippo context` first.\n").unwrap();
    let before: Vec<String> = files.iter().map(|(p, _)| std::fs::read_to_string(p).unwrap()).collect();
    let untouched = |when: &str| {
        for ((p, _), b) in files.iter().zip(&before) {
            assert_eq!(std::fs::read_to_string(p).ok().as_ref(), Some(b), "{when}: {}", p.display());
        }
        assert_eq!(std::fs::read_to_string(&toml).unwrap(), their_toml, "{when}");
        assert_eq!(std::fs::read_to_string(&md).unwrap(), "Run `hippo context` first.\n", "{when}");
    };
    const AGENTS: [&str; 10] = [
        "claude-code",
        "claude-desktop",
        "cursor",
        "gemini",
        "codex",
        "vscode",
        "zed",
        "copilot",
        "factory",
        "cline",
    ];
    for a in AGENTS {
        h.ok(&["setup", a, "--remove"]);
        untouched(&format!("{a} --remove with only theirs there"));
    }
    // The other tool's rules file would be in the way of ours.
    std::fs::remove_file(&md).unwrap();
    for a in AGENTS {
        let out = h.ok(&["setup", a]);
        let again = h.ok(&["setup", a]);
        assert!(!again.contains("written") && !again.contains("added to"), "{a} twice:\n{again}");
        if a != "claude-code" && a != "cursor" {
            assert!(out.contains("another tool"), "{a} says so:\n{out}");
        }
        h.ok(&["setup", a, "--remove"]);
    }
    std::fs::write(&md, "Run `hippo context` first.\n").unwrap();
    for ((p, v), _) in files.iter().zip(&before) {
        assert_eq!(&h.json(p), v, "setup then --remove: {}", p.display());
    }
    assert_eq!(std::fs::read_to_string(&toml).unwrap(), their_toml);
}

#[test]
fn setup_keeps_both_and_says_so() {
    let h = Home::new("both");
    let mcp = h.at(".copilot/mcp-config.json");
    let theirs = h.at(".copilot/hooks/hippo.json");
    h.write(&mcp, &json!({"mcpServers": {"hippo": their_server()}}));
    h.write(&theirs, &their_copilot_hooks());
    let before = std::fs::read_to_string(&theirs).unwrap();
    let out = h.ok(&["setup", "copilot"]);
    assert!(out.contains("another tool") && out.contains("hippo-mem"), "{out}");
    let v = h.json(&mcp);
    assert_eq!(v["mcpServers"]["hippo"], their_server(), "theirs stays");
    assert_eq!(v["mcpServers"]["hippo-mem"]["args"], json!(["serve"]));
    assert_eq!(v["mcpServers"]["hippo-mem"]["command"], h.exe.display().to_string());
    assert_eq!(std::fs::read_to_string(&theirs).unwrap(), before);
    let ours = h.json(&h.at(".copilot/hooks/hippo-mcp.json"));
    assert!(ours["hooks"]["sessionStart"][0]["command"].as_str().unwrap().contains(" hook session-start"));
    let rules = std::fs::read_to_string(h.at(".copilot/instructions/hippo.instructions.md")).unwrap();
    assert!(rules.contains("\"hippo-mem\""), "the rules name our server: {rules}");
    // What earlier versions wrote goes, under both names they used; a server
    // of the tool whose name starts like ours stays.
    let old = json!({"command": "/old/bin/hippo", "args": ["serve"]});
    let memory = json!({"command": "hippo", "args": ["mcp"]});
    h.write(&mcp, &json!({"mcpServers": {"hippo": old, "hippo-mcp": old, "hippo-memory": memory}}));
    h.ok(&["setup", "copilot"]);
    let v = h.json(&mcp);
    let names: Vec<&String> = v["mcpServers"].as_object().unwrap().keys().collect();
    assert_eq!(names, ["hippo-mem", "hippo-memory"], "{v}");

    let toml = h.at(".codex/config.toml");
    std::fs::create_dir_all(toml.parent().unwrap()).unwrap();
    std::fs::write(&toml, "[mcp_servers.hippo]\ncommand = \"hippo\"\nargs = [\"mcp\"]\n").unwrap();
    h.ok(&["setup", "codex"]);
    let t: toml_edit::DocumentMut = std::fs::read_to_string(&toml).unwrap().parse().unwrap();
    assert_eq!(t["mcp_servers"]["hippo"]["args"][0].as_str(), Some("mcp"));
    assert_eq!(t["mcp_servers"]["hippo-mem"]["args"][0].as_str(), Some("serve"));
}

/// `claude` is asked to add ours under another name, and never to remove theirs.
#[cfg(unix)]
#[test]
fn claude_code_keeps_a_server_called_hippo_that_is_not_ours() {
    use std::os::unix::fs::PermissionsExt;
    let h = Home::new("claude");
    let log = h.root.join("calls.txt");
    let claude = h.root.join("bin/claude");
    let version = "[ \"$1\" = --version ] && echo '2.1.200 (Claude Code)' && exit";
    std::fs::write(&claude, format!("#!/bin/sh\n{version}\necho \"$@\" >> '{}'\n", log.display())).unwrap();
    std::fs::set_permissions(&claude, std::fs::Permissions::from_mode(0o755)).unwrap();
    let registry = h.at("claude/.claude.json");
    h.write(&registry, &json!({"mcpServers": {"hippo": their_server()}}));
    let out = h.ok(&["setup", "claude-code", "--remove"]);
    assert!(out.contains("another tool"), "{out}");
    assert!(!log.exists(), "nothing of ours to remove: {out}");
    h.ok(&["setup", "claude-code"]);
    let calls = std::fs::read_to_string(&log).unwrap();
    assert_eq!(
        calls.trim(),
        format!("mcp add --transport stdio --scope user hippo-mem -- {} serve", h.exe.display())
    );
    let settings: Value =
        serde_json::from_str(&std::fs::read_to_string(h.at("claude/settings.json")).unwrap()).unwrap();
    let after = settings["hooks"]["PostToolUse"].as_array().unwrap();
    let asked: Vec<&Value> =
        after.iter().map(|g| &g["hooks"][0]).filter(|h| h["type"] == "mcp_tool").collect();
    assert_eq!(asked.len(), 1, "{after:?}");
    assert_eq!(asked[0]["server"], "hippo-mem", "the hook asks our server, not theirs");
    let ours = json!({"command": h.exe.display().to_string(), "args": ["serve"]});
    h.write(&registry, &json!({"mcpServers": {"hippo": their_server(), "hippo-mem": ours}}));
    assert!(h.ok(&["doctor"]).contains("MCP server: registered in Claude Code"));
    h.ok(&["setup", "claude-code", "--remove"]);
    let calls = std::fs::read_to_string(&log).unwrap();
    assert!(calls.trim_end().ends_with("mcp remove --scope user hippo-mem"), "{calls}");
    assert!(!calls.contains("user hippo\n"), "{calls}");
}

/// The hooks for the second look need a Claude Code that knows their type. They were left
/// out without a word where `claude` was not on PATH.
#[cfg(unix)]
#[test]
fn the_second_look_is_set_up_or_said_to_be_missing() {
    use std::os::unix::fs::PermissionsExt;
    let h = Home::new("look");
    let put = |to: &str, version: &str| {
        let p = h.root.join(to);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(
            &p,
            format!("#!/bin/sh\n[ \"$1\" = --version ] && echo '{version} (Claude Code)'\nexit 0\n"),
        )
        .unwrap();
        std::fs::set_permissions(&p, std::fs::Permissions::from_mode(0o755)).unwrap();
    };
    let settings = h.at("claude/settings.json");
    let looks = || std::fs::read_to_string(&settings).unwrap().matches("mcp_tool").count();
    let run = |args: &[&str]| {
        let out = h.run_on(&["bin"], args, "");
        String::from_utf8_lossy(&out.stdout).to_string() + &String::from_utf8_lossy(&out.stderr)
    };
    let setup = || run(&["setup", "claude-code"]);
    // No `claude` anywhere: said by setup, by the one for all agents, and by doctor.
    std::fs::create_dir_all(h.at("claude")).unwrap();
    for out in [setup(), run(&["setup", "--dry-run"]), run(&["doctor"])] {
        assert!(
            out.contains("no second look") && out.contains("`claude --version` could not be asked"),
            "{out}"
        );
        assert!(out.contains("run `hippo-mem setup claude-code` again"), "{out}");
    }
    assert_eq!(looks(), 0);
    // One that is too old for them, on PATH: the newer one elsewhere is not in use.
    put("bin/claude", "2.1.117");
    put("home/.local/bin/claude", "2.1.200");
    for out in [setup(), run(&["doctor"])] {
        assert!(out.contains("needs Claude Code 2.1.118, here is 2.1.117"), "{out}");
    }
    assert_eq!(looks(), 0);
    // Not on PATH, where its installer puts it. Of two, the older one counts.
    std::fs::remove_file(h.root.join("bin/claude")).unwrap();
    put("home/.claude/local/claude", "2.1.100");
    assert!(setup().contains("here is 2.1.100"));
    assert_eq!(looks(), 0);
    std::fs::remove_file(h.at(".claude/local/claude")).unwrap();
    let out = setup();
    assert!(out.contains("Done.") && !out.contains("no second look"), "{out}");
    assert_eq!(looks(), 2);
    // Those that are there stay when it can't be asked.
    std::fs::remove_file(h.at(".local/bin/claude")).unwrap();
    let (out, doctor) = (setup(), run(&["doctor"]));
    assert!(!out.contains("no second look") && !doctor.contains("no second look"), "{out}{doctor}");
    assert_eq!(looks(), 2);
}

/// Setup goes on without a `claude` that is there but does not work, and does not wait for
/// one that never answers.
#[cfg(unix)]
#[test]
fn a_claude_that_does_not_work_does_not_stop_setup() {
    use std::os::unix::fs::PermissionsExt;
    let put = |h: &Home, to: &str, script: &str| {
        let p = h.root.join(to);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(&p, script).unwrap();
        std::fs::set_permissions(&p, std::fs::Permissions::from_mode(0o755)).unwrap();
    };
    let run = |h: &Home, args: &[&str]| {
        let since = std::time::Instant::now();
        let out = h.run_with(&["bin"], args, "", &[("HIPPO_TEST_CLAUDE_MS", "3000")]);
        let text = String::from_utf8_lossy(&out.stdout).to_string() + &String::from_utf8_lossy(&out.stderr);
        assert!(since.elapsed().as_secs() < 25, "{args:?}: {:?}: {text}", since.elapsed());
        text
    };
    let good = "#!/bin/sh\n[ \"$1\" = --version ] && echo '2.1.200 (Claude Code)'\nexit 0\n";
    let (fails, no_node, hangs) =
        ("#!/bin/sh\necho broken >&2\nexit 1\n", "#!/no/such/node\n", "#!/bin/sh\nexec /bin/sleep 60\n");
    for (i, (bad, why)) in
        [(fails, "broken"), (no_node, "does not run"), (hangs, "no answer within 3 seconds")]
            .iter()
            .enumerate()
    {
        let h = Home::new(&format!("broken{i}"));
        put(&h, "home/.local/bin/claude", bad);
        let out = run(&h, &["setup", "claude-code"]);
        assert!(out.contains(why) && out.contains(".local/bin/claude"), "{out}");
        assert!(
            out.contains("One step is left") && out.contains("claude mcp add --transport stdio"),
            "{out}"
        );
        let settings = std::fs::read_to_string(h.at("claude/settings.json")).unwrap();
        assert!(settings.contains("hook prompt") && !settings.contains("mcp_tool"), "{settings}");
        let doctor = run(&h, &["doctor"]);
        assert!(doctor.contains(why) && doctor.contains(".local/bin/claude"), "{doctor}");
        // The next place has one that works.
        put(&h, "home/.bun/bin/claude", good);
        let out = run(&h, &["setup", "claude-code"]);
        assert!(out.contains("Done.") && out.contains("added at user scope"), "{out}");
        assert!(std::fs::read_to_string(h.at("claude/settings.json")).unwrap().contains("mcp_tool"));
    }
    // One whose child lives on and holds the output, and one that hangs at the change.
    let h = Home::new("holds");
    put(&h, "bin/claude", &good.replace("#!/bin/sh\n", "#!/bin/sh\n/bin/sleep 60 &\n"));
    assert!(run(&h, &["setup", "claude-code"]).contains("Done."));
    put(&h, "bin/claude", &good.replace("exit 0", "[ \"$1\" = --version ] || exec /bin/sleep 60"));
    let out = run(&h, &["setup", "claude-code"]);
    assert!(out.contains("perhaps not registered") && out.contains("`claude mcp list` says"), "{out}");
    assert!(out.contains("One step is left"), "{out}");
}

#[cfg(unix)]
fn script(h: &Home, to: &str, text: &str) {
    use std::os::unix::fs::PermissionsExt;
    let p = h.root.join(to);
    std::fs::create_dir_all(p.parent().unwrap()).unwrap();
    std::fs::write(&p, text).unwrap();
    std::fs::set_permissions(&p, std::fs::Permissions::from_mode(0o755)).unwrap();
}

/// The hooks stayed in if `claude` failed at removing the server, as it does when there
/// is none: they kept running after an uninstall.
#[cfg(unix)]
#[test]
fn the_hooks_go_whatever_claude_answers() {
    let claude = |then: &str| {
        format!("#!/bin/sh\n[ \"$1\" = --version ] && echo '2.1.200 (Claude Code)' && exit 0\n{then}\n")
    };
    let gone = claude("echo 'No MCP server named \"hippo-mem\" in user scope' >&2; exit 1");
    let fails = claude("echo 'no rights' >&2; exit 1");
    let hangs = "#!/bin/sh\nexec /bin/sleep 60\n".to_string();
    let ends = claude("exec /bin/sleep 60");
    // (claude, whether its record still has the server; None: no record)
    let cases = [
        (Some(&gone), Some(false)),
        (Some(&gone), None),
        (Some(&fails), Some(false)),
        (Some(&fails), Some(true)),
        (Some(&hangs), Some(false)),
        (Some(&hangs), Some(true)),
        (Some(&ends), Some(true)),
        (None, None),
        (None, Some(true)),
    ];
    for args in [&["uninstall"][..], &["setup", "claude-code", "--remove"]] {
        for (i, (exe, there)) in cases.iter().enumerate() {
            let h = Home::new(&format!("goes{i}"));
            script(&h, "bin/claude", &claude("exit 0"));
            let settings = h.at("claude/settings.json");
            h.write(
                &settings,
                &json!({"model": "x", "hooks": {"Stop": [{"hooks": [{"type": "command", "command": "mine"}]}]}}),
            );
            let before = h.json(&settings);
            let run = |args: &[&str]| h.run_with(&["bin"], args, "", &[("HIPPO_TEST_CLAUDE_MS", "1500")]);
            assert!(h.run_on(&["bin"], &["setup", "claude-code"], "").status.success());
            assert!(h.json(&settings).to_string().contains("hook prompt"));
            let record = h.at("claude/.claude.json");
            let other = json!({"command": "npx", "args": ["other"]});
            let mut servers = json!({"other": other});
            if *there == Some(true) {
                servers["hippo-mem"] = json!({"command": h.exe, "args": ["serve"]});
            }
            if there.is_some() {
                h.write(&record, &json!({"mcpServers": servers}));
            }
            match exe {
                Some(s) => script(&h, "bin/claude", s),
                None => std::fs::remove_file(h.root.join("bin/claude")).unwrap(),
            }
            let out = run(args);
            let text =
                String::from_utf8_lossy(&out.stdout).to_string() + &String::from_utf8_lossy(&out.stderr);
            assert_eq!(h.json(&settings), before, "{args:?} {i}: {text}");
            assert_eq!(out.status.success(), *there != Some(true), "{args:?} {i}: {text}");
            if *there == Some(true) {
                assert!(text.contains("claude mcp remove --scope user hippo-mem"), "{args:?} {i}: {text}");
                assert!(text.contains(".claude.json"), "{args:?} {i}: {text}");
            }
        }
        // Settings that can't be read: the server goes, the lines to take out are shown.
        let h = Home::new("unread");
        script(&h, "bin/claude", &format!("#!/bin/sh\necho \"$@\" >> '{}'\n", h.root.join("log").display()));
        assert!(h.run_on(&["bin"], &["setup", "claude-code"], "").status.success());
        let settings = h.at("claude/settings.json");
        let broken = format!("{{ broken\n{}", std::fs::read_to_string(&settings).unwrap());
        std::fs::write(&settings, &broken).unwrap();
        h.write(
            &h.at("claude/.claude.json"),
            &json!({"mcpServers": {"hippo-mem": {"command": h.exe, "args": ["serve"]}}}),
        );
        let out = h.run_on(&["bin"], args, "");
        let text = String::from_utf8_lossy(&out.stdout).to_string() + &String::from_utf8_lossy(&out.stderr);
        assert!(!out.status.success() && text.contains("Take hippo's entries out of it yourself"), "{text}");
        assert!(std::fs::read_to_string(h.root.join("log")).unwrap().contains("mcp remove"), "{text}");
        assert_eq!(std::fs::read_to_string(&settings).unwrap(), broken);
    }
}

/// A `claude` on PATH that fails at `mcp add` stopped setup before the hooks.
#[cfg(unix)]
#[test]
fn a_failing_add_leaves_one_step_and_the_hooks_go_in() {
    for at in ["bin/claude", "home/.local/bin/claude"] {
        let h = Home::new("addfails");
        script(
            &h,
            at,
            "#!/bin/sh\n[ \"$1\" = --version ] && echo 2.1.200 && exit 0\necho 'no rights' >&2; exit 1\n",
        );
        let out = h.run_on(&["bin"], &["setup", "claude-code"], "");
        let text = String::from_utf8_lossy(&out.stdout).to_string() + &String::from_utf8_lossy(&out.stderr);
        assert!(!out.status.success() && text.contains("no rights"), "{at}: {text}");
        assert!(
            text.contains("One step is left") && text.contains("claude mcp add --transport stdio"),
            "{at}: {text}"
        );
        assert!(h.json(&h.at("claude/settings.json")).to_string().contains("hook prompt"), "{at}: {text}");
    }
}

/// What a `claude` that never answers had started lived on. Another's process does.
#[cfg(unix)]
#[test]
fn at_a_time_out_all_of_claude_ends() {
    let h = Home::new("tree");
    let kids = h.root.join("kids");
    let hangs = "#!/bin/sh\n/bin/sleep 61 &\necho $! >> 'KIDS'\n(/bin/sleep 62 & echo $! >> 'KIDS'; wait)\n";
    script(&h, "bin/claude", &hangs.replace("KIDS", &kids.display().to_string()));
    let mut other = Command::new("/bin/sleep").arg("63").spawn().unwrap();
    h.run_with(&["bin"], &["setup", "claude-code"], "", &[("HIPPO_TEST_CLAUDE_MS", "1500")]);
    let alive = |id: &str| {
        let ps = Command::new("/bin/ps").args(["-o", "stat=", "-p", id]).output().unwrap();
        let stat = String::from_utf8_lossy(&ps.stdout).trim().to_string();
        !stat.is_empty() && !stat.starts_with('Z')
    };
    let ids = std::fs::read_to_string(&kids).unwrap();
    let left: Vec<&str> = ids.lines().filter(|id| alive(id)).collect();
    let others = alive(&other.id().to_string());
    let _ = other.kill();
    let _ = other.wait();
    assert!(ids.lines().count() >= 2 && left.is_empty(), "{left:?} of {ids}");
    assert!(others);
}

/// `claude` runs in a session of its own, so that the system does not stop it at our
/// terminal; Ctrl-C ends it with us all the same.
#[cfg(unix)]
#[test]
fn claude_runs_apart_and_ends_with_us() {
    // Ctrl-C, the terminal that closes, `kill`.
    for (sign, code) in [("-INT", 130), ("-HUP", 129), ("-TERM", 143)] {
        let h = Home::new("apart");
        let (stat, kid) = (h.root.join("stat"), h.root.join("kid"));
        let text = "#!/bin/sh\n/bin/ps -o stat= -p $$ > 'STAT'\n/bin/sleep 64 &\necho $! > 'KID.new'\n/bin/mv 'KID.new' 'KID'\nwait\n";
        let text =
            text.replace("STAT", &stat.display().to_string()).replace("KID", &kid.display().to_string());
        script(&h, "bin/claude", &text);
        let mut us = Command::new(&h.exe)
            .args(["setup", "claude-code"])
            .env_clear()
            .env("HOME", h.root.join("home"))
            .env("CLAUDE_CONFIG_DIR", h.at("claude"))
            .env("HIPPO_HOME", h.root.join("hippo-home"))
            .env("HIPPO_NO_MODEL", "1")
            .env("HIPPO_TEST_CLAUDE_AT_HOME", "1")
            .env("PATH", h.root.join("bin"))
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .spawn()
            .unwrap();
        let wait = |mut done: Box<dyn FnMut() -> bool + '_>| {
            (0..80).any(|_| {
                std::thread::sleep(std::time::Duration::from_millis(100));
                done()
            })
        };
        assert!(wait(Box::new(|| kid.exists())));
        let id = std::fs::read_to_string(&kid).unwrap().trim().to_string();
        let _ = Command::new("/bin/kill").args([sign, &us.id().to_string()]).status();
        let ended = wait(Box::new(|| us.try_wait().unwrap().is_some()));
        let alive = || {
            let ps = Command::new("/bin/ps").args(["-o", "stat=", "-p", &id]).output().unwrap();
            let stat = String::from_utf8_lossy(&ps.stdout).trim().to_string();
            !stat.is_empty() && !stat.starts_with('Z')
        };
        let gone = wait(Box::new(|| !alive()));
        if !gone {
            let _ = Command::new("/bin/kill").arg(&id).status();
        }
        let _ = us.kill();
        let ended = us.wait().unwrap().code().filter(|_| ended);
        assert!(ended == Some(code) && gone, "{sign}: ended {ended:?}, its child gone {gone}");
        assert!(std::fs::read_to_string(&stat).unwrap().contains('s'), "no session of its own");
    }
}

/// A server that names us and that setup did not write was "not registered".
#[cfg(unix)]
#[test]
fn a_server_setup_did_not_write_is_named_with_the_command_to_remove_it() {
    let h = Home::new("foreign");
    script(&h, "bin/claude", "#!/bin/sh\n[ \"$1\" = --version ] && echo 2.1.200\nexit 0\n");
    let text = |args: &[&str]| {
        let out = h.run_on(&["bin"], args, "");
        let text = String::from_utf8_lossy(&out.stdout).to_string() + &String::from_utf8_lossy(&out.stderr);
        assert!(out.status.success(), "{args:?}: {text}");
        text
    };
    let servers = json!({
        "hippo-mem": {"command": "/opt/membrain", "args": ["serve"]},
        "npx": {"command": "npx", "args": ["-y", "hippo-mem", "serve"]},
        "notes": {"command": h.exe, "args": ["serve"]},
        "hippo": {"command": "hippo", "args": ["mcp"]},
        "hippo-memory": {"command": "npx", "args": ["hippo-memory", "mcp"]}
    });
    for args in [
        &["setup", "claude-code", "--remove", "--dry-run"][..],
        &["setup", "claude-code", "--remove"],
        &["setup", "claude-code", "--remove"],
        &["uninstall", "--dry-run"],
        &["uninstall"],
        &["uninstall"],
    ] {
        if args.len() == 3 || args.len() == 1 {
            text(&["setup", "claude-code"]);
        }
        h.write(&h.at("claude/.claude.json"), &json!({"mcpServers": servers}));
        let out = text(args);
        for n in ["hippo-mem", "npx", "notes"] {
            let said = format!(
                "an entry called `{n}` is there, not written by setup; to remove it: claude mcp remove --scope user {n}\n"
            );
            assert_eq!(out.matches(&said).count(), 1, "{args:?} {n}: {out}");
        }
        assert!(
            !out.contains("was not registered") && !out.contains("called `hippo-memory`"),
            "{args:?}: {out}"
        );
        assert!(!out.contains("--scope user hippo\n"), "{args:?}: {out}");
    }
}

/// A `claude` that crashes, and a record that can't be read: one line of the trace, and
/// no word that the server is gone.
#[cfg(unix)]
#[test]
fn a_crash_is_one_line_and_a_broken_record_is_said() {
    let trace = "Traceback (most recent call last):\n  File \"x.py\", line 1\nValueError: no good\n";
    let node =
        "/x/cli.js:12\n  boom()\n  ^\n\nTypeError: no good\n    at boom (/x/cli.js:12)\n\nNode.js v22.1.0\n";
    for crash in [trace, node] {
        let h = Home::new("crash");
        let version = "[ \"$1\" = --version ] && echo 2.1.200 && exit 0\n";
        let crashes = format!("cat >&2 <<'END'\n{crash}END\nexit 1\n").replace("cat", "/bin/cat");
        let run = |record: &str, args: &[&str]| {
            script(&h, "bin/claude", &format!("#!/bin/sh\n{version}exit 0\n"));
            assert!(h.run_on(&["bin"], &["setup", "claude-code"], "").status.success());
            script(&h, "bin/claude", &format!("#!/bin/sh\n{version}{crashes}"));
            std::fs::write(h.at("claude/.claude.json"), record).unwrap();
            let out = h.run_on(&["bin"], args, "");
            let _ = std::fs::remove_file(h.at("claude/.claude.json"));
            let text =
                String::from_utf8_lossy(&out.stdout).to_string() + &String::from_utf8_lossy(&out.stderr);
            assert!(text.contains("Error: no good"), "{text}");
            for part in
                ["Traceback", "x.py", "cli.js", "Node.js", "start a new session", "not registered any more"]
            {
                assert!(!text.contains(part), "{part}: {text}");
            }
            assert!(!h.json(&h.at("claude/settings.json")).to_string().contains("hook prompt"), "{text}");
            (out.status.success(), text)
        };
        for args in [&["uninstall"][..], &["setup", "claude-code", "--remove"]] {
            let (ok, text) = run("{\"mcpServers\": {", args);
            assert!(
                ok && text.contains("could not be asked") && text.contains(".claude.json is not valid JSON"),
                "{text}"
            );
            let (ok, text) = run("{\"mcpServers\": {\"hippo-mem\": ", args);
            assert!(
                !ok && text.contains("NOT removed") && text.contains(".claude.json is not valid JSON"),
                "{text}"
            );
        }
        // One that crashes at once.
        script(&h, "bin/claude", &format!("#!/bin/sh\n{crashes}"));
        let out = h.run_on(&["bin"], &["setup", "claude-code"], "");
        let text = String::from_utf8_lossy(&out.stdout).to_string();
        assert!(text.contains("Error: no good") && !text.contains("Node.js"), "{text}");
    }
}

/// A folder that is called hippo-mem, among the arguments of another tool's server, is not us.
#[cfg(unix)]
#[test]
fn a_server_that_reads_a_folder_called_hippo_mem_is_not_ours() {
    let h = Home::new("folder");
    script(&h, "bin/claude", "#!/bin/sh\n[ \"$1\" = --version ] && echo 2.1.200\nexit 0\n");
    let folder = h.at("Dev/hippo-mem");
    std::fs::create_dir_all(&folder).unwrap();
    let fs = json!({"command": "npx", "args": ["-y", "fs", folder]});
    let run = json!({"command": "cargo", "args": ["run", "--manifest-path", folder.join("Cargo.toml")]});
    let servers = json!({
        "fs": fs, "far": {"command": "npx", "args": ["fs", "/gone/hippo-mem", "/x"]}, "cargo": run,
        "docs": {"command": "mkdocs", "args": ["-C", folder, "serve"]},
        "uvx": {"command": "sh", "args": ["-c", "exec hippo-mem serve"]},
        "old": {"command": "/x/hippo-mem-0.32.2", "args": ["serve"]}
    });
    h.write(&h.at("claude/.claude.json"), &json!({"mcpServers": servers}));
    h.write(&h.at(".cursor/mcp.json"), &json!({"mcpServers": servers}));
    std::fs::create_dir_all(h.at(".gemini")).unwrap();
    std::fs::write(
        h.at(".gemini/settings.json"),
        json!({"mcpServers": {"fs": fs, "far": {"command": "npx", "args": ["fs", "/gone/hippo-mem", "/x"]}}})
            .to_string(),
    )
    .unwrap();
    for args in [&["uninstall"][..], &["setup", "claude-code", "--remove"]] {
        let out = h.run_on(&["bin"], args, "");
        let text = String::from_utf8_lossy(&out.stdout).to_string() + &String::from_utf8_lossy(&out.stderr);
        for n in ["fs", "far", "cargo", "docs"] {
            assert!(!text.contains(&format!("called `{n}`")), "{args:?} {n}: {text}");
        }
        for n in ["uvx", "old"] {
            assert!(text.contains(&format!("called `{n}`")), "{args:?} {n}: {text}");
        }
        assert!(!text.contains("Dev/hippo-mem") && !text.contains(".gemini"), "{args:?}: {text}");
        if args.len() == 1 {
            assert!(text.contains("hippo-mem serve") && text.contains("/x/hippo-mem-0.32.2"), "{text}");
        }
    }
}

/// A `claude` that keeps its record as the real one does (2.1.358), and fails at the calls that
/// `FAIL` names: "add hippo-mem" fails at adding that one.
#[cfg(unix)]
const CLAUDE: &str = r#"#!/usr/bin/perl
use strict; use JSON::PP;
my $f = "$ENV{CLAUDE_CONFIG_DIR}/.claude.json";
if ($ARGV[0] eq "--version") { print "2.1.358 (Claude Code)\n"; exit 0 }
my $j = JSON::PP->new->pretty->canonical;
sub all { local $/; open(my $h, "<", $f) or return {}; my $t = <$h>; $j->decode($t) }
my $d = all(); my $s = $d->{mcpServers} ||= {};
my ($verb, $n, $after) = ($ARGV[1], "", "");
for my $i (0..$#ARGV) { $n = $ARGV[$i + 2] if $ARGV[$i] eq "--scope" }
$n = $ARGV[2] if $verb eq "get";
open(my $l, ">>", "$ENV{CLAUDE_CONFIG_DIR}/calls"); print $l join(" ", @ARGV[1..$#ARGV]), " | ", join(",", sort keys %$s), "\n";
if (open(my $h, "<", "$ENV{CLAUDE_CONFIG_DIR}/fail")) { while (<$h>) { chomp; if ($_ eq "$verb $n") { print STDERR "no rights\n"; exit 1 } exit 0 if $_ eq "lies $verb $n"; $after = $1 if $_ =~ /^(hangs|errs|breaks|empties) after \Q$verb $n\E$/ } }
if ($verb eq "get") { exit(exists $s->{$n} ? 0 : 1) }
if ($verb eq "remove") {
  if (!exists $s->{$n}) { print STDERR "No MCP server named \"$n\" in user scope\n"; exit 1 }
  delete $s->{$n};
} else {
  if (exists $s->{$n}) { print STDERR "MCP server $n already exists in user config\n"; exit 1 }
  if ($verb eq "add-json") { $s->{$n} = $j->decode($ARGV[-1]) }
  else { my $i = 0; $i++ while $ARGV[$i] ne "--"; $s->{$n} = {type => "stdio", command => $ARGV[$i + 1], args => [@ARGV[$i + 2..$#ARGV]], env => {}} }
}
open(my $h, ">", $f) or die; print $h $j->encode($d); close $h;
sleep 60 if $after eq "hangs";
if ($after eq "breaks") { open(my $b, ">", $f); print $b "{\"mcpServers\": {\"hip"; close $b; print STDERR "disk full\n"; exit 1 }
if ($after eq "empties") { open(my $b, ">", $f); close $b; exit 0 }
if ($after eq "errs") { print STDERR "boom\n"; exit 1 }
"#;

/// The server stayed at the first program's path: once that was deleted, recall was gone, and
/// setup and doctor said that all was well.
#[cfg(unix)]
#[test]
fn setup_moves_the_server_to_the_program_that_runs() {
    let h = Home::new("moved");
    script(&h, "bin/claude", CLAUDE);
    let record = h.at("claude/.claude.json");
    let me = h.exe.display().to_string();
    let run = |args: &[&str]| {
        let out = h.run_with(&["bin"], args, "", &[("HIPPO_TEST_CLAUDE_MS", "2500")]);
        let text = String::from_utf8_lossy(&out.stdout).to_string() + &String::from_utf8_lossy(&out.stderr);
        (out.status.code().unwrap(), text)
    };
    let fail = |at: &str| std::fs::write(h.at("claude/fail"), at).unwrap();
    let calls = || std::fs::read_to_string(h.at("claude/calls")).unwrap_or_default();
    let gone = "/gone/hippo-mem";
    let plain = json!({"type": "stdio", "command": gone, "args": ["serve"], "env": {}});
    let more = json!({"type": "stdio", "command": gone, "args": ["-n", "work", "serve"], "env": {"KEY": "s3cr\"et"}, "timeout": 9000});
    let other = json!({"command": gone, "args": ["serve"]});
    let set = |e: &Value| h.write(&record, &json!({"mcpServers": {"hippo-mem": e, "memory": other}}));
    let servers = || h.json(&record)["mcpServers"].clone();
    for old in [&plain, &more] {
        set(old);
        let (code, text) = run(&["doctor"]);
        assert!(code == 1 && text.contains("its program is gone (/gone/hippo-mem)"), "{text}");
        assert!(text.contains("setup claude-code") && !text.contains("registered in Claude Code"), "{text}");
        let (_, text) = run(&["setup", "claude-code", "--dry-run"]);
        assert!(
            text.contains(&format!("would move the MCP server `hippo-mem` from {gone} to {me}")),
            "{text}"
        );
        assert_eq!(servers()["hippo-mem"], *old);
        let _ = std::fs::remove_file(h.at("claude/calls"));
        let (code, text) = run(&["setup", "claude-code"]);
        assert!(code == 0 && text.contains(&format!("moved from {gone} to {me}")), "{text}");
        let mut new = old.clone();
        new["command"] = json!(me);
        assert_eq!(servers(), json!({"hippo-mem": new, "memory": other}), "{text}");
        // One of ours was there at each step.
        let steps = calls();
        assert!(steps.lines().all(|l| l.split(" | ").nth(1).unwrap().contains("hippo-mem")), "{steps}");
        let (code, text) = run(&["doctor"]);
        assert!(code == 0 && text.contains("registered in Claude Code"), "{text}");
        let (_, text) = run(&["setup", "claude-code"]);
        assert!(text.contains("already registered"), "{text}");
    }
    // Whatever fails: one of ours is there, and the user is told what to run.
    for (at, code_is, names) in [
        ("add hippo-mem-2\nadd-json hippo-mem-2", 1, "hippo-mem,memory"),
        ("remove hippo-mem", 1, "hippo-mem,memory"),
        ("add-json hippo-mem", 1, "hippo-mem-2,memory"),
        ("remove hippo-mem-2", 0, "hippo-mem,hippo-mem-2,memory"),
    ] {
        set(&more);
        fail(at);
        let (code, text) = run(&["setup", "claude-code"]);
        let now = servers();
        let mut there: Vec<&String> = now.as_object().unwrap().keys().collect();
        there.sort();
        assert_eq!(
            (code, there.iter().map(|s| s.as_str()).collect::<Vec<_>>().join(",").as_str()),
            (code_is, names),
            "{at}: {text}"
        );
        if code == 1 {
            assert!(text.contains("claude mcp add-json --scope user hippo-mem '"), "{at}: {text}");
            assert!(!text.contains("s3cr"), "a secret is shown: {text}");
            let both = text.contains("claude mcp remove --scope user hippo-mem\n");
            assert_eq!(text.contains("copy the values of `env` first"), both, "{at}: {text}");
        }
        fail("");
        // The next setup mends it, and nothing that was in it is lost.
        let (code, text) = run(&["setup", "claude-code"]);
        let mut new = more.clone();
        new["command"] = json!(me);
        assert_eq!((code, servers()), (0, json!({"hippo-mem": new, "memory": other})), "{at}: {text}");
    }
    // `claude` does its work and then hangs or fails: what counts is the record.
    for how in ["hangs", "errs"] {
        for step in ["add-json hippo-mem-2", "remove hippo-mem", "add-json hippo-mem", "remove hippo-mem-2"] {
            set(&more);
            fail(&format!("{how} after {step}"));
            let (code, text) = run(&["setup", "claude-code"]);
            let mut new = more.clone();
            new["command"] = json!(me);
            let there = json!({"hippo-mem": new, "memory": other});
            assert_eq!((code, servers()), (0, there), "{how} after {step}: {text}");
            assert!(
                text.contains("moved from") && !text.contains("still there"),
                "{how} after {step}: {text}"
            );
        }
    }
    // An entry under the old name goes only once the new one is seen.
    let mut old = more.clone();
    old["command"] = json!("/gone/hippo");
    h.write(&record, &json!({"mcpServers": {"hippo": old}}));
    fail("lies add-json hippo-mem");
    let (code, text) = run(&["setup", "claude-code"]);
    assert_eq!((code, servers()), (1, json!({"hippo": old})), "{text}");
    // Only the spare one has the values: the user is sent there.
    set(&more);
    fail("hangs after remove hippo-mem\nadd-json hippo-mem");
    let (code, text) = run(&["setup", "claude-code"]);
    assert_eq!((code, servers()["hippo-mem-2"]["env"].clone()), (1, more["env"].clone()), "{text}");
    assert!(
        text.contains("called `hippo-mem-2` now") && text.contains("<KEY from `hippo-mem-2` in "),
        "{text}"
    );
    fail("");
    // The new entry can't be added, the old one can: it is put back.
    set(&plain);
    std::fs::write(h.root.join("bin/claude"), CLAUDE.replace("if ($verb eq \"get\")", "if ($verb eq \"add\" && $n eq \"hippo-mem\" && $ARGV[-2] ne \"/gone/hippo-mem\") { print STDERR \"no\\n\"; exit 1 }\nif ($verb eq \"get\")")).unwrap();
    let (code, text) = run(&["setup", "claude-code"]);
    assert_eq!((code, servers()), (1, json!({"hippo-mem": plain, "memory": other})), "{text}");
    assert!(text.contains("It still runs /gone/hippo-mem"), "{text}");
    // Without `claude` the commands are given.
    std::fs::remove_file(h.root.join("bin/claude")).unwrap();
    let (code, text) = run(&["setup", "claude-code"]);
    assert!(code == 1 && text.contains("claude mcp remove --scope user hippo-mem"), "{text}");
    assert!(
        text.contains(&format!("claude mcp add --transport stdio --scope user hippo-mem -- {me} serve")),
        "{text}"
    );
}

/// A `.claude.json` that is JSON but no settings made setup panic. Other agents' files: what
/// stood where the servers belong was written over.
#[cfg(unix)]
#[test]
fn a_file_of_the_wrong_kind_is_named_and_left() {
    let h = Home::new("kind");
    script(&h, "bin/claude", CLAUDE);
    let run = |args: &[&str]| {
        let out = h.run_on(&["bin"], args, "");
        let text = String::from_utf8_lossy(&out.stdout).to_string() + &String::from_utf8_lossy(&out.stderr);
        (out.status.code().unwrap(), text)
    };
    let record = h.at("claude/.claude.json");
    let name = record.display().to_string();
    let none = format!("{name} holds no settings");
    let other = format!("{name} holds something else than servers under `mcpServers`");
    std::fs::create_dir_all(record.parent().unwrap()).unwrap();
    for (t, why) in [
        ("[]", &none),
        ("\"x\"", &none),
        (r#"{"mcpServers":[]}"#, &other),
        (r#"{"mcpServers":"x"}"#, &other),
        (r#"{"mcpServers":[{"command":"/x/hippo-mem","args":["serve"]}]}"#, &other),
    ] {
        std::fs::write(&record, t).unwrap();
        for (args, codes) in [
            (&["setup", "claude-code"][..], &[1][..]),
            (&["setup", "claude-code", "--dry-run"], &[0]),
            (&["doctor"], &[0]),
            (&["uninstall"], &[0, 1]),
            (&["setup", "claude-code", "--remove"], &[0, 1]),
        ] {
            let (code, text) = run(args);
            assert!(codes.contains(&code) && !text.contains("panicked"), "{t} {args:?}: {code} {text}");
            assert!(text.contains(why) || codes.len() > 1, "{t} {args:?}: {text}");
            assert_eq!(std::fs::read_to_string(&record).unwrap(), t, "{args:?}");
        }
    }
    let servers = [(".cursor/mcp.json", "cursor", "mcpServers"), (".cursor/hooks.json", "cursor", "hooks")];
    for (file, agent, key) in servers.into_iter().chain([("claude/settings.json", "claude-code", "hooks")]) {
        let text = json!({key: [{"a": 1}]}).to_string();
        std::fs::create_dir_all(h.at(file).parent().unwrap()).unwrap();
        std::fs::write(h.at(file), &text).unwrap();
        let _ = std::fs::remove_file(&record);
        let (code, said) = run(&["setup", agent]);
        assert!(code == 1 && said.contains(&format!("`{key}` is not an object; not touching it")), "{said}");
        assert_eq!(std::fs::read_to_string(h.at(file)).unwrap(), text);
        std::fs::remove_file(h.at(file)).unwrap();
    }
}

/// The record breaks while the server is moved: that is said, and nobody is sent to it for the
/// values of `env`. The old name counts as removed only once it is gone from the record.
#[cfg(unix)]
#[test]
fn a_record_that_breaks_or_keeps_the_old_name_is_told_as_it_is() {
    let h = Home::new("breaks");
    script(&h, "bin/claude", CLAUDE);
    let record = h.at("claude/.claude.json");
    let entry = |c: &str| json!({"type": "stdio", "command": c, "args": ["serve"], "env": {"KEY": "s3cret"}});
    let run = |name: &str, fail: &str| {
        h.write(&record, &json!({"mcpServers": {name: entry(&format!("/gone/{name}"))}}));
        std::fs::write(h.at("claude/fail"), fail).unwrap();
        let out = h.run_on(&["bin"], &["setup", "claude-code"], "");
        let text = String::from_utf8_lossy(&out.stdout).to_string() + &String::from_utf8_lossy(&out.stderr);
        (out.status.code().unwrap(), text)
    };
    let broken = format!("{} is not valid JSON", record.display());
    let steps = ["add-json hippo-mem-2", "remove hippo-mem", "add-json hippo-mem", "remove hippo-mem-2"];
    for step in steps {
        let (code, text) = run("hippo-mem", &format!("breaks after {step}"));
        assert!(text.contains(&broken) && text.contains("Put that file right first"), "{step}: {text}");
        assert!(!text.contains("No entry is seen") && !text.contains("<KEY from"), "{step}: {text}");
        assert!(code == 1 && !text.contains("s3cret"), "{step}: {code} {text}");
    }
    for step in steps {
        let (code, text) = run("hippo-mem", &format!("empties after {step}"));
        assert!(
            code == 1 && text.contains(&format!("{} is empty", record.display())),
            "{step}: {code} {text}"
        );
        assert!(!text.contains("moved from") && !text.contains("<KEY from"), "{step}: {text}");
    }
    for fail in ["lies remove hippo", "breaks after remove hippo", "empties after remove hippo"] {
        let (code, text) = run("hippo", fail);
        assert!(
            code == 1 && text.contains("could not remove the server's old name, `hippo`"),
            "{fail}: {text}"
        );
        assert!(!text.contains("removed the server's old name"), "{fail}: {text}");
    }
    let (code, text) = run("hippo", "");
    assert!(code == 0 && text.contains("removed the server's old name, `hippo`"), "{text}");
}

/// One event that is no list was passed over: setup said that all was done, and doctor "ok".
#[cfg(unix)]
#[test]
fn an_event_of_the_wrong_kind_is_named_and_not_passed_over() {
    let h = Home::new("event");
    script(&h, "bin/claude", CLAUDE);
    let run = |args: &[&str]| {
        let out = h.run_on(&["bin"], args, "");
        let text = String::from_utf8_lossy(&out.stdout).to_string() + &String::from_utf8_lossy(&out.stderr);
        (out.status.code().unwrap(), text)
    };
    for (agent, name, file, event) in [
        ("claude-code", "Claude Code", "claude/settings.json", "SessionStart"),
        ("cursor", "Cursor", ".cursor/hooks.json", "sessionStart"),
        ("gemini", "Gemini CLI", ".gemini/settings.json", "SessionStart"),
        ("codex", "Codex", ".codex/hooks.json", "SessionStart"),
        ("copilot", "Copilot CLI", ".copilot/hooks/hippo-mcp.json", "sessionStart"),
        ("factory", "Factory", ".factory/settings.json", "SessionStart"),
        ("qwen", "Qwen Code", ".qwen/settings.json", "SessionStart"),
    ] {
        let file = h.at(file);
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        for wrong in [json!("x"), json!({"a": 1}), json!(3)] {
            let text = json!({"hooks": {event: wrong, "Mine": []}}).to_string();
            std::fs::write(&file, &text).unwrap();
            let (code, said) = run(&["setup", agent]);
            assert!(
                code == 1 && said.contains(&format!("`hooks.{event}` is not ")),
                "{agent}: {code} {said}"
            );
            assert!(said.contains(&file.display().to_string()), "{agent}: {said}");
            assert_eq!(std::fs::read_to_string(&file).unwrap(), text, "{agent}");
            let (_, said) = run(&["doctor"]);
            assert!(!said.contains(&format!("ok  {name} hooks")), "{agent}: {said}");
            assert!(said.contains(&format!("hooks.{event}")), "{agent}: {said}");
        }
        // Nothing is lost with `null`: our hook goes in. For Qwen Code it is refused.
        if agent == "qwen" {
            continue;
        }
        std::fs::write(&file, json!({"hooks": {event: null}}).to_string()).unwrap();
        let (code, said) = run(&["setup", agent]);
        assert_eq!(code, 0, "{agent}: {said}");
        // Claude Code's start has further ones, for all notes.
        let ours = if agent == "claude-code" { 3 } else { 1 };
        assert_eq!(h.json(&file)["hooks"][event].as_array().map(Vec::len), Some(ours), "{agent}: {said}");
        std::fs::remove_file(&file).unwrap();
    }
}

/// Without our hooks, doctor said "not set up" and nothing of a `.claude.json` that is broken.
#[cfg(unix)]
#[test]
fn doctor_names_a_broken_record_where_nothing_is_set_up() {
    let h = Home::new("bare");
    script(&h, "bin/claude", CLAUDE);
    let record = h.at("claude/.claude.json");
    std::fs::create_dir_all(record.parent().unwrap()).unwrap();
    let doctor = || {
        let out = h.run_on(&["bin"], &["doctor"], "");
        assert!(out.status.success());
        String::from_utf8_lossy(&out.stdout).to_string()
    };
    let name = record.display().to_string();
    assert!(!doctor().contains(&name));
    for right in ["{}", r#"{"mcpServers":{}}"#, r#"{"a":1,"mcpServers":null}"#] {
        std::fs::write(&record, right).unwrap();
        assert!(!doctor().contains(&name), "{right}: {}", doctor());
    }
    for wrong in ["[]", r#"{"mcpServers":[]}"#, r#"{"mcpServers":{"#, ""] {
        std::fs::write(&record, wrong).unwrap();
        let said = doctor();
        assert!(said.lines().any(|l| l.starts_with("!!  ") && l.contains(&name)), "{wrong}: {said}");
    }
}

/// What `setup` and `uninstall --dry-run` say beforehand is what is done.
#[cfg(unix)]
#[test]
fn a_preview_promises_nothing_that_a_broken_record_prevents() {
    let h = Home::new("before");
    script(&h, "bin/claude", CLAUDE);
    let record = h.at("claude/.claude.json");
    std::fs::create_dir_all(record.parent().unwrap()).unwrap();
    let run = |args: &[&str]| {
        let out = h.run_on(&["bin"], args, "");
        let text = String::from_utf8_lossy(&out.stdout).to_string() + &String::from_utf8_lossy(&out.stderr);
        (out.status.code().unwrap(), text)
    };
    std::fs::write(&record, "[]").unwrap();
    for args in [&["setup", "--dry-run"][..], &["setup", "--yes"]] {
        let (code, said) = run(args);
        assert!(code == 1 && !said.contains("register the MCP server"), "{args:?}: {said}");
        assert!(said.contains(&format!("left alone: {} holds no settings", record.display())), "{said}");
    }
    std::fs::remove_file(h.at("claude/settings.json")).unwrap();
    let ours = r#"{"mcpServers":[{"command":"/x/hippo-mem","args":["serve"]}]}"#;
    std::fs::write(&record, ours).unwrap();
    for args in [&["uninstall", "--dry-run"][..], &["uninstall"]] {
        let (code, said) = run(args);
        assert!(code == 1 && !said.contains("remove the MCP server"), "{args:?}: {said}");
        assert!(
            said.contains("Hippo is still in these files") && said.contains("yourself"),
            "{args:?}: {said}"
        );
        assert_eq!(std::fs::read_to_string(&record).unwrap(), ours);
    }
}

/// A project's path with our name in it is no entry of ours: `uninstall` ended with an error.
#[cfg(unix)]
#[test]
fn only_what_stands_where_servers_belong_is_ours_in_a_broken_record() {
    let h = Home::new("path");
    script(&h, "bin/claude", CLAUDE);
    let record = h.at("claude/.claude.json");
    let projects = json!({"/x/hippo-mem": {}});
    let fs = json!({"command": "fs", "args": ["/x/hippo-mem/docs"]});
    let ours = json!({"command": "/x/hippo-mem", "args": ["serve"]});
    for (servers, there) in [
        (json!([]), false),
        (json!([fs]), false),
        (json!("x"), false),
        (json!([fs, ours]), true),
        (json!([{"hippo-mem": ours}]), true),
        (json!([[{"name": "hippo-mem", "command": "/x/run"}]]), true),
        (json!(["npx -y hippo-mem serve"]), true),
    ] {
        h.write(&record, &json!({"mcpServers": servers, "projects": projects}));
        for args in [&["uninstall"][..], &["uninstall", "--dry-run"]] {
            let out = h.run_on(&["bin"], args, "");
            let text =
                String::from_utf8_lossy(&out.stdout).to_string() + &String::from_utf8_lossy(&out.stderr);
            assert_eq!(out.status.code(), Some(i32::from(there)), "{servers} {args:?}: {text}");
            assert_eq!(text.contains("Hippo is still in these files"), there, "{servers} {args:?}: {text}");
        }
    }
}

/// A server by a link or by PATH that leads to this program is right as it is; one that runs
/// another program than the hooks is said. The other agents' too, if it is gone.
#[cfg(unix)]
#[test]
fn doctor_looks_where_the_servers_programs_are() {
    let h = Home::new("where");
    script(&h, "bin/claude", CLAUDE);
    std::os::unix::fs::symlink(&h.exe, h.root.join("bin/hippo-mem")).unwrap();
    let link = h.root.join("bin/hippo-mem").display().to_string();
    let run = |args: &[&str]| {
        let out = h.run_on(&["bin"], args, "");
        (out.status.code().unwrap(), String::from_utf8_lossy(&out.stdout).to_string())
    };
    let set = |c: &str| {
        let e = json!({"command": c, "args": ["serve"]});
        h.write(&h.at("claude/.claude.json"), &json!({"mcpServers": {"hippo-mem": e}}));
    };
    for c in [link.as_str(), "hippo-mem"] {
        set(c);
        let (code, text) = run(&["setup", "claude-code"]);
        assert!(code == 0 && text.contains("already registered"), "{text}");
        assert_eq!(h.json(&h.at("claude/.claude.json"))["mcpServers"]["hippo-mem"]["command"], c);
        assert_eq!(run(&["doctor"]).0, 0);
    }
    let copy = h.root.join("other/hippo-mem");
    std::fs::create_dir_all(copy.parent().unwrap()).unwrap();
    std::fs::copy(&h.exe, &copy).unwrap();
    set(&copy.display().to_string());
    let (code, text) = run(&["doctor"]);
    assert!(code == 0 && text.contains("!!  MCP server `hippo-mem`: it runs"), "{text}");
    set("hippo-mem");
    for (agent, file) in [
        ("cursor", ".cursor/mcp.json"),
        ("codex", ".codex/config.toml"),
        ("opencode", ".config/opencode/opencode.json"),
    ] {
        std::fs::create_dir_all(h.at(file).parent().unwrap()).unwrap();
        run(&["setup", agent]);
        let text = std::fs::read_to_string(h.at(file)).unwrap();
        std::fs::write(h.at(file), text.replace(&h.exe.display().to_string(), "/gone/hippo-mem")).unwrap();
        let (code, said) = run(&["doctor"]);
        assert!(code == 1 && said.contains("its program is gone (/gone/hippo-mem)"), "{agent}: {said}");
        assert!(said.contains(&format!("setup {agent}")), "{said}");
        run(&["setup", agent]);
        assert_eq!(run(&["doctor"]).0, 0, "{agent}");
    }
}

/// `uninstall` and `setup` took a person's own command away with the hook in it.
#[cfg(unix)]
#[test]
fn a_line_of_the_users_with_our_hook_in_it_stays() {
    let h = Home::new("lines");
    script(&h, "bin/claude", CLAUDE);
    let settings = h.at("claude/settings.json");
    let theirs = [
        "my-backup.sh && /x/hippo-mem hook stop",
        "A=1 /x/hippo-mem hook stop",
        "/x/hippo-mem hook stop | tee /tmp/l",
        "/x/hippo-mem hook stop 2>/tmp/l",
        "my-backup.sh && /x/hippo hook stop",
        "/x/hippo-mem hook stop; my-backup.sh",
        "$(which hippo-mem) hook stop",
        "/x/hippo-mem list",
    ];
    let hook = |c: &str| json!({"hooks": [{"type": "command", "command": c}]});
    let only = json!({"hooks": {"Stop": theirs.map(hook)}});
    let mut all = only.clone();
    all["hooks"]["Stop"].as_array_mut().unwrap().push(hook("/x/hippo-mem hook stop"));
    h.write(&settings, &all);
    let run = |args: &[&str]| String::from_utf8_lossy(&h.run_on(&["bin"], args, "").stdout).to_string();
    let said = run(&["setup", "claude-code"]);
    let stop = h.json(&settings)["hooks"]["Stop"].to_string();
    for c in theirs {
        // Only `uninstall` names what is no hook of ours.
        assert!((said.contains(c) || c.ends_with(" list")) && stop.contains(c), "{c}: {said}");
    }
    assert_eq!(stop.matches("hook stop").count(), 8, "{stop}");
    let said = run(&["uninstall"]);
    assert_eq!(h.json(&settings), only, "{said}");
    for c in theirs {
        assert!(said.split("These still name").nth(1).unwrap().contains(c), "{c}: {said}");
    }
}

/// A hook of ours without `timeout` stopped setup: "`hooks.Stop` is not an object".
#[cfg(unix)]
#[test]
fn a_hook_of_ours_without_a_timeout_does_not_stop_setup() {
    let h = Home::new("timeout");
    script(&h, "bin/claude", CLAUDE);
    let settings = h.at("claude/settings.json");
    h.write(
        &settings,
        &json!({"hooks": {"Stop": [{"hooks": [{"type": "command", "command": "/x/hippo-mem hook stop"}]}]}}),
    );
    let out = h.run_on(&["bin"], &["setup", "claude-code"], "");
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    let stop = &h.json(&settings)["hooks"]["Stop"];
    assert_eq!(stop.as_array().unwrap().len(), 1, "{stop}");
    assert_eq!(stop[0]["hooks"][0]["command"], format!("{} hook stop", h.exe.display()));
    assert_eq!(stop[0]["hooks"][0]["timeout"], 15);
}

/// Entries of ours that somebody wrote by hand are named in every file, other tools never.
#[cfg(unix)]
#[test]
fn entries_by_hand_are_named_and_names_that_begin_alike_are_not() {
    let entry = |c: &str, a: &[&str]| (c.to_string(), a.iter().map(|x| x.to_string()).collect::<Vec<_>>());
    let ours = [
        entry("/gone dir/hippo-mem", &["-n", "x", "serve"]),
        entry("env", &["A=1", "/gone/hippo-mem", "serve"]),
        entry("sh", &["-c", "exec '/gone dir/hippo-mem' serve"]),
        entry("npx", &["-y", "hippo-mem@latest", "serve"]),
        entry("npx", &["-y", "hippo-mem", "--db", "/x/y.db", "serve"]),
        entry("sh", &["-c", "/gone/hippo-mem serve 2>>/tmp/log"]),
        entry("timeout", &["5", "/gone/hippo-mem", "serve"]),
        // Not surely: without a command that removes it.
        entry("mcp-proxy", &["--port", "80", "/gone/hippo-mem", "serve"]),
        entry("ssh", &["host", "hippo-mem", "serve"]),
        entry("cargo", &["run", "--bin", "hippo-mem", "--", "serve"]),
        entry("node", &["/u/node_modules/hippo-mem/bin/cli.js", "serve"]),
    ];
    let sure = 7;
    let theirs = [
        entry("/x/hippo-membrane", &["serve"]),
        entry("/x/hippo-mem-proxy", &["serve"]),
        entry("mkdocs", &["-C", "/gone/hippo-mem", "serve"]),
    ];
    for (i, (command, args)) in ours.iter().chain(&theirs).enumerate() {
        let one = json!({"mcpServers": {"mine": {"command": command, "args": args}}});
        let files = [
            ("claude/.claude.json", one.to_string()),
            (".cursor/mcp.json", one.to_string()),
            (".gemini/settings.json", serde_json::to_string_pretty(&one).unwrap()),
            (
                ".codex/config.toml",
                format!("[mcp_servers.mine]\ncommand = {}\nargs = {}\n", json!(command), json!(args)),
            ),
        ];
        let h = Home::new("by-hand");
        script(&h, "bin/claude", "#!/bin/sh\n[ \"$1\" = --version ] && echo 2.1.200\nexit 0\n");
        for (file, text) in &files {
            std::fs::create_dir_all(h.at(file).parent().unwrap()).unwrap();
            std::fs::write(h.at(file), text).unwrap();
        }
        let out = String::from_utf8_lossy(&h.run_on(&["bin"], &["uninstall"], "").stdout).to_string();
        let named = out.split("What stays").next().unwrap();
        for (file, text) in &files {
            assert_eq!(&std::fs::read_to_string(h.at(file)).unwrap(), text, "{out}");
            let said = match *file {
                "claude/.claude.json" => named.contains("called `mine`"),
                f => named.contains(f),
            };
            assert_eq!(said, i < ours.len(), "{file} {text}: {out}");
            assert_eq!(named.contains("look at it yourself"), (sure..ours.len()).contains(&i), "{out}");
            assert_eq!(named.contains("claude mcp remove"), i < sure, "{out}");
        }
    }
}

/// `hippo-mem-0.33.0` set up, another version or the plain name after it: one server, no hook
/// twice, and all of it goes.
#[cfg(unix)]
#[test]
fn versions_by_name_know_each_others_entries() {
    let mut h = Home::new("versions");
    let one = h.exe.with_file_name("hippo-mem-0.33.0");
    let two = h.exe.with_file_name("hippo-mem-0.33.1");
    std::fs::copy(&h.exe, &one).unwrap();
    std::fs::copy(&h.exe, &two).unwrap();
    let plain = h.exe.clone();
    let theirs = json!({"mcpServers": {"mine": {"command": "x"}}});
    for (a, b) in [(&one, &two), (&one, &plain), (&plain, &one)] {
        h.write(&h.at(".cursor/mcp.json"), &theirs);
        h.write(&h.at("claude/settings.json"), &json!({"model": "x"}));
        let mut run = |exe: &PathBuf, args: &[&str]| {
            h.exe = exe.clone();
            let out = h.run_on(&["bin"], args, "");
            String::from_utf8_lossy(&out.stdout).to_string() + &String::from_utf8_lossy(&out.stderr)
        };
        let mut said = String::new();
        for exe in [a, b] {
            run(exe, &["setup", "cursor"]);
            said = run(exe, &["setup", "claude-code"]);
        }
        assert!(!said.contains("hooks.PostToolUse"), "{said}");
        let servers = h.json(&h.at(".cursor/mcp.json"))["mcpServers"].clone();
        assert_eq!(servers.as_object().unwrap().len(), 2, "{servers}");
        assert_eq!(servers["hippo-mem"]["command"], b.display().to_string());
        let hooks = h.json(&h.at("claude/settings.json"))["hooks"].to_string();
        // Each of the three once, by the later program.
        let of = |x: &PathBuf| hooks.matches(&format!("{} hook session-start", x.display())).count();
        assert_eq!((hooks.matches("hook session-start").count(), of(b)), (3, 3), "{hooks}");
        h.exe = a.clone();
        let out = h.run_on(&["bin"], &["uninstall"], "");
        let out = String::from_utf8_lossy(&out.stdout).to_string();
        assert_eq!(h.json(&h.at(".cursor/mcp.json")), theirs, "{out}");
        assert_eq!(h.json(&h.at("claude/settings.json")), json!({"model": "x"}), "{out}");
        assert!(!out.contains("still name"), "{out}");
    }
}

/// `nohup hippo-mem setup` goes on when the terminal closes.
#[cfg(unix)]
#[test]
fn a_signal_that_is_ignored_stays_ignored() {
    let h = Home::new("nohup");
    let up = h.root.join("up");
    let text = format!("#!/bin/sh\necho > '{}'\n/bin/sleep 2\necho 2.1.200\n", up.display());
    script(&h, "bin/claude", &text);
    let mut us = Command::new("/bin/sh")
        .args(["-c", "trap '' HUP; exec \"$0\" setup claude-code"])
        .arg(&h.exe)
        .env_clear()
        .env("HOME", h.root.join("home"))
        .env("CLAUDE_CONFIG_DIR", h.at("claude"))
        .env("HIPPO_HOME", h.root.join("hippo-home"))
        .env("HIPPO_NO_MODEL", "1")
        .env("HIPPO_TEST_CLAUDE_AT_HOME", "1")
        .env("PATH", h.root.join("bin"))
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .unwrap();
    for _ in 0..100 {
        std::thread::sleep(std::time::Duration::from_millis(50));
        if up.exists() {
            break;
        }
    }
    let _ = Command::new("/bin/kill").args(["-HUP", &us.id().to_string()]).status();
    let code = us.wait().unwrap().code();
    assert!(code.is_some_and(|c| c != 129), "{code:?}");
    assert!(h.at("claude/settings.json").exists());
}

/// The program under another name (`hippo-mem-0.32.2`): its own entries stayed.
#[test]
fn a_renamed_program_takes_out_what_it_set_up() {
    let mut h = Home::new("renamed");
    let to = h.exe.with_file_name(if cfg!(windows) { "memory tool.exe" } else { "memory tool" });
    std::fs::rename(&h.exe, &to).unwrap();
    h.exe = to;
    let theirs = json!({"mcpServers": {"mine": {"command": "x"}}});
    h.write(&h.at(".cursor/mcp.json"), &theirs);
    h.write(&h.at("claude/settings.json"), &json!({"model": "x"}));
    let run = |args: &[&str]| {
        let out = h.run_on(&["bin"], args, "");
        String::from_utf8_lossy(&out.stdout).to_string() + &String::from_utf8_lossy(&out.stderr)
    };
    run(&["setup", "cursor"]);
    run(&["setup", "cursor"]);
    run(&["setup", "claude-code"]);
    let hooks = h.json(&h.at("claude/settings.json"));
    run(&["setup", "claude-code"]);
    assert_eq!(h.json(&h.at("claude/settings.json")), hooks, "set up again");
    assert_eq!(h.json(&h.at(".cursor/mcp.json"))["mcpServers"].as_object().unwrap().len(), 2);
    let out = run(&["uninstall"]);
    assert_eq!(h.json(&h.at(".cursor/mcp.json")), theirs, "{out}");
    assert_eq!(h.json(&h.at("claude/settings.json")), json!({"model": "x"}), "{out}");
    assert!(!h.at(".cursor/hooks.json").exists(), "{out}");
}

/// HF_HUB_OFFLINE was ignored: setup fetched the models all the same.
#[test]
fn offline_nothing_is_downloaded() {
    let h = Home::new("offline");
    // Were anything asked for, it would be from here.
    let door = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    door.set_nonblocking(true).unwrap();
    let proxy = format!("http://{}", door.local_addr().unwrap());
    for v in ["1", "true", "ON"] {
        let env = [
            ("HIPPO_NO_MODEL", "false"),
            ("HF_HUB_OFFLINE", v),
            ("ALL_PROXY", &proxy),
            ("HTTPS_PROXY", &proxy),
        ];
        let run = |args: &[&str]| {
            let out = h.run_with(&["bin"], args, "", &env);
            let text =
                String::from_utf8_lossy(&out.stdout).to_string() + &String::from_utf8_lossy(&out.stderr);
            assert!(out.status.success() && door.accept().is_err(), "{args:?}: {text}");
            assert!(!text.contains("downloading") && !text.contains("290 MB"), "{args:?}: {text}");
            text
        };
        let out = run(&["setup", "codex"]);
        assert!(
            out.contains("NOT there: embeddings, reranker, sentence encoder. HF_HUB_OFFLINE is set"),
            "{out}"
        );
        assert!(out.contains("share words with the question") && out.contains("Done."), "{out}");
        assert!(run(&["doctor"]).contains("not downloaded: HF_HUB_OFFLINE is set"));
        let saved = run(&["remember", "The kiln heats to 900 degrees"]);
        assert!(saved.contains("not on disk, and HF_HUB_OFFLINE is set"), "{saved}");
        assert!(run(&["recall", "kiln degrees"]).contains("900 degrees"));
        // The server that starts in a session.
        let out = h.run_with(&["bin"], &["serve"], "", &env);
        let said = String::from_utf8_lossy(&out.stderr);
        assert!(said.contains("HF_HUB_OFFLINE is set") && door.accept().is_err(), "{said}");
        assert!(!said.contains("downloading") && !said.contains("models ready"), "{said}");
    }
}

/// From `hippo` to `hippo-mem`: the new name is added before the old goes, the
/// old hooks are replaced, and theirs is never touched.
#[cfg(unix)]
#[test]
fn claude_code_moves_from_the_old_name() {
    let h = Home::new("upgrade");
    let log = h.at("claude/calls");
    script(&h, "bin/claude", CLAUDE);
    let old = json!({"command": "/old/bin/hippo", "args": ["serve"]});
    h.write(&h.at("claude/.claude.json"), &json!({"mcpServers": {"hippo": old}}));
    let hook =
        json!([{"hooks": [{"type": "command", "command": "/old/bin/hippo hook prompt", "timeout": 15}]}]);
    h.write(&h.at("claude/settings.json"), &json!({"hooks": {"UserPromptSubmit": hook}}));
    let doctor = h.run_on(&["bin"], &["doctor"], "");
    let said = String::from_utf8_lossy(&doctor.stdout).to_string();
    assert!(
        said.contains("under its old name") && said.contains("its program is gone (/old/bin/hippo)"),
        "{said}"
    );
    assert_eq!(doctor.status.code(), Some(1));
    let _ = std::fs::remove_file(&log);
    h.ok(&["setup", "claude-code"]);
    let calls = std::fs::read_to_string(&log).unwrap();
    let calls: Vec<&str> = calls.lines().filter(|l| !l.starts_with("get")).collect();
    assert_eq!(calls.len(), 2, "{calls:?}");
    assert!(calls[0].starts_with("add --transport stdio --scope user hippo-mem -- "), "{calls:?}");
    assert_eq!(calls[1], "remove --scope user hippo | hippo,hippo-mem");
    let s = std::fs::read_to_string(h.at("claude/settings.json")).unwrap();
    assert!(!s.contains("/old/bin/hippo") && s.contains("hippo-mem hook prompt"), "{s}");
}

#[test]
fn hooks_an_earlier_setup_put_in_hippo_json_move_out() {
    let h = Home::new("move");
    let old = h.at(".copilot/hooks/hippo.json");
    let cmd = |e: &str| json!([{"type": "command", "command": format!("/old/bin/hippo hook {e} --format copilot"), "timeoutSec": 15}]);
    h.write(&old, &json!({"version": 1, "hooks": {"sessionStart": cmd("session-start"), "userPromptSubmitted": cmd("prompt")}}));
    let doctor = h.ok(&["doctor"]);
    assert!(doctor.contains("!!  Copilot CLI hooks"), "{doctor}");
    h.ok(&["setup", "copilot"]);
    assert!(!old.exists(), "ours moved to its own file, or both would run");
    assert!(h.at(".copilot/hooks/hippo-mcp.json").exists());
    h.ok(&["setup", "copilot", "--remove"]);
    assert!(!h.at(".copilot/hooks/hippo-mcp.json").exists());
}

#[test]
fn doctor_reports_the_other_tool() {
    let h = Home::new("doctor");
    let quiet = h.ok(&["doctor"]);
    assert!(!quiet.contains("another"), "{quiet}");

    h.write(&h.at("claude/settings.json"), &their_settings());
    h.write(&h.at(".copilot/hooks/hippo.json"), &their_copilot_hooks());
    h.write(&h.at(".copilot/mcp-config.json"), &json!({"mcpServers": {"hippo": their_server()}}));
    h.other_hippo();
    // An update leaves a link with our old name; on Windows the old program is
    // still there.
    #[cfg(unix)]
    std::os::unix::fs::symlink(&h.exe, h.root.join("ours/hippo")).unwrap();
    #[cfg(windows)]
    std::fs::copy(&h.exe, h.root.join("ours/hippo.exe")).unwrap();
    let doctor = |path: &[&str]| {
        let out = h.run_on(path, &["doctor"], "");
        assert!(out.status.success());
        String::from_utf8_lossy(&out.stdout).to_string()
    };
    let ours_first = doctor(&["ours", "bin"]);
    let line = |text: &str, what: &str| {
        text.lines()
            .find(|l| l.contains(what))
            .unwrap_or_else(|| panic!("no {what:?} in:\n{text}"))
            .to_string()
    };
    let path = line(&ours_first, "another tool called `hippo` is there");
    assert!(path.contains(&h.root.join("bin").display().to_string()), "{path}");
    let hooks = line(&ours_first, "settings.json has another tool's hooks");
    assert!(hooks.starts_with("!!") && hooks.contains("hippo context") && hooks.contains("PATH"), "{hooks}");
    assert!(line(&ours_first, "hippo.json has another tool's hooks").starts_with("!!"));
    assert!(ours_first.contains("Copilot CLI MCP server: not set up"), "theirs is not ours:\n{ours_first}");

    let theirs_first = doctor(&["bin", "ours"]);
    assert!(
        line(&theirs_first, "settings.json has another tool's hooks").starts_with("ok"),
        "{theirs_first}"
    );
}

#[test]
fn team_advice_names_only_our_files() {
    let h = Home::new("team");
    let repo = h.root.join("shop");
    std::fs::create_dir_all(repo.join(".git")).unwrap();
    let mut c = Command::new(&h.exe);
    let out = c
        .args(["team", "init"])
        .current_dir(&repo)
        .env("HOME", h.root.join("home"))
        .env("USERPROFILE", h.root.join("home"))
        .env("HIPPO_HOME", h.root.join("hippo-home"))
        .env("HIPPO_NO_MODEL", "1")
        .output()
        .unwrap();
    let text = String::from_utf8_lossy(&out.stdout).to_string();
    let want = "git add .hippo/memories.jsonl .hippo/.gitattributes";
    assert!(text.contains(want), "{text}{}", String::from_utf8_lossy(&out.stderr));
    for doc in ["README.md", "docs/cli.md"] {
        let t = std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(doc)).unwrap();
        assert!(t.contains(want) && !t.contains("git add .hippo "), "{doc}");
    }
}
