//! Who runs the model: the `claude` command (the user's subscription), a
//! local Ollama, the Anthropic API, or any OpenAI-compatible API.

use super::{Args, CHILD_ENV, ProviderKind};
use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize};
use std::io::{Read, Write};
use std::process::{Command, Stdio};
use std::sync::Arc;
use std::time::{Duration, Instant};

/// A model's reply and what it cost.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Reply {
    pub text: String,
    pub tokens_in: u64,
    pub tokens_out: u64,
    /// As the provider reports it (the `claude` command does; APIs don't).
    pub usd: f64,
    /// Where the user's plan stands after this call, if the provider says so.
    #[serde(skip)]
    pub plan: Option<Plan>,
}

/// The fullest window of the user's plan.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Plan {
    /// From 0 to 1; above 1 what is used is billed on top of the plan.
    pub used: f64,
    /// When it is empty again, in unix seconds.
    pub resets: i64,
}

/// The call was refused because a usage limit is reached: until when, if the
/// provider said so.
#[derive(Debug)]
pub struct Limited(pub Option<i64>);

impl std::fmt::Display for Limited {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "the usage limit is reached")
    }
}

impl std::error::Error for Limited {}

pub trait Provider: Send + Sync {
    /// "claude-cli haiku", for logs.
    fn name(&self) -> String;
    fn complete(&self, system: &str, prompt: &str, timeout: Duration, room: u64) -> Result<Reply>;
}

/// The longest reply asked of a model: hippo's stages answer in short JSON.
pub const MAX_TOKENS: u64 = 1024;

pub fn build(a: &Args) -> Result<Arc<dyn Provider>> {
    let model = a.model.clone().filter(|m| !m.trim().is_empty());
    let key = |default: &str| -> Result<String> {
        let var = a.key_env.clone().unwrap_or_else(|| default.to_string());
        std::env::var(&var).ok().filter(|k| !k.trim().is_empty()).with_context(|| {
            format!("model mode: the API key is not set (put it in {var}, or name another variable with --llm-key-env)")
        })
    };
    Ok(match a.provider {
        ProviderKind::ClaudeCli => Arc::new(ClaudeCli {
            command: a.command.clone().unwrap_or_else(|| "claude".into()),
            model: model.unwrap_or_else(|| "haiku".into()),
        }),
        ProviderKind::Ollama => Arc::new(Ollama {
            url: a.url.clone().unwrap_or_else(|| "http://127.0.0.1:11434".into()),
            model: model.context("model mode: name the Ollama model with --llm-model (e.g. qwen2.5:7b)")?,
        }),
        ProviderKind::Anthropic => Arc::new(Anthropic {
            url: a.url.clone().unwrap_or_else(|| "https://api.anthropic.com".into()),
            model: model.unwrap_or_else(|| "claude-haiku-5-5".into()),
            key: key("ANTHROPIC_API_KEY")?,
        }),
        ProviderKind::OpenaiCompatible => Arc::new(OpenAi {
            url: a.url.clone().context("model mode: give the API's base URL with --llm-url")?,
            model: model.context("model mode: name the model with --llm-model")?,
            key: key("OPENAI_API_KEY").ok(),
        }),
    })
}

/// Flags that isolate a `claude -p` child from the user's setup, exactly as
/// eval/qa/run_qa.py runs its reader and judge: safe mode, no settings,
/// hooks, MCP servers, slash commands or tools, no session saved.
pub const CLAUDE_FLAGS: &[&str] = &[
    "--safe-mode",
    "--setting-sources",
    "",
    "--strict-mcp-config",
    "--mcp-config",
    "{\"mcpServers\":{}}",
    "--disable-slash-commands",
    "--no-session-persistence",
    "--tools",
    "",
    "--output-format",
    "json",
];

/// The last thing `claude` said about the plan's windows, in stream output.
fn plan_of(lines: &[serde_json::Value]) -> Option<Plan> {
    let i = &lines.iter().rfind(|d| d["type"] == "rate_limit_event")?["rate_limit_info"];
    let resets = |v: &serde_json::Value| v["resetsAt"].as_i64().unwrap_or(0);
    let mut plan = Plan { used: 0.0, resets: resets(i) };
    for w in i["unifiedWindows"].as_object().into_iter().flat_map(|o| o.values()) {
        let used = w["utilization"].as_f64().unwrap_or(0.0);
        if used > plan.used {
            plan = Plan { used, resets: resets(w) };
        }
    }
    if i["isUsingOverage"] == true {
        plan.used = 1.01;
    } else if i["status"] == "rejected" || i["status"] == "allowed_warning" {
        plan = Plan { used: plan.used.max(0.9), resets: resets(i) };
    }
    Some(plan)
}

