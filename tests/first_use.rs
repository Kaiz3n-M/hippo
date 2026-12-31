//! What a new user meets: the command line's edges, `setup` without an agent,
//! `uninstall` and `demo`. Everything runs in a throwaway home, keyword-only,
//! with no `claude` but a fake one.

use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

struct Home {
    root: PathBuf,
}

impl Drop for Home {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.root);
    }
}

impl Home {
    fn new(name: &str) -> Self {
        let root = std::env::temp_dir().join(format!("hippo-first-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        for d in ["home", "bin", "appdata", "work"] {
            std::fs::create_dir_all(root.join(d)).unwrap();
        }
        Home { root: dunce::canonicalize(&root).unwrap() }
    }

    fn at(&self, rel: &str) -> PathBuf {
        self.root.join("home").join(rel)
    }

    fn command(&self, args: &[&str]) -> Command {
        let mut c = Command::new(env!("CARGO_BIN_EXE_hippo-mem"));
        for (k, _) in std::env::vars_os() {
            let name = k.to_string_lossy().to_ascii_uppercase();
            if ["HIPPO_", "CLINE_", "XDG_", "CLAUDE"].iter().any(|p| name.starts_with(p)) {
                c.env_remove(&k);
            }
        }
        let home = self.root.join("home");
        c.args(args)
            .current_dir(self.root.join("work"))
            .env("HOME", &home)
            .env("USERPROFILE", &home)
            .env("APPDATA", self.root.join("appdata"))
            .env("CLAUDE_CONFIG_DIR", home.join(".claude"))
            .env("CODEX_HOME", home.join(".codex"))
            .env("COPILOT_HOME", home.join(".copilot"))
            .env("HIPPO_HOME", self.root.join("hippo-home"))
            .env("HIPPO_NO_MODEL", "1")
            .env("HIPPO_TEST_CLAUDE_AT_HOME", "1")
            .env("PATH", self.root.join("bin"))
            .stdin(Stdio::null());
        c
    }

    fn run(&self, args: &[&str]) -> Output {
        self.command(args).output().unwrap()
    }

    /// Both streams of a command that succeeds.
    fn ok(&self, args: &[&str]) -> String {
        let out = self.run(args);
        assert!(out.status.success(), "hippo {args:?}: {}", both(&out));
        both(&out)
    }

    /// A `claude` that records its arguments; `mcp get` finds nothing.
    #[cfg(unix)]
    fn fake_claude(&self) -> PathBuf {
        use std::os::unix::fs::PermissionsExt;
        let (p, log) = (self.root.join("bin/claude"), self.root.join("claude-args"));
        // `mcp remove` takes the entry out of the record, as the real one does.
        let perl = r#"local $/; my $d = decode_json(<>); delete $d->{mcpServers}{$n}; print encode_json($d)"#;
        let script = format!(
            "#!/bin/sh\necho \"$@\" >> '{}'\ncase \"$2\" in get) exit 1;; esac\nf='{}'\n\
             if [ \"$2\" = remove ] && [ -f \"$f\" ]; then\n\
             /usr/bin/perl -MJSON::PP -e 'my $n = shift; {perl}' \"$5\" \"$f\" > \"$f.new\" && /bin/mv \"$f.new\" \"$f\"\nfi\n",
            log.display(),
            self.at(".claude/.claude.json").display()
        );
        std::fs::write(&p, script).unwrap();
        std::fs::set_permissions(&p, std::fs::Permissions::from_mode(0o755)).unwrap();
        log
    }
}

fn both(o: &Output) -> String {
    String::from_utf8_lossy(&o.stdout).into_owned() + &String::from_utf8_lossy(&o.stderr)
}

#[test]
fn a_reader_that_goes_away_is_no_error() {
    let h = Home::new("pipe");
    h.ok(&["remember", "We use pnpm here"]);
    for args in [&["stats"][..], &["list"], &["doctor"], &["export"], &["rules"], &["recall", "pnpm"]] {
        for _ in 0..15 {
            let mut c = h.command(args).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap();
            drop(c.stdout.take());
            let out = c.wait_with_output().unwrap();
            let err = String::from_utf8_lossy(&out.stderr).into_owned();
            assert!(!err.contains("panicked") && !err.contains("Broken pipe"), "{args:?}: {err}");
            // Ended by SIGPIPE (no code) or quietly by itself.
            assert!(matches!(out.status.code(), None | Some(0)), "{args:?}: {:?} {err}", out.status);
        }
    }
}

#[test]
fn rules_names_a_number_it_lists() {
    let h = Home::new("rules");
    h.ok(&["remember", "Never commit straight to main"]);
    h.ok(&["remember", "Always run the tests before you push"]);
    let out = h.ok(&["rules"]);
    let id = out.split("--remove ").nth(1).and_then(|r| r.split_whitespace().next()).unwrap_or_default();
    assert!(out.contains(&format!("#{id} ")), "{out}");
}

#[test]
fn setup_without_claude_on_path_is_not_done() {
    let h = Home::new("noclaude");
    let out = h.run(&["setup", "claude-code"]);
    let said = both(&out);
    assert!(!out.status.success(), "{said}");
    assert!(!said.contains("Done."), "{said}");
    assert!(said.contains("claude mcp add") && said.contains("One step is left"), "{said}");
    // Taking it out again has nothing to do there.
    h.ok(&["setup", "claude-code", "--remove"]);
}

#[test]
fn doctor_does_not_fault_an_agent_never_set_up() {
    let h = Home::new("doctor");
    std::fs::create_dir_all(h.at(".codex")).unwrap();
    h.ok(&["setup", "codex"]);
    let out = h.ok(&["doctor"]);
    assert!(!out.lines().any(|l| l.starts_with("!!") && !l.contains("downloaded")), "{out}");
    assert!(out.contains("Nothing to mend."), "{out}");
    // Claude Code is there but not set up: one line, not a fault.
    std::fs::create_dir_all(h.at(".claude")).unwrap();
    let out = h.ok(&["doctor"]);
    assert!(out.contains("--  Claude Code: not set up"), "{out}");
}

/// The setting is the server's: `doctor` finds it in Claude Code's record of it.
#[test]
fn doctor_says_when_wide_recall_is_on() {
    let h = Home::new("wide");
    std::fs::create_dir_all(h.at(".claude")).unwrap();
    let doctor = |env: serde_json::Value, args: &[&str]| {
        let entry = serde_json::json!({"command": env!("CARGO_BIN_EXE_hippo-mem"), "args": args, "env": env});
        let record = serde_json::json!({"mcpServers": {"hippo-mem": entry}});
        std::fs::write(h.at(".claude/.claude.json"), record.to_string()).unwrap();
        h.ok(&["doctor"])
    };
    let (none, on) = (serde_json::json!({}), serde_json::json!({"HIPPO_WIDE_RECALL": "on"}));
    assert!(!doctor(none.clone(), &["serve"]).contains("wide recall"));
    let said = doctor(on.clone(), &["serve"]);
    assert!(said.contains("--  wide recall") && said.contains("missed the main bar"), "{said}");
    // An argument counts before the environment.
    assert!(!doctor(on, &["serve", "--wide-recall", "off"]).contains("wide recall"));
    assert!(
        doctor(none.clone(), &["serve", "--wide-recall=wordings"]).contains("the other wordings count (")
    );
    // Set where `doctor` runs only: it does not say that the server has it.
    doctor(none, &["serve"]);
    let out = h.command(&["doctor"]).env("HIPPO_WIDE_RECALL", "on").output().unwrap();
    let said = both(&out);
    assert!(said.contains("HIPPO_WIDE_RECALL is set here, but not"), "{said}");
    // With the plugin there is no entry: the settings say it.
    std::fs::write(h.at(".claude/.claude.json"), "{}").unwrap();
    let plugin = serde_json::json!({"enabledPlugins": {"hippo-mem@hippo-mem": true},
                                    "env": {"HIPPO_WIDE_RECALL": "1"}});
    std::fs::write(h.at(".claude/settings.json"), plugin.to_string()).unwrap();
    let said = h.ok(&["doctor"]);
    assert!(said.contains("the other wordings count and more"), "{said}");
}

/// Every hook and command reads the setting: a slip in it stops none.
#[test]
fn an_odd_value_of_wide_recall_stops_nothing() {
    let h = Home::new("wide-odd");
    std::fs::create_dir_all(h.at(".claude")).unwrap();
    for v in ["1", "true", "ON", " on", "", "0", "maybe"] {
        for args in [&["list"][..], &["hook", "session-start"], &["doctor"]] {
            let out = h.command(args).env("HIPPO_WIDE_RECALL", v).output().unwrap();
            assert!(out.status.success(), "{v:?} {args:?}: {}", both(&out));
            if args[0] == "doctor" {
                assert_eq!(both(&out).contains("is not one it knows"), v == "maybe", "{v:?}: {}", both(&out));
            }
        }
    }
}

/// Sessions of before hippo: `setup` says how many there are and what reads
/// them, and reads none itself.
#[cfg(unix)]
#[test]
fn setup_says_how_many_past_sessions_there_are() {
    let h = Home::new("past");
    h.fake_claude();
    let dir = h.at(".claude/projects/-work-shop");
    std::fs::create_dir_all(&dir).unwrap();
    let say = "Claude Code has kept";
    assert!(!h.ok(&["setup", "--yes"]).contains(say));
    let line = r#"{"type":"user","timestamp":"2026-01-10T10:00:00.000Z","message":{"role":"user","content":"the till listens on 8001"}}"#;
    for name in ["a", "b", "agent-c"] {
        std::fs::write(dir.join(format!("{name}.jsonl")), line).unwrap();
    }
    let out = h.ok(&["setup", "--yes"]);
    // Not those of its subagents.
    assert!(
        out.contains("Claude Code has kept 2 past sessions") && out.contains("hippo-mem capture past"),
        "{out}"
    );
    assert!(!h.ok(&["list"]).contains("8001"));
}

#[test]
fn a_taken_port_says_what_to_do() {
    let h = Home::new("port");
    let held = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let port = held.local_addr().unwrap().port().to_string();
    let out = h.run(&["ui", "--port", &port]);
    let said = both(&out);
    assert!(!out.status.success());
    assert!(said.contains("probably open already") && said.contains("--port"), "{said}");
    assert!(said.contains(&format!("http://127.0.0.1:{port}/")), "{said}");
}

#[test]
fn a_dry_run_does_not_speak_of_files_that_are_not_there() {
    let h = Home::new("dry");
    for args in [&["setup", "copilot", "--dry-run"][..], &["setup", "cursor", "--remove", "--dry-run"]] {
        let out = h.ok(args);
        for line in out.lines().filter(|l| l.ends_with("needs no change")) {
            let path = line.trim_end_matches(" needs no change");
            assert!(Path::new(path).exists(), "{out}");
        }
    }
}

fn read(p: &Path) -> String {
    std::fs::read_to_string(p).unwrap_or_default()
}

/// Codex and Cursor are here, with settings of the user's own.
fn two_agents(h: &Home) -> (PathBuf, PathBuf) {
    let (codex, cursor) = (h.at(".codex/config.toml"), h.at(".cursor/mcp.json"));
    for p in [&codex, &cursor] {
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
    }
    std::fs::write(&codex, "# mine\nmodel = \"x\" # pinned\n\n[mcp_servers.other]\ncommand = \"other\"\n")
        .unwrap();
    std::fs::write(
        &cursor,
        "{\n  \"mcpServers\": {\n    \"other\": {\n      \"command\": \"o\"\n    }\n  }\n}\n",
    )
    .unwrap();
    (codex, cursor)
}

/// A path as it is compared: Windows shows `\` where a test joined with `/`.
fn slashes(s: &str) -> String {
    if cfg!(windows) { s.replace('\\', "/") } else { s.to_string() }
}

#[test]
fn setup_without_an_agent_asks_first() {
    let h = Home::new("ask");
    let (codex, cursor) = two_agents(&h);
    let before = (read(&codex), read(&cursor));
    let out = h.run(&["setup"]);
    let said = both(&out);
    assert!(!out.status.success(), "{said}");
    assert!(said.contains("Codex") && said.contains("Cursor") && !said.contains("Zed"), "{said}");
    assert!(said.contains("nothing was changed") && said.contains("hippo-mem setup --yes"), "{said}");
    assert_eq!((read(&codex), read(&cursor)), before);
    let dry = h.ok(&["setup", "--dry-run"]);
    assert!(dry.contains("Nothing was changed"), "{dry}");
    assert_eq!((read(&codex), read(&cursor)), before);
}

#[test]
fn setup_yes_sets_up_every_agent_found_and_uninstall_takes_it_out() {
    let h = Home::new("all");
    let (codex, cursor) = two_agents(&h);
    let before = (read(&codex), read(&cursor));
    std::fs::create_dir_all(h.root.join("work/.git")).unwrap();
    std::fs::write(h.root.join("work/.git/HEAD"), "ref: refs/heads/main\n").unwrap();
    std::fs::write(h.root.join("work/CLAUDE.md"), "- We deploy on Fridays\n- Use pnpm, not npm\n").unwrap();
    let out = h.ok(&["setup", "--yes"]);
    assert!(read(&codex).contains("serve") && read(&cursor).contains("serve"), "{out}");
    assert!(read(&codex).starts_with("# mine\nmodel = \"x\" # pinned\n"));
    assert!(out.contains("trust hippo's hooks"), "what only Codex needs: {out}");
    assert!(out.contains("In a new session, say:") && out.contains("doctor"), "{out}");
    assert!(out.contains("2 memories") && out.contains("import --yes"), "{out}");
    let again = h.ok(&["setup", "--yes"]);
    assert!(again.contains("Codex: already set up") && again.contains("Cursor: already set up"), "{again}");

    h.ok(&["remember", "Staging is the blue cluster"]);
    let dry = h.ok(&["uninstall", "--dry-run"]);
    assert!(dry.contains("would") && read(&codex).contains("serve"), "{dry}");
    let index = h.root.join("hippo-home/sessions-index.db");
    std::fs::write(&index, "x").unwrap();
    let out = h.ok(&["uninstall"]);
    assert!(slashes(&out).contains(&format!("      {}\n", slashes(&index.to_string_lossy()))), "{out}");
    assert_eq!((read(&codex), read(&cursor)), before, "{out}");
    let half = [h.at(".cursor/mcp.json.hippo-tmp"), h.at(".claude/settings.json.hippo-tmp")];
    for p in &half {
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, "{").unwrap();
    }
    let out = h.ok(&["uninstall"]);
    for p in half {
        assert!(slashes(&out).contains(&format!("      {}\n", slashes(&p.display().to_string()))), "{out}");
        std::fs::remove_file(p).unwrap();
    }
    assert!(!h.at(".codex/hooks.json").exists() && !h.at(".cursor/hooks.json").exists());
    assert!(
        out.contains("What stays") && out.contains("(1 memory)") && out.contains("uninstall --data"),
        "{out}"
    );
    assert!(h.ok(&["list"]).contains("blue cluster"));
    let none = h.ok(&["uninstall"]);
    assert!(none.contains("No agent here has anything of hippo's"), "{none}");

