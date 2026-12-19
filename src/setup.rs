//! `hippo setup claude-code`: register the MCP server and the hooks.

use anyhow::{Context, Result, bail};
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use std::process::Command;

/// Marks the hook entries hippo owns, so re-running setup replaces them and
/// `--remove` takes out exactly those.
const MARK: &str = " hook ";

pub struct Options {
    pub dry_run: bool,
    pub no_hooks: bool,
    pub remove: bool,
}

fn settings_path() -> PathBuf {
    env_dir("CLAUDE_CONFIG_DIR", || user_home().join(".claude")).join("settings.json")
}

/// The user's home folder as the agents see it. On Windows that is
/// `%USERPROFILE%`, which Node's `os.homedir()` reads (Claude Code, Cursor,
/// Gemini CLI, Copilot CLI); `dirs` asks Windows for the profile folder
/// instead and ignores the variable.
pub fn user_home() -> PathBuf {
    #[cfg(windows)]
    if let Some(p) = std::env::var_os("USERPROFILE").filter(|v| !v.is_empty()) {
        return PathBuf::from(p);
    }
    dirs::home_dir().unwrap_or_default()
}

/// Where desktop apps keep settings: `%APPDATA%` on Windows (read from the
/// variable, as Node apps do), `~/Library/Application Support` on macOS,
/// `$XDG_CONFIG_HOME` or `~/.config` on Linux.
fn app_config_dir() -> PathBuf {
    #[cfg(windows)]
    if let Some(p) = std::env::var_os("APPDATA").filter(|v| !v.is_empty()) {
        return PathBuf::from(p);
    }
    dirs::config_dir().unwrap_or_else(|| user_home().join(".config"))
}

/// This binary, as configs should name it. On Windows `canonicalize` gives a
/// `\\?\C:\...` path, which some programs and shells cannot run; `dunce`
/// turns it back into `C:\...` when that is equivalent.
pub fn this_exe() -> std::io::Result<PathBuf> {
    dunce::canonicalize(std::env::current_exe()?)
}

/// The binary as the first word of a hook command, which agents run through
/// a shell: `sh` on macOS and Linux; on Windows Claude Code uses Git Bash, or
/// PowerShell when Git Bash is missing. Windows paths get forward slashes
/// (bash would eat backslashes; PowerShell takes either) and quotes only when
/// needed, since PowerShell cannot run a quoted path without `&`: a path with
/// spaces works in Git Bash but not in PowerShell.
pub fn shell_path(exe: &Path) -> String {
    let s = exe.display().to_string();
    let plain = |c: char| c.is_alphanumeric() || "/:._-+@".contains(c);
    if cfg!(windows) {
        let s = s.replace('\\', "/");
        if s.chars().all(plain) { s } else { format!("\"{s}\"") }
    } else if s.chars().all(plain) {
        s
    } else if !s.contains(['$', '`', '"', '\\']) {
        format!("\"{s}\"")
    } else {
        format!("'{}'", s.replace('\'', r"'\''"))
    }
}

/// Runs the `claude` CLI. npm installs it on Windows as `claude.cmd`, which
/// `Command` does not find by the bare name.
fn run_claude(args: &[String]) -> std::io::Result<std::process::Output> {
    match Command::new("claude").args(args).output() {
        Err(e) if cfg!(windows) && e.kind() == std::io::ErrorKind::NotFound => {
            Command::new("claude.cmd").args(args).output()
        }
        r => r,
    }
}

fn is_ours(handler: &Value) -> bool {
    handler.get("command").and_then(Value::as_str).is_some_and(|c| c.contains("hippo") && c.contains(MARK))
}

/// A hook hippo installs in a Claude-style settings file: `{"hooks": {event:
/// [{"matcher"?, "hooks": [handler]}]}}` (Claude Code, Codex, Gemini CLI).
pub struct HookSpec {
    pub event: &'static str,
    pub matcher: Option<&'static str>,
    pub handler: Value,
}

/// `exe hook <arg>`, with `--format <f>` for agents that want JSON back.
fn hook_command(exe: &Path, arg: &str, format: Option<&str>) -> String {
    let mut c = format!("{}{MARK}{arg}", shell_path(exe));
    if let Some(f) = format {
        c.push_str(" --format ");
        c.push_str(f);
    }
    c
}

/// Claude Code's events and hippo's hook for each.
const CLAUDE_EVENTS: &[(&str, &str)] = &[
    ("SessionStart", "session-start"),
    ("UserPromptSubmit", "prompt"),
    ("Stop", "stop"),
    ("PreCompact", "pre-compact"),
];

fn claude_specs(exe: &Path) -> Vec<HookSpec> {
    specs(exe, CLAUDE_EVENTS)
}

