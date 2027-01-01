//! End to end, as a user would: `hippo-mem setup <agent>` for every agent in a
//! throwaway home, then the hook commands exactly as setup wrote them, run
//! through the shell the agent uses, then `hippo-mem doctor`, then `--remove`.
//! Keyword-only (`HIPPO_NO_MODEL=1`) and offline.
//!
//! The binary is copied to a folder with a space in its name, so the hook
//! commands need quoting. Shells:
//! - macOS and Linux: `sh -c`, as Claude Code runs shell-form hooks.
//! - Windows: Git Bash (`bash.exe -c`), which Claude Code uses when Git for
//!   Windows is installed. It finds it as Claude Code does: from
//!   `CLAUDE_CODE_GIT_BASH_PATH`, else next to `git.exe`. Claude Code falls
//!   back to PowerShell without Git Bash; PowerShell cannot run a quoted
//!   path, so that is checked with a second copy of the binary at a path
//!   without spaces. Under CI both shells must be found.
//!
//! Nothing here reads or writes the real home: HOME, USERPROFILE, APPDATA,
//! XDG_CONFIG_HOME and every agent-specific variable point into a temp
//! folder, `claude` on PATH is a fake that records its arguments, and the
//! test fails if any config lands outside that folder.

use serde_json::{Value, json};
use std::ffi::OsString;
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

const AGENTS: [&str; 16] = [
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
    "opencode",
    "windsurf",
    "antigravity",
    "kiro",
    "amp",
    "qwen",
];

struct Sandbox {
    root: PathBuf,
    home: PathBuf,
    appdata: PathBuf,
    fake_bin: PathBuf,
}

