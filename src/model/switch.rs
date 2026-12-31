//! `hippo-mem capture on` and `off`: whether sessions are read by a model, and by
//! which. A file in hippo's home, so that every hook sees it whatever
//! environment the agent starts it in. (`HIPPO_MODE=model` with the stage
//! `capture` in `HIPPO_LLM_STAGES` does the same.) Off unless it is there.

use super::{Args, Mode, ProviderKind, Stage, consolidate, is_child};
use crate::private;
use anyhow::{Context, Result};
use clap::ValueEnum;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Serialize, Deserialize, Default)]
struct Choice {
    provider: String,
    model: Option<String>,
    url: Option<String>,
    key_env: Option<String>,
    command: Option<String>,
    max_calls: u32,
}

fn file(home: &Path) -> PathBuf {
    home.join("capture.json")
}

fn named(a: &Args) -> bool {
    a.mode == Mode::Model && a.stages.split(',').any(|s| Stage::parse(s).is_ok_and(|s| s == Stage::Capture))
}

/// Whether sessions are to be read. All that a hook does when they are not is
/// to look for the file.
pub fn is_on(home: &Path, a: &Args) -> bool {
    !is_child() && (named(a) || file(home).exists())
}

/// Whether `turn_on` switched it on, whatever the environment says.
pub fn by_file(home: &Path) -> bool {
    file(home).exists()
}

/// The settings to read them with: those of the environment or the command
/// line if they name the stage, else those of the file.
pub fn args(home: &Path, a: &Args) -> Result<Args> {
    if named(a) {
        return Ok(a.clone());
    }
    let s = std::fs::read_to_string(file(home)).context("capture is off (hippo-mem capture on)")?;
    let c: Choice =
        serde_json::from_str(&s).with_context(|| format!("{} is damaged", file(home).display()))?;
    let provider = ProviderKind::from_str(&c.provider, true).map_err(anyhow::Error::msg)?;
    Ok(Args {
        mode: Mode::Model,
        provider,
        model: c.model,
        stages: Stage::Capture.name().into(),
        max_calls: c.max_calls,
        url: c.url,
        key_env: c.key_env,
        command: c.command,
        ..a.clone()
    })
}

/// Why nothing is read although it was switched on: its settings cannot be read.
pub fn broken(home: &Path, a: &Args) -> Option<String> {
    let e = is_on(home, a).then(|| args(home, a).err()).flatten()?;
    Some(format!("{e:#}, so no session is read; `hippo-mem capture on` writes it anew"))
}

/// The same for `capture past`, which the user starts whether it is on or not.
pub fn args_asked(home: &Path, a: &Args) -> Result<Args> {
    if is_on(home, a) {
        return args(home, a);
    }
    Ok(Args { mode: Mode::Model, stages: Stage::Capture.name().into(), ..a.clone() })
}

/// The settings that `turn_on` would switch on, if a model can be asked with them.
pub fn ready(a: &Args) -> Result<Args> {
    let on = Args { mode: Mode::Model, stages: Stage::Capture.name().into(), ..a.clone() };
    super::provider::build(&on)?;
    Ok(on)
}

/// If that fails, the choice from before still stands.
pub fn turn_on(home: &Path, a: &Args) -> Result<Args> {
    let on = ready(a)?;
    let c = Choice {
        provider: a.provider.to_possible_value().map(|p| p.get_name().to_string()).unwrap_or_default(),
        model: a.model.clone(),
        url: a.url.clone(),
        key_env: a.key_env.clone(),
        command: a.command.clone(),
        max_calls: a.max_calls,
    };
    private::create_dir_all(home)?;
    let new = home.join("capture.json.tmp");
    private::write(&new, &(serde_json::to_string_pretty(&c)? + "\n"))?;
    std::fs::rename(&new, file(home)).with_context(|| file(home).display().to_string())?;
    Ok(on)
}

pub fn turn_off(home: &Path) -> Result<bool> {
    match std::fs::remove_file(file(home)) {
        Ok(()) => Ok(true),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(false),
        Err(e) => Err(e.into()),
    }
}

/// Who reads, where the words go, who pays.
fn who(a: &Args) -> (String, String, String) {
    let model = a.model.clone().unwrap_or_else(|| "haiku".into());
    match a.provider {
        ProviderKind::ClaudeCli => (
            format!("your own Claude plan (`claude -p`, model {model})"),
            "Anthropic, as your Claude Code sessions themselves do".to_string(),
            "It counts against your plan's usage".to_string(),
        ),
        ProviderKind::Anthropic => (
            format!("the Anthropic API (model {model})"),
            "Anthropic".into(),
            "It is billed to your API key".into(),
        ),
        ProviderKind::OpenaiCompatible => (
            format!("the API at {} (model {model})", a.url.as_deref().unwrap_or("?")),
            a.url.clone().unwrap_or_default(),
            "It is billed as that provider does".into(),
        ),
        ProviderKind::Ollama => {
            let at = a.url.as_deref().unwrap_or("http://127.0.0.1:11434");
            (format!("Ollama at {at} (model {model})"), at.to_string(), "Nothing is billed".into())
        }
    }
}