fn specs(exe: &Path, events: &[(&'static str, &str)]) -> Vec<HookSpec> {
    events
        .iter()
        .copied()
        .map(|(event, arg)| HookSpec {
            event,
            matcher: None,
            handler: json!({"type": "command", "command": hook_command(exe, arg, None), "timeout": 15}),
        })
        .collect()
}

/// Codex reads the same events and plain-text output as Claude Code, and the
/// same JSON from Stop; its timeout is also in seconds. Its PreCompact
/// ignores plain text, so hippo does not hook it there.
fn codex_specs(exe: &Path) -> Vec<HookSpec> {
    specs(exe, &CLAUDE_EVENTS[..3])
}

/// Gemini CLI: BeforeAgent is its prompt-submit event; JSON output; timeout in ms.
fn gemini_specs(exe: &Path) -> Vec<HookSpec> {
    [("SessionStart", None, "session-start"), ("BeforeAgent", Some("*"), "prompt")]
        .into_iter()
        .map(|(event, matcher, arg)| HookSpec {
            event,
            matcher,
            handler: json!({
                "name": "hippo",
                "type": "command",
                "command": hook_command(exe, arg, Some("gemini")),
                "timeout": 15000
            }),
        })
        .collect()
}

/// Settings with hippo's hooks removed, then (if `add`) the given ones added.
pub fn with_nested_hooks(mut settings: Value, specs: &[HookSpec], add: bool) -> Value {
    if !settings.is_object() {
        settings = json!({});
    }
    let hooks = settings.as_object_mut().unwrap().entry("hooks").or_insert_with(|| json!({}));
    if !hooks.is_object() {
        *hooks = json!({});
    }
    let hooks = hooks.as_object_mut().unwrap();
    for (_, groups) in hooks.iter_mut() {
        if let Some(groups) = groups.as_array_mut() {
            for g in groups.iter_mut() {
                if let Some(hs) = g.get_mut("hooks").and_then(Value::as_array_mut) {
                    hs.retain(|h| !is_ours(h));
                }
            }
            groups.retain(|g| g.get("hooks").and_then(Value::as_array).is_none_or(|h| !h.is_empty()));
        }
    }
    hooks.retain(|_, g| g.as_array().is_none_or(|a| !a.is_empty()));
    if add {
        for s in specs {
            let mut entry = serde_json::Map::new();
            if let Some(m) = s.matcher {
                entry.insert("matcher".into(), json!(m));
            }
            entry.insert("hooks".into(), json!([s.handler]));
            let groups = hooks.entry(s.event).or_insert_with(|| json!([]));
            if let Some(a) = groups.as_array_mut() {
                a.push(Value::Object(entry));
            }
        }
    }
    if hooks.is_empty() {
        settings.as_object_mut().unwrap().remove("hooks");
    }
    settings
}

/// Claude Code settings with hippo's hooks removed, then (unless removing) added back.
pub fn with_hooks(settings: Value, exe: &Path, add: bool) -> Value {
    with_nested_hooks(settings, &claude_specs(exe), add)
}

/// Cursor's `hooks.json`: `{"version": 1, "hooks": {event: [{"command": ...}]}}`.
/// Only sessionStart can add context; beforeSubmitPrompt is used to keep
/// what the user states.
pub fn with_cursor_hooks(mut config: Value, exe: &Path, add: bool) -> Value {
    if !config.is_object() {
        config = json!({});
    }
    let obj = config.as_object_mut().unwrap();
    let hooks = obj.entry("hooks").or_insert_with(|| json!({}));
    if !hooks.is_object() {
        *hooks = json!({});
    }
    let hooks = hooks.as_object_mut().unwrap();
    for (_, list) in hooks.iter_mut() {
        if let Some(list) = list.as_array_mut() {
            list.retain(|h| !is_ours(h));
        }
    }
    hooks.retain(|_, l| l.as_array().is_none_or(|a| !a.is_empty()));
    if add {
        for (event, arg) in [("sessionStart", "session-start"), ("beforeSubmitPrompt", "prompt")] {
            let entry = json!({"command": hook_command(exe, arg, Some("cursor")), "timeout": 15});
            if let Some(a) = hooks.entry(event).or_insert_with(|| json!([])).as_array_mut() {
                a.push(entry);
            }
        }
    }
    let empty = hooks.is_empty();
    if empty {
        obj.remove("hooks");
        if obj.len() == 1 && obj.get("version") == Some(&json!(1)) {
            obj.remove("version");
        }
    } else if !obj.contains_key("version") {
        // Cursor requires the schema version; keep it first, as in its docs.
        let rest = std::mem::take(obj);
        obj.insert("version".into(), json!(1));
        obj.extend(rest);
    }
    config
}

/// Factory's Droid reads Claude Code's hook format from `~/.factory/settings.json`
/// and adds plain stdout to the context at SessionStart and UserPromptSubmit.
fn factory_specs(exe: &Path) -> Vec<HookSpec> {
    specs(exe, &CLAUDE_EVENTS[..2])
}

/// A Cline hook: an executable named after its event in
/// `~/Documents/Cline/Hooks/`, which Cline runs with the event's JSON on
/// stdin (not supported on Windows).
pub fn cline_hook_script(exe: &Path, arg: &str) -> String {
    format!(
        "#!/bin/sh\n# Written by `hippo setup cline`; removed by `hippo setup cline --remove`.\nexec {}\n",
        hook_command(exe, arg, Some("cline"))
    )
}

/// What hippo asks of agents that load an instructions file but cannot
/// recall on each prompt by themselves (Copilot, Zed): about 100 tokens,
/// read once per session.
pub const RULES: &str = "hippo is the user's memory across sessions (MCP server \"hippo\"). Before \
answering anything that may depend on the user, this project or earlier sessions, or asking something \
they may have said before, call `recall`. Save what a later session would need (a preference, a \
convention, a decision and why, a hard-won fix) with `remember`, one self-contained sentence; for a \
temporary instruction (\"for now…\") pass `expires: \"session\"`.";

const BLOCK_START: &str = "<!-- hippo:start (written by `hippo setup`; edit outside this block) -->";
const BLOCK_END: &str = "<!-- hippo:end -->";

/// Markdown `text` with hippo's block taken out, then (if `add`) `block`
/// appended. Whatever else is in the file stays as it is.
pub fn with_block(text: &str, block: &str, add: bool) -> String {
    let mut out = text.to_string();
    if let (Some(a), Some(b)) = (out.find(BLOCK_START), out.find(BLOCK_END))
        && a < b
    {
        let mut end = b + BLOCK_END.len();
        if out[end..].starts_with('\n') {
            end += 1;
        }
        let start = if a > 0 && out[..a].ends_with("\n\n") { a - 1 } else { a };
        out.replace_range(start..end, "");
    }
    if add {
        if !out.is_empty() && !out.ends_with('\n') {
            out.push('\n');
        }
        if !out.is_empty() {
            out.push('\n');
        }
        out.push_str(&format!("{BLOCK_START}\n{block}\n{BLOCK_END}\n"));
    }
    out
}

/// GitHub Copilot CLI loads every `*.json` in `~/.copilot/hooks/`: hippo owns
/// `hippo.json` there. Only sessionStart output reaches the model;
/// userPromptSubmitted is used to keep what the user states.
pub fn copilot_hooks_file(exe: &Path) -> Value {
    let h = |arg| json!([{"type": "command", "command": hook_command(exe, arg, Some("copilot")), "timeoutSec": 15}]);
    json!({"version": 1, "hooks": {"sessionStart": h("session-start"), "userPromptSubmitted": h("prompt")}})
}

/// What `hippo doctor` reports about the Claude Code integration.
pub fn claude_code_status() -> Vec<(bool, String)> {
    let mut out = Vec::new();
    let path = settings_path();
    let settings: Value = std::fs::read_to_string(&path)
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or(Value::Null);
    let exe = this_exe().ok().map(|e| shell_path(&e));
    for &(event, arg) in CLAUDE_EVENTS {
        let cmds: Vec<String> = settings["hooks"][event]
            .as_array()
            .into_iter()
            .flatten()
            .flat_map(|g| g["hooks"].as_array().into_iter().flatten())
            .filter(|h| is_ours(h))
            .filter_map(|h| h["command"].as_str().map(str::to_string))
            .collect();
        match cmds.first() {
            None => out.push((false, format!("{event} hook: not installed (run `hippo setup claude-code`)"))),
            Some(c) => {
                let current = exe.as_ref().is_some_and(|e| c.starts_with(&format!("{e}{MARK}")));
                let note = if current { "" } else { " (points at a different hippo binary)" };
                out.push((current && c.ends_with(arg), format!("{event} hook: {c}{note}")));
            }
        }
    }
    match run_claude(&["mcp".into(), "get".into(), "hippo".into()]) {
        Ok(o) if o.status.success() => out.push((true, "MCP server: registered in Claude Code".into())),
        Ok(_) => out.push((false, "MCP server: not registered (run `hippo setup claude-code`)".into())),
        Err(_) => out.push((false, "MCP server: `claude` is not on PATH, could not check".into())),
    }
    out
}

pub fn claude_code(o: Options, download: impl FnOnce() -> Result<()>) -> Result<()> {
    let exe = this_exe()?;
    let path = settings_path();
    let before: Value = match std::fs::read_to_string(&path) {
        Ok(s) if !s.trim().is_empty() => serde_json::from_str(&s)
            .with_context(|| format!("{} is not valid JSON; not touching it", path.display()))?,
        Ok(_) => json!({}),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => json!({}),
        Err(e) => return Err(e).with_context(|| format!("reading {}", path.display())),
    };
    let after = with_hooks(before.clone(), &exe, !o.remove && !o.no_hooks);
    let mcp_args = |verb: &str| -> Vec<String> {
        match verb {
            "add" => ["mcp", "add", "--transport", "stdio", "--scope", "user", "hippo", "--"]
                .into_iter()
                .map(String::from)
                .chain([exe.display().to_string(), "serve".into()])
                .collect(),
            _ => ["mcp", "remove", "--scope", "user", "hippo"].into_iter().map(String::from).collect(),
        }
    };
    let verb = if o.remove { "remove" } else { "add" };

    if o.dry_run {
        println!("would run: claude {}", mcp_args(verb).join(" "));
        if after != before {
            println!("would write {}:\n{}", path.display(), serde_json::to_string_pretty(&after)?);
        } else {
            println!("{} needs no change", path.display());
        }
        return Ok(());
    }

    if !o.remove {
        println!("1/3 models: checking (first run downloads ~120 MB)");
        download()?;
    }
    let step = if o.remove { "1/2" } else { "2/3" };
    match run_claude(&mcp_args(verb)) {
        Ok(out) if out.status.success() => println!("{step} MCP server: {verb}ed at user scope"),
        Ok(out) => {
            let msg =
                String::from_utf8_lossy(&out.stderr).to_string() + &String::from_utf8_lossy(&out.stdout);
            if msg.contains("already exists") {
                println!("{step} MCP server: already registered");
            } else if msg.contains("not found") && o.remove {
                println!("{step} MCP server: was not registered");
            } else {
                bail!("claude {} failed: {}", mcp_args(verb).join(" "), msg.trim());
            }
        }
        Err(_) => println!(
            "{step} MCP server: `claude` is not on PATH; run this yourself:\n    claude {}",
            mcp_args(verb).join(" ")
        ),
    }
    let step = if o.remove { "2/2" } else { "3/3" };
    if after == before {
        println!("{step} hooks: {} needs no change", path.display());
    } else {
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir)?;
        }
        if path.exists() {
            let backup = path.with_extension("json.hippo-backup");
            std::fs::copy(&path, &backup)?;
            println!("    backed up {} to {}", path.display(), backup.display());
        }
        let tmp = path.with_extension("json.hippo-tmp");
        let old = std::fs::read_to_string(&path).ok();
        std::fs::write(&tmp, line_endings_of(old.as_deref(), serde_json::to_string_pretty(&after)? + "\n"))?;
        std::fs::rename(&tmp, &path)?;
        let what = if o.remove { "removed from" } else { "added to" };
        println!("{step} hooks: {what} {}", path.display());
    }
    if !o.remove {
        println!(
            "\nDone. Start a new Claude Code session; hippo now recalls on every prompt and keeps what you tell it."
        );
    }
    Ok(())
}

