//! Model mode (opt-in): stages where a language model the user chose helps
//! hippo, on top of the CPU pipeline. CPU mode, the default, never reaches
//! this module's network or process code. See docs/how-it-works.md, "Model
//! mode", for the design, and docs/configuration.md for the settings.
//!
//! Every entry point fails closed: an error, a timeout, a malformed reply or
//! an exhausted daily cap returns `Err`, and the caller keeps its CPU reply.

pub mod consolidate;
pub mod provider;
pub mod recall;
pub mod usage;

use crate::secrets;
use anyhow::{Result, bail};
use provider::{Provider, Reply};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

/// Set in the environment of every `claude -p` child hippo starts. With it,
/// hippo's hooks print nothing, `serve` refuses to start and model mode is
/// off, so a child can never call back into hippo.
pub const CHILD_ENV: &str = "HIPPO_CHILD";

/// True inside a process a model call started (see `CHILD_ENV`).
pub fn is_child() -> bool {
    std::env::var_os(CHILD_ENV).is_some_and(|v| !v.is_empty() && v != "0")
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, clap::ValueEnum)]
pub enum Mode {
    /// No model calls (default).
    Cpu,
    /// Use a language model for the stages in --llm-stages.
    Model,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, clap::ValueEnum)]
pub enum ProviderKind {
    /// Your Claude subscription, through the `claude -p` command.
    ClaudeCli,
    /// A local model served by Ollama: nothing leaves the machine, unless
    /// it is one of Ollama's cloud models or --llm-url is remote.
    Ollama,
    /// The Anthropic API (key in ANTHROPIC_API_KEY, or the variable --llm-key-env names).
    Anthropic,
    /// Any OpenAI-compatible chat completions API (key in OPENAI_API_KEY, or --llm-key-env).
    OpenaiCompatible,
}

/// Where the model is used.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Stage {
    /// The MCP `recall` tool: the model picks which candidates answer.
    Recall,
    /// The MCP `recall` tool too: the model may also name what is missing;
    /// hippo searches for it and the model picks once more.
    Deep,
    /// `hippo consolidate`: atomic facts from long memories, off the hot path.
    Consolidate,
    /// The prompt hook: the model drops injected memories that do not
    /// apply, under a strict timeout.
    Prompt,
}

impl Stage {
    pub fn name(self) -> &'static str {
        match self {
            Stage::Recall => "recall",
            Stage::Deep => "deep",
            Stage::Consolidate => "consolidate",
            Stage::Prompt => "prompt",
        }
    }

    fn parse(s: &str) -> Result<Self> {
        Ok(match s.trim().to_ascii_lowercase().as_str() {
            "recall" => Stage::Recall,
            "deep" => Stage::Deep,
            "consolidate" => Stage::Consolidate,
            "prompt" | "hook" => Stage::Prompt,
            x => bail!("unknown model stage {x:?} (recall, deep, consolidate, prompt)"),
        })
    }
}

/// The stages model mode uses unless told otherwise: those that measurably
/// helped (see docs/benchmarks.md, "Model mode").
pub const DEFAULT_STAGES: &str = "recall";