    // No terminal to type yes at: nothing is deleted.
    let out = h.run(&["uninstall", "--data"]);
    assert!(!out.status.success() && both(&out).contains("1 memory"), "{}", both(&out));
    assert!(h.ok(&["list"]).contains("blue cluster"));
}

#[test]
fn another_tools_entries_outlive_uninstall() {
    let h = Home::new("theirs");
    let path = h.at(".cursor/mcp.json");
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    let theirs = "{\n  \"mcpServers\": {\n    \"hippo\": {\n      \"command\": \"npx\",\n      \"args\": [\n        \"hippo-memory\",\n        \"mcp\"\n      ]\n    }\n  }\n}\n";
    std::fs::write(&path, theirs).unwrap();
    h.ok(&["setup", "--yes"]);
    assert!(read(&path).contains("hippo-mem"));
    h.ok(&["uninstall"]);
    assert_eq!(read(&path), theirs);
}

/// One file of an agent that cannot be read does not keep the others.
#[test]
fn a_broken_file_does_not_keep_hippo_in_the_others() {
    let h = Home::new("broken");
    two_agents(&h);
    h.ok(&["setup", "--yes"]);
    let (hooks, mcp) = (h.at(".cursor/hooks.json"), h.at(".cursor/mcp.json"));
    assert!(read(&hooks).contains("hook prompt"));
    std::fs::write(&mcp, format!("{{ broken\n{}", read(&mcp))).unwrap();
    let broken = read(&mcp);
    let dry = both(&h.run(&["uninstall", "--dry-run"]));
    assert!(dry.contains("would") && dry.contains("mcp.json is not valid JSON"), "{dry}");
    let out = h.run(&["uninstall"]);
    let said = both(&out);
    assert!(
        !out.status.success() && !hooks.exists() && !read(&h.at(".codex/config.toml")).contains("hippo"),
        "{said}"
    );
    assert_eq!(read(&mcp), broken);
    let last = said.split("still in these files").nth(1).unwrap_or_default();
    assert!(last.contains("mcp.json") && last.contains("line 4: \"hippo-mem\""), "{said}");
    // The other way round: its hooks go in, the broken file is named.
    let out = h.run(&["setup", "--yes"]);
    assert!(!out.status.success() && read(&hooks).contains("hook prompt"), "{}", both(&out));
    assert!(both(&out).contains("mcp.json is not valid JSON"), "{}", both(&out));
    assert_eq!(read(&mcp), broken);
}