/// Agents set up by editing their config files directly.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Agent {
    ClaudeDesktop,
    Cursor,
    Gemini,
    Codex,
    VsCode,
    Zed,
    Copilot,
    Factory,
    Cline,
}

pub const AGENTS: [Agent; 9] = [
    Agent::ClaudeDesktop,
    Agent::Cursor,
    Agent::Gemini,
    Agent::Codex,
    Agent::VsCode,
    Agent::Zed,
    Agent::Copilot,
    Agent::Factory,
    Agent::Cline,
];

fn env_dir(var: &str, default: impl FnOnce() -> PathBuf) -> PathBuf {
    std::env::var_os(var).filter(|v| !v.is_empty()).map(PathBuf::from).unwrap_or_else(default)
}

/// Zed's settings folder: `%APPDATA%\\Zed` on Windows, otherwise
/// `$XDG_CONFIG_HOME/zed` or `~/.config/zed`.
fn zed_dir() -> PathBuf {
    if cfg!(windows) {
        app_config_dir().join("Zed")
    } else {
        env_dir("XDG_CONFIG_HOME", || user_home().join(".config")).join("zed")
    }
}

type JsonEdit = Box<dyn Fn(Value, bool) -> Value>;
type TomlEdit = Box<dyn Fn(&str, bool) -> Result<String>>;

/// How one file changes: a JSON or TOML transform (`add` = put hippo in,
/// otherwise take it out), or a whole file hippo owns.
enum Edit {
    Json(JsonEdit),
    Toml(TomlEdit),
    Owned(Value),
    /// A whole text file hippo owns; one that someone else wrote is left alone.
    Text(String),
    /// hippo's block in a Markdown file (`with_block`).
    Block(String),
}

/// One piece of an agent's setup.
struct Part {
    /// "MCP server" or "hooks".
    label: &'static str,
    path: PathBuf,
    edit: Edit,
}

impl Part {
    fn hooks(&self) -> bool {
        self.label == "hooks"
    }
}

/// `{"command": exe, "args": ["serve"]}` plus any agent-specific fields.
fn server_entry(exe: &Path, extra: Value) -> Value {
    let mut e = json!({"command": exe.display().to_string(), "args": ["serve"]});
    if let (Some(e), Some(x)) = (e.as_object_mut(), extra.as_object()) {
        let rest = std::mem::take(e);
        e.extend(x.clone());
        e.extend(rest);
    }
    e
}