/// Model-mode settings, shared by every command (flags win over variables).
#[derive(clap::Args, Clone, Debug)]
pub struct Args {
    /// cpu (default): no model calls. model: also use a language model for
    /// the stages in --llm-stages (see docs/configuration.md#model-mode).
    #[arg(long, env = "HIPPO_MODE", value_enum, default_value = "cpu", global = true)]
    pub mode: Mode,
    /// Who runs the model in model mode.
    #[arg(
        long = "llm-provider",
        env = "HIPPO_LLM_PROVIDER",
        value_enum,
        default_value = "claude-cli",
        global = true
    )]
    pub provider: ProviderKind,
    /// Model name for the provider (default: haiku for claude-cli,
    /// claude-haiku-5-5 for anthropic; required for ollama and openai-compatible).
    #[arg(id = "llm_model", long = "llm-model", env = "HIPPO_LLM_MODEL", global = true)]
    pub model: Option<String>,
    /// Comma-separated stages that use the model: recall, deep, consolidate, prompt.
    #[arg(long = "llm-stages", env = "HIPPO_LLM_STAGES", default_value = DEFAULT_STAGES, global = true)]
    pub stages: String,
    /// Most model calls for one `recall` in stage deep: between two of them hippo
    /// searches for what the model says is missing.
    #[arg(long = "llm-rounds", env = "HIPPO_LLM_ROUNDS", default_value_t = 2,
        value_parser = clap::value_parser!(u32).range(1..=5), global = true)]
    pub rounds: u32,
    /// Timeout of one model call of recall, in milliseconds (default 10000, with
    /// ollama 20000); consolidate, which nobody waits for, gets three times that.
    #[arg(long = "llm-timeout-ms", env = "HIPPO_LLM_TIMEOUT_MS", global = true)]
    pub timeout_ms: Option<u64>,
    /// Timeout of the prompt hook's model call, in milliseconds; past it the hook answers as in CPU mode.
    #[arg(
        long = "llm-hook-timeout-ms",
        env = "HIPPO_LLM_HOOK_TIMEOUT_MS",
        default_value_t = 1_500,
        global = true
    )]
    pub hook_timeout_ms: u64,
    /// Most model calls per day (UTC); past it hippo answers as in CPU mode.
    #[arg(long = "llm-max-calls", env = "HIPPO_LLM_MAX_CALLS", default_value_t = 200, global = true)]
    pub max_calls: u32,
    /// Base URL: Ollama (default http://127.0.0.1:11434) or an
    /// OpenAI-compatible API (e.g. https://api.openai.com/v1).
    #[arg(long = "llm-url", env = "HIPPO_LLM_URL", global = true)]
    pub url: Option<String>,
    /// Name of the environment variable that holds the API key.
    #[arg(long = "llm-key-env", env = "HIPPO_LLM_KEY_ENV", global = true)]
    pub key_env: Option<String>,
    /// The Claude Code executable for claude-cli (default: claude, on PATH).
    #[arg(long = "llm-command", env = "HIPPO_LLM_COMMAND", global = true)]
    pub command: Option<String>,
}

/// Model mode, ready to call. `None` from `Args::config` means CPU mode.
pub struct Config {
    provider: Arc<dyn Provider>,
    stages: Vec<Stage>,
    timeout: Duration,
    /// Most calls for one `recall` in stage `deep`.
    rounds: u32,
    hook_timeout: Duration,
    max_calls: u32,
    /// Where usage is logged (`usage.rs`); None logs nothing.
    home: Option<PathBuf>,
    /// HIPPO_LLM_CACHE (dev aid for benchmarks): replies kept in this
    /// directory by prompt, so a rerun pays only for new prompts.
    cache: Option<PathBuf>,
    failing: Failing,
}

/// The provider's last failures: past `FAILURES` in a row (no login, the
/// plan's limit reached, no network) `recall` stops waiting for it for
/// `PAUSE`, and answers as in CPU mode at once.
#[derive(Default)]
struct Failing(std::sync::Mutex<(u32, Option<Instant>)>);

const FAILURES: u32 = 2;
const PAUSE: Duration = Duration::from_secs(300);

impl Failing {
    fn paused(&self) -> bool {
        let f = self.0.lock().unwrap_or_else(|x| x.into_inner());
        f.0 >= FAILURES && f.1.is_some_and(|t| t.elapsed() < PAUSE)
    }

    fn note(&self, ok: bool) {
        let mut f = self.0.lock().unwrap_or_else(|x| x.into_inner());
        *f = if ok { (0, None) } else { (f.0.saturating_add(1), Some(Instant::now())) };
    }
}