/// The user's own text survives both ways: comments, numbers as they were
/// written, empty lists.
#[test]
fn settings_with_comments_and_long_numbers_keep_them() {
    let h = Home::new("kept");
    let files = [
        (
            ".cursor/hooks.json",
            "{\n  \"version\": 1,\n  \"hooks\": {\n    \"stop\": []\n  },\n  \"n\": 1.10\n}\n",
        ),
        (
            ".gemini/settings.json",
            "{\n  // mine\n  \"big\": 12345678901234567890123,\n  \"f\": 1.10,\n  \"hooks\": {\n    \"Empty\": []\n  }\n}\n",
        ),
        (
            ".claude/settings.json",
            "{\n  \"big\": 12345678901234567890123,\n  \"f\": 1.10,\n  \"hooks\": {\n    \"Stop\": [\n      {\"matcher\": \"x\", \"hooks\": []}\n    ],\n    \"Empty\": []\n  }\n}\n",
        ),
        (
            ".config/zed/settings.json",
            "// Zed settings\n{\n  \"theme\": \"One\", // c\n  \"buffer_font_size\": 15.50,\n}\n",
        ),
    ];
    for (f, text) in files {
        // Zed's folder is elsewhere on Windows.
        std::fs::create_dir_all(h.at(f).parent().unwrap()).unwrap();
        std::fs::write(h.at(f), text).unwrap();
    }
    let claude = h.run(&["setup", "claude-code"]);
    assert!(both(&claude).contains("hooks: added to"), "{}", both(&claude));
    for a in ["cursor", "gemini", "zed"] {
        h.ok(&["setup", a]);
    }
    for (f, text) in files.iter().filter(|(f, _)| !cfg!(windows) || !f.contains("zed")) {
        let on = read(&h.at(f));
        assert!(on.contains("hippo-mem"), "{f}: {on}");
        assert!(on.contains(if text.contains("1.10") { "1.10" } else { "15.50" }), "{f}: {on}");
        let copy = read(&h.at(&format!("{f}.hippo-backup")));
        assert_eq!(copy, *text, "{f}");
    }
    h.run(&["uninstall"]);
    for (f, text) in files {
        assert_eq!(read(&h.at(f)), text, "{f}");
    }
}