/// Config with `<key>.hippo` set to `entry`, or removed when `entry` is None.
pub fn with_server(mut config: Value, key: &str, entry: Option<Value>) -> Value {
    if !config.is_object() {
        config = json!({});
    }
    let obj = config.as_object_mut().unwrap();
    let servers = obj.entry(key).or_insert_with(|| json!({}));
    if !servers.is_object() {
        *servers = json!({});
    }
    let servers = servers.as_object_mut().unwrap();
    match entry {
        Some(e) => {
            servers.insert("hippo".into(), e);
        }
        None => {
            servers.remove("hippo");
        }
    }
    if servers.is_empty() {
        obj.remove(key);
    }
    config
}

#[cfg(test)]
/// Settings with `mcpServers.hippo` set to `exe serve`, or removed.
pub fn with_mcp_server(config: Value, exe: &Path, add: bool) -> Value {
    with_server(config, "mcpServers", add.then(|| server_entry(exe, json!({}))))
}

/// Codex's `config.toml` with `[mcp_servers.hippo]` set or removed. Edits in
/// place, so comments and the rest of the file are kept as they are.
pub fn with_codex_server(text: &str, exe: &Path, add: bool) -> Result<String> {
    use toml_edit::{Array, DocumentMut, Item, Table, value};
    let mut doc: DocumentMut = text.parse().context("not valid TOML; not touching it")?;
    let exe = exe.display().to_string();
    if add {
        if !doc.contains_key("mcp_servers") {
            let mut t = Table::new();
            t.set_implicit(true);
            doc.insert("mcp_servers", Item::Table(t));
        }
        let servers =
            doc["mcp_servers"].as_table_mut().context("mcp_servers is not a table; not touching it")?;
        if !servers.contains_key("hippo") {
            servers.insert("hippo", Item::Table(Table::new()));
        }
        let h =
            servers["hippo"].as_table_mut().context("mcp_servers.hippo is not a table; not touching it")?;
        if h.get("command").and_then(Item::as_str) != Some(exe.as_str()) {
            h.insert("command", value(exe));
        }
        let args_ok = h
            .get("args")
            .and_then(Item::as_array)
            .is_some_and(|a| a.len() == 1 && a.get(0).and_then(|v| v.as_str()) == Some("serve"));
        if !args_ok {
            h.insert("args", value(Array::from_iter(["serve"])));
        }
    } else if let Some(servers) = doc.get_mut("mcp_servers").and_then(Item::as_table_like_mut) {
        servers.remove("hippo");
        if servers.is_empty() {
            doc.remove("mcp_servers");
        }
    }
    Ok(doc.to_string())
}

impl Agent {
    pub fn name(self) -> &'static str {
        match self {
            Self::ClaudeDesktop => "Claude Desktop",
            Self::Cursor => "Cursor",
            Self::Gemini => "Gemini CLI",
            Self::Codex => "Codex",
            Self::VsCode => "VS Code",
            Self::Zed => "Zed",
            Self::Copilot => "Copilot CLI",
            Self::Factory => "Factory Droid",
            Self::Cline => "Cline",
        }
    }

    /// The name `hippo setup` takes.
    pub fn arg(self) -> &'static str {
        match self {
            Self::ClaudeDesktop => "claude-desktop",
            Self::Cursor => "cursor",
            Self::Gemini => "gemini",
            Self::Codex => "codex",
            Self::VsCode => "vscode",
            Self::Zed => "zed",
            Self::Copilot => "copilot",
            Self::Factory => "factory",
            Self::Cline => "cline",
        }
    }

    fn parts(self, exe: &Path) -> Vec<Part> {
        let exe = exe.to_path_buf();
        let codex = || env_dir("CODEX_HOME", || user_home().join(".codex"));
        let copilot = || env_dir("COPILOT_HOME", || user_home().join(".copilot"));
        let mcp = |path: PathBuf, key: &'static str, extra: Value| {
            let exe = exe.clone();
            Part {
                label: "MCP server",
                path,
                edit: Edit::Json(Box::new(move |v, add| {
                    with_server(v, key, add.then(|| server_entry(&exe, extra.clone())))
                })),
            }
        };
        let nested = |path: PathBuf, specs: fn(&Path) -> Vec<HookSpec>| {
            let exe = exe.clone();
            Part {
                label: "hooks",
                path,
                edit: Edit::Json(Box::new(move |v, add| with_nested_hooks(v, &specs(&exe), add))),
            }
        };
        match self {
            Self::ClaudeDesktop => {
                vec![mcp(
                    app_config_dir().join("Claude").join("claude_desktop_config.json"),
                    "mcpServers",
                    json!({}),
                )]
            }
            Self::Cursor => {
                let e = exe.clone();
                vec![
                    mcp(user_home().join(".cursor").join("mcp.json"), "mcpServers", json!({})),
                    Part {
                        label: "hooks",
                        path: user_home().join(".cursor").join("hooks.json"),
                        edit: Edit::Json(Box::new(move |v, add| with_cursor_hooks(v, &e, add))),
                    },
                ]
            }
            Self::Gemini => {
                let settings = user_home().join(".gemini").join("settings.json");
                vec![mcp(settings.clone(), "mcpServers", json!({})), nested(settings, gemini_specs)]
            }
            Self::Codex => {
                let e = exe.clone();
                vec![
                    Part {
                        label: "MCP server",
                        path: codex().join("config.toml"),
                        edit: Edit::Toml(Box::new(move |t, add| with_codex_server(t, &e, add))),
                    },
                    nested(codex().join("hooks.json"), codex_specs),
                ]
            }
            Self::VsCode => vec![mcp(
                app_config_dir().join("Code").join("User").join("mcp.json"),
                "servers",
                json!({"type": "stdio"}),
            )],
            // Zed has no hooks: its personal rules file asks the agent to recall.
            Self::Zed => vec![
                mcp(zed_dir().join("settings.json"), "context_servers", json!({})),
                Part { label: "rules", path: zed_dir().join("AGENTS.md"), edit: Edit::Block(RULES.into()) },
            ],
            Self::Factory => {
                let dir = user_home().join(".factory");
                vec![
                    mcp(dir.join("mcp.json"), "mcpServers", json!({"type": "stdio"})),
                    nested(dir.join("settings.json"), factory_specs),
                ]
            }
            Self::Cline => {
                let cline = env_dir("CLINE_DIR", || user_home().join(".cline"));
                let data = env_dir("CLINE_DATA_DIR", || cline.join("data"));
                let mut v =
                    vec![mcp(data.join("settings").join("cline_mcp_settings.json"), "mcpServers", json!({}))];
                // Cline runs hook files on macOS and Linux only.
                if !cfg!(windows) {
                    let hooks = user_home().join("Documents").join("Cline").join("Hooks");
                    for (event, arg) in [("TaskStart", "session-start"), ("UserPromptSubmit", "prompt")] {
                        v.push(Part {
                            label: "hooks",
                            path: hooks.join(event),
                            edit: Edit::Text(cline_hook_script(&exe, arg)),
                        });
                    }
                }
                v
            }
            Self::Copilot => vec![
                mcp(
                    copilot().join("mcp-config.json"),
                    "mcpServers",
                    json!({"type": "local", "tools": ["*"]}),
                ),
                Part {
                    label: "hooks",
                    path: copilot().join("hooks").join("hippo.json"),
                    edit: Edit::Owned(copilot_hooks_file(&exe)),
                },
                // Read by Copilot CLI and VS Code's Copilot agent in every session.
                Part {
                    label: "rules",
                    path: copilot().join("instructions").join("hippo.instructions.md"),
                    edit: Edit::Text(format!(
                        "---\napplyTo: \"**\"\n---\n\n<!-- Written by `hippo setup copilot`. -->\n\n{RULES}\n"
                    )),
                },
            ],
        }
    }

    /// What to tell the user once setup is done.
    fn after_note(self) -> &'static str {
        match self {
            Self::Codex => {
                "Restart Codex, then run /hooks once to review and trust hippo's hooks (Codex skips new hooks until you do)."
            }
            Self::Cursor => {
                "Restart Cursor. Cursor's hooks can add context only at session start, so recall on each prompt goes through the MCP tools."
            }
            Self::Copilot => {
                "Start a new Copilot CLI session. Copilot's hooks can add context only at session start; the instructions file asks the agent to call recall itself."
            }
            Self::Factory => "Start a new Droid session; hippo now recalls on every prompt.",
            Self::Cline => {
                if cfg!(windows) {
                    "Restart the Cline CLI. In the VS Code extension, add the server under MCP Servers > Configure. Cline does not run hooks on Windows, so recall goes through the MCP tools."
                } else {
                    "Restart Cline. The CLI reads the MCP server from this file; in the VS Code extension, add it under MCP Servers > Configure (the hooks work in both)."
                }
            }
            Self::Gemini => "Restart Gemini CLI to load hippo.",
            Self::VsCode => "Restart VS Code (or run MCP: List Servers) and start hippo when asked.",
            Self::Zed => {
                "Zed picks up settings changes on its own. Zed has no hooks: its rules file (AGENTS.md) asks the agent to call recall."
            }
            Self::ClaudeDesktop => "Restart Claude Desktop to load hippo.",
        }
    }
}