impl Sandbox {
    fn new() -> Self {
        let root = std::env::temp_dir().join(format!("hippo-e2e-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        // Canonical, so paths compare equal to what hippo writes (macOS /var -> /private/var).
        let root = dunce::canonicalize(&root).unwrap();
        let home = root.join("home");
        let appdata = home.join("AppData").join("Roaming");
        let fake_bin = root.join("fake-bin");
        for d in [&home, &appdata, &fake_bin] {
            std::fs::create_dir_all(d).unwrap();
        }
        let s = Sandbox { root, home, appdata, fake_bin };
        s.write_fake_claude();
        s
    }

    /// A `claude` that appends its arguments to a file and succeeds.
    fn write_fake_claude(&self) {
        if cfg!(windows) {
            std::fs::write(self.fake_bin.join("claude.cmd"), "@echo %*>>\"%~dp0claude-args.txt\"\r\n@if \"%1\"==\"--version\" echo 2.1.200 (Claude Code)\r\n")
                .unwrap();
        } else {
            let p = self.fake_bin.join("claude");
            // No PATH lookups in it: the sandbox PATH holds only this folder.
            let log = self.fake_bin.join("claude-args.txt");
            std::fs::write(&p, format!("#!/bin/sh\necho \"$@\" >> '{}'\n[ \"$1\" != --version ] || echo '2.1.200 (Claude Code)'\n", log.display())).unwrap();
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                std::fs::set_permissions(&p, std::fs::Permissions::from_mode(0o755)).unwrap();
            }
        }
    }

    fn claude_calls(&self) -> String {
        std::fs::read_to_string(self.fake_bin.join("claude-args.txt")).unwrap_or_default()
    }

    /// The environment every process gets: the sandbox home and nothing
    /// from the real one. `isolated_path` also hides the real `claude`.
    fn env(&self, c: &mut Command, isolated_path: bool) {
        for (k, _) in std::env::vars_os() {
            if k.to_string_lossy().to_ascii_uppercase().starts_with("HIPPO_") {
                c.env_remove(&k);
            }
        }
        for k in [
            "CLAUDE_CONFIG_DIR",
            "CODEX_HOME",
            "COPILOT_HOME",
            "XDG_CONFIG_HOME",
            "CLINE_DIR",
            "CLINE_DATA_DIR",
            "OPENCODE_CONFIG_DIR",
            "QWEN_HOME",
            "KIRO_HOME",
        ] {
            c.env_remove(k);
        }
        c.env("HOME", &self.home)
            .env("USERPROFILE", &self.home)
            .env("APPDATA", &self.appdata)
            .env("HIPPO_HOME", self.root.join("hippo-home"))
            .env("HIPPO_NO_MODEL", "1")
            .env("HIPPO_TEST_CLAUDE_AT_HOME", "1");
        if isolated_path {
            let mut path = OsString::from(self.fake_bin.as_os_str());
            if let Some(sys) = std::env::var_os("SystemRoot") {
                path.push(";");
                path.push(PathBuf::from(sys).join("System32"));
            }
            c.env("PATH", path);
        }
    }

    fn hippo(&self, exe: &Path, args: &[&str]) -> String {
        let mut c = Command::new(exe);
        c.args(args).current_dir(&self.root);
        self.env(&mut c, true);
        let out = c.output().unwrap();
        let text = String::from_utf8_lossy(&out.stdout).to_string() + &String::from_utf8_lossy(&out.stderr);
        assert!(out.status.success(), "hippo {args:?} failed:\n{text}");
        text
    }

    fn read_json(&self, p: &Path) -> Value {
        let s = std::fs::read_to_string(p).unwrap_or_else(|e| panic!("{}: {e}", p.display()));
        serde_json::from_str(&s).unwrap_or_else(|e| panic!("{} is not JSON ({e}):\n{s}", p.display()))
    }
}

/// Where each agent's files are on this OS, as the agents themselves look for them.
fn paths(s: &Sandbox) -> Vec<(&'static str, PathBuf)> {
    let h = &s.home;
    let app = if cfg!(windows) {
        s.appdata.clone()
    } else if cfg!(target_os = "macos") {
        h.join("Library").join("Application Support")
    } else {
        h.join(".config")
    };
    let zed = if cfg!(windows) { s.appdata.join("Zed") } else { h.join(".config").join("zed") };
    let mut v = vec![
        ("claude-code", h.join(".claude").join("settings.json")),
        ("claude-desktop", app.join("Claude").join("claude_desktop_config.json")),
        ("cursor", h.join(".cursor").join("mcp.json")),
        ("cursor", h.join(".cursor").join("hooks.json")),
        ("gemini", h.join(".gemini").join("settings.json")),
        ("codex", h.join(".codex").join("config.toml")),
        ("codex", h.join(".codex").join("hooks.json")),
        ("vscode", app.join("Code").join("User").join("mcp.json")),
        ("zed", zed.join("settings.json")),
        ("copilot", h.join(".copilot").join("mcp-config.json")),
        ("copilot", h.join(".copilot").join("hooks").join("hippo-mcp.json")),
        ("factory", h.join(".factory").join("mcp.json")),
        ("factory", h.join(".factory").join("settings.json")),
        ("cline", h.join(".cline").join("data").join("settings").join("cline_mcp_settings.json")),
        ("copilot", h.join(".copilot").join("instructions").join("hippo.instructions.md")),
        ("zed", zed.join("AGENTS.md")),
    ];
    // Cline runs hook files on macOS and Linux only.
    if !cfg!(windows) {
        let hooks = h.join("Documents").join("Cline").join("Hooks");
        v.push(("cline", hooks.join("TaskStart")));
        v.push(("cline", hooks.join("UserPromptSubmit")));
    }
    let config = h.join(".config");
    let devin = if cfg!(windows) { s.appdata.join("devin") } else { config.join("devin") };
    let antigravity = h.join(".gemini").join("config");
    let kiro = h.join(".kiro");
    v.extend([
        ("opencode", config.join("opencode").join("opencode.json")),
        ("opencode", config.join("opencode").join("AGENTS.md")),
        ("windsurf", devin.join("mcp_config.json")),
        ("windsurf", devin.join("AGENTS.md")),
        ("antigravity", antigravity.join("mcp_config.json")),
        ("antigravity", antigravity.join("AGENTS.md")),
        ("kiro", kiro.join("settings").join("mcp.json")),
        ("kiro", kiro.join("hooks").join("hippo-mem.json")),
        ("kiro", kiro.join("steering").join("hippo-mem.md")),
        ("amp", config.join("amp").join("settings.json")),
        ("amp", config.join("amp").join("AGENTS.md")),
        ("qwen", h.join(".qwen").join("settings.json")),
    ]);
    v
}

/// Every file under `dir`.
fn files(dir: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    for e in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        let p = e.path();
        if p.is_dir() { out.extend(files(&p)) } else { out.push(p) }
    }
    out
}