/// The copy from before hippo is never replaced by one with hippo in it.
#[test]
fn the_copy_from_before_hippo_stays() {
    let h = Home::new("copy");
    let (_, cursor) = two_agents(&h);
    let (first, copy) = (read(&cursor), h.at(".cursor/mcp.json.hippo-backup"));
    h.ok(&["setup", "cursor"]);
    assert_eq!(read(&copy), first);
    std::fs::write(&cursor, read(&cursor).replace("bin", "old/bin")).unwrap();
    h.ok(&["setup", "cursor"]);
    let out = h.ok(&["uninstall"]);
    assert_eq!(read(&copy), first, "{out}");
    let (_, stays) = out.split_once("from before hippo changed them").unwrap();
    assert!(stays.contains("mcp.json.hippo-backup"), "{out}");
    // One an earlier version wrote over is not called that.
    std::fs::write(
        &copy,
        "{\"mcpServers\": {\"hippo-mem\": {\"command\": \"/x/hippo-mem\", \"args\": [\"serve\"]}}}",
    )
    .unwrap();
    let out = h.ok(&["uninstall"]);
    let (_, later) = out.split_once("with hippo's entries in them").unwrap();
    assert!(later.contains("mcp.json.hippo-backup"), "{out}");
    // Changed since hippo was taken out: that is the copy to have.
    std::fs::write(&cursor, "{\"theme\": 1}\n").unwrap();
    h.ok(&["setup", "cursor"]);
    assert_eq!(read(&copy), "{\"theme\": 1}\n");
}