/// What a file should become.
#[derive(Debug, PartialEq)]
enum Plan {
    Unchanged,
    Write(String),
    Delete,
}

fn read_text(path: &Path) -> Result<Option<String>> {
    match std::fs::read_to_string(path) {
        Ok(s) => Ok(Some(s)),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e).with_context(|| format!("reading {}", path.display())),
    }
}

fn parse_json(path: &Path, text: Option<&str>) -> Result<Value> {
    match text {
        Some(s) if !s.trim().is_empty() => serde_json::from_str(s).with_context(|| {
            format!("{} is not plain JSON (comments or trailing commas?); not touching it", path.display())
        }),
        _ => Ok(json!({})),
    }
}

/// `new` with Windows line endings if `old` had them: TOML and JSON
/// writers only emit `\n`, and a file edited on Windows should stay as it was.
fn line_endings_of(old: Option<&str>, new: String) -> String {
    if old.is_some_and(|o| o.contains("\r\n")) {
        new.replace("\r\n", "\n").replace('\n', "\r\n")
    } else {
        new
    }
}

/// Apply every part that touches `path` to its current contents.
fn plan(path: &Path, parts: &[&Part], add_mcp: bool, add_hooks: bool) -> Result<Plan> {
    let text = read_text(path)?;
    let add = |p: &Part| if p.hooks() { add_hooks } else { add_mcp };
    let pretty =
        |v: &Value| serde_json::to_string_pretty(v).map(|s| line_endings_of(text.as_deref(), s + "\n"));
    match &parts[0].edit {
        Edit::Text(content) => {
            let ours = |t: &str| t.contains("hippo setup");
            Ok(match (add(parts[0]), &text) {
                (_, Some(t)) if !ours(t) => {
                    bail!("{} is not hippo's; not touching it", path.display())
                }
                (true, Some(t)) if t == content => Plan::Unchanged,
                (true, _) => Plan::Write(content.clone()),
                (false, Some(_)) => Plan::Delete,
                (false, None) => Plan::Unchanged,
            })
        }
        Edit::Block(block) => {
            let before = text.clone().unwrap_or_default();
            let after = line_endings_of(text.as_deref(), with_block(&before, block, add(parts[0])));
            Ok(match &text {
                Some(t) if *t == after => Plan::Unchanged,
                None if after.is_empty() => Plan::Unchanged,
                Some(_) if after.trim().is_empty() => Plan::Delete,
                _ => Plan::Write(after),
            })
        }
        Edit::Owned(content) => Ok(match (add(parts[0]), &text) {
            (true, Some(t)) if serde_json::from_str::<Value>(t).ok().as_ref() == Some(content) => {
                Plan::Unchanged
            }
            (true, _) => Plan::Write(pretty(content)?),
            (false, Some(_)) => Plan::Delete,
            (false, None) => Plan::Unchanged,
        }),
        Edit::Toml(_) => {
            let mut after = text.clone().unwrap_or_default();
            for p in parts {
                if let Edit::Toml(f) = &p.edit {
                    after = f(&after, add(p)).with_context(|| path.display().to_string())?;
                }
            }
            let after = line_endings_of(text.as_deref(), after);
            Ok(match &text {
                Some(t) if *t == after => Plan::Unchanged,
                None if after.is_empty() => Plan::Unchanged,
                Some(_) if after.trim().is_empty() => Plan::Delete,
                _ => Plan::Write(after),
            })
        }
        Edit::Json(_) => {
            let before = parse_json(path, text.as_deref())?;
            let mut after = before.clone();
            for p in parts {
                if let Edit::Json(f) = &p.edit {
                    after = f(after, add(p));
                }
            }
            Ok(if after == before {
                Plan::Unchanged
            } else if after == json!({}) && text.is_some() {
                Plan::Delete
            } else {
                Plan::Write(pretty(&after)?)
            })
        }
    }
}