fn speaks_of_a_limit(text: &str) -> bool {
    let t = text.to_lowercase();
    t.contains("usage limit") || t.contains("limit reached") || t.contains("hit your") && t.contains("limit")
}

pub struct ClaudeCli {
    pub command: String,
    pub model: String,
}

impl Provider for ClaudeCli {
    fn name(&self) -> String {
        format!("claude-cli {}", self.model)
    }

    fn complete(&self, system: &str, prompt: &str, timeout: Duration, room: u64) -> Result<Reply> {
        // An empty directory: no CLAUDE.md or project settings to discover.
        let cwd = std::env::temp_dir().join("hippo-model-cwd");
        crate::private::create_dir_all(&cwd)?;
        let mut cmd = Command::new(&self.command);
        cmd.arg("-p")
            .args(CLAUDE_FLAGS)
            // What reads whole sessions in the background has to know how much
            // of the plan is left, which only this output says.
            .args(if room > MAX_TOKENS { &["--output-format", "stream-json", "--verbose"][..] } else { &[] })
            .args(["--model", &self.model, "--system-prompt", system])
            .env(CHILD_ENV, "1")
            .current_dir(&cwd);
        let out = run_with_timeout(cmd, prompt, timeout)?;
        let mut lines: Vec<serde_json::Value> =
            out.lines().filter_map(|l| serde_json::from_str(l).ok()).collect();
        let plan = plan_of(&lines);
        let d = match lines.iter().rposition(|d| d["type"] == "result") {
            Some(i) => lines.swap_remove(i),
            None => serde_json::from_str(out.trim()).with_context(|| {
                format!("claude -p: unreadable output: {}", out.chars().take(200).collect::<String>())
            })?,
        };
        if d["is_error"].as_bool() == Some(true)
            && speaks_of_a_limit(d["result"].as_str().unwrap_or_default())
        {
            return Err(Limited(plan.map(|p| p.resets)).into());
        }
        if d["is_error"].as_bool() == Some(true) || d["result"].is_null() {
            bail!("claude -p failed: {}", d["result"].as_str().unwrap_or("no result"));
        }
        let u = &d["usage"];
        let n = |k: &str| u[k].as_u64().unwrap_or(0);
        Ok(Reply {
            text: d["result"].as_str().unwrap_or_default().trim().to_string(),
            tokens_in: n("input_tokens") + n("cache_creation_input_tokens") + n("cache_read_input_tokens"),
            tokens_out: n("output_tokens"),
            usd: d["total_cost_usd"].as_f64().unwrap_or(0.0),
            plan,
        })
    }
}

/// Run `cmd` with `input` on stdin; its stdout, or an error past `timeout`
/// (the child is killed).
fn run_with_timeout(mut cmd: Command, input: &str, timeout: Duration) -> Result<String> {
    let mut child = cmd
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .with_context(|| format!("model mode: could not run {:?}", cmd.get_program()))?;
    let mut stdin = child.stdin.take().context("no stdin")?;
    let input = input.to_string();
    let writer = std::thread::spawn(move || {
        let _ = stdin.write_all(input.as_bytes());
    });
    let mut stdout = child.stdout.take().context("no stdout")?;
    let reader = std::thread::spawn(move || {
        let mut s = String::new();
        let _ = stdout.read_to_string(&mut s);
        s
    });
    let t = Instant::now();
    loop {
        if let Some(status) = child.try_wait()? {
            let _ = writer.join();
            let out = reader.join().unwrap_or_default();
            if !status.success() && out.trim().is_empty() {
                bail!("model command exited with {status}");
            }
            return Ok(out);
        }
        if t.elapsed() > timeout {
            let _ = child.kill();
            let _ = child.wait();
            bail!("model call timed out after {} ms", timeout.as_millis());
        }
        std::thread::sleep(Duration::from_millis(10));
    }
}

/// Whether `url` names this machine.
fn on_this_machine(url: &str) -> bool {
    let Ok(uri) = url.parse::<axum::http::Uri>() else { return false };
    let host = uri.host().unwrap_or("").trim_matches(['[', ']']);
    host.eq_ignore_ascii_case("localhost")
        || host.parse::<std::net::IpAddr>().is_ok_and(|ip| ip.is_loopback() || ip.is_unspecified())
}