/// How an agent would run a shell-form hook command on this OS.
#[derive(Debug, Clone)]
enum Runner {
    Sh,
    Bash(PathBuf),
    PowerShell,
}

impl Runner {
    fn command(&self, line: &str) -> Command {
        match self {
            Runner::Sh => {
                let mut c = Command::new("/bin/sh");
                c.arg("-c").arg(line);
                c
            }
            Runner::Bash(bash) => {
                let mut c = Command::new(bash);
                c.arg("-c").arg(line);
                c
            }
            Runner::PowerShell => {
                let mut c = Command::new("powershell.exe");
                c.args(["-NoProfile", "-NonInteractive", "-Command", line]);
                c
            }
        }
    }
}

/// Git Bash as Claude Code finds it: `CLAUDE_CODE_GIT_BASH_PATH`, else
/// `bin\bash.exe` in the Git install that holds `git.exe` on PATH.
fn git_bash() -> Option<PathBuf> {
    if let Some(p) = std::env::var_os("CLAUDE_CODE_GIT_BASH_PATH").map(PathBuf::from) {
        return p.exists().then_some(p);
    }
    let path = std::env::var_os("PATH")?;
    for dir in std::env::split_paths(&path) {
        if dir.join("git.exe").exists() {
            for root in dir.ancestors().take(3) {
                let bash = root.join("bin").join("bash.exe");
                if bash.exists() {
                    return Some(bash);
                }
            }
        }
    }
    let default = PathBuf::from(r"C:\Program Files\Git\bin\bash.exe");
    default.exists().then_some(default)
}

/// Runs `line` the way an agent runs a hook: in a shell, the event's JSON on stdin.
fn run_hook(s: &Sandbox, shell: &Runner, line: &str, input: &Value) -> String {
    let mut c = shell.command(line);
    c.current_dir(&s.root).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped());
    s.env(&mut c, false);
    let mut child = c.spawn().unwrap_or_else(|e| panic!("{shell:?}: {e}"));
    child.stdin.take().unwrap().write_all(input.to_string().as_bytes()).unwrap();
    let out = child.wait_with_output().unwrap();
    let stdout = String::from_utf8_lossy(&out.stdout).to_string();
    assert!(
        out.status.success(),
        "{shell:?} `{line}` exited with {}:\nstdout: {stdout}\nstderr: {}",
        out.status,
        String::from_utf8_lossy(&out.stderr)
    );
    stdout
}

/// The command of hippo's handler for `event` in a `{"hooks": {event: [...]}}`
/// file; `nested` for Claude-style groups (`[{"hooks": [handler]}]`).
fn hook_line(file: &Value, event: &str, nested: bool) -> String {
    let entries = file["hooks"][event].as_array().unwrap_or_else(|| panic!("no {event} hooks in {file}"));
    let handlers: Vec<&Value> = if nested {
        entries.iter().flat_map(|g| g["hooks"].as_array().unwrap().iter()).collect()
    } else {
        entries.iter().collect()
    };
    handlers
        .iter()
        .filter_map(|h| h["command"].as_str())
        .find(|c| c.contains(" hook "))
        .unwrap_or_else(|| panic!("no hippo {event} hook in {file}"))
        .to_string()
}

