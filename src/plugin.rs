//! Running as part of the Claude Code plugin in `plugin/`, beside a `hippo-mem
//! setup claude-code` that may be there too. Claude Code keeps a plugin's
//! hooks and MCP server apart from the user's own, so without a look each hook
//! would run twice and the agent would get every tool twice. The plugin's side
//! gives way: a hook the settings already run does nothing, and a server the
//! user already added leaves the plugin's one without tools.

use crate::namesake;
use crate::setup;
use rmcp::model::{ServerCapabilities, ServerConfig};
use rmcp::{ServerHandler, ServiceExt};
use serde_json::Value;
use std::path::{Path, PathBuf};

/// Set by the plugin's hooks and server entry.
const ENV: &str = "HIPPO_PLUGIN";

fn from_plugin() -> bool {
    std::env::var_os(ENV).is_some_and(|v| v == "claude")
}

fn read(path: &Path) -> Value {
    let text = std::fs::read_to_string(path).unwrap_or_default();
    serde_json::from_str(&text).unwrap_or_default()
}

/// The project Claude Code runs in, as it tells hooks and servers.
fn project() -> Option<PathBuf> {
    let told = std::env::var_os("CLAUDE_PROJECT_DIR").map(PathBuf::from);
    told.or_else(|| std::env::current_dir().ok())
}

/// Whether this is the plugin's hook for `event` and the user's or the
/// project's settings run ours for it already.
pub fn hook_runs_already(event: &str) -> bool {
    if !from_plugin() {
        return false;
    }
    let mut files = vec![setup::claude_dir().join("settings.json")];
    if let Some(p) = project() {
        files.extend(["settings.json", "settings.local.json"].map(|f| p.join(".claude").join(f)));
    }
    files.iter().any(|f| runs(&read(f), event))
}

fn runs(settings: &Value, event: &str) -> bool {
    let groups = settings["hooks"].as_object().into_iter().flat_map(|h| h.values());
    let mut handlers = groups
        .filter_map(Value::as_array)
        .flatten()
        .flat_map(|g| g["hooks"].as_array().into_iter().flatten())
        .filter_map(|h| h["command"].as_str());
    handlers.any(|c| {
        let arg = c.rsplit_once(" hook ").and_then(|(_, rest)| rest.split_whitespace().next());
        namesake::is_our_hook(c) && arg == Some(event)
    })
}

fn has_server(servers: &Value) -> bool {
    servers.as_object().into_iter().flatten().any(|(_, e)| namesake::is_our_server_json(e))
}

/// Whether this is the plugin's server and Claude Code has one of ours from
/// the user: at user scope, for this project, or in its `.mcp.json`.
pub fn server_is_there_already() -> bool {
    if !from_plugin() {
        return false;
    }
    let user = read(&setup::claude_json());
    let project = project();
    let local = project.as_ref().and_then(|p| user["projects"].get(p.to_str()?));
    has_server(&user["mcpServers"])
        || local.is_some_and(|l| has_server(&l["mcpServers"]))
        || project.is_some_and(|p| has_server(&read(&p.join(".mcp.json"))["mcpServers"]))
}

/// A server that offers nothing, so that the other one is the only hippo.
struct Quiet;

impl ServerHandler for Quiet {
    fn get_info(&self) -> ServerConfig {
        ServerConfig::new(ServerCapabilities::builder().enable_tools().build())
    }
}

pub async fn serve_nothing() -> anyhow::Result<()> {
    Quiet.serve(rmcp::transport::stdio()).await?.waiting().await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::namesake::NAME;
    use serde_json::json;

    #[test]
    fn a_hook_counts_only_for_its_own_event() {
        let s = json!({"hooks": {"UserPromptSubmit": [{"hooks": [{"command": "/opt/hippo hook prompt"}]}],
            "Stop": [{"hooks": [{"command": "say done"}]}]}});
        assert!(runs(&s, "prompt"));
        assert!(!runs(&s, "stop") && !runs(&s, "session-start"));
        assert!(!runs(&Value::Null, "prompt"));
    }

    #[test]
    fn the_plugin_runs_what_setup_installs() {
        let plugin: Value = serde_json::from_str(include_str!("../plugin/hooks/hooks.json")).unwrap();
        for s in setup::claude_specs(Path::new(NAME)) {
            let group = &plugin["hooks"][s.event][0];
            assert_eq!(group["matcher"].as_str(), s.matcher, "{}", s.event);
            let ours = s.handler["command"].as_str().unwrap();
            let theirs = group["hooks"][0]["command"].as_str().unwrap();
            assert!(theirs.contains(&format!("HIPPO_PLUGIN=claude {ours};")), "{}: {theirs}", s.event);
            assert_eq!(group["hooks"][0]["timeout"], s.handler["timeout"], "{}", s.event);
        }
        assert!(plugin["hooks"]["SessionEnd"].is_array(), "for `hippo-mem capture`");
        let server: Value = serde_json::from_str(include_str!("../plugin/.mcp.json")).unwrap();
        assert!(namesake::is_our_server_json(&server["mcpServers"][NAME]));
        assert_eq!(server["mcpServers"][NAME]["env"][ENV], "claude");
    }
}