/// POST JSON, read JSON. Uses the operating system's certificate store, as
/// model downloads do.
fn post(
    url: &str,
    headers: &[(&str, String)],
    body: &serde_json::Value,
    timeout: Duration,
) -> Result<serde_json::Value> {
    let tls = ureq::tls::TlsConfig::builder().root_certs(ureq::tls::RootCerts::PlatformVerifier).build();
    // A model on this machine is never reached through a proxy, which would
    // see the memories; and no redirect passes the key and the text on.
    let proxy = if on_this_machine(url) { None } else { ureq::Proxy::try_from_env() };
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .tls_config(tls)
        .proxy(proxy)
        .max_redirects(0)
        .timeout_global(Some(timeout))
        .http_status_as_error(false)
        .build()
        .into();
    let mut req = agent.post(url).header("content-type", "application/json");
    for (k, v) in headers {
        req = req.header(*k, v.as_str());
    }
    let mut resp = req.send(body.to_string())?;
    let status = resp.status();
    let text = resp.body_mut().read_to_string()?;
    if status.as_u16() == 429 {
        return Err(Limited(None).into());
    }
    if !status.is_success() {
        bail!("{url}: HTTP {status}: {}", text.chars().take(200).collect::<String>());
    }
    serde_json::from_str(&text).with_context(|| format!("{url}: reply is not JSON"))
}

pub struct Ollama {
    pub url: String,
    pub model: String,
}

impl Provider for Ollama {
    fn name(&self) -> String {
        format!("ollama {}", self.model)
    }

    fn complete(&self, system: &str, prompt: &str, timeout: Duration, room: u64) -> Result<Reply> {
        let body = serde_json::json!({
            "model": self.model,
            "messages": [{"role": "system", "content": system}, {"role": "user", "content": prompt}],
            "stream": false,
            "format": "json",
            // Its own default context may be too short for a session.
            "options": {"temperature": 0, "num_predict": room, "num_ctx": if room > MAX_TOKENS { 16_384 } else { 8192 }},
        });
        let d = post(&format!("{}/api/chat", self.url.trim_end_matches('/')), &[], &body, timeout)?;
        let text = d["message"]["content"].as_str().context("ollama: no message in the reply")?;
        Ok(Reply {
            text: text.trim().to_string(),
            tokens_in: d["prompt_eval_count"].as_u64().unwrap_or(0),
            tokens_out: d["eval_count"].as_u64().unwrap_or(0),
            usd: 0.0,
            plan: None,
        })
    }
}

pub struct Anthropic {
    pub url: String,
    pub model: String,
    pub key: String,
}

impl Provider for Anthropic {
    fn name(&self) -> String {
        format!("anthropic {}", self.model)
    }

    fn complete(&self, system: &str, prompt: &str, timeout: Duration, room: u64) -> Result<Reply> {
        let body = serde_json::json!({
            "model": self.model,
            "max_tokens": room,
            "system": system,
            "messages": [{"role": "user", "content": prompt}],
        });
        let headers = [("x-api-key", self.key.clone()), ("anthropic-version", "2023-06-01".to_string())];
        let d = post(&format!("{}/v1/messages", self.url.trim_end_matches('/')), &headers, &body, timeout)?;
        let text: String = d["content"]
            .as_array()
            .context("anthropic: no content in the reply")?
            .iter()
            .filter_map(|b| b["text"].as_str())
            .collect();
        Ok(Reply {
            text: text.trim().to_string(),
            tokens_in: d["usage"]["input_tokens"].as_u64().unwrap_or(0),
            tokens_out: d["usage"]["output_tokens"].as_u64().unwrap_or(0),
            usd: 0.0,
            plan: None,
        })
    }
}

pub struct OpenAi {
    pub url: String,
    pub model: String,
    pub key: Option<String>,
}

impl Provider for OpenAi {
    fn name(&self) -> String {
        format!("openai-compatible {}", self.model)
    }