/// Starts the MCP server as an agent would from its config, and checks the handshake.
fn mcp_handshake(s: &Sandbox, command: &str, args: &[String]) {
    let mut c = Command::new(command);
    c.args(args).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null());
    s.env(&mut c, true);
    let mut child = c.spawn().unwrap_or_else(|e| panic!("starting {command}: {e}"));
    let mut stdin = child.stdin.take().unwrap();
    let init = json!({"jsonrpc":"2.0","id":1,"method":"initialize","params":{
        "protocolVersion":"2025-06-18","capabilities":{},"clientInfo":{"name":"e2e","version":"0"}}});
    writeln!(stdin, "{init}").unwrap();
    let mut line = String::new();
    let mut out = BufReader::new(child.stdout.take().unwrap());
    out.read_line(&mut line).unwrap();
    drop(stdin);
    let _ = child.wait();
    let v: Value = serde_json::from_str(&line).unwrap_or_else(|e| panic!("{e}: {line}"));
    assert_eq!(v["result"]["serverInfo"]["name"], "hippo-mem", "{line}");
}

#[test]
fn setup_hooks_doctor_and_remove_for_every_agent() {
    let s = Sandbox::new();
    let dir = s.root.join("hippo bin");
    std::fs::create_dir_all(&dir).unwrap();
    let exe = dir.join(Path::new(env!("CARGO_BIN_EXE_hippo-mem")).file_name().unwrap());
    std::fs::copy(env!("CARGO_BIN_EXE_hippo-mem"), &exe).unwrap();
    let exe_str = exe.display().to_string();

    // A project whose `.git` is a file, as in a git worktree.
    let repo = s.root.join("work dir").join("Shop-Repo");
    std::fs::create_dir_all(repo.join("src")).unwrap();
    std::fs::write(repo.join(".git"), "gitdir: /elsewhere/.git/worktrees/shop\n").unwrap();
    let cwd = repo.join("src").display().to_string();

    // Settings the user already had, with Windows line endings: kept as they are.
    let claude_settings = s.home.join(".claude").join("settings.json");
    std::fs::create_dir_all(claude_settings.parent().unwrap()).unwrap();
    std::fs::write(
        &claude_settings,
        "{\r\n  \"model\": \"opus\",\r\n  \"hooks\": {\"UserPromptSubmit\": [{\"hooks\": [{\"type\": \"command\", \"command\": \"echo mine\"}]}]}\r\n}\r\n",
    )
    .unwrap();
    let codex_toml = s.home.join(".codex").join("config.toml");
    std::fs::create_dir_all(codex_toml.parent().unwrap()).unwrap();
    let codex_before = "# my codex config\r\nmodel = \"gpt-5\"\r\n";
    std::fs::write(&codex_toml, codex_before).unwrap();

    for a in AGENTS {
        let out = s.hippo(&exe, &["setup", a]);
        assert!(out.contains("Done."), "setup {a}:\n{out}");
        let again = s.hippo(&exe, &["setup", a]);
        assert!(!again.contains("written") && !again.contains("added to"), "setup {a} twice:\n{again}");
    }

    // Every config is where the agent looks, and nothing is anywhere else.
    let expected = paths(&s);
    let mut written: Vec<PathBuf> =
        files(&s.home).into_iter().filter(|p| !p.to_string_lossy().ends_with(".hippo-backup")).collect();
    written.sort();
    let mut want: Vec<PathBuf> = expected.iter().map(|(_, p)| p.clone()).collect();
    want.sort();
    assert_eq!(written, want, "config files written");
    let calls = s.claude_calls();
    assert!(calls.contains("mcp add --transport stdio --scope user hippo-mem --"), "{calls}");
    assert!(calls.contains("serve"), "{calls}");

    // MCP server entries name this binary and parse.
    let server = |p: &PathBuf, key: &str| s.read_json(p)[key]["hippo-mem"].clone();
    for (key, p) in [
        ("mcpServers", &expected[1].1),
        ("mcpServers", &expected[2].1),
        ("mcpServers", &expected[4].1),
        ("servers", &expected[7].1),
        ("context_servers", &expected[8].1),
        ("mcpServers", &expected[9].1),
        ("mcpServers", &expected[11].1),
        ("mcpServers", &expected[13].1),
    ] {
        let e = server(p, key);
        assert_eq!(e["command"], exe_str.as_str(), "{}", p.display());
        assert_eq!(e["args"], json!(["serve"]), "{}", p.display());
    }
    let toml: toml_edit::DocumentMut = std::fs::read_to_string(&codex_toml).unwrap().parse().unwrap();
    assert_eq!(toml["mcp_servers"]["hippo-mem"]["command"].as_str(), Some(exe_str.as_str()));
    assert_eq!(toml["model"].as_str(), Some("gpt-5"));
    mcp_handshake(&s, &exe_str, &["serve".into()]);
    let desktop = server(&expected[1].1, "mcpServers");
    mcp_handshake(&s, desktop["command"].as_str().unwrap(), &["serve".into()]);

    // The Claude Code hooks, through the shell Claude Code would use.
    let settings = s.read_json(&claude_settings);
    assert_eq!(settings["model"], "opus");
    assert_eq!(settings["hooks"]["UserPromptSubmit"][0]["hooks"][0]["command"], "echo mine");
    let start = hook_line(&settings, "SessionStart", true);
    let prompt = hook_line(&settings, "UserPromptSubmit", true);
    assert!(std::fs::read_to_string(&claude_settings).unwrap().contains("\r\n"), "line endings kept");
    assert!(start.starts_with('"') && start.contains("hippo bin"), "the path is quoted: {start}");
    if cfg!(windows) {
        assert!(!start.contains('\\'), "no backslashes for bash to eat: {start}");
    }
    let shells: Vec<Runner> = if cfg!(windows) {
        match git_bash() {
            Some(b) => vec![Runner::Bash(b)],
            None if std::env::var_os("CI").is_some() => panic!("Git Bash not found on the CI runner"),
            None => {
                eprintln!(
                    "Git Bash not found: hook commands with spaces checked in PowerShell only up to setup"
                );
                vec![]
            }
        }
    } else {
        vec![Runner::Sh]
    };
    let ev = |name: &str, extra: Value| {
        let mut v = json!({"session_id": "e2e", "hook_event_name": name, "cwd": cwd});
        v.as_object_mut().unwrap().extend(extra.as_object().unwrap().clone());
        v
    };
    for (i, sh) in shells.iter().enumerate() {
        let brief = run_hook(&s, sh, &start, &ev("SessionStart", json!({"source": "startup"})));
        if i == 0 {
            assert_eq!(brief.trim(), "", "nothing remembered yet");
            let saved = run_hook(
                &s,
                sh,
                &prompt,
                &ev("UserPromptSubmit", json!({"prompt": "remember that I prefer pnpm"})),
            );
            assert!(saved.contains("hippo saved") && saved.contains("pnpm"), "{saved}");
        }
        let recalled = run_hook(
            &s,
            sh,
            &prompt,
            &ev(
                "UserPromptSubmit",
                json!({"prompt": "which package manager should I use to add a dependency?"}),
            ),
        );
        assert!(recalled.contains("<hippo-memory>") && recalled.contains("pnpm"), "{sh:?}: {recalled}");
        let brief = run_hook(&s, sh, &start, &ev("SessionStart", json!({"source": "startup"})));
        assert!(brief.contains("pnpm") && brief.contains("\"shop-repo\""), "{sh:?}: {brief}");
        // Stop answers JSON, and never blocks while a stop hook is what keeps
        // the agent going; PreCompact gives the summary its instructions.
        let stop = hook_line(&settings, "Stop", true);
        for active in [true, false] {
            let out = run_hook(&s, sh, &stop, &ev("Stop", json!({"stop_hook_active": active})));
            assert_eq!(out.trim(), "{}", "{sh:?} stop_hook_active={active}: {out}");
        }
        let out = run_hook(&s, sh, &hook_line(&settings, "PreCompact", true), &ev("PreCompact", json!({})));
        assert!(out.contains("Not yet saved to hippo"), "{sh:?}: {out}");

        // "Let's carry on" in a new session: the last one here is quoted.
        let half = s.home.join("half.jsonl");
        let said = "rename the price field in every serializer";
        let line = json!({"type": "user", "message": {"content": said}}).to_string() + "\n";
        std::fs::write(&half, line).unwrap();
        let run = |id: &str, prompt: &str, transcript: &std::path::Path| {
            let v = json!({"session_id": id, "hook_event_name": "UserPromptSubmit", "cwd": cwd,
                "transcript_path": transcript, "prompt": prompt});
            run_hook(&s, sh, &hook_line(&settings, "UserPromptSubmit", true), &v)
        };
        run(&format!("one{i}"), said, &half);
        let none = s.home.join("none.jsonl");
        let out = run(&format!("two{i}"), "ok, let's carry on", &none);
        assert!(out.contains("The last session here ended") && out.contains(said), "{sh:?}: {out}");
        let out = run(&format!("three{i}"), "add a test for the cart", &none);
        assert!(!out.contains("The last session here"), "{sh:?}: {out}");

        // The other agents' hooks, through the same shell.
        let codex = s.read_json(&expected[6].1);
        let out = run_hook(&s, sh, &hook_line(&codex, "SessionStart", true), &ev("SessionStart", json!({})));
        assert!(out.contains("pnpm"), "codex: {out}");
        let gemini = s.read_json(&expected[4].1);
        let out = run_hook(
            &s,
            sh,
            &hook_line(&gemini, "BeforeAgent", true),
            &ev("BeforeAgent", json!({"prompt": "which package manager should I use here?"})),
        );
        let v: Value = serde_json::from_str(&out).unwrap_or_else(|e| panic!("gemini {e}: {out}"));
        assert!(v["hookSpecificOutput"]["additionalContext"].as_str().unwrap().contains("pnpm"), "{out}");
        let cursor = s.read_json(&expected[3].1);
        let out = run_hook(
            &s,
            sh,
            &hook_line(&cursor, "sessionStart", false),
            &json!({"hook_event_name": "sessionStart", "workspace_roots": [cwd]}),
        );
        let v: Value = serde_json::from_str(&out).unwrap_or_else(|e| panic!("cursor {e}: {out}"));
        assert!(v["additional_context"].as_str().unwrap().contains("shop-repo"), "{out}");
        let copilot = s.read_json(&expected[10].1);
        let out = run_hook(&s, sh, &hook_line(&copilot, "sessionStart", false), &json!({"cwd": cwd}));
        let v: Value = serde_json::from_str(&out).unwrap_or_else(|e| panic!("copilot {e}: {out}"));
        assert!(v["additionalContext"].as_str().unwrap().contains("pnpm"), "{out}");
        // Factory Droid: Claude Code's format, plain stdout on every prompt.
        let factory = s.read_json(&expected[12].1);
        let out = run_hook(
            &s,
            sh,
            &hook_line(&factory, "UserPromptSubmit", true),
            &ev("UserPromptSubmit", json!({"prompt": "which package manager should I use here?"})),
        );
        assert!(out.contains("<hippo-memory>") && out.contains("pnpm"), "factory: {out}");
        // Qwen Code and Kiro's CLI read plain stdout too.
        let file = |agent: &str, name: &str| {
            let found = expected.iter().find(|(a, p)| *a == agent && p.ends_with(name));
            s.read_json(&found.unwrap().1)
        };
        let ask = ev("UserPromptSubmit", json!({"prompt": "which package manager should I use here?"}));
        let qwen = file("qwen", "settings.json");
        let out = run_hook(&s, sh, &hook_line(&qwen, "UserPromptSubmit", true), &ask);
        assert!(out.contains("<hippo-memory>") && out.contains("pnpm"), "qwen: {out}");
        let kiro = file("kiro", "hippo-mem.json");
        assert_eq!(kiro["hooks"][1]["trigger"], "UserPromptSubmit");
        let out = run_hook(&s, sh, kiro["hooks"][1]["action"]["command"].as_str().unwrap(), &ask);
        assert!(out.contains("<hippo-memory>") && out.contains("pnpm"), "kiro: {out}");
    }

    // Cline runs its hook files itself (a shebang, no shell line), with
    // its own JSON: the prompt nested, the session as taskId.
    #[cfg(unix)]
    {
        let hooks = s.home.join("Documents").join("Cline").join("Hooks");
        let cline = |file: &str, input: Value| {
            let mut c = Command::new(hooks.join(file));
            c.current_dir(&s.root).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped());
            s.env(&mut c, false);
            let mut child = c.spawn().unwrap_or_else(|e| panic!("cline {file}: {e}"));
            child.stdin.take().unwrap().write_all(input.to_string().as_bytes()).unwrap();
            let out = child.wait_with_output().unwrap();
            assert!(out.status.success(), "cline {file}: {}", String::from_utf8_lossy(&out.stderr));
            let v: Value = serde_json::from_slice(&out.stdout).unwrap();
            assert_eq!(v["cancel"], false, "{v}");
            v["contextModification"].as_str().unwrap_or_default().to_string()
        };
        let base = json!({"taskId": "t1", "workspaceRoots": [cwd], "clineVersion": "3.40.0"});
        let mut prompt = base.clone();
        prompt["hookName"] = json!("UserPromptSubmit");
        prompt["userPromptSubmit"] =
            json!({"prompt": "which package manager should I use here?", "attachments": []});
        assert!(cline("UserPromptSubmit", prompt).contains("pnpm"));
        let mut start = base;
        start["hookName"] = json!("TaskStart");
        start["taskStart"] = json!({"taskMetadata": {"taskId": "t1", "initialTask": "add a lint script"}});
        assert!(cline("TaskStart", start).contains("shop-repo"));
    }

    // "For now" steering is kept for its session only.
    if let Some(sh) = shells.first() {
        let out = run_hook(
            &s,
            sh,
            &prompt,
            &ev("UserPromptSubmit", json!({"prompt": "For now, skip the integration tests."})),
        );
        assert!(out.contains("hippo keeps for a while"), "{out}");
        let same = run_hook(&s, sh, &start, &ev("SessionStart", json!({"source": "compact"})));
        assert!(same.contains("skip the integration tests.") && same.contains("this session only"), "{same}");
        let mut other = ev("SessionStart", json!({"source": "startup"}));
        other["session_id"] = json!("another");
        let out = run_hook(&s, sh, &start, &other);
        assert!(out.contains("pnpm") && !out.contains("integration"), "{out}");
    }

    // The rules files the agent loads every session ask it to call recall.
    for p in [&expected[14].1, &expected[15].1] {
        let text = std::fs::read_to_string(p).unwrap();
        assert!(text.contains("call `recall`"), "{}: {text}", p.display());
    }

    // Claude Code's fallback shell on Windows: PowerShell runs an unquoted
    // path, so check a copy of the binary whose path needs no quotes.
    if cfg!(windows) {
        let plain_dir = s.root.join("plainbin");
        std::fs::create_dir_all(&plain_dir).unwrap();
        let plain = plain_dir.join("hippo.exe");
        std::fs::copy(&exe, &plain).unwrap();
        let mut c = Command::new(&plain);
        c.args(["setup", "claude-code", "--dry-run"]).current_dir(&s.root);
        s.env(&mut c, true);
        let out = String::from_utf8_lossy(&c.output().unwrap().stdout).to_string();
        let json_start = out.find('{').unwrap_or_else(|| panic!("{out}"));
        let plan: Value = serde_json::from_str(&out[json_start..]).unwrap_or_else(|e| panic!("{e}: {out}"));
        let line = hook_line(&plan, "UserPromptSubmit", true);
        assert!(!line.contains('"') && !line.contains('\\'), "{line}");
        run_hook(
            &s,
            &Runner::PowerShell,
            &line,
            &ev("UserPromptSubmit", json!({"prompt": "remember that I prefer pnpm"})),
        );
        let out = run_hook(
            &s,
            &Runner::PowerShell,
            &line,
            &ev(
                "UserPromptSubmit",
                json!({"prompt": "which package manager should I use to add a dependency?"}),
            ),
        );
        assert!(out.contains("pnpm"), "PowerShell: {out}");
    }

    // doctor sees every integration as set up for this binary.
    let mut c = Command::new(&exe);
    c.arg("doctor").current_dir(&repo);
    s.env(&mut c, true);
    let doctor = String::from_utf8_lossy(&c.output().unwrap().stdout).to_string();
    assert!(!doctor.lines().any(|l| l.starts_with("!!") || l.starts_with("--")), "{doctor}");
    for want in [
        "ok  SessionStart hook",
        "ok  UserPromptSubmit hook",
        "ok  MCP server: registered",
        "project here: \"shop-repo\"",
    ] {
        assert!(doctor.contains(want), "doctor lacks {want:?}:\n{doctor}");
    }
    for name in [
        "Claude Desktop",
        "Cursor",
        "Gemini CLI",
        "Codex",
        "VS Code",
        "Zed",
        "Copilot CLI",
        "Factory Droid",
        "Cline",
        "OpenCode",
        "Windsurf (Devin)",
        "Antigravity",
        "Kiro",
        "Amp",
        "Qwen Code",
    ] {
        assert!(doctor.contains(&format!("ok  {name} MCP server")), "{name}:\n{doctor}");
    }
    let hooks = if cfg!(windows) { 7 } else { 9 };
    assert_eq!(
        doctor.matches(" hooks: ").count(),
        hooks,
        "Cursor, Gemini, Codex, Copilot, Factory, Cline, Kiro, Qwen:\n{doctor}"
    );
    assert_eq!(doctor.matches(" rules: ").count(), 7, "Zed, Copilot and five more:\n{doctor}");

    // --remove takes hippo out and leaves the rest as it was.
    for a in AGENTS {
        s.hippo(&exe, &["setup", a, "--remove"]);
    }
    assert!(s.claude_calls().contains("mcp remove --scope user hippo-mem"));
    let settings = s.read_json(&claude_settings);
    assert_eq!(
        settings,
        json!({"model": "opus", "hooks": {"UserPromptSubmit": [{"hooks": [{"type": "command", "command": "echo mine"}]}]}})
    );
    let codex_after = std::fs::read_to_string(&codex_toml).unwrap();
    assert_eq!(codex_after, codex_before, "Codex config restored byte for byte");
    for (a, p) in &expected {
        if !["claude-code", "codex"].contains(a) || p.ends_with("hooks.json") {
            assert!(!p.exists(), "{} should be gone after --remove", p.display());
        }
    }
    let mut c = Command::new(&exe);
    c.arg("doctor").current_dir(&repo);
    s.env(&mut c, true);
    let doctor = String::from_utf8_lossy(&c.output().unwrap().stdout).to_string();
    assert!(doctor.contains("--  Claude Code: not set up"), "{doctor}");

    let _ = std::fs::remove_dir_all(&s.root);
}