/// `settings.json` -> `settings.json.<suffix>`, next to it.
fn sibling(path: &Path, suffix: &str) -> PathBuf {
    let mut name = path.file_name().unwrap_or_default().to_os_string();
    name.push(".");
    name.push(suffix);
    path.with_file_name(name)
}

/// Back up, then replace atomically (or delete).
fn apply(path: &Path, plan: &Plan) -> Result<()> {
    if *plan == Plan::Unchanged {
        return Ok(());
    }
    if path.exists() {
        let backup = sibling(path, "hippo-backup");
        std::fs::copy(path, &backup)?;
        println!("    backed up {} to {}", path.display(), backup.display());
    }
    match plan {
        Plan::Write(s) => {
            if let Some(dir) = path.parent() {
                std::fs::create_dir_all(dir)?;
            }
            let tmp = sibling(path, "hippo-tmp");
            std::fs::write(&tmp, s)?;
            // A hook script: executable.
            #[cfg(unix)]
            if s.starts_with("#!") {
                use std::os::unix::fs::PermissionsExt;
                std::fs::set_permissions(&tmp, std::fs::Permissions::from_mode(0o755))?;
            }
            std::fs::rename(&tmp, path)?;
        }
        Plan::Delete => std::fs::remove_file(path)?,
        Plan::Unchanged => {}
    }
    Ok(())
}

/// Parts grouped by file, in order.
fn by_file(parts: &[Part]) -> Vec<(&Path, Vec<&Part>)> {
    let mut out: Vec<(&Path, Vec<&Part>)> = Vec::new();
    for p in parts {
        match out.iter_mut().find(|(f, _)| *f == p.path.as_path()) {
            Some((_, v)) => v.push(p),
            None => out.push((&p.path, vec![p])),
        }
    }
    out
}

pub fn agent(agent: Agent, o: Options, download: impl FnOnce() -> Result<()>) -> Result<()> {
    let exe = this_exe()?;
    let parts = agent.parts(&exe);
    let (add_mcp, add_hooks) = (!o.remove, !o.remove && !o.no_hooks);
    let mut plans = Vec::new();
    for (path, ps) in by_file(&parts) {
        let labels: Vec<&str> = ps.iter().map(|p| p.label).collect();
        let p = plan(path, &ps, add_mcp, add_hooks).map_err(|e| {
            // Say what to add by hand: the same edits applied to an empty file.
            let mut by_hand = json!({});
            for p in &ps {
                if let Edit::Json(f) = &p.edit {
                    by_hand = f(by_hand, if p.hooks() { add_hooks } else { add_mcp });
                }
            }
            match serde_json::to_string_pretty(&by_hand) {
                Ok(s) if add_mcp && by_hand != json!({}) => {
                    anyhow::anyhow!("{e:#}\nAdd this to it yourself:\n{s}")
                }
                _ => e,
            }
        })?;
        plans.push((path, labels.join(" and "), p));
    }
    if o.dry_run {
        for (path, _, plan) in &plans {
            match plan {
                Plan::Unchanged => println!("{} needs no change", path.display()),
                Plan::Write(s) => println!("would write {}:\n{s}", path.display()),
                Plan::Delete => println!("would delete {} (nothing else left in it)", path.display()),
            }
        }
        return Ok(());
    }
    let total = plans.len() + usize::from(!o.remove);
    let mut step = 0;
    if !o.remove {
        step += 1;
        println!("{step}/{total} models: checking (first run downloads ~120 MB)");
        download()?;
    }
    for (path, what, plan) in &plans {
        step += 1;
        apply(path, plan)?;
        let done = match (plan, o.remove) {
            (Plan::Unchanged, _) => "needs no change".to_string(),
            (Plan::Delete, _) => "deleted (hippo was all that was in it)".to_string(),
            (Plan::Write(_), false) => "written".to_string(),
            (Plan::Write(_), true) => "hippo removed".to_string(),
        };
        println!("{step}/{total} {} {what}: {} {done}", agent.name(), path.display());
    }
    if !o.remove {
        println!("\nDone. {}", agent.after_note());
    }
    Ok(())
}

/// How one piece of an integration looks on disk.
pub enum Status {
    Ok,
    /// hippo is there but not as setup would write it now.
    Stale,
    Off,
}