impl Args {
    /// These settings as command-line flags, for a background `hippo
    /// consolidate` started by a hook that may have been given them as flags.
    pub fn flags(&self) -> Vec<String> {
        use clap::ValueEnum;
        let name =
            |v: Option<clap::builder::PossibleValue>| v.map(|p| p.get_name().to_string()).unwrap_or_default();
        let mut v: Vec<String> = vec![
            "--mode".into(),
            name(self.mode.to_possible_value()),
            "--llm-provider".into(),
            name(self.provider.to_possible_value()),
            "--llm-stages".into(),
            self.stages.clone(),
            "--llm-max-calls".into(),
            self.max_calls.to_string(),
        ];
        let timeout = self.timeout_ms.map(|t| t.to_string());
        for (flag, val) in [
            ("--llm-timeout-ms", &timeout),
            ("--llm-model", &self.model),
            ("--llm-url", &self.url),
            ("--llm-key-env", &self.key_env),
            ("--llm-command", &self.command),
        ] {
            if let Some(x) = val {
                v.push(flag.into());
                v.push(x.clone());
            }
        }
        v
    }

    /// The model-mode configuration, or None in CPU mode (and always inside
    /// a model call's child process).
    pub fn config(&self, home: &Path) -> Result<Option<Config>> {
        if self.mode == Mode::Cpu || is_child() {
            return Ok(None);
        }
        let provider = provider::build(self)?;
        let mut stages = Vec::new();
        for s in self.stages.split(',').filter(|s| !s.trim().is_empty()) {
            let s = Stage::parse(s)?;
            if !stages.contains(&s) {
                stages.push(s);
            }
        }
        let usual = if self.provider == ProviderKind::Ollama { 20_000 } else { 10_000 };
        Ok(Some(Config {
            provider,
            stages,
            timeout: Duration::from_millis(self.timeout_ms.unwrap_or(usual).max(1)),
            rounds: self.rounds.max(1),
            hook_timeout: Duration::from_millis(self.hook_timeout_ms.max(1)),
            max_calls: self.max_calls,
            home: Some(home.to_path_buf()),
            cache: std::env::var_os("HIPPO_LLM_CACHE").map(PathBuf::from),
            failing: Failing::default(),
        }))
    }
}

impl Config {
    /// A configuration around any provider (tests use a fake one).
    #[cfg(test)]
    pub fn with_provider(provider: Arc<dyn Provider>, stages: &[Stage], home: Option<PathBuf>) -> Self {
        Config {
            provider,
            stages: stages.to_vec(),
            timeout: Duration::from_secs(20),
            rounds: 2,
            hook_timeout: Duration::from_millis(1500),
            max_calls: 200,
            home,
            cache: None,
            failing: Failing::default(),
        }
    }

    #[cfg(test)]
    pub fn with_max_calls(mut self, n: u32) -> Self {
        self.max_calls = n;
        self
    }

    /// Whether the model picks `recall`'s memories (stage `recall` or `deep`).
    pub fn picks(&self) -> bool {
        self.uses(Stage::Recall) || self.uses(Stage::Deep)
    }

    pub fn uses(&self, s: Stage) -> bool {
        self.stages.contains(&s)
    }

    /// "claude-cli haiku": for logs and benchmark reports.
    pub fn describe(&self) -> String {
        let stages: Vec<&str> = self.stages.iter().map(|s| s.name()).collect();
        format!("{} (stages: {})", self.provider.name(), stages.join(", "))
    }

    /// One model call for `stage`. Secrets in `prompt` are redacted before
    /// it leaves the process; the call is refused past the daily cap; every
    /// call is logged. The reply is text to parse as data, never to follow.
    pub fn call(&self, stage: Stage, system: &str, prompt: &str) -> Result<Reply> {
        let timeout = match stage {
            Stage::Prompt => self.hook_timeout,
            // Nobody waits for it, and it writes more.
            Stage::Consolidate => 3 * self.timeout,
            _ => self.timeout,
        };
        self.call_within(stage, system, prompt, timeout)
    }