    fn complete(&self, system: &str, prompt: &str, timeout: Duration, room: u64) -> Result<Reply> {
        let body = serde_json::json!({
            "model": self.model,
            "messages": [{"role": "system", "content": system}, {"role": "user", "content": prompt}],
            "temperature": 0,
            "max_tokens": room,
        });
        let headers: Vec<(&str, String)> =
            self.key.iter().map(|k| ("authorization", format!("Bearer {k}"))).collect();
        let d =
            post(&format!("{}/chat/completions", self.url.trim_end_matches('/')), &headers, &body, timeout)?;
        let text = d["choices"][0]["message"]["content"].as_str().context("no message in the reply")?;
        Ok(Reply {
            text: text.trim().to_string(),
            tokens_in: d["usage"]["prompt_tokens"].as_u64().unwrap_or(0),
            tokens_out: d["usage"]["completion_tokens"].as_u64().unwrap_or(0),
            usd: 0.0,
            plan: None,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::net::TcpListener;

    /// A one-request HTTP server that answers `body` and hands back the request it read.
    fn serve_once(body: &'static str) -> (String, std::thread::JoinHandle<String>) {
        let l = TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}", l.local_addr().unwrap());
        let h = std::thread::spawn(move || {
            let (mut s, _) = l.accept().unwrap();
            s.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
            let mut req = Vec::new();
            let mut buf = [0u8; 4096];
            // Headers, then the body by content-length.
            loop {
                let n = s.read(&mut buf).unwrap_or(0);
                if n == 0 {
                    break;
                }
                req.extend_from_slice(&buf[..n]);
                let text = String::from_utf8_lossy(&req).to_string();
                if let Some(end) = text.find("\r\n\r\n") {
                    let len = text[..end]
                        .lines()
                        .find_map(|l| {
                            l.to_ascii_lowercase()
                                .strip_prefix("content-length:")
                                .map(|v| v.trim().to_string())
                        })
                        .and_then(|v| v.parse::<usize>().ok())
                        .unwrap_or(0);
                    if req.len() >= end + 4 + len {
                        break;
                    }
                }
            }
            let resp = format!(
                "HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}",
                body.len()
            );
            s.write_all(resp.as_bytes()).unwrap();
            String::from_utf8_lossy(&req).to_string()
        });
        (url, h)
    }

    #[test]
    fn ollama_speaks_its_chat_api() {
        let (url, h) = serve_once(
            r#"{"message":{"role":"assistant","content":"{\"relevant\":[3]}"},"prompt_eval_count":42,"eval_count":7}"#,
        );
        let o = Ollama { url, model: "qwen2.5:7b".into() };
        let r = o.complete("sys", "the prompt", Duration::from_secs(5), MAX_TOKENS).unwrap();
        assert_eq!(r.text, r#"{"relevant":[3]}"#);
        assert_eq!((r.tokens_in, r.tokens_out), (42, 7));
        let req = h.join().unwrap();
        assert!(req.starts_with("POST /api/chat"), "{req}");
        assert!(req.contains("\"stream\":false") && req.contains("the prompt") && req.contains("qwen2.5:7b"));
    }

    #[test]
    fn a_redirect_gets_neither_the_key_nor_the_text() {
        let other = TcpListener::bind("127.0.0.1:0").unwrap();
        other.set_nonblocking(true).unwrap();
        let to = other.local_addr().unwrap();
        let l = TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}", l.local_addr().unwrap());
        let h = std::thread::spawn(move || {
            let (mut s, _) = l.accept().unwrap();
            let _ = s.read(&mut [0u8; 65536]);
            let head = format!("HTTP/1.1 302 Found\r\nlocation: http://{to}/x\r\ncontent-length: 0\r\n\r\n");
            s.write_all(head.as_bytes()).unwrap();
        });
        let a = Anthropic { url, model: "m".into(), key: "k-123".into() };
        assert!(a.complete("s", "p", Duration::from_secs(5), MAX_TOKENS).is_err());
        h.join().unwrap();
        assert!(other.accept().is_err(), "the redirect was followed");
    }

    #[test]
    fn a_local_model_is_told_from_a_remote_one() {
        for u in [
            "http://127.0.0.1:11434",
            "http://localhost:11434/api/chat",
            "http://[::1]:1/x",
            "http://LOCALHOST",
        ] {
            assert!(on_this_machine(u), "{u}");
        }
        for u in
            ["https://api.openai.com/v1", "http://192.168.1.5:11434", "http://localhost.example.com", "x"]
        {
            assert!(!on_this_machine(u), "{u}");
        }
    }

    #[test]
    fn anthropic_and_openai_apis_send_their_keys() {
        let (url, h) = serve_once(
            r#"{"content":[{"type":"text","text":"ok"}],"usage":{"input_tokens":5,"output_tokens":1}}"#,
        );
        let a = Anthropic { url, model: "m".into(), key: "k-123".into() };
        assert_eq!(a.complete("s", "p", Duration::from_secs(5), MAX_TOKENS).unwrap().text, "ok");
        let req = h.join().unwrap().to_ascii_lowercase();
        assert!(req.contains("post /v1/messages") && req.contains("x-api-key: k-123"));
        let (url, h) = serve_once(
            r#"{"choices":[{"message":{"content":"fine"}}],"usage":{"prompt_tokens":3,"completion_tokens":2}}"#,
        );
        let o = OpenAi { url, model: "m".into(), key: Some("sk-9".into()) };
        assert_eq!(o.complete("s", "p", Duration::from_secs(5), MAX_TOKENS).unwrap().tokens_out, 2);
        let req = h.join().unwrap().to_ascii_lowercase();
        assert!(req.contains("post /chat/completions") && req.contains("authorization: bearer sk-9"));
    }

    #[cfg(unix)]
    #[test]
    fn claude_cli_runs_isolated_marks_the_child_and_times_out() {
        use std::os::unix::fs::PermissionsExt;
        let dir = std::env::temp_dir().join(format!("hippo-fake-claude-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        // A stand-in for `claude`: echoes its flags and HIPPO_CHILD back as the result.
        let bin = dir.join("claude");
        std::fs::write(
            &bin,
            "#!/bin/sh\ncat > /dev/null\nargs=\"$*\"\n[ \"$1\" = \"-p\" ] || exit 3\ncase \"$args\" in *slow*) sleep 5;; esac\n\
             printf '{\"is_error\":false,\"result\":\"child=%s safe=%s\",\"usage\":{\"input_tokens\":9,\"output_tokens\":2},\"total_cost_usd\":0.001}' \
             \"$HIPPO_CHILD\" \"$(echo \"$args\" | grep -c -- '--safe-mode --setting-sources  --strict-mcp-config')\"\n",
        )
        .unwrap();
        std::fs::set_permissions(&bin, std::fs::Permissions::from_mode(0o755)).unwrap();
        let c = ClaudeCli { command: bin.display().to_string(), model: "haiku".into() };
        let r = c.complete("system", "prompt", Duration::from_secs(10), MAX_TOKENS).unwrap();
        assert_eq!(r.text, "child=1 safe=1");
        assert_eq!((r.tokens_in, r.usd), (9, 0.001));
        let slow = ClaudeCli { command: bin.display().to_string(), model: "slow".into() };
        let t = Instant::now();
        assert!(slow.complete("system", "prompt", Duration::from_millis(300), MAX_TOKENS).is_err());
        assert!(t.elapsed() < Duration::from_secs(3));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_fullest_window_of_a_plan_counts() {
        let line = |status: &str, five: f64, week: f64, over: bool| {
            serde_json::json!({"type": "rate_limit_event", "rate_limit_info": {"status": status, "resetsAt": 100, "isUsingOverage": over,
                "unifiedWindows": {"five_hour": {"utilization": five, "resetsAt": 100}, "seven_day": {"utilization": week, "resetsAt": 900}}}})
        };
        assert_eq!(plan_of(&[]), None);
        assert_eq!(plan_of(&[line("allowed", 0.05, 0.36, false)]), Some(Plan { used: 0.36, resets: 900 }));
        assert_eq!(
            plan_of(&[line("allowed_warning", 0.5, 0.2, false)]),
            Some(Plan { used: 0.9, resets: 100 })
        );
        assert!(plan_of(&[line("allowed", 0.5, 0.2, true)]).unwrap().used > 1.0);
        assert!(
            speaks_of_a_limit("You've hit your 5-hour limit \u{b7} resets 5am")
                && speaks_of_a_limit("Claude usage limit reached")
        );
        assert!(!speaks_of_a_limit("Not logged in") && !speaks_of_a_limit("the file is over the size limit"));
    }

    #[cfg(unix)]
    #[test]
    fn a_reached_limit_is_told_from_a_failure() {
        use std::os::unix::fs::PermissionsExt;
        let dir = std::env::temp_dir().join(format!("hippo-limit-claude-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let bin = dir.join("claude");
        let say = |lines: &str| {
            std::fs::write(&bin, format!("#!/bin/sh\ncat > /dev/null\ncat <<'X'\n{lines}\nX\nexit 1\n"))
                .unwrap();
            std::fs::set_permissions(&bin, std::fs::Permissions::from_mode(0o755)).unwrap();
        };
        let c = ClaudeCli { command: bin.display().to_string(), model: "haiku".into() };
        let ask = || c.complete("s", "p", Duration::from_secs(10), 6000);
        say(
            "{\"type\":\"rate_limit_event\",\"rate_limit_info\":{\"status\":\"rejected\",\"resetsAt\":777}}\n\
             {\"type\":\"result\",\"is_error\":true,\"result\":\"You've hit your 5-hour limit\"}",
        );
        assert_eq!(ask().unwrap_err().downcast_ref::<Limited>().unwrap().0, Some(777));
        say("{\"type\":\"result\",\"is_error\":true,\"result\":\"Not logged in\"}");
        assert!(ask().unwrap_err().downcast_ref::<Limited>().is_none());
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