/// Claude Code writes to its settings while setup runs (the download alone
/// can take minutes): a permission granted meanwhile must survive.
#[cfg(unix)]
#[test]
fn a_setting_changed_while_setup_runs_is_kept() {
    use std::os::unix::fs::PermissionsExt;
    let root = std::env::temp_dir().join(format!("hippo-e2e-meanwhile-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    let (claude, bin) = (root.join("claude"), root.join("bin"));
    for d in [&claude, &bin] {
        std::fs::create_dir_all(d).unwrap();
    }
    let settings = claude.join("settings.json");
    std::fs::write(&settings, r#"{"model": "opus"}"#).unwrap();
    let fake = bin.join("claude");
    let change = format!(r#"echo '{{"model": "opus", "granted": true}}' > '{}'"#, settings.display());
    std::fs::write(&fake, format!("#!/bin/sh\n{change}\n")).unwrap();
    std::fs::set_permissions(&fake, std::fs::Permissions::from_mode(0o755)).unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_hippo-mem"))
        .args(["setup", "claude-code"])
        .env("HOME", &root)
        .env("CLAUDE_CONFIG_DIR", &claude)
        .env("HIPPO_HOME", root.join("hippo-home"))
        .env("HIPPO_NO_MODEL", "1")
        .env("HIPPO_TEST_CLAUDE_AT_HOME", "1")
        .env("PATH", &bin)
        .output()
        .unwrap();
    assert!(out.status.success(), "{out:?}");
    let v: Value = serde_json::from_str(&std::fs::read_to_string(&settings).unwrap()).unwrap();
    assert!(v["granted"] == true && v["hooks"]["Stop"].is_array(), "{v}");
    let _ = std::fs::remove_dir_all(&root);
}