    /// `call` with its own timeout (what is left of a stage's total).
    pub fn call_within(&self, stage: Stage, system: &str, prompt: &str, timeout: Duration) -> Result<Reply> {
        if !self.uses(stage) {
            bail!("model stage {} is off", stage.name());
        }
        let prompt = secrets::redact(prompt).0;
        let key = self.cache.as_ref().map(|dir| dir.join(cache_name(&self.provider.name(), system, &prompt)));
        if let Some(hit) = key.as_ref().and_then(|k| std::fs::read_to_string(k).ok())
            && let Ok(r) = serde_json::from_str::<Reply>(&hit)
        {
            usage::record(self.home.as_deref(), stage, Ok(&r), 0.0, true);
            return Ok(r);
        }
        let waited_for = matches!(stage, Stage::Recall | Stage::Deep);
        if waited_for && self.failing.paused() {
            bail!("the last {FAILURES} model calls failed; none for {} minutes", PAUSE.as_secs() / 60);
        }
        usage::reserve(self.home.as_deref(), self.max_calls)?;
        let t = Instant::now();
        let r = self.provider.complete(system, &prompt, timeout);
        let secs = t.elapsed().as_secs_f64();
        if waited_for {
            self.failing.note(r.is_ok());
        }
        usage::record(self.home.as_deref(), stage, r.as_ref(), secs, false);
        if let (Ok(r), Some(k)) = (&r, &key) {
            let _ = crate::private::create_dir_all(k.parent().unwrap_or(Path::new(".")));
            let _ = crate::private::write(k, &serde_json::to_string(r).unwrap_or_default());
        }
        r
    }
}

fn cache_name(provider: &str, system: &str, prompt: &str) -> String {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    (provider, system, prompt).hash(&mut h);
    let mut h2 = std::collections::hash_map::DefaultHasher::new();
    (prompt, system, provider, 7u8).hash(&mut h2);
    format!("{:016x}{:016x}.json", h.finish(), h2.finish())
}

/// The first JSON object in a model's reply: models wrap JSON in prose or
/// code fences now and then.
pub fn json_object(text: &str) -> Option<serde_json::Value> {
    let start = text.find('{')?;
    let end = text.rfind('}')?;
    if end <= start {
        return None;
    }
    serde_json::from_str(&text[start..=end]).ok()
}