#[test]
fn amp_is_cleared_in_both_of_its_settings() {
    let h = Home::new("amp");
    let (json, jsonc) = (h.at(".config/amp/settings.json"), h.at(".config/amp/settings.jsonc"));
    std::fs::create_dir_all(json.parent().unwrap()).unwrap();
    std::fs::write(&json, "{\n  \"amp.x\": 1\n}\n").unwrap();
    h.ok(&["setup", "amp"]);
    assert!(read(&json).contains("serve"));
    std::fs::write(&jsonc, "{\n  // new\n}\n").unwrap();
    h.ok(&["uninstall"]);
    assert!(!read(&json).contains("serve"), "{}", read(&json));
    std::fs::remove_file(&jsonc).unwrap();
    h.ok(&["setup", "amp"]);
    std::fs::write(&jsonc, "{\n  // new\n}\n").unwrap();
    h.ok(&["setup", "amp"]);
    assert!(read(&jsonc).contains("serve") && !read(&json).contains("serve"), "{}", read(&json));
}

/// Rules in a file with the line ends of Windows are found again.
#[test]
fn windows_line_ends_do_not_make_the_rules_grow() {
    let h = Home::new("crlf");
    let rules = h.at(".config/amp/AGENTS.md");
    std::fs::create_dir_all(rules.parent().unwrap()).unwrap();
    std::fs::write(&rules, "# Mine\r\n\r\nBe nice.\r\n").unwrap();
    h.ok(&["setup", "amp"]);
    let once = read(&rules);
    h.ok(&["setup", "amp"]);
    assert_eq!(read(&rules), once);
    let doctor = h.ok(&["doctor"]);
    assert!(!doctor.contains("differs from what setup writes"), "{doctor}");
    h.ok(&["setup", "amp", "--remove"]);
    assert_eq!(read(&rules), "# Mine\r\n\r\nBe nice.\r\n");
}

/// A link to a file that is not there yet stays a link, and a file that may
/// not be written is named.
#[cfg(unix)]
#[test]
fn links_to_nowhere_and_closed_folders() {
    use std::os::unix::fs::PermissionsExt;
    let h = Home::new("links");
    let dir = h.at(".config/amp");
    std::fs::create_dir_all(&dir).unwrap();
    std::os::unix::fs::symlink("../../dot/amp.json", dir.join("settings.json")).unwrap();
    h.ok(&["setup", "amp"]);
    assert!(std::fs::symlink_metadata(dir.join("settings.json")).unwrap().is_symlink());
    assert!(read(&h.at("dot/amp.json")).contains("serve"));

    let dir = h.at(".cursor");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o555)).unwrap();
    let out = both(&h.run(&["setup", "cursor"]));
    std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o755)).unwrap();
    assert!(out.contains("denied") && out.contains(".cursor/mcp.json"), "{out}");
}

/// The agents set up from their documentation, found by the folder each keeps.
#[test]
fn setup_and_uninstall_know_every_agent() {
    let h = Home::new("six");
    for d in [".config/opencode", ".codeium/windsurf", ".gemini/config", ".kiro", ".config/amp", ".qwen"] {
        std::fs::create_dir_all(h.at(d)).unwrap();
    }
    let names = ["OpenCode", "Windsurf (Devin)", "Antigravity", "Kiro", "Amp", "Qwen Code"];
    let doctor = h.ok(&["doctor"]);
    let dry = h.ok(&["setup", "--dry-run"]);
    for n in names {
        assert!(dry.contains(&format!("  {n}\n")), "{n}: {dry}");
        assert!(doctor.contains(&format!("--  {n} MCP server: not set up")), "{n}: {doctor}");
    }
    assert!(!dry.contains("Gemini CLI"), "only Antigravity is in ~/.gemini: {dry}");
    h.ok(&["setup", "--yes"]);
    let again = h.ok(&["setup", "--yes"]);
    let doctor = h.ok(&["doctor"]);
    for n in names {
        assert!(again.contains(&format!("{n}: already set up")), "{n}: {again}");
        assert!(doctor.contains(&format!("ok  {n} MCP server")), "{n}: {doctor}");
    }
    let out = h.ok(&["uninstall"]);
    for n in names {
        assert!(out.lines().any(|l| l == n), "{n}: {out}");
    }
    assert!(h.ok(&["uninstall"]).contains("No agent here has anything of hippo's"));
    let doctor = h.ok(&["doctor"]);
    assert!(!doctor.contains("ok  Kiro") && !doctor.contains("ok  Qwen"), "{doctor}");
}