/// Whether the prices of Haiku hold.
pub fn haiku(a: &Args) -> bool {
    a.provider != ProviderKind::Ollama
        && a.model.as_deref().is_none_or(|m| m.to_lowercase().contains("haiku"))
}

const SENT: &str = "your messages and the assistant's, and the start (160 characters) of each \
    command, file path, web address or search it used, not what came back, unless it was quoted in the talk. \
    And up to 40 stored memories, your personal ones too. Secrets that hippo recognises are masked first.";

/// The same for the sessions of the past.
pub fn statement_past(a: &Args) -> String {
    let (who, goes, pays) = who(a);
    format!(
        "Read by {who}.\n\
         What is sent: {SENT} It goes to {goes}. Not what was said during `hippo-mem pause`, nor what \
         stands in <private> tags or a message with a word on your never-save list, nor the reply to either, and nothing of projects \
         you told `hippo-mem sessions` to ignore.\n\
         {pays}; at most {} calls a day (--llm-max-calls), and it stops when 80 % of a Claude plan's five-hour or \
         weekly limit is used.",
        a.max_calls
    )
}

/// What it does, where the words go and what it costs, said before anything
/// is read.
pub fn statement(a: &Args) -> String {
    let (who, goes, pays) = who(a);
    format!(
        "After each Claude Code session, and before one is compacted, hippo has {who} read what was said since the \
         last time, and saves the lasting facts itself.\n\
         What is sent: {SENT} It goes to {goes}.\n\
         What it costs: {COST}. {pays}; at most {} calls a day (--llm-max-calls), \
         and none while 80 % or more of a Claude plan's five-hour or weekly limit is used, by whatever: it catches up \
         when that limit is reset.\n\
         While it is on, hippo asks the agent to look back only for what it met in files, logs and output, since that \
         is not sent.\n\
         Only what is said from now on is read. Not what is said during `hippo-mem pause`, nor a message that \
         names a word on your never-save list (`hippo-mem never`), nor the reply to it; and the model is told to \
         leave out what you ask not to be kept, which it may miss.\n\
         hippo-mem capture status   what was saved, from which session\n\
         hippo-mem capture undo     take the last reading back\n\
         hippo-mem capture off      stop",
        a.max_calls
    )
}

/// Measured in eval/capture2.
const COST: &str = "one call for a session of ordinary length, about 16,000 tokens ($0.006 at Haiku's list price), \
    more for a long one";

/// Start `hippo-mem capture run` detached, for session `id` too if it is given.
pub fn spawn(flags: &[String], id: Option<&str>) -> Result<()> {
    let mut args = vec!["capture".to_string(), "run".into(), "--quiet".into()];
    if let Some(i) = id {
        args.extend(["--session".to_string(), i.to_string()]);
    }
    consolidate::detached(flags, &args)
}

/// One run at a time. The system lets go of it when the process ends, however
/// it ends.
pub fn lock(home: &Path) -> Result<Option<std::fs::File>> {
    private::create_dir_all(home)?;
    let f = std::fs::OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .open(home.join("capture.lock"))?;
    Ok(f.try_lock().is_ok().then_some(f))
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::Parser;

    #[derive(Parser)]
    struct T {
        #[command(flatten)]
        a: Args,
    }

    #[test]
    fn it_is_off_until_it_is_turned_on() {
        let home = std::env::temp_dir().join(format!("hippo-switch-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&home);
        let of = |v: &[&str]| T::try_parse_from(std::iter::once(&"t").chain(v)).unwrap().a;
        let plain = of(&[]);
        assert!(!is_on(&home, &plain) && args(&home, &plain).is_err());
        assert!(!is_on(&home, &of(&["--mode", "model"])), "another stage does not turn it on");
        assert!(is_on(&home, &of(&["--mode", "model", "--llm-stages", "recall,capture"])));
        assert!(turn_on(&home, &of(&["--llm-provider", "openai-compatible"])).is_err(), "no URL");
        assert!(!is_on(&home, &plain));
        turn_on(&home, &of(&["--llm-model", "sonnet", "--llm-max-calls", "7"])).unwrap();
        assert!(is_on(&home, &plain));
        let a = args(&home, &plain).unwrap();
        assert_eq!((a.model.as_deref(), a.max_calls, a.stages.as_str()), (Some("sonnet"), 7, "capture"));
        assert!(statement(&a).contains("at most 7 calls") && statement(&a).contains("sonnet"));
        let one = lock(&home).unwrap();
        assert!(one.is_some() && lock(&home).unwrap().is_none());
        drop(one);
        assert!(lock(&home).unwrap().is_some());
        assert!(turn_off(&home).unwrap() && !turn_off(&home).unwrap() && !is_on(&home, &plain));
        std::fs::remove_dir_all(&home).unwrap();
    }
}
