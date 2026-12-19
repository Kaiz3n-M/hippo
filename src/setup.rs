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
    std::env::var_os("CLAUDE_CONFIG_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| dirs::home_dir().unwrap_or_default().join(".claude"))
        .join("settings.json")
}

fn quote(p: &Path) -> String {
    let s = p.display().to_string();
    if s.contains(' ') { format!("\"{s}\"") } else { s }
}

fn is_ours(handler: &Value) -> bool {
    handler.get("command").and_then(Value::as_str).is_some_and(|c| c.contains("hippo") && c.contains(MARK))
}

/// Settings with hippo's hooks removed, then (unless removing) added back.
pub fn with_hooks(mut settings: Value, exe: &Path, add: bool) -> Value {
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
        let exe = quote(exe);
        for (event, arg) in [("SessionStart", "session-start"), ("UserPromptSubmit", "prompt")] {
            let entry = json!({"hooks": [{"type": "command", "command": format!("{exe}{MARK}{arg}"), "timeout": 15}]});
            let groups = hooks.entry(event).or_insert_with(|| json!([]));
            if let Some(a) = groups.as_array_mut() {
                a.push(entry);
            }
        }
    }
    if hooks.is_empty() {
        settings.as_object_mut().unwrap().remove("hooks");
    }
    settings
}

/// What `hippo doctor` reports about the Claude Code integration.
pub fn claude_code_status() -> Vec<(bool, String)> {
    let mut out = Vec::new();
    let path = settings_path();
    let settings: Value = std::fs::read_to_string(&path)
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or(Value::Null);
    let exe = std::env::current_exe().ok().and_then(|p| p.canonicalize().ok());
    for (event, arg) in [("SessionStart", "session-start"), ("UserPromptSubmit", "prompt")] {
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
                let current = exe.as_ref().is_some_and(|e| c.contains(&e.display().to_string()));
                let note = if current { "" } else { " (points at a different hippo binary)" };
                out.push((current && c.ends_with(arg), format!("{event} hook: {c}{note}")));
            }
        }
    }
    match Command::new("claude").args(["mcp", "get", "hippo"]).output() {
        Ok(o) if o.status.success() => out.push((true, "MCP server: registered in Claude Code".into())),
        Ok(_) => out.push((false, "MCP server: not registered (run `hippo setup claude-code`)".into())),
        Err(_) => out.push((false, "MCP server: `claude` is not on PATH, could not check".into())),
    }
    out
}

pub fn claude_code(o: Options, download: impl FnOnce() -> Result<()>) -> Result<()> {
    let exe = std::env::current_exe()?.canonicalize()?;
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
    match Command::new("claude").args(mcp_args(verb)).output() {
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
        std::fs::write(&tmp, serde_json::to_string_pretty(&after)? + "\n")?;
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

/// Agents configured by an `mcpServers` map in a JSON file.
#[derive(Clone, Copy)]
pub enum JsonAgent {
    ClaudeDesktop,
    Cursor,
    Gemini,
}

impl JsonAgent {
    fn name(self) -> &'static str {
        match self {
            Self::ClaudeDesktop => "Claude Desktop",
            Self::Cursor => "Cursor",
            Self::Gemini => "Gemini CLI",
        }
    }

    fn config_path(self) -> PathBuf {
        let home = dirs::home_dir().unwrap_or_default();
        match self {
            Self::ClaudeDesktop => dirs::config_dir()
                .unwrap_or_else(|| home.join(".config"))
                .join("Claude")
                .join("claude_desktop_config.json"),
            Self::Cursor => home.join(".cursor").join("mcp.json"),
            Self::Gemini => home.join(".gemini").join("settings.json"),
        }
    }
}

/// Settings with `mcpServers.hippo` set to `exe serve`, or removed.
pub fn with_mcp_server(mut config: Value, exe: &Path, add: bool) -> Value {
    if !config.is_object() {
        config = json!({});
    }
    let obj = config.as_object_mut().unwrap();
    let servers = obj.entry("mcpServers").or_insert_with(|| json!({}));
    if !servers.is_object() {
        *servers = json!({});
    }
    let servers = servers.as_object_mut().unwrap();
    if add {
        servers.insert("hippo".into(), json!({"command": exe.display().to_string(), "args": ["serve"]}));
    } else {
        servers.remove("hippo");
    }
    if servers.is_empty() {
        obj.remove("mcpServers");
    }
    config
}

fn read_json(path: &Path) -> Result<Value> {
    match std::fs::read_to_string(path) {
        Ok(s) if !s.trim().is_empty() => serde_json::from_str(&s)
            .with_context(|| format!("{} is not valid JSON; not touching it", path.display())),
        Ok(_) => Ok(json!({})),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(json!({})),
        Err(e) => Err(e).with_context(|| format!("reading {}", path.display())),
    }
}

/// Back up, then replace atomically.
fn write_json(path: &Path, v: &Value) -> Result<()> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    if path.exists() {
        let backup = path.with_extension("json.hippo-backup");
        std::fs::copy(path, &backup)?;
        println!("    backed up {} to {}", path.display(), backup.display());
    }
    let tmp = path.with_extension("json.hippo-tmp");
    std::fs::write(&tmp, serde_json::to_string_pretty(v)? + "\n")?;
    std::fs::rename(&tmp, path)?;
    Ok(())
}

pub fn json_agent(agent: JsonAgent, o: Options, download: impl FnOnce() -> Result<()>) -> Result<()> {
    let exe = std::env::current_exe()?.canonicalize()?;
    let path = agent.config_path();
    let before = read_json(&path)?;
    let after = with_mcp_server(before.clone(), &exe, !o.remove);
    if o.dry_run {
        if after == before {
            println!("{} needs no change", path.display());
        } else {
            println!("would write {}:\n{}", path.display(), serde_json::to_string_pretty(&after)?);
        }
        return Ok(());
    }
    if !o.remove {
        println!("1/2 models: checking (first run downloads ~120 MB)");
        download()?;
    }
    let step = if o.remove { "1/1" } else { "2/2" };
    if after == before {
        println!("{step} {}: {} needs no change", agent.name(), path.display());
    } else {
        write_json(&path, &after)?;
        let what = if o.remove { "removed from" } else { "added to" };
        println!("{step} {}: hippo {what} {}", agent.name(), path.display());
    }
    if !o.remove {
        println!("\nDone. Restart {} to load hippo.", agent.name());
    }
    Ok(())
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
}