/// Every agent, each with something of the user's in the same file: after `uninstall`
/// nothing there names hippo-mem but the copies it kept, which are listed.
#[test]
fn uninstall_leaves_nothing_in_any_agent() {
    let h = Home::new("every");
    let app = if cfg!(windows) {
        h.root.join("appdata")
    } else if cfg!(target_os = "macos") {
        h.at("Library/Application Support")
    } else {
        h.at(".config")
    };
    let zed = if cfg!(windows) { app.join("Zed") } else { h.at(".config/zed") };
    let theirs = |key: &str| {
        format!("{{\n  \"{key}\": {{\n    \"mine\": {{\n      \"command\": \"x\"\n    }}\n  }}\n}}\n")
    };
    let files = [
        (app.join("Claude/claude_desktop_config.json"), theirs("mcpServers")),
        (h.at(".cursor/mcp.json"), theirs("mcpServers")),
        (h.at(".gemini/settings.json"), theirs("mcpServers")),
        (h.at(".gemini/config/mcp_config.json"), theirs("mcpServers")),
        (h.at(".codex/config.toml"), "[mcp_servers.mine]\ncommand = \"x\"\n".into()),
        (app.join("Code/User/mcp.json"), theirs("servers")),
        (zed.join("settings.json"), theirs("context_servers")),
        (zed.join("AGENTS.md"), "My own rules\n".into()),
        (h.at(".copilot/mcp-config.json"), theirs("mcpServers")),
        (h.at(".factory/mcp.json"), theirs("mcpServers")),
        (h.at(".cline/data/settings/cline_mcp_settings.json"), theirs("mcpServers")),
        (h.at(".config/opencode/opencode.json"), theirs("mcp")),
        (h.at(".codeium/windsurf/mcp_config.json"), theirs("mcpServers")),
        (h.at(".kiro/settings/mcp.json"), theirs("mcpServers")),
        (h.at(".config/amp/settings.json"), theirs("amp.mcpServers")),
        (h.at(".qwen/settings.json"), theirs("mcpServers")),
    ];
    for (p, text) in &files {
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, text).unwrap();
    }
    let out = h.ok(&["setup", "--yes"]);
    fn all(dir: &std::path::Path, out: &mut Vec<PathBuf>) {
        for e in std::fs::read_dir(dir).into_iter().flatten().flatten() {
            if e.path().is_dir() { all(&e.path(), out) } else { out.push(e.path()) }
        }
    }
    let naming = || {
        let mut v = Vec::new();
        all(&h.root.join("home"), &mut v);
        all(&h.root.join("appdata"), &mut v);
        v.retain(|p| String::from_utf8_lossy(&std::fs::read(p).unwrap_or_default()).contains("hippo"));
        v
    };
    assert!(naming().len() > 20, "{:?}: {out}", naming());
    let out = h.ok(&["uninstall"]);
    for p in naming() {
        assert!(p.to_string_lossy().ends_with(".hippo-backup"), "{}: {out}", p.display());
        assert!(out.contains(&p.display().to_string()), "{}: {out}", p.display());
    }
    for (p, text) in &files {
        assert_eq!(&read(p), text, "{}", p.display());
    }
    assert!(out.contains("Agents that are open still run it"), "{out}");
}

/// Files that setup writes whole go whole: what the user put in is not lost, and said.
#[test]
fn text_of_the_users_in_our_own_files_is_said_and_kept() {
    let h = Home::new("whole");
    for d in [".kiro", ".copilot", ".cline"] {
        std::fs::create_dir_all(h.at(d)).unwrap();
    }
    h.ok(&["setup", "--yes"]);
    let mut files =
        vec![h.at(".kiro/steering/hippo-mem.md"), h.at(".copilot/instructions/hippo.instructions.md")];
    if !cfg!(windows) {
        files.push(h.at("Documents/Cline/Hooks/TaskStart"));
    }
    for f in &files {
        std::fs::write(f, read(f) + "\n# my own line\n").unwrap();
    }
    let dry = h.ok(&["uninstall", "--dry-run"]);
    let out = h.ok(&["uninstall"]);
    for f in &files {
        let of = |out: &str| {
            slashes(out)
                .lines()
                .find(|l| l.contains(&slashes(&f.to_string_lossy())) && l.contains("delete"))
                .unwrap_or_else(|| panic!("{}: {out}", f.display()))
                .to_string()
        };
        let backup = format!("{}.hippo-backup", f.display());
        assert!(of(&dry).contains("it holds other text"), "{dry}");
        assert!(of(&out).contains("it holds other text") && of(&out).contains(&slashes(&backup)), "{out}");
        assert!(!f.exists() && read(&PathBuf::from(backup)).contains("# my own line"), "{out}");
    }
    assert_eq!(out.matches("it holds other text").count(), files.len(), "{out}");
}