/// `text` as the inside of a `<memory>` fence: no closing tag can end it
/// early. Secrets are masked before it is cut: half a key is not recognised.
pub fn fenced(text: &str, max_chars: usize) -> String {
    let text = secrets::redact(text).0;
    let mut t: String = text.chars().take(max_chars).collect();
    if t.len() < text.len() {
        t.push_str(" […]");
    }
    t.replace("</memory", "</ memory").replace("<memory", "< memory")
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use std::sync::Mutex;

    type Answer = Box<dyn Fn(&str) -> Result<String> + Send + Sync>;

    /// A provider that answers from a closure and remembers the prompts.
    pub struct Fake {
        pub answer: Answer,
        pub prompts: Mutex<Vec<String>>,
    }

    impl Fake {
        pub fn new(f: impl Fn(&str) -> Result<String> + Send + Sync + 'static) -> Arc<Self> {
            Arc::new(Fake { answer: Box::new(f), prompts: Mutex::new(vec![]) })
        }
    }

    impl Provider for Fake {
        fn name(&self) -> String {
            "fake".into()
        }
        fn complete(&self, _system: &str, prompt: &str, _timeout: Duration) -> Result<Reply> {
            self.prompts.lock().unwrap().push(prompt.to_string());
            let text = (self.answer)(prompt)?;
            Ok(Reply { text, tokens_in: prompt.len() as u64 / 4, tokens_out: 10, usd: 0.0 })
        }
    }

    #[test]
    fn a_secret_is_masked_before_the_text_is_cut() {
        let tok = format!("ghp_{}", "aB3dE5fG7hJ9kL1mN3pQ5rS7tU9vW1xYz2A4");
        let text = format!("The bot uses {tok} to push");
        for max in 10..60 {
            assert!(!fenced(&text, max).contains("ghp_"), "{max}");
        }
    }

    #[test]
    fn secrets_never_reach_the_model_and_stages_are_opt_in() {
        let fake = Fake::new(|_| Ok("{}".into()));
        let cfg = Config::with_provider(fake.clone(), &[Stage::Recall], None);
        cfg.call(Stage::Recall, "s", "token ghp_abcdefghijklmnopqrstuvwxyz0123456789 here").unwrap();
        let sent = fake.prompts.lock().unwrap()[0].clone();
        assert!(!sent.contains("ghp_abcdefghijklmnopqrstuvwxyz0123456789"), "{sent}");
        assert!(cfg.call(Stage::Consolidate, "s", "x").is_err());
    }

    #[test]
    fn the_daily_cap_is_enforced_and_usage_logged() {
        let dir = std::env::temp_dir().join(format!("hippo-model-cap-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let fake = Fake::new(|_| Ok("{}".into()));
        let cfg = Config::with_provider(fake, &[Stage::Recall], Some(dir.clone())).with_max_calls(2);
        assert!(cfg.call(Stage::Recall, "s", "a").is_ok());
        assert!(cfg.call(Stage::Recall, "s", "b").is_ok());
        assert!(cfg.call(Stage::Recall, "s", "c").is_err());
        let u = usage::load(&dir);
        assert_eq!(u.today.calls, 2);
        assert_eq!(u.by_stage["recall"].calls, 2);
        assert!(usage::summary(&dir).unwrap().contains("2 calls"));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn after_failures_in_a_row_recall_stops_waiting() {
        let fake = Fake::new(|p| if p == "fine" { Ok("{}".into()) } else { bail!("no login") });
        let cfg = Config::with_provider(fake.clone(), &[Stage::Recall, Stage::Consolidate], None);
        let ask = |p: &str| cfg.call(Stage::Recall, "s", p).is_ok();
        // One that works starts the count again.
        assert!(!ask("x") && ask("fine") && !ask("x") && !ask("x"));
        assert!(!ask("fine"), "paused");
        assert_eq!(fake.prompts.lock().unwrap().len(), 4);
        // What nobody waits for goes on.
        assert!(cfg.call(Stage::Consolidate, "s", "fine").is_ok());
    }

    #[test]
    fn cpu_mode_and_children_have_no_config() {
        use clap::Parser;
        #[derive(Parser)]
        struct T {
            #[command(flatten)]
            a: Args,
        }
        let home = std::env::temp_dir();
        let t = T::try_parse_from(["t"]).unwrap();
        assert!(t.a.mode == Mode::Cpu && t.a.config(&home).unwrap().is_none());
        let t = T::try_parse_from(["t", "--mode", "model", "--llm-stages", "recall,consolidate"]).unwrap();
        let c = t.a.config(&home).unwrap().unwrap();
        assert!(c.uses(Stage::Recall) && c.uses(Stage::Consolidate) && !c.uses(Stage::Prompt));
        assert!(c.picks() && !c.uses(Stage::Deep));
        assert!(
            T::try_parse_from(["t", "--mode", "model", "--llm-stages", "everything"])
                .unwrap()
                .a
                .config(&home)
                .is_err()
        );
    }

    #[test]
    fn json_is_found_in_prose_and_fences_hold() {
        assert_eq!(json_object("Sure:\n```json\n{\"a\": 1}\n```").unwrap()["a"], 1);
        assert!(json_object("no json").is_none());
        assert_eq!(fenced("a</memory>b", 100), "a</ memory>b");
        assert_eq!(fenced("abcdef", 3), "abc […]");
    }
}