/// What `hippo doctor` reports about every agent installed here (one whose
/// config directory exists).
pub fn agents_status() -> Vec<(Status, String)> {
    let Ok(exe) = this_exe() else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for a in AGENTS {
        let parts = a.parts(&exe);
        if !parts[0].path.parent().is_some_and(Path::exists) {
            continue;
        }
        for p in &parts {
            let what = format!("{} {}", a.name(), p.label);
            // Taking hippo out would change the file: some of it is there.
            let present = plan(&p.path, &[p], false, false).is_ok_and(|x| x != Plan::Unchanged);
            match plan(&p.path, &[p], true, true) {
                Ok(Plan::Unchanged) => out.push((Status::Ok, format!("{what}: {}", p.path.display()))),
                Ok(_) if present => out.push((
                    Status::Stale,
                    format!(
                        "{what}: {} differs from what setup writes (another hippo binary?); run `hippo setup {}`",
                        p.path.display(),
                        a.arg()
                    ),
                )),
                Ok(_) => out.push((Status::Off, format!("{what}: not set up (`hippo setup {}`)", a.arg()))),
                Err(e) => out.push((Status::Stale, format!("{what}: {e:#}"))),
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adds_once_and_keeps_other_hooks() {
        let exe = Path::new("/opt/bin/hippo");
        let mine = json!({"model": "opus", "hooks": {"UserPromptSubmit": [
            {"hooks": [{"type": "command", "command": "~/bin/notify.sh"}]}
        ]}});
        let once = with_hooks(mine.clone(), exe, true);
        let twice = with_hooks(once.clone(), exe, true);
        assert_eq!(once, twice, "setup must be idempotent");
        assert_eq!(once["model"], "opus");
        let ups = once["hooks"]["UserPromptSubmit"].as_array().unwrap();
        assert_eq!(ups.len(), 2);
        assert_eq!(ups[0]["hooks"][0]["command"], "~/bin/notify.sh");
        assert_eq!(ups[1]["hooks"][0]["command"], "/opt/bin/hippo hook prompt");
        assert_eq!(
            once["hooks"]["SessionStart"][0]["hooks"][0]["command"],
            "/opt/bin/hippo hook session-start"
        );
        assert_eq!(with_hooks(once, exe, false), mine, "remove restores the original");
    }

    #[test]
    fn mcp_server_entry_is_added_and_removed_cleanly() {
        let exe = Path::new("/opt/bin/hippo");
        let mine = json!({"theme": "dark", "mcpServers": {"github": {"command": "gh-mcp"}}});
        let added = with_mcp_server(mine.clone(), exe, true);
        assert_eq!(added["mcpServers"]["hippo"]["args"][0], "serve");
        assert_eq!(added["mcpServers"]["github"]["command"], "gh-mcp");
        assert_eq!(with_mcp_server(added.clone(), exe, true), added);
        assert_eq!(with_mcp_server(added, exe, false), mine);
        assert_eq!(with_mcp_server(json!({}), exe, false), json!({}));
    }

    #[test]
    fn remove_from_settings_without_hooks_is_a_no_op() {
        let s = json!({"theme": "dark"});
        assert_eq!(with_hooks(s.clone(), Path::new("/x/hippo"), false), s);
    }

    #[test]
    fn codex_toml_keeps_comments_and_other_servers() {
        let exe = Path::new("/opt/bin/hippo");
        let mine =
            "# my codex config\nmodel = \"gpt-5\" # pinned\n\n[mcp_servers.github]\ncommand = \"gh-mcp\"\n";
        let added = with_codex_server(mine, exe, true).unwrap();
        assert!(added.starts_with(mine), "the rest of the file is untouched:\n{added}");
        assert!(
            added.contains("[mcp_servers.hippo]\ncommand = \"/opt/bin/hippo\"\nargs = [\"serve\"]"),
            "{added}"
        );
        let doc: toml_edit::DocumentMut = added.parse().unwrap();
        assert_eq!(doc["mcp_servers"]["github"]["command"].as_str(), Some("gh-mcp"));
        assert_eq!(with_codex_server(&added, exe, true).unwrap(), added, "idempotent");
        assert_eq!(with_codex_server(&added, exe, false).unwrap(), mine, "remove restores the original");
        assert_eq!(with_codex_server("", exe, false).unwrap(), "");
    }

    #[test]
    fn codex_toml_from_scratch_and_with_user_edits() {
        let exe = Path::new("/opt/bin/hippo");
        let added = with_codex_server("", exe, true).unwrap();
        assert_eq!(added.trim(), "[mcp_servers.hippo]\ncommand = \"/opt/bin/hippo\"\nargs = [\"serve\"]");
        assert_eq!(with_codex_server(&added, exe, false).unwrap(), "");
        // An env table the user added survives a re-run with a new binary.
        let edited = format!("{added}\n[mcp_servers.hippo.env]\nHIPPO_HOME = \"/data\"\n");
        let moved = with_codex_server(&edited, Path::new("/new/hippo"), true).unwrap();
        let doc: toml_edit::DocumentMut = moved.parse().unwrap();
        assert_eq!(doc["mcp_servers"]["hippo"]["command"].as_str(), Some("/new/hippo"));
        assert_eq!(doc["mcp_servers"]["hippo"]["env"]["HIPPO_HOME"].as_str(), Some("/data"));
        assert!(with_codex_server("mcp_servers = 3", exe, true).is_err());
        assert!(with_codex_server("not = [toml", exe, true).is_err());
    }

    #[test]
    fn codex_and_gemini_hooks_use_their_own_events() {
        let exe = Path::new("/opt/bin/hippo");
        let mine = json!({"hooks": {"Stop": [{"hooks": [{"type": "command", "command": "say done"}]}]}});
        let c = with_nested_hooks(mine.clone(), &codex_specs(exe), true);
        assert_eq!(c["hooks"]["UserPromptSubmit"][0]["hooks"][0]["command"], "/opt/bin/hippo hook prompt");
        assert_eq!(c["hooks"]["SessionStart"][0]["hooks"][0]["timeout"], 15);
        assert_eq!(with_nested_hooks(c.clone(), &codex_specs(exe), true), c);
        assert_eq!(with_nested_hooks(c, &codex_specs(exe), false), mine);

        let mine = json!({"theme": "dark", "mcpServers": {"github": {"command": "gh-mcp"}}});
        let g = with_nested_hooks(with_mcp_server(mine.clone(), exe, true), &gemini_specs(exe), true);
        let before_agent = &g["hooks"]["BeforeAgent"][0];
        assert_eq!(before_agent["matcher"], "*");
        assert_eq!(before_agent["hooks"][0]["command"], "/opt/bin/hippo hook prompt --format gemini");
        assert_eq!(before_agent["hooks"][0]["timeout"], 15000, "Gemini counts milliseconds");
        assert_eq!(
            g["hooks"]["SessionStart"][0]["hooks"][0]["command"],
            "/opt/bin/hippo hook session-start --format gemini"
        );
        assert_eq!(g["mcpServers"]["hippo"]["command"], "/opt/bin/hippo");
        let again = with_nested_hooks(with_mcp_server(g.clone(), exe, true), &gemini_specs(exe), true);
        assert_eq!(again, g, "idempotent");
        let removed = with_nested_hooks(with_mcp_server(g, exe, false), &gemini_specs(exe), false);
        assert_eq!(removed, mine);
    }

    #[test]
    fn cursor_hooks_file_is_added_and_removed_cleanly() {
        let exe = Path::new("/opt/bin/hippo");
        let added = with_cursor_hooks(json!({}), exe, true);
        assert_eq!(added["version"], 1);
        assert_eq!(
            added["hooks"]["sessionStart"][0]["command"],
            "/opt/bin/hippo hook session-start --format cursor"
        );
        assert_eq!(
            added["hooks"]["beforeSubmitPrompt"][0]["command"],
            "/opt/bin/hippo hook prompt --format cursor"
        );
        assert_eq!(with_cursor_hooks(added.clone(), exe, true), added);
        assert_eq!(with_cursor_hooks(added, exe, false), json!({}));

        let mine = json!({"version": 1, "hooks": {"afterFileEdit": [{"command": "./format.sh"}],
            "sessionStart": [{"command": "./hello.sh"}]}});
        let added = with_cursor_hooks(mine.clone(), exe, true);
        assert_eq!(added["hooks"]["sessionStart"].as_array().unwrap().len(), 2);
        assert_eq!(added["hooks"]["sessionStart"][0]["command"], "./hello.sh");
        assert_eq!(with_cursor_hooks(added.clone(), exe, true), added);
        assert_eq!(with_cursor_hooks(added, exe, false), mine);
    }

    #[test]
    fn copilot_hooks_file_lists_both_events() {
        let f = copilot_hooks_file(Path::new("/opt/bin/hippo"));
        assert_eq!(f["version"], 1);
        assert_eq!(
            f["hooks"]["sessionStart"][0]["command"],
            "/opt/bin/hippo hook session-start --format copilot"
        );
        assert_eq!(f["hooks"]["userPromptSubmitted"][0]["type"], "command");
        assert_eq!(f["hooks"]["userPromptSubmitted"][0]["timeoutSec"], 15);
    }

    #[test]
    fn server_maps_for_vscode_zed_and_copilot() {
        let exe = Path::new("/opt/bin/hippo");
        for (key, extra, mine) in [
            (
                "servers",
                json!({"type": "stdio"}),
                json!({"servers": {"pw": {"type": "stdio", "command": "npx"}}}),
            ),
            (
                "context_servers",
                json!({}),
                json!({"theme": "One Dark", "context_servers": {"x": {"command": "x"}}}),
            ),
            ("mcpServers", json!({"type": "local", "tools": ["*"]}), json!({})),
        ] {
            let entry = server_entry(exe, extra.clone());
            let added = with_server(mine.clone(), key, Some(entry.clone()));
            assert_eq!(added[key]["hippo"]["command"], "/opt/bin/hippo");
            assert_eq!(added[key]["hippo"]["args"], json!(["serve"]));
            for (k, v) in extra.as_object().unwrap() {
                assert_eq!(&added[key]["hippo"][k], v);
            }
            assert_eq!(with_server(added.clone(), key, Some(entry)), added);
            assert_eq!(with_server(added, key, None), mine);
        }
        let vs = server_entry(exe, json!({"type": "stdio"}));
        assert_eq!(vs.as_object().unwrap().keys().next().map(String::as_str), Some("type"));
    }

    #[test]
    fn rules_block_is_added_once_and_removed_cleanly() {
        for mine in ["", "# My rules\n\nAlways answer in English.\n", "No newline at the end"] {
            let added = with_block(mine, "Call recall.", true);
            assert!(added.starts_with(mine) && added.contains("Call recall."), "{added:?}");
            assert_eq!(with_block(&added, "Call recall.", true), added, "idempotent");
            let changed = with_block(&added, "Call recall first.", true);
            assert_eq!(changed.matches(BLOCK_START).count(), 1, "{changed:?}");
            let removed = with_block(&added, "Call recall.", false);
            assert_eq!(removed.trim_end(), mine.trim_end(), "{removed:?}");
        }
    }

    #[test]
    fn owned_text_files_are_never_taken_over() {
        let dir = std::env::temp_dir().join(format!("hippo-text-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let script = cline_hook_script(Path::new("/opt/bin/hippo"), "prompt");
        assert!(
            script.starts_with("#!/bin/sh\n")
                && script.contains("exec /opt/bin/hippo hook prompt --format cline")
        );
        let part = Part { label: "hooks", path: dir.join("UserPromptSubmit"), edit: Edit::Text(script) };
        let Plan::Write(s) = plan(&part.path, &[&part], true, true).unwrap() else { panic!() };
        apply(&part.path, &Plan::Write(s)).unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = std::fs::metadata(&part.path).unwrap().permissions().mode();
            assert_eq!(mode & 0o111, 0o111, "executable");
        }
        assert_eq!(plan(&part.path, &[&part], true, true).unwrap(), Plan::Unchanged);
        assert_eq!(plan(&part.path, &[&part], false, false).unwrap(), Plan::Delete);
        std::fs::write(&part.path, "#!/bin/sh\n./my-own-hook.sh\n").unwrap();
        assert!(plan(&part.path, &[&part], true, true).is_err(), "the user's own hook stays");
        assert!(plan(&part.path, &[&part], false, false).is_err());
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn rules_text_is_short() {
        // Read once per session by Copilot and Zed: keep it cheap.
        assert!(crate::text::approx_tokens(RULES) <= 120, "{}", crate::text::approx_tokens(RULES));
    }

    #[test]
    fn hook_commands_survive_the_shell() {
        let p = |s: &str| shell_path(Path::new(s));
        if cfg!(windows) {
            assert_eq!(p(r"C:\Users\ci\bin\hippo.exe"), "C:/Users/ci/bin/hippo.exe");
            assert_eq!(p(r"C:\Users\John Smith\hippo.exe"), "\"C:/Users/John Smith/hippo.exe\"");
            assert_eq!(p(r"C:\Users\José\hippo.exe"), "C:/Users/José/hippo.exe");
        } else {
            assert_eq!(p("/opt/bin/hippo"), "/opt/bin/hippo");
            assert_eq!(p("/Users/John Smith/bin/hippo"), "\"/Users/John Smith/bin/hippo\"");
            assert_eq!(p("/home/o'brien/$x/hippo"), r"'/home/o'\''brien/$x/hippo'");
        }
    }

    #[test]
    fn plans_files_on_disk() {
        let dir = std::env::temp_dir().join(format!("hippo-setup-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let exe = Path::new("/opt/bin/hippo");
        let parts = Agent::Gemini.parts(exe);
        let path = dir.join("settings.json");
        let parts: Vec<Part> = parts.into_iter().map(|p| Part { path: path.clone(), ..p }).collect();
        let refs: Vec<&Part> = parts.iter().collect();
        assert_eq!(by_file(&parts).len(), 1, "both Gemini parts edit one file");
        let Plan::Write(s) = plan(&path, &refs, true, true).unwrap() else { panic!("should write") };
        apply(&path, &Plan::Write(s)).unwrap();
        assert_eq!(plan(&path, &refs, true, true).unwrap(), Plan::Unchanged);
        let Plan::Write(no_hooks) = plan(&path, &refs, true, false).unwrap() else { panic!() };
        assert!(!no_hooks.contains("hook prompt"));
        assert_eq!(plan(&path, &refs, false, false).unwrap(), Plan::Delete, "nothing but hippo was in it");
        std::fs::write(&path, "{ // comment\n}").unwrap();
        assert!(plan(&path, &refs, true, true).is_err(), "JSON with comments is left alone");

        let owned = Part { label: "hooks", path: dir.join("hippo.json"), edit: Edit::Owned(json!({"a": 1})) };
        assert_eq!(plan(&owned.path, &[&owned], true, false).unwrap(), Plan::Unchanged);
        let Plan::Write(s) = plan(&owned.path, &[&owned], true, true).unwrap() else { panic!() };
        apply(&owned.path, &Plan::Write(s)).unwrap();
        assert_eq!(plan(&owned.path, &[&owned], true, true).unwrap(), Plan::Unchanged);
        assert_eq!(plan(&owned.path, &[&owned], false, false).unwrap(), Plan::Delete);
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