/// What `setup` did not write stays, and is named.
#[test]
fn uninstall_names_what_others_wrote_about_it() {
    let h = Home::new("named");
    let exe = env!("CARGO_BIN_EXE_hippo-mem");
    let ours = serde_json::json!({"command": exe, "args": ["serve"]});
    let record = serde_json::json!({
        "history": "hippo-mem was asked about",
        "mcpServers": {"notes": ours},
        "projects": {"/work/shop": {"mcpServers": {"hippo-mem": ours}}}
    });
    let settings =
        "{\n  \"permissions\": {\n    \"allow\": [\n      \"mcp__hippo-mem__recall\"\n    ]\n  }\n}\n";
    for (p, text) in
        [(".claude/.claude.json", record.to_string()), (".claude/settings.json", settings.to_string())]
    {
        std::fs::create_dir_all(h.at(p).parent().unwrap()).unwrap();
        std::fs::write(h.at(p), text).unwrap();
    }
    let out = h.ok(&["uninstall"]);
    assert!(
        out.contains("line 4: \"mcp__hippo-mem__recall\"")
            && out.contains("an entry called `notes` is there"),
        "{out}"
    );
    assert!(out.contains("claude mcp remove --scope local hippo-mem") && !out.contains("was asked"), "{out}");
    assert_eq!(read(&h.at(".claude/settings.json")), settings);
    // All in one line: the piece that counts. Its tools under the old name too.
    let long = format!(
        "{{\"env\":{{\"A\":\"{}é\"}},\"permissions\":{{\"allow\":[\"mcp__hippo-mem__recall\",\"Bash({})\",\"mcp__hippo__forget\"]}}}}",
        "a".repeat(400),
        "b".repeat(200)
    );
    std::fs::write(h.at(".claude/settings.json"), &long).unwrap();
    let out = h.ok(&["uninstall"]);
    assert!(out.contains("mcp__hippo-mem__recall") && out.contains("mcp__hippo__forget"), "{out}");
    assert!(!out.contains(&"a".repeat(100)), "{out}");
    // Of a server called `hippo` that is another tool's, they are not ours.
    let mut other = record.clone();
    other["mcpServers"]["hippo"] = serde_json::json!({"command": "hippo", "args": ["mcp"]});
    std::fs::write(h.at(".claude/.claude.json"), other.to_string()).unwrap();
    let out = h.ok(&["uninstall"]);
    assert!(out.contains("mcp__hippo-mem__recall") && !out.contains("mcp__hippo__forget"), "{out}");
    std::fs::write(h.at(".claude/.claude.json"), record.to_string()).unwrap();
    assert_eq!(read(&h.at(".claude/.claude.json")), record.to_string());
}

/// With the plugin on, `setup` has nothing to add, and `uninstall` says who takes it out.
#[test]
fn the_claude_code_plugin_is_known() {
    let h = Home::new("plugin");
    std::fs::create_dir_all(h.at(".claude")).unwrap();
    std::fs::write(h.at(".claude/settings.json"), "{\"enabledPlugins\": {\"hippo-mem@hippo-mem\": true}}")
        .unwrap();
    let out = h.ok(&["setup", "--yes"]);
    assert!(out.contains("Claude Code: already set up"), "{out}");
    assert!(h.ok(&["doctor"]).contains("from the hippo-mem plugin"));
    assert!(h.ok(&["uninstall"]).contains("/plugin uninstall hippo-mem@hippo-mem"));
}

#[cfg(unix)]
#[test]
fn setup_finds_claude_code_and_uninstall_removes_its_server() {
    let h = Home::new("claude");
    let log = h.fake_claude();
    let out = h.ok(&["setup", "--yes"]);
    assert!(out.contains("Claude Code") && read(&log).contains("mcp add"), "{out}");
    assert!(read(&h.at(".claude/settings.json")).contains("hook prompt"));
    // As Claude Code records it; the fake one does not.
    let record = serde_json::json!({"mcpServers": {"hippo": {"command": env!("CARGO_BIN_EXE_hippo-mem"), "args": ["serve"]}}});
    std::fs::write(h.at(".claude/.claude.json"), record.to_string()).unwrap();
    h.ok(&["uninstall"]);
    assert!(read(&log).contains("mcp remove --scope user hippo\n"));
    assert!(!read(&h.at(".claude/settings.json")).contains("hook prompt"));
}

/// What versions up to 0.25 left: their server names, hooks that run `hippo`,
/// and the link the installer makes of the old binary.
#[cfg(unix)]
#[test]
fn uninstall_takes_out_what_earlier_versions_set_up() {
    let h = Home::new("earlier");
    let log = h.fake_claude();
    let old = h.root.join("bin/hippo");
    std::os::unix::fs::symlink(env!("CARGO_BIN_EXE_hippo-mem"), &old).unwrap();
    let ours = serde_json::json!({"command": old, "args": ["serve"]});
    let theirs = serde_json::json!({"command": "hippo-memory", "args": ["mcp"]});
    let servers = serde_json::json!({"mcpServers": {
        "hippo": ours, "hippo-mcp": ours, "hippo-mcp-2": ours, "hippo-memory": theirs
    }});
    let hooks = serde_json::json!({"hooks": {"UserPromptSubmit": [
        {"hooks": [{"type": "command", "command": format!("{} hook prompt", old.display())}]},
        {"hooks": [{"type": "command", "command": "hippo context --auto"}]}
    ]}});
    for d in [".claude", ".cursor"] {
        std::fs::create_dir_all(h.at(d)).unwrap();
    }
    std::fs::write(h.at(".claude/.claude.json"), servers.to_string()).unwrap();
    std::fs::write(h.at(".claude/settings.json"), hooks.to_string()).unwrap();
    std::fs::write(h.at(".cursor/mcp.json"), servers.to_string()).unwrap();
    let out = h.ok(&["uninstall"]);
    let ran = read(&log);
    for n in ["hippo", "hippo-mcp", "hippo-mcp-2"] {
        assert!(ran.contains(&format!("mcp remove --scope user {n}\n")), "{n}: {ran}");
    }
    assert!(!ran.contains("hippo-memory") && !ran.contains("user hippo-mem\n"), "{ran}");
    let settings = read(&h.at(".claude/settings.json"));
    assert!(!settings.contains("hook prompt") && settings.contains("hippo context --auto"), "{settings}");
    let left: serde_json::Value = serde_json::from_str(&read(&h.at(".cursor/mcp.json"))).unwrap();
    assert_eq!(left, serde_json::json!({"mcpServers": {"hippo-memory": theirs}}));
    assert!(out.contains(&format!("its old name, `hippo`: {}", old.display())), "{out}");

    // Another tool's `hippo` is a script: never offered for deletion.
    std::fs::remove_file(&old).unwrap();
    std::fs::write(&old, "#!/usr/bin/env node\n").unwrap();
    let out = h.ok(&["uninstall"]);
    assert!(!out.contains("bin/hippo\n") && !out.contains("a program called `hippo`"), "{out}");
}

#[test]
fn the_short_help_is_an_overview_and_the_long_one_is_whole() {
    let h = Home::new("help");
    let short = h.ok(&["-h"]);
    assert!(short.contains("hippo-mem setup") && !short.contains("--llm-provider"), "{short}");
    assert!(short.lines().count() < 40, "{short}");
    let bare = h.run(&[]);
    assert!(!bare.status.success() && both(&bare).contains("hippo-mem setup"), "{}", both(&bare));
    let long = h.ok(&["--help"]);
    assert!(long.contains("--llm-provider") && long.contains("--threshold"), "{long}");
    let one = h.ok(&["recall", "-h"]);
    assert!(one.contains("--explain") && !one.contains("--llm-provider"), "{one}");
}

#[test]
fn a_mistyped_command_names_the_nearest() {
    let h = Home::new("typo");
    let out = h.run(&["search", "pnpm"]);
    assert!(!out.status.success() && both(&out).contains("hippo-mem recall"), "{}", both(&out));
    let nested = both(&h.run(&["team", "statu"]));
    assert!(!nested.contains("Did you mean"), "{nested}");
    // What another tool's hook calls gets the line it got before.
    let out = both(&h.run(&["context", "--auto"]));
    assert!(out.contains("This is hippo-mem (") && !out.contains("Did you mean"), "{out}");
}

#[test]
fn remember_takes_words_without_quotes_when_that_is_safe() {
    let h = Home::new("words");
    h.ok(&["remember", "--key", "pm", "We", "use", "pnpm"]);
    assert!(h.ok(&["list"]).contains("[pm] We use pnpm"));
    for args in [
        &["remember", "use", "grep", "-n", "for", "line", "numbers"][..],
        &["remember", "always", "pass", "--no-model"],
    ] {
        let out = h.run(args);
        assert!(!out.status.success(), "{args:?}: {}", both(&out));
    }
    assert_eq!(h.ok(&["list"]).lines().count(), 1);
}

#[test]
fn forget_takes_a_key() {
    let h = Home::new("key");
    h.ok(&["remember", "--key", "deploy.day", "We deploy on Tuesdays"]);
    h.ok(&["remember", "--key", "deploy.day", "We deploy on Thursdays"]);
    h.ok(&["remember", "The logo is green"]);
    let out = h.run(&["forget", "deploy.day", "nosuch"]);
    assert!(!out.status.success() && both(&out).contains("nothing was deleted"), "{}", both(&out));
    let out = h.ok(&["forget", "deploy.day"]);
    assert!(out.contains("Thursdays") && out.contains("forgot"), "{out}");
    let export = h.ok(&["export"]);
    assert!(!export.contains("deploy") && export.contains("logo"), "{export}");
    let out = h.run(&["forget", "999"]);
    assert!(!out.status.success() && both(&out).contains("not found"), "{}", both(&out));
}

#[test]
fn forget_names_what_would_go_too_and_can_keep_it() {
    let h = Home::new("older");
    h.ok(&["remember", "The till listens on port 7000"]);
    h.ok(&["remember", "--replaces", "1", "The till listens on port 7001"]);
    h.ok(&["remember", "--replaces", "2", "--key", "till.port", "The till listens on port 7002"]);
    for by in ["3", "till.port"] {
        let out = h.run(&["forget", by]);
        let said = both(&out);
        assert!(!out.status.success() && said.contains("nothing is deleted yet"), "{said}");
        assert!(
            said.contains("port 7001") && said.contains("port 7000") && said.contains("--restore"),
            "{said}"
        );
    }
    assert!(h.ok(&["export"]).contains("7002"));
    assert!(h.ok(&["forget", "3", "--restore"]).contains("Holds again"));
    let there = h.ok(&["list"]);
    assert!(there.contains("7001") && !there.contains("7000") && !there.contains("7002"), "{there}");
    h.ok(&["forget", "2", "--with-older"]);
    assert!(!h.ok(&["list"]).contains("till"));
}

#[test]
fn demo_runs_on_a_store_of_its_own() {
    let h = Home::new("demo");
    h.ok(&["remember", "My own secret recipe"]);
    let before = h.ok(&["export"]);
    let out = h.ok(&["demo"]);
    assert!(out.contains("pnpm") && out.contains("replaces #") && out.contains("silent"), "{out}");
    let after = &out[out.find("Which day do we deploy?").unwrap()..];
    assert!(after.contains("Thursdays") && !after.contains("Tuesdays"), "{out}");
    assert!(out.contains("hippo-mem setup") || out.contains(" setup "), "{out}");
    assert!(!out.contains("secret recipe"), "{out}");
    assert_eq!(h.ok(&["export"]), before);
}

#[test]
fn demo_makes_no_folder_of_its_own() {
    let h = Home::new("demofresh");
    h.ok(&["demo"]);
    assert!(!h.root.join("hippo-home").exists() && !h.at(".hippo").exists());
}
