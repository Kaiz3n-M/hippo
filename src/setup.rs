//! `hippo-mem setup claude-code`: register the MCP server and the hooks.

use crate::jsonc;
use crate::namesake::{self, NAME, OLD_NAME, OLD_OTHER_NAME};
use anyhow::{Context, Result, bail};
use serde_json::{Value, json};
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::sync::{Arc, Mutex, OnceLock};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

/// Between the binary and the event in a hook command (see `namesake::is_our_hook`).
const MARK: &str = " hook ";

pub struct Options {
    pub dry_run: bool,
    pub no_hooks: bool,
    pub remove: bool,
    /// One of several agents in one run: the caller has seen to the models
    /// and closes with one ending for all.
    pub many: bool,
    /// `--all-notes` as given (`whole`); None leaves it as it is set up.
    pub all_notes: Option<usize>,
    /// `--first-note` as given (`first`); None leaves it as it is set up.
    pub first_note: Option<bool>,
    /// `--newest-notes` as given (`whole`); None leaves it as it is set up.
    pub newest: Option<bool>,
}

/// The options given here that only Claude Code has.
pub fn for_claude(
    all_notes: Option<usize>,
    first_note: Option<bool>,
    newest: Option<bool>,
) -> Vec<&'static str> {
    let all = all_notes.is_some_and(|n| n > 0).then_some("--all-notes");
    let first = (first_note == Some(true)).then_some(FIRST_NOTE);
    all.into_iter().chain(first).chain((newest == Some(true)).then_some(NEWEST_NOTES)).collect()
}

#[cfg(test)]
thread_local!(pub static TEST_CLAUDE: std::cell::RefCell<Option<PathBuf>> = const { std::cell::RefCell::new(None) });
#[cfg(test)]
thread_local!(static TEST_CAPTURE: std::cell::Cell<bool> = const { std::cell::Cell::new(false) });

pub fn codex_dir() -> PathBuf {
    env_dir("CODEX_HOME", || user_home().join(".codex"))
}

/// Where Claude Code keeps the user's settings and rules.
pub fn claude_dir() -> PathBuf {
    #[cfg(test)]
    if let Some(d) = TEST_CLAUDE.with_borrow(Clone::clone) {
        return d;
    }
    env_dir("CLAUDE_CONFIG_DIR", || user_home().join(".claude"))
}

fn settings_path() -> PathBuf {
    claude_dir().join("settings.json")
}

/// Claude Code's own file, where it keeps the MCP servers the user added.
pub fn claude_json() -> PathBuf {
    env_dir("CLAUDE_CONFIG_DIR", user_home).join(".claude.json")
}

/// The plugin in this repository (`plugin/`), by the name `/plugin` gives it.
const PLUGIN: &str = "hippo-mem@hippo-mem";

fn has_plugin(settings: &Value) -> bool {
    settings["enabledPlugins"][PLUGIN] == true
}

/// Whether the user turned that plugin on: Claude Code alone takes it out.
pub fn plugin_is_on() -> bool {
    has_plugin(&read_config(&settings_path()))
}

/// Whether Claude Code runs our hooks.
pub fn claude_has_hooks() -> bool {
    let s = std::fs::read_to_string(settings_path()).unwrap_or_default();
    serde_json::from_str(&s).is_ok_and(|v: Value| has_our_hooks(&v) || has_plugin(&v))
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

fn first_run() -> &'static str {
    if crate::embed::offline() { "" } else { " (first run downloads ~290 MB)" }
}

/// With this set (in tests), `claude` is not looked for outside of the home folder.
const TEST_AT_HOME: &str = "HIPPO_TEST_CLAUDE_AT_HOME";

/// Where installers put `claude`, for a shell or an app that has another PATH than the
/// user's terminal: those that are there.
fn usual_claudes() -> Vec<PathBuf> {
    let home = user_home();
    let mut all: Vec<PathBuf> = if cfg!(windows) {
        let npm = env_dir("APPDATA", || home.join("AppData/Roaming")).join("npm/claude.cmd");
        vec![home.join(".local/bin/claude.exe"), npm]
    } else {
        let dirs = [".local/bin", ".claude/local", ".npm-global/bin", ".bun/bin", ".volta/bin"];
        dirs.iter().map(|d| home.join(d).join("claude")).collect()
    };
    let node = std::fs::read_dir(home.join(".nvm/versions/node")).into_iter().flatten().flatten();
    all.extend(node.map(|v| v.path().join("bin/claude")));
    if !cfg!(windows) && std::env::var_os(TEST_AT_HOME).is_none() {
        all.extend(["/opt/homebrew/bin/claude", "/usr/local/bin/claude"].map(PathBuf::from));
    }
    all.retain(|p| p.is_file());
    all
}

/// How long `claude` may take to answer, and to change its own settings.
const ANSWER: Duration = Duration::from_secs(10);
const CHANGE: Duration = Duration::from_secs(60);
/// Both in milliseconds, in tests.
const TEST_WITHIN: &str = "HIPPO_TEST_CLAUDE_MS";

/// The `claude` that runs now.
static RUNNING: Mutex<Option<u32>> = Mutex::new(None);

fn running() -> std::sync::MutexGuard<'static, Option<u32>> {
    RUNNING.lock().unwrap_or_else(|e| e.into_inner())
}

/// Until we are to end, by Ctrl-C or as the terminal closes. The code to end with.
#[cfg(unix)]
async fn told_to_end() -> i32 {
    use tokio::signal::unix::{SignalKind, signal};
    // What is ignored from the start (`nohup`) stays so.
    let ignored = |n: i32| {
        unsafe extern "C" {
            fn signal(n: i32, to: usize) -> usize;
        }
        const IGNORE: usize = 1;
        // SAFETY: no handler of ours is there yet; what was there is put back.
        unsafe {
            let was = signal(n, IGNORE);
            if was != IGNORE {
                signal(n, was);
            }
            was == IGNORE
        }
    };
    let comes = async |kind: SignalKind| {
        let on = if ignored(kind.as_raw_value()) { None } else { signal(kind).ok() };
        match on {
            Some(mut s) => s.recv().await,
            None => std::future::pending().await,
        }
    };
    tokio::select! {
        _ = comes(SignalKind::interrupt()) => 130,
        _ = comes(SignalKind::hangup()) => 129,
        _ = comes(SignalKind::terminate()) => 143,
    }
}

#[cfg(not(unix))]
async fn told_to_end() -> i32 {
    if tokio::signal::ctrl_c().await.is_err() {
        std::future::pending::<()>().await;
    }
    130
}

/// None of that reaches a `claude` in a session of its own: it ends with us.
fn end_with_us() {
    static ON: OnceLock<()> = OnceLock::new();
    let Ok(rt) = tokio::runtime::Handle::try_current() else { return };
    ON.get_or_init(|| {
        rt.spawn(async {
            let code = told_to_end().await;
            if let Some(id) = *running() {
                end_all(id);
            }
            std::process::exit(code);
        });
    });
}

/// End process `id`, which leads a group of its own, and all it started: by the system's
/// own tool, while `id` can't be another's yet.
fn end_all(id: u32) {
    let mut c = if cfg!(windows) {
        let mut c = Command::new("taskkill");
        c.args(["/T", "/F", "/PID", &id.to_string()]);
        c
    } else {
        let mut c = Command::new("/bin/sh");
        c.args(["-c", &format!("kill -s KILL -- -{id}")]);
        c
    };
    let _ = c.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).status();
}

/// What `exe` says, within `most`. A child of it that lives on and holds the output is
/// not waited for.
fn run_claude_at(exe: &Path, args: &[String], most: Duration) -> std::io::Result<Output> {
    let test = std::env::var(TEST_WITHIN).ok().and_then(|v| v.parse().ok()).map(Duration::from_millis);
    let most = test.unwrap_or(most);
    let mut c = Command::new(exe);
    // The one of npm is a script for the `node` beside it.
    if let Some(dir) = exe.parent().filter(|d| d.is_absolute()) {
        let path = std::env::var_os("PATH").unwrap_or_default();
        let dirs = std::iter::once(dir.to_path_buf()).chain(std::env::split_paths(&path));
        if let Ok(path) = std::env::join_paths(dirs) {
            c.env("PATH", path);
        }
    }
    // A session of its own: a group, to end what it starts as well, and without our terminal,
    // whose use would stop a group that is not in front.
    #[cfg(unix)]
    {
        unsafe extern "C" {
            fn setsid() -> i32;
        }
        let apart = || match unsafe { setsid() } {
            -1 => Err(std::io::Error::last_os_error()),
            _ => Ok(()),
        };
        // SAFETY: `setsid` may be called between fork and exec.
        unsafe { std::os::unix::process::CommandExt::pre_exec(&mut c, apart) };
    }
    end_with_us();
    c.args(args).stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped());
    let mut child = {
        let mut now = running();
        let child = c.spawn()?;
        *now = Some(child.id());
        child
    };
    fn read(from: Option<impl std::io::Read + Send + 'static>) -> (Arc<Mutex<Vec<u8>>>, JoinHandle<()>) {
        let all = Arc::new(Mutex::new(Vec::new()));
        let to = all.clone();
        let reader = std::thread::spawn(move || {
            let (mut from, mut some) = (from, [0; 8192]);
            while let Some(n) = from.as_mut().and_then(|f| f.read(&mut some).ok()).filter(|n| *n > 0) {
                to.lock().unwrap_or_else(|e| e.into_inner()).extend(&some[..n]);
            }
        });
        (all, reader)
    }
    let (out, err) = (read(child.stdout.take()), read(child.stderr.take()));
    let since = Instant::now();
    let nap = || std::thread::sleep(Duration::from_millis(5));
    let status = loop {
        let mut now = running();
        if let Some(s) = child.try_wait()? {
            *now = None;
            break s;
        }
        if since.elapsed() > most {
            end_all(child.id());
            let _ = child.kill();
            let _ = child.wait();
            *now = None;
            let why = format!("{} gave no answer within {} seconds", exe.display(), most.as_secs());
            return Err(std::io::Error::new(ErrorKind::TimedOut, why));
        }
        drop(now);
        nap();
    };
    let gone = Instant::now();
    while !(out.1.is_finished() && err.1.is_finished()) && gone.elapsed() < Duration::from_millis(500) {
        nap();
    }
    let said = |x: &Mutex<Vec<u8>>| std::mem::take(&mut *x.lock().unwrap_or_else(|e| e.into_inner()));
    Ok(Output { status, stdout: said(&out.0), stderr: said(&err.0) })
}

/// The `claude` that is used here.
struct Claude {
    exe: PathBuf,
    /// Of the oldest, where none is on PATH and there are several: nobody knows which is
    /// in use. None: one does not say.
    version: Option<(u32, u32, u32)>,
}

/// The first `claude` that works: those on PATH, then the usual places. Or what is
/// wrong with the one that was found, None without any. Asked once.
fn claude() -> std::result::Result<&'static Claude, Option<&'static str>> {
    static FOUND: OnceLock<std::result::Result<Claude, Option<String>>> = OnceLock::new();
    let found = FOUND.get_or_init(|| {
        let names: &[&str] = if cfg!(windows) { &["claude.exe", "claude.cmd"] } else { &["claude"] };
        let path = std::env::var_os("PATH").unwrap_or_default();
        let on_path = std::env::split_paths(&path).flat_map(|d| names.iter().map(move |n| d.join(n)));
        let mut broken = None;
        let mut ask = |exe: &Path| -> Option<Option<(u32, u32, u32)>> {
            let why = match run_claude_at(exe, &["--version".into()], ANSWER) {
                Ok(o) if o.status.success() => return Some(version_of(&String::from_utf8_lossy(&o.stdout))),
                Ok(o) => {
                    let said = match one_line(&String::from_utf8_lossy(&o.stderr)) {
                        l if l.is_empty() => l,
                        l => format!(": {l}"),
                    };
                    format!("{} does not run ({}{said})", exe.display(), o.status)
                }
                Err(e) if e.kind() == ErrorKind::TimedOut => e.to_string(),
                Err(e) => format!("{} does not run ({e})", exe.display()),
            };
            broken.get_or_insert(crate::shell::seen(&why));
            None
        };
        for exe in on_path.filter(|p| p.is_file()) {
            if let Some(version) = ask(&exe) {
                return Ok(Claude { exe, version });
            }
        }
        let usual: Vec<_> = usual_claudes().into_iter().filter_map(|p| ask(&p).map(|v| (p, v))).collect();
        let version = usual.iter().map(|x| x.1).min().flatten();
        let first = usual.into_iter().next();
        first.map(|(exe, _)| Claude { exe, version }).ok_or(broken)
    });
    found.as_ref().map_err(|e| e.as_deref())
}

/// The line that says what went wrong, without the trace around it.
fn one_line(said: &str) -> String {
    let error = |l: &&str| {
        let kind = l.split(':').next().unwrap_or_default().to_ascii_lowercase();
        l.contains(':') && (kind.ends_with("error") || kind.ends_with("exception"))
    };
    let lines = || said.lines().map(str::trim_end).filter(|l| !l.is_empty());
    let line = lines().rfind(error).or_else(|| lines().next_back()).unwrap_or_default();
    crate::shell::seen(&line.trim().chars().take(200).collect::<String>())
}

/// Why `claude` can't be asked.
fn no_claude(why: Option<&str>) -> String {
    why.map_or("`claude` is not on PATH".into(), String::from)
}

/// Asks the `claude` CLI, or lets it change its settings. Once it gave no answer it is
/// not asked again.
fn run_claude(args: &[String], most: Duration) -> std::io::Result<Output> {
    static SILENT: OnceLock<String> = OnceLock::new();
    let c = claude().map_err(|e| std::io::Error::new(ErrorKind::NotFound, no_claude(e)))?;
    if let Some(why) = SILENT.get().filter(|_| most == ANSWER) {
        return Err(std::io::Error::new(ErrorKind::TimedOut, why.clone()));
    }
    let out = run_claude_at(&c.exe, args, most);
    if let Err(e) = &out
        && e.kind() == ErrorKind::TimedOut
    {
        let _ = SILENT.set(e.to_string());
    }
    out
}

fn is_ours(handler: &Value) -> bool {
    is_look(handler) || is_command_of_ours(handler)
}

/// The hook that asks the running server for a second look (`look`).
fn is_look(handler: &Value) -> bool {
    handler["type"] == "mcp_tool"
        && handler["tool"] == crate::look::TOOL
        && handler["server"].as_str().is_some_and(namesake::is_our_name)
}

/// The settings that Claude Code reads for the project at `cwd`.
fn hook_files(cwd: Option<&str>) -> Vec<Value> {
    let project = std::env::var_os("CLAUDE_PROJECT_DIR").map(PathBuf::from).or(cwd.map(PathBuf::from));
    let local = ["settings.json", "settings.local.json"];
    let project = project.into_iter().flat_map(|p| local.map(|f| p.join(".claude").join(f)));
    std::iter::once(settings_path()).chain(project).map(|f| read_config(&f)).collect()
}

/// Whether Claude Code is set up here to ask for a second look after an edit:
/// in the user's settings, or in those of the project at `cwd`. The plugin has
/// no such hook.
pub fn looks_after_edits(cwd: Option<&str>) -> bool {
    // Forks of Gemini CLI set Claude Code's variable beside their own.
    if ["GEMINI_PROJECT_DIR", "QWEN_PROJECT_DIR"].iter().any(|v| std::env::var_os(v).is_some()) {
        return false;
    }
    let all = hook_files(cwd);
    all.iter().all(|v| v["disableAllHooks"] != true)
        && all.iter().any(|v| {
            let groups = v["hooks"][LOOK_EVENTS[0]].as_array().into_iter().flatten();
            groups
                .filter(|g| g["matcher"].as_str().is_none_or(|m| m == GUARDED_TOOLS || m.contains("Edit")))
                .any(|g| g["hooks"].as_array().into_iter().flatten().any(is_look))
        })
}

/// The commands of our session start hooks in these settings.
fn starts(settings: &Value) -> Vec<&str> {
    let groups = settings["hooks"]["SessionStart"].as_array().into_iter().flatten();
    let hooks = groups.flat_map(|g| g["hooks"].as_array().into_iter().flatten());
    hooks.filter_map(|h| h["command"].as_str()).filter(|c| namesake::runs_our_hook(c)).collect()
}

/// The hooks of `event` that somebody wrote and that run ours among other things: setup
/// leaves them as they are.
fn by_somebody<'a>(settings: &'a Value, event: &str) -> Vec<&'a str> {
    let groups = settings["hooks"][event].as_array().into_iter().flatten();
    let hooks = groups.flat_map(|g| g["hooks"].as_array().into_iter().flatten());
    let commands = hooks.filter_map(|h| h["command"].as_str());
    commands.filter(|c| namesake::runs_our_hook(c) && !namesake::is_our_hook(c)).collect()
}

fn flag_of(command: &str, flag: &str) -> Option<usize> {
    let mut words = command.split_whitespace().skip_while(|w| *w != flag);
    words.nth(1)?.parse().ok()
}

/// The budget that `--all-notes` set up in these settings; 0: turned off.
fn all_notes(settings: &Value) -> Option<usize> {
    starts(settings).into_iter().find_map(|c| flag_of(c, "--all-notes"))
}

/// The same of the user's settings; None without our hooks there, Some(None) where they
/// are of a hippo-mem that did not write one.
pub fn all_notes_here() -> Option<Option<usize>> {
    let settings = read_config(&settings_path());
    (!starts(&settings).is_empty()).then(|| all_notes(&settings))
}

/// Whether `HIPPO_ALL_NOTES=0` turns it off for sessions at `cwd`: by Claude Code's settings,
/// which count before what is set where this runs.
pub fn all_notes_off(cwd: Option<&str>) -> bool {
    set_for_sessions(cwd, crate::whole::VAR).is_some_and(|v| v.trim().parse() == Ok(0))
}

/// A variable as sessions at `cwd` have it: by Claude Code's settings, or else as it is here.
fn set_for_sessions(cwd: Option<&str>, var: &str) -> Option<String> {
    set_in_files(cwd, var).or_else(|| std::env::var(var).ok())
}

/// The same by Claude Code's settings alone.
fn set_in_files(cwd: Option<&str>, var: &str) -> Option<String> {
    let files = hook_files(cwd);
    let set = files.iter().rev().map(|f| &f["env"][var]).find(|v| !v.is_null());
    set.map(|v| v.as_str().map_or_else(|| v.to_string(), str::to_string))
}

/// What `HIPPO_WIDE_RECALL` or `--wide-recall` says for Claude Code's server of ours at `cwd`:
/// in the entry that counts there, or else in the settings that sessions have. None without such
/// a server or a word on it.
pub fn wide_recall_here(cwd: &Path) -> Option<String> {
    const VAR: &str = "HIPPO_WIDE_RECALL";
    let record = read_config(&claude_json());
    let ours = |v: &Value| {
        let mut all = v.as_object().into_iter().flat_map(|o| o.values());
        all.find(|e| namesake::is_our_server_json(e)).cloned()
    };
    let up = || cwd.ancestors();
    let entry = up()
        .find_map(|d| ours(&record["projects"][d.display().to_string()]["mcpServers"]))
        .or_else(|| up().find_map(|d| ours(&read_config(&d.join(".mcp.json"))["mcpServers"])))
        .or_else(|| ours(&record["mcpServers"]));
    // The plugin brings its server along, and has no entry.
    let Some(entry) = entry else {
        let plugin = hook_files(cwd.to_str()).iter().any(has_plugin);
        return plugin.then(|| set_in_files(cwd.to_str(), VAR)).flatten();
    };
    let args: Vec<&str> = entry["args"].as_array().into_iter().flatten().filter_map(Value::as_str).collect();
    let after = |(i, a): (usize, &&str)| match a.strip_prefix("--wide-recall")? {
        "" => args.get(i + 1).map(|v| v.to_string()),
        v => v.strip_prefix('=').map(str::to_string),
    };
    args.iter()
        .enumerate()
        .find_map(after)
        .or_else(|| entry["env"][VAR].as_str().map(str::to_string))
        .or_else(|| set_in_files(cwd.to_str(), VAR))
}

/// The budget to write into `settings`: as given, as it is there, or the default.
fn budget_for(given: Option<usize>, settings: &Value) -> usize {
    given.or_else(|| all_notes(settings)).unwrap_or(crate::whole::DEFAULT).min(crate::whole::MOST)
}

/// That `budget_for` gives the default.
fn default_told(given: Option<usize>, settings: &Value) -> Option<String> {
    given.or_else(|| all_notes(settings)).is_none().then(|| {
        format!(
            "{} a project's notes fit {} tokens, a session starts with all of them. Off: {} setup claude-code --all-notes 0",
            if starts(settings).is_empty() { "While" } else { "New: while" },
            crate::count(crate::whole::DEFAULT),
            crate::onboard::command_name()
        )
    })
}

/// `--all-notes` in the session start hook, and the further ones it needs. 0 is written
/// too: without it, a later `setup` would take it for never set.
fn give_all(specs: &mut Vec<HookSpec>, exe: &Path, tokens: usize, newest: bool) {
    let mut arg = format!("session-start --all-notes {tokens}");
    // With 0 too, where it does nothing: it is there again once all notes are.
    if newest {
        arg.push_str(&format!(" {NEWEST_NOTES}"));
    }
    for h in specs.iter_mut().filter(|h| h.event == "SessionStart") {
        h.handler["command"] = json!(hook_command(exe, &arg, None));
    }
    for n in 2..=crate::whole::hooks(tokens) {
        specs.extend(crate::setup::specs(exe, &[("SessionStart", &format!("{arg} --part {n}"))]));
    }
}

const NEWEST_NOTES: &str = "--newest-notes";

/// What `--newest-notes` does once it is set up with the limit `tokens`.
fn newest_told(tokens: usize) -> String {
    let n = crate::count;
    match tokens {
        0 => {
            format!(
                "{NEWEST_NOTES}: kept, but it does nothing while all notes at the start are off (--all-notes 0)"
            )
        }
        _ => format!(
            "{NEWEST_NOTES}: where a project's notes take more than {} tokens, up to {}, a session starts with the \
             newest conversations and the number of notes left out, not with the brief, unless that shows more notes. In our test (Claude \
             Haiku 5.5) such a session cost 17 to 21% more. Off: {} setup claude-code {NEWEST_NOTES}=false",
            n(tokens),
            n(tokens * crate::whole::NEWEST),
            crate::onboard::command_name()
        ),
    }
}

/// What a word of a command says of `--newest-notes`.
pub fn newest_word(word: &str) -> Option<bool> {
    flag_word(word, NEWEST_NOTES)
}

/// Whether the session start hooks in these settings have it.
fn newest_notes(settings: &Value) -> bool {
    starts(settings).into_iter().any(has_newest)
}

fn has_newest(command: &str) -> bool {
    command.split_whitespace().any(|w| newest_word(w) == Some(true))
}

const FIRST_NOTE: &str = "--first-note";

/// What `--first-note` does once it is set up.
fn first_note_told() -> String {
    let chooses = "the running server chooses the notes for a message, from the next session on";
    let what = if cfg!(windows) { "not on Windows, where the hook chooses alone" } else { chooses };
    format!("{FIRST_NOTE}: {what}")
}

/// What `setup` without an agent says it is going to do by the options of Claude Code's
/// hooks: they change no line of the preview.
/// `limit`: the one that will hold.
fn options_told(
    tokens: Option<usize>,
    first: Option<bool>,
    newest: Option<bool>,
    limit: usize,
) -> Vec<String> {
    let all = tokens.map(|n| match n.min(crate::whole::MOST) {
        0 => "--all-notes 0: off, a session starts with the brief, also when setup is run again".to_string(),
        n => format!(
            "--all-notes {n}: a session starts with all notes of a project while they fit {} tokens",
            crate::count(n)
        ),
    });
    let newest = (newest == Some(true)).then(|| newest_told(limit));
    all.into_iter().chain((first == Some(true)).then(first_note_told)).chain(newest).collect()
}

/// What a value of `HIPPO_FIRST_NOTE` or `--first-note=` says; None for no such value.
pub fn said(value: &str) -> Option<bool> {
    use clap::builder::TypedValueParser;
    let parser = clap::builder::BoolishValueParser::new();
    parser.parse_ref(&clap::Command::new(""), None, value.as_ref()).ok()
}

/// What a word of a command says of it: `--first-note`, or with a value.
pub fn first_word(word: &str) -> Option<bool> {
    flag_word(word, FIRST_NOTE)
}

fn flag_word(word: &str, flag: &str) -> Option<bool> {
    match word.strip_prefix(flag)? {
        "" => Some(true),
        value => said(value.strip_prefix('=')?),
    }
}

/// Whether the prompt hook in these settings lets the running server choose (`first`).
fn first_note(settings: &Value) -> bool {
    let groups = settings["hooks"]["UserPromptSubmit"].as_array().into_iter().flatten();
    let hooks = groups.flat_map(|g| g["hooks"].as_array().into_iter().flatten());
    let commands = hooks.filter_map(|h| h["command"].as_str()).filter(|c| namesake::runs_our_hook(c));
    commands.flat_map(str::split_whitespace).any(|w| first_word(w) == Some(true))
}

/// The same of all settings that Claude Code reads for the project at `cwd`.
pub fn first_note_here(cwd: Option<&str>) -> bool {
    hook_files(cwd).iter().any(first_note)
}

/// `--first-note` in the prompt hook, where the server looks for it too.
fn ask_server(specs: &mut [HookSpec], exe: &Path, on: bool) {
    for h in specs.iter_mut().filter(|h| on && h.event == "UserPromptSubmit") {
        h.handler["command"] = json!(hook_command(exe, &format!("prompt {FIRST_NOTE}"), None));
    }
}

/// The last word of `text` as a shell reads it: without quotes, variables filled in.
/// None if a quote stays open (`sh -c '… hook …'`).
fn last_word(text: &str) -> Option<String> {
    let var = |n: &str| std::env::var(n).unwrap_or_default();
    let (mut word, mut quote, mut ended) = (String::new(), None, false);
    let mut rest = text.trim_end().chars().peekable();
    while let Some(c) = rest.next() {
        if ended && !c.is_whitespace() {
            (word, ended) = (String::new(), false);
        }
        match c {
            _ if quote == Some(c) => quote = None,
            '"' | '\'' if quote.is_none() => quote = Some(c),
            '\\' if quote != Some('\'') && !cfg!(windows) => word.extend(rest.next()),
            '$' if quote != Some('\'') => {
                let braced = rest.next_if_eq(&'{').is_some();
                let mut name = String::new();
                while let Some(c) = rest.next_if(|c| c.is_alphanumeric() || *c == '_') {
                    name.push(c);
                }
                if braced {
                    rest.next_if_eq(&'}');
                }
                word.push_str(&var(&name));
            }
            '~' if quote.is_none() && word.is_empty() => word.push_str(&user_home().to_string_lossy()),
            c if c.is_whitespace() && quote.is_none() => ended = true,
            c => word.push(c),
        }
    }
    quote.is_none().then_some(word)
}

/// The program that a hook command runs, links followed; None if there is none, or it
/// can't be run. One that can't be read out of the command passes for there.
fn program(command: &str) -> Option<PathBuf> {
    let Some(word) = last_word(command.rsplit_once(MARK)?.0) else { return Some(command.into()) };
    let runs = |p: PathBuf| {
        let p = dunce::canonicalize(&p).or_else(|_| dunce::canonicalize(p.with_extension("exe"))).ok()?;
        let meta = p.metadata().ok().filter(|m| m.is_file())?;
        #[cfg(unix)]
        if std::os::unix::fs::PermissionsExt::mode(&meta.permissions()) & 0o111 == 0 {
            return None;
        }
        let _ = meta;
        Some(p)
    };
    if word.contains(['/', '\\']) {
        return runs(crate::native_dir(&word));
    }
    std::env::split_paths(&std::env::var_os("PATH")?).find_map(|d| runs(d.join(&word)))
}

/// The session start hooks for all notes, in the settings of the user and of the
/// project at `cwd`, whose program is there: one that is not prints nothing.
pub struct Starts(Vec<(String, PathBuf)>);

impl Starts {
    pub fn any(&self) -> bool {
        self.0.iter().any(|c| flag_of(&c.0, "--all-notes").is_some_and(|n| n > 0))
    }

    pub fn here(cwd: Option<&str>) -> Self {
        let mut out: Vec<(String, PathBuf)> = vec![];
        for c in hook_files(cwd).iter().flat_map(starts).filter(|c| flag_of(c, "--all-notes").is_some()) {
            // The same command twice runs once.
            if !out.iter().any(|x| x.0 == c) {
                out.extend(program(c).map(|p| (c.to_string(), p)));
            }
        }
        Starts(out)
    }

    /// How many outputs a session start has with the budget `tokens`: the hook itself,
    /// and the further ones.
    pub fn hooks(&self, tokens: usize) -> usize {
        let of = |c: &&(String, PathBuf)| flag_of(&c.0, "--all-notes") == Some(tokens);
        let parts: Vec<usize> = self.0.iter().filter(of).filter_map(|c| flag_of(&c.0, "--part")).collect();
        (2..).take_while(|n| parts.contains(n)).count() + 1
    }

    /// Whether sessions at `cwd` with this budget start with the newest conversations where not
    /// all notes fit (`--newest-notes`): as the variable says, or else one of these hooks. Every
    /// hook asks this, and so do `setup` and `doctor`: they must agree.
    /// With a hook missing it is the brief: what is there would hold less than is said.
    pub fn newest(&self, cwd: Option<&str>, tokens: usize) -> bool {
        self.missing(tokens).0 == 0 && self.asks_newest(cwd, tokens)
    }

    /// The same, whether or not a hook is missing.
    pub fn asks_newest(&self, cwd: Option<&str>, tokens: usize) -> bool {
        let of = |c: &(String, PathBuf)| flag_of(&c.0, "--all-notes") == Some(tokens) && has_newest(&c.0);
        tokens > 0
            && set_for_sessions(cwd, crate::whole::NEWEST_VAR)
                .and_then(|v| said(v.trim()))
                .unwrap_or_else(|| self.0.iter().any(of))
    }

    /// How many of the further hooks for the budget `tokens` are not there, and how many
    /// hooks it needs in all.
    pub fn missing(&self, tokens: usize) -> (usize, usize) {
        let of = |c: &&(String, PathBuf)| flag_of(&c.0, "--all-notes") == Some(tokens);
        let parts: Vec<usize> = self.0.iter().filter(of).filter_map(|c| flag_of(&c.0, "--part")).collect();
        let need = crate::whole::hooks(tokens.min(crate::whole::MOST));
        ((2..=need).filter(|n| !parts.contains(n)).count(), need)
    }

    /// The budget that counts where several are set: the largest that has all its hooks.
    /// Without such a one, `own`.
    pub fn budget(&self, own: usize) -> usize {
        let all = self.0.iter().filter_map(|c| flag_of(&c.0, "--all-notes"));
        let whole = |n: &usize| self.hooks(*n) >= crate::whole::hooks((*n).min(crate::whole::MOST));
        all.filter(whole).max().unwrap_or(own)
    }

    /// Whether part `part` is there several times, by other programs or other spellings
    /// of this one's path, and another of them prints it.
    pub fn another_prints(&self, tokens: usize, part: usize, session: Option<&str>) -> bool {
        let Ok(me) = this_exe() else { return false };
        let same = |c: &&(String, PathBuf)| {
            flag_of(&c.0, "--all-notes") == Some(tokens) && flag_of(&c.0, "--part") == Some(part)
        };
        let all: Vec<&PathBuf> = self.0.iter().filter(same).map(|c| &c.1).collect();
        let mine = all.iter().filter(|p| ***p == me).count();
        // A script may run this very program: only one known to print it is left to do so.
        let first = all.iter().find(|p| ***p == me || crate::whole::printed_by(p));
        mine > 0
            && (first.is_some_and(|p| **p != me)
                || crate::whole::claimed(&crate::home(), session, part, mine))
    }
}

/// Why `--all-notes` is not all there, if it is set up in part (`doctor`).
fn parts_missing(settings: &Value) -> Option<String> {
    let tokens = all_notes(settings).filter(|n| *n > 0)?;
    let have: Vec<usize> = starts(settings).into_iter().map(|c| flag_of(c, "--part").unwrap_or(1)).collect();
    let need = crate::whole::hooks(tokens);
    let gone = (1..=need).filter(|n| !have.contains(n)).count();
    (gone > 0).then(|| format!(" ({})", crate::whole::missing(gone, need)))
}

fn is_command_of_ours(handler: &Value) -> bool {
    handler.get("command").and_then(Value::as_str).is_some_and(namesake::is_our_hook)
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
    ("PreToolUse", "pre-tool"),
    ("PostToolUse", "post-tool"),
];

/// The calls the `pre-tool` hook reads (`guard::call`).
const GUARDED_TOOLS: &str = "Bash|Edit|Write|MultiEdit";

pub fn claude_specs(exe: &Path) -> Vec<HookSpec> {
    let mut s = specs(exe, CLAUDE_EVENTS);
    for h in &mut s {
        h.matcher = match h.event {
            "PreToolUse" => Some(GUARDED_TOOLS),
            "PostToolUse" => Some(crate::dialog::TOOL),
            _ => continue,
        };
        h.handler["timeout"] = json!(5);
    }
    if reads_sessions() {
        s.extend(specs(exe, &[SESSION_END]));
    }
    s
}

/// Only with `hippo-mem capture` on.
const SESSION_END: (&str, &str) = ("SessionEnd", "session-end");

/// Whether `hippo-mem capture` is on: only then does the end of a session matter.
fn reads_sessions() -> bool {
    #[cfg(test)]
    return TEST_CAPTURE.get();
    #[cfg(not(test))]
    crate::model::switch::by_file(&crate::home())
}

/// Puts the hook for the end of a session into Claude Code's settings, or takes it out (`on`), if
/// hippo's hooks are there. Whether they are.
pub fn follow_capture(on: bool) -> Result<bool> {
    let path = settings_path();
    let Some(old) = read_text(&path)? else { return Ok(false) };
    let before = parse_json(&path, Some(&old))?;
    let ours = has_our_hooks(&before);
    if !ours && has_plugin(&before) {
        // The plugin's hooks need no change.
        return Ok(true);
    }
    if on && let Some(why) = no_place(&before) {
        bail!("{}: {why}; not touching it", path.display());
    }
    if !ours {
        return Ok(false);
    }
    let after = with_session_end(before.clone(), &this_exe()?, on);
    if after != before {
        apply(&path, &Plan::Write(rewritten(Some(&old), &after)?))?;
    }
    Ok(true)
}

/// Why the hook for the end of a session has no place in these settings.
fn no_place(settings: &Value) -> Option<String> {
    let hooks = &settings["hooks"];
    if !settings.is_object() {
        return Some("holds no settings".into());
    }
    if !hooks.is_null() && !hooks.is_object() && hooks.as_array().is_none_or(|a| !a.is_empty()) {
        return Some("`hooks` is not an object".into());
    }
    wrong_event(settings, std::iter::once(SESSION_END.0))
}

/// With `capture` on: what to do if Claude Code has no hook of ours for the end of a session.
pub fn no_session_end() -> Option<String> {
    let path = settings_path();
    let mend = "`hippo-mem setup claude-code` puts it in";
    let settings = match read_text(&path).and_then(|t| parse_json(&path, t.as_deref())) {
        Ok(s) => s,
        Err(e) => return Some(format!("{e:#}")),
    };
    let there = has_our_hooks(&json!({"hooks": {SESSION_END.0: settings["hooks"][SESSION_END.0]}}))
        || !by_somebody(&settings, SESSION_END.0).is_empty();
    if there || has_plugin(&settings) {
        return None;
    }
    let why = no_place(&settings).map(|w| format!("{}: {w}; once that is put right, ", path.display()));
    Some(why.unwrap_or_default() + mend)
}

/// Settings with our hook for the end of a session, or without it. All other
/// hooks stay as `hippo-mem setup` wrote them: which of them there are depends on
/// the Claude Code it found and on the server's name.
fn with_session_end(mut settings: Value, exe: &Path, on: bool) -> Value {
    let (event, arg) = SESSION_END;
    let theirs = settings["hooks"][event].take();
    let only = if theirs.is_null() { json!({}) } else { json!({"hooks": {event: theirs}}) };
    let mut only = with_nested_hooks(only, &specs(exe, &[(event, arg)]), on);
    let groups = only["hooks"][event].take();
    settings["hooks"][event] = groups;
    if let Some(h) = settings["hooks"].as_object_mut() {
        h.retain(|_, g| !g.is_null());
    }
    settings
}

/// Claude Code's events after a call, and what of each `look` reads.
const LOOK_EVENTS: [&str; 2] = ["PostToolUse", "PostToolUseFailure"];
/// The first Claude Code with hooks that call an MCP server's tool.
const MCP_HOOKS_SINCE: (u32, u32, u32) = (2, 1, 118);

/// The second look: the server that runs already answers, no process is started.
fn look_specs(server: &str) -> Vec<HookSpec> {
    let input = |event| {
        json!({
            "event": event, "tool": "${tool_name}", "input": "${tool_input}", "error": "${error}",
            "session": "${session_id}", "agent": "${agent_id}"
        })
    };
    let handler = |event| json!({"type": "mcp_tool", "server": server, "tool": crate::look::TOOL, "timeout": 5, "input": input(event)});
    let spec = |event| HookSpec { event, matcher: Some(GUARDED_TOOLS), handler: handler(event) };
    LOOK_EVENTS.into_iter().map(spec).collect()
}

/// `2.1.358 (Claude Code)`.
fn version_of(said: &str) -> Option<(u32, u32, u32)> {
    let mut p = said.split_whitespace().next()?.split('.').map(|x| x.parse().ok());
    Some((p.next()??, p.next()??, p.next()??))
}

/// Why there are no hooks for the second look, if there can be none: the installed
/// Claude Code is older than hooks of the type `mcp_tool`, or does not say what it is.
/// What it would make of a type it does not know is not ours to try in someone's settings.
fn no_mcp_hooks() -> Option<(Status, String)> {
    let (a, b, c) = MCP_HOOKS_SINCE;
    let what = "no second look (notes that fit the file just edited, or the command that just failed)";
    let again = "run `hippo-mem setup claude-code` again";
    let asked = claude();
    match asked.as_ref().ok().and_then(|c| c.version) {
        Some(v) if v >= MCP_HOOKS_SINCE => None,
        Some((x, y, z)) => Some((
            Status::Off,
            format!("{what}: it needs Claude Code {a}.{b}.{c}, here is {x}.{y}.{z}. Update it, then {again}"),
        )),
        None => Some((
            Status::Stale,
            format!(
                "{what}: it needs Claude Code {a}.{b}.{c}, and `claude --version` could not be asked{}. In a \
                 terminal where that works, {again}",
                asked.err().flatten().map_or_else(String::new, |why| format!(": {why}"))
            ),
        )),
    }
}

fn has_look(settings: &Value) -> bool {
    LOOK_EVENTS.iter().any(|e| {
        let groups = settings["hooks"][e].as_array().into_iter().flatten();
        groups.flat_map(|g| g["hooks"].as_array().into_iter().flatten()).any(is_look)
    })
}

/// The hooks for the second look where Claude Code takes them, or why there are none.
/// Those that are there stay when its version can't be asked now.
fn looks(settings: &Value, server: &str) -> std::result::Result<Vec<HookSpec>, String> {
    match no_mcp_hooks() {
        Some((Status::Stale, _)) if has_look(settings) => Ok(look_specs(server)),
        Some((_, note)) => Err(note),
        None => Ok(look_specs(server)),
    }
}

/// What `setup` without an agent says if Claude Code gets no hooks for the second look.
pub fn no_look() -> Option<String> {
    looks(&read_config(&settings_path()), NAME).err()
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
                "name": NAME,
                "type": "command",
                "command": hook_command(exe, arg, Some("gemini")),
                "timeout": 15000
            }),
        })
        .collect()
}

/// Whether any handler under `hooks` is one of ours: `[{"hooks": [handler]}]`
/// or `[handler]` per event.
fn has_our_hooks(config: &Value) -> bool {
    let groups = config["hooks"].as_object().into_iter().flat_map(|h| h.values());
    groups
        .filter_map(Value::as_array)
        .flatten()
        .any(|g| is_ours(g) || g["hooks"].as_array().is_some_and(|hs| hs.iter().any(is_ours)))
}

/// The first of `events` under which something else than a list of hooks stands: ours has no
/// place there. `null` is as good as nothing.
fn wrong_event<'a>(config: &Value, mut events: impl Iterator<Item = &'a str>) -> Option<String> {
    let wrong = |v: &Value| !v.is_null() && !v.is_array();
    let event = events.find(|e| wrong(&config["hooks"][*e]))?;
    Some(format!("`hooks.{event}` is not a list"))
}

/// The events whose list is empty as it is.
fn empty_lists(hooks: &serde_json::Map<String, Value>) -> Vec<String> {
    hooks.iter().filter(|(_, l)| l.as_array().is_some_and(Vec::is_empty)).map(|(k, _)| k.clone()).collect()
}

/// Settings with hippo's hooks removed, then (if `add`) the given ones added.
pub fn with_nested_hooks(mut settings: Value, specs: &[HookSpec], add: bool) -> Value {
    if !add && !has_our_hooks(&settings) {
        return settings;
    }
    if !settings.is_object() {
        settings = json!({});
    }
    let hooks = settings.as_object_mut().unwrap().entry("hooks").or_insert_with(|| json!({}));
    if !hooks.is_object() {
        *hooks = json!({});
    }
    let hooks = hooks.as_object_mut().unwrap();
    let empty = empty_lists(hooks);
    for (_, groups) in hooks.iter_mut() {
        if let Some(groups) = groups.as_array_mut() {
            groups.retain_mut(|g| {
                let Some(hs) = g.get_mut("hooks").and_then(Value::as_array_mut) else { return true };
                let had = hs.len();
                hs.retain(|h| !is_ours(h));
                // An empty list that was there is not ours to take away.
                had == 0 || !hs.is_empty()
            });
        }
    }
    hooks.retain(|k, g| empty.contains(k) || g.as_array().is_none_or(|a| !a.is_empty()));
    if add {
        for s in specs {
            let mut entry = serde_json::Map::new();
            if let Some(m) = s.matcher {
                entry.insert("matcher".into(), json!(m));
            }
            entry.insert("hooks".into(), json!([s.handler]));
            let groups = hooks.entry(s.event).or_insert_with(|| json!([]));
            if groups.is_null() {
                *groups = json!([]);
            }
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
#[cfg(test)]
pub fn with_hooks(settings: Value, exe: &Path, add: bool) -> Value {
    with_nested_hooks(settings, &claude_specs(exe), add)
}

/// Cursor's `hooks.json`: `{"version": 1, "hooks": {event: [{"command": ...}]}}`.
/// Only sessionStart can add context; beforeSubmitPrompt is used to keep
/// what the user states.
pub fn with_cursor_hooks(config: Value, exe: &Path, add: bool) -> Value {
    let entry =
        |event, arg| (event, json!({"command": hook_command(exe, arg, Some("cursor")), "timeout": 15}));
    let ours = [entry("sessionStart", "session-start"), entry("beforeSubmitPrompt", "prompt")];
    with_flat_hooks(config, if add { &ours } else { &[] })
}

/// `{"version": 1, "hooks": {event: [handler]}}` (Cursor, Copilot CLI) with
/// hippo's handlers removed, then the given ones added.
fn with_flat_hooks(mut config: Value, add: &[(&str, Value)]) -> Value {
    if add.is_empty() && !has_our_hooks(&config) {
        return config;
    }
    if !config.is_object() {
        config = json!({});
    }
    let obj = config.as_object_mut().unwrap();
    let hooks = obj.entry("hooks").or_insert_with(|| json!({}));
    if !hooks.is_object() {
        *hooks = json!({});
    }
    let hooks = hooks.as_object_mut().unwrap();
    let none = empty_lists(hooks);
    for (_, list) in hooks.iter_mut() {
        if let Some(list) = list.as_array_mut() {
            list.retain(|h| !is_ours(h));
        }
    }
    hooks.retain(|k, l| none.contains(k) || l.as_array().is_none_or(|a| !a.is_empty()));
    for (event, entry) in add {
        let list = hooks.entry(*event).or_insert_with(|| json!([]));
        if list.is_null() {
            *list = json!([]);
        }
        if let Some(a) = list.as_array_mut() {
            a.push(entry.clone());
        }
    }
    let empty = hooks.is_empty();
    if empty {
        obj.remove("hooks");
        if obj.len() == 1 && obj.get("version") == Some(&json!(1)) {
            obj.remove("version");
        }
    } else if !obj.contains_key("version") {
        // Both require the schema version; keep it first, as in its docs.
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
        "#!/bin/sh\n# Written by `hippo-mem setup cline`; removed by `hippo-mem setup cline --remove`.\nexec {}\n",
        hook_command(exe, arg, Some("cline"))
    )
}

/// What hippo asks of agents that load an instructions file but cannot
/// recall on each prompt by themselves (Copilot, Zed): about 100 tokens,
/// read once per session.
const RULES: &str = "hippo-mem is the user's memory across sessions (MCP server \"hippo-mem\"). Before \
answering anything that may depend on the user, this project or earlier sessions, or asking something \
they may have said before, call `recall`. Save what a later session would need (a preference, a \
convention, a decision and why, a hard-won fix) with `remember`, one self-contained sentence; for a \
temporary instruction (\"for now…\") pass `expires: \"session\"`.";

/// `RULES` for our server under the name it has in this agent.
fn rules(server: &str) -> String {
    RULES.replacen("\"hippo-mem\"", &format!("\"{server}\""), 1)
}

/// As written since the first version: a changed marker would leave the old block.
const BLOCK_START: &str = "<!-- hippo:start (written by `hippo setup`; edit outside this block) -->";
const BLOCK_END: &str = "<!-- hippo:end -->";

/// Markdown `text` with hippo's block taken out, then (if `add`) `block`
/// appended. Whatever else is in the file stays as it is.
pub fn with_block(text: &str, block: &str, add: bool) -> String {
    let nl = if text.contains("\r\n") { "\r\n" } else { "\n" };
    let mut out = text.to_string();
    // Another tool's block may end with the same marker: ours is the first
    // one after our start.
    if let Some(a) = out.find(BLOCK_START)
        && let Some(b) = out[a..].find(BLOCK_END)
    {
        let mut end = a + b + BLOCK_END.len();
        if out[end..].starts_with(nl) {
            end += nl.len();
        }
        let start = if out[..a].ends_with(&nl.repeat(2)) { a - nl.len() } else { a };
        out.replace_range(start..end, "");
    }
    if add {
        if !out.is_empty() && !out.ends_with('\n') {
            out.push_str(nl);
        }
        if !out.is_empty() {
            out.push_str(nl);
        }
        out.push_str(&[BLOCK_START, &block.replace('\n', nl), BLOCK_END, ""].join(nl));
    }
    out
}

/// GitHub Copilot CLI loads every `*.json` in `~/.copilot/hooks/`. Ours was
/// `hippo.json` up to 0.12.0; another tool writes a file of that name, so
/// ours is `hippo-mcp.json` and both can be there. Only sessionStart output reaches the model;
/// userPromptSubmitted is used to keep what the user states.
pub fn with_copilot_hooks(config: Value, exe: &Path, add: bool) -> Value {
    let h = |event, arg| {
        let command = hook_command(exe, arg, Some("copilot"));
        (event, json!({"type": "command", "command": command, "timeoutSec": 15}))
    };
    let ours = [h("sessionStart", "session-start"), h("userPromptSubmitted", "prompt")];
    with_flat_hooks(config, if add { &ours } else { &[] })
}

/// Claude Code's own record of a user-scope MCP server: None if there is
/// none, otherwise whether it is ours. It is in `.claude.json`; without that
/// file and if `ask`, `claude mcp get` is asked.
fn claude_server(name: &str, ask: bool) -> Option<bool> {
    let file = claude_json();
    if file.exists() {
        return read_config(&file)["mcpServers"].get(name).map(namesake::is_our_server_json);
    }
    if !ask {
        return None;
    }
    let out =
        run_claude(&["mcp".into(), "get".into(), name.into()], ANSWER).ok().filter(|o| o.status.success())?;
    let text = String::from_utf8_lossy(&out.stdout).to_string();
    let field = |k: &str| text.lines().find_map(|l| l.trim().strip_prefix(k)).map(str::trim);
    let command = field("Command:")?;
    let args: Vec<&str> = field("Args:").unwrap_or_default().split_whitespace().collect();
    Some(namesake::is_our_server(Some(command), &args))
}

/// What `hippo-mem doctor` says about another tool called `hippo`: on PATH, and
/// its hooks in the agents' configs. Empty when there is none.
pub fn namesake_status() -> Vec<(bool, String)> {
    let Ok(exe) = this_exe() else { return Vec::new() };
    let mut out = Vec::new();
    let found = namesake::on_path(&exe);
    for o in &found {
        let p = o.path.display();
        out.push((
            true,
            if o.script {
                format!("PATH: another tool called `hippo` is there: {p}. It does not get in the way: this one is `hippo-mem`")
            } else {
                format!(
                    "PATH: another `hippo` binary is there: {p}. If it is this tool from before it was called \
                     hippo-mem, delete it once `hippo-mem setup` has run for each of your agents"
                )
            },
        ));
    }
    // Its hooks say `hippo …` with no path: they work only if it comes first.
    let theirs_first = found.first().is_some_and(|o| o.first && o.script);
    let mut files = vec![settings_path()];
    for a in AGENTS {
        files.extend(a.parts(&exe).into_iter().map(|p| p.path));
    }
    files.sort();
    files.dedup();
    for f in files {
        let (_, hooks) = others_in(&f);
        let Some(c) = hooks.first() else { continue };
        let short: String = c.chars().take(40).collect();
        let advice = if theirs_first {
            "they run that tool, and both add to the agent's context".to_string()
        } else {
            "`hippo` on PATH is not that tool, so they fail (without blocking you). To use both, delete the \
             old `hippo` of this tool, or put that tool's folder before it on PATH; otherwise remove those \
             hooks with that tool's own uninstall command, or by hand"
                .to_string()
        };
        out.push((theirs_first, format!("{} has another tool's hooks (`{short}`…): {advice}", f.display())));
    }
    out
}

/// What `hippo-mem doctor` reports about the Claude Code integration.
pub fn claude_code_status() -> Vec<(Status, String)> {
    let mut out = Vec::new();
    let path = settings_path();
    let settings = read_config(&path);
    if settings.is_null() && path.exists() {
        out.push((Status::Stale, format!("Claude Code hooks: {} is not valid JSON", path.display())));
    }
    if has_plugin(&settings) && !has_our_hooks(&settings) {
        out.push((Status::Ok, "hooks and MCP server: from the hippo-mem plugin (`/plugin`)".into()));
        return out;
    }
    let ours = !our_servers(true).is_empty();
    // Someone who does not use it has nothing to mend.
    if out.is_empty() && !has_our_hooks(&settings) && !ours {
        if claude_here() {
            out.push((Status::Off, "Claude Code: not set up (`hippo-mem setup claude-code`)".into()));
        }
        out.extend(record_broken().map(|why| (Status::Stale, format!("Claude Code: {why}"))));
        return out;
    }
    let status = |ok: bool| if ok { Status::Ok } else { Status::Stale };
    let exe = this_exe().ok().map(|e| shell_path(&e));
    for &(event, arg) in CLAUDE_EVENTS.iter().chain(reads_sessions().then_some(&SESSION_END)) {
        let cmds: Vec<String> = settings["hooks"][event]
            .as_array()
            .into_iter()
            .flatten()
            .flat_map(|g| g["hooks"].as_array().into_iter().flatten())
            .filter(|h| is_ours(h))
            .filter_map(|h| h["command"].as_str().map(str::to_string))
            .collect();
        let theirs = by_somebody(&settings, event);
        match cmds.first() {
            None if !theirs.is_empty() => {
                let c = crate::secrets::redact(theirs[0]).0;
                out.push((
                    Status::Ok,
                    format!("{event} hook: {} (not written by setup)", crate::shell::seen(&c)),
                ));
            }
            None => out.push((
                Status::Stale,
                match wrong_event(&settings, std::iter::once(event)) {
                    Some(why) => format!("{event} hook: not installed: {}: {why}", path.display()),
                    None => format!("{event} hook: not installed (run `hippo-mem setup claude-code`)"),
                },
            )),
            Some(c) => {
                let current = exe.as_ref().is_some_and(|e| c.starts_with(&format!("{e}{MARK}")));
                let mut note = if current {
                    String::new()
                } else {
                    " (names another binary; run `hippo-mem setup claude-code`)".into()
                };
                let bare = c
                    .rsplit_once(' ')
                    .filter(|(_, last)| first_word(last).is_some())
                    .map_or(c.as_str(), |x| x.0);
                let mut right = bare.ends_with(arg);
                if event == "SessionStart" && flag_of(c, "--all-notes").is_some() {
                    let missing = parts_missing(&settings);
                    right = c.contains(&format!("{MARK}{arg} --all-notes ")) && missing.is_none();
                    note.push_str(&missing.unwrap_or_default());
                }
                out.push((status(current && right), format!("{event} hook: {c}{note}")));
            }
        }
    }
    if has_look(&settings) {
        out.push((Status::Ok, format!("second look: {} ask the running server", LOOK_EVENTS.join(" and "))));
    } else {
        out.push(no_mcp_hooks().unwrap_or_else(|| {
            let what = LOOK_EVENTS.join(" and ");
            (Status::Stale, format!("second look: {what} not installed (run `hippo-mem setup claude-code`)"))
        }));
    }
    let registered = "MCP server: registered in Claude Code";
    let missing = "MCP server: not registered (run `hippo-mem setup claude-code`)";
    let recorded = |n: &str| claude_server(n, false) == Some(true);
    let other = other_name(&|n| claude_server(n, false));
    out.push(match run_claude(&["mcp".into(), "get".into(), NAME.into()], ANSWER) {
        Ok(o) if o.status.success() && claude_server(NAME, true) != Some(false) => {
            (Status::Ok, registered.into())
        }
        // Without `claude`, its own record.
        Err(_) if recorded(NAME) => (Status::Ok, registered.into()),
        // `hippo-mem` is another server there: ours has a number.
        _ if other.is_some() => (Status::Ok, format!("{registered} as `{}`", other.unwrap_or_default())),
        _ if our_servers(false).iter().any(|n| !namesake::is_new_name(n)) => {
            (Status::Stale, format!("{registered} under its old name (run `hippo-mem setup claude-code`)"))
        }
        _ if record_broken().is_some() => {
            (Status::Stale, format!("MCP server: {}, could not check", record_broken().unwrap_or_default()))
        }
        Ok(_) => (Status::Stale, missing.into()),
        Err(_) if claude_json().exists() => (Status::Stale, missing.into()),
        Err(e) => (Status::Stale, format!("MCP server: {e}, could not check")),
    });
    let programs = server_programs(&settings);
    // Registered, but not well.
    if programs.iter().any(|p| !p.1.contains(" only: ")) && matches!(out.last(), Some((Status::Ok, _))) {
        out.pop();
    }
    out.extend(programs);
    out
}

/// What is wrong with the programs that Claude Code's servers of ours run: those of the user,
/// and those for this folder only.
fn server_programs(settings: &Value) -> Vec<(Status, String)> {
    let record = read_config(&claude_json());
    let mut out = Vec::new();
    let how = format!("{} setup claude-code", crate::onboard::command_name());
    let ours = |v: &Value| -> Vec<(String, Value)> {
        let all = v.as_object().into_iter().flatten();
        let all = all.filter(|(n, e)| ours_by_name(n) && namesake::is_our_server_json(e));
        all.map(|(n, e)| (n.clone(), e.clone())).collect()
    };
    let hooks = CLAUDE_EVENTS.iter().find_map(|(event, _)| {
        let groups = settings["hooks"][event].as_array().into_iter().flatten();
        let mut all = groups.flat_map(|g| g["hooks"].as_array().into_iter().flatten());
        all.find(|h| is_command_of_ours(h))?["command"].as_str().and_then(program)
    });
    for (n, e) in ours(&record["mcpServers"]) {
        let said = crate::shell::seen(server_program(&e));
        match place(&e) {
            Place::Gone => out.push((
                Status::Broken,
                format!("MCP server `{n}`: its program is gone ({said}), so recall, remember and the second look do not work. To mend it: {how}"),
            )),
            Place::NotOnPath => out.push((
                Status::Stale,
                format!("MCP server `{n}`: `{said}` is not on PATH here. To give it this program: {how}"),
            )),
            Place::At(p) if hooks.as_ref().is_some_and(|h| h.is_absolute() && *h != p) => out.push((
                Status::Stale,
                format!(
                    "MCP server `{n}`: it runs {said}, the hooks run {}. To have both run this program: {how}",
                    hooks.as_deref().unwrap_or(Path::new("")).display()
                ),
            )),
            _ => {}
        }
    }
    let here = std::env::current_dir().unwrap_or_default();
    for dir in here.ancestors().map(|d| d.display().to_string()) {
        for (n, e) in ours(&record["projects"][&dir]["mcpServers"]) {
            if place(&e) == Place::Gone {
                let said = crate::shell::seen(server_program(&e));
                out.push((Status::Broken, format!(
                    "MCP server `{n}` for {dir} only: its program is gone ({said}). To take it out, in that folder: claude mcp remove --scope local {n}"
                )));
            }
        }
    }
    out
}

/// The name with a number ours has where `hippo-mem` is not ours.
fn other_name(owner: &dyn Fn(&str) -> Option<bool>) -> Option<String> {
    let name = server_name(owner);
    (name != NAME && owner(&name) == Some(true)).then_some(name)
}

/// What is wrong with Claude Code's own record, if it can't be read.
fn record_broken() -> Option<String> {
    let file = claude_json();
    let why = match read_text(&file) {
        Ok(None) => return None,
        Ok(Some(t)) if t.trim().is_empty() => "is empty",
        Ok(Some(t)) => match jsonc::parse(&t) {
            Ok(v) => wrong_kind(&v)?,
            Err(_) => "is not valid JSON",
        },
        Err(_) => "can't be read",
    };
    Some(format!("{} {why}", file.display()))
}

/// What is wrong with a record that is JSON, but not of Claude Code's form.
fn wrong_kind(record: &Value) -> Option<&'static str> {
    let servers = record.get("mcpServers");
    match record.is_object() {
        false => Some("holds no settings"),
        true if servers.is_none_or(|s| s.is_object() || s.is_null()) => None,
        true => Some("holds something else than servers under `mcpServers`"),
    }
}

/// The same in full. What `claude` would make of such a file is not ours to try; one that is empty
/// or no JSON, it names itself.
fn record_of_wrong_kind() -> Option<String> {
    let record = read_config(&claude_json());
    record_broken().filter(|_| !record.is_null() && wrong_kind(&record).is_some())
}

/// The servers of the user in Claude Code's own record. Null: none, or none to read.
fn recorded() -> Value {
    read_config(&claude_json()).get("mcpServers").cloned().unwrap_or_default()
}

/// Whether Claude Code's own record names us and can't be read. Of one that is JSON, only what
/// stands where servers belong counts: a project's path may have our name in it too.
fn record_unreadable() -> bool {
    if record_broken().is_none() {
        return false;
    }
    let record = read_config(&claude_json());
    if record.is_null() {
        return names_us(&claude_json());
    }
    if !record.is_object() {
        return holds_us(&record);
    }
    let projects = record["projects"].as_object().into_iter().flat_map(|p| p.values());
    projects.chain([&record]).any(|p| holds_us(&p["mcpServers"]))
}

/// Whether a server of ours is anywhere in `v`, whatever form that has.
fn holds_us(v: &Value) -> bool {
    let runs = |e: &Value| namesake::is_our_server_json(e) || namesake::runs_us(e) != namesake::Runs::No;
    match v {
        Value::Array(a) => a.iter().any(holds_us),
        Value::Object(o) => {
            let named = |n: &str| ours_by_name(n) && n != OLD_NAME;
            runs(v)
                || v["name"].as_str().is_some_and(named)
                || o.iter().any(|(k, e)| named(k) || (e.is_object() || e.is_array()) && holds_us(e))
        }
        Value::String(s) => runs(&json!({"command": s})),
        _ => false,
    }
}

/// The servers of Claude Code's record that have a name of ours or run hippo-mem, and that
/// setup did not write: each with the command that removes it. Without a record and if
/// `ask`, `claude` is asked for our name.
pub fn not_by_setup(ask: bool) -> Vec<String> {
    let record = read_config(&claude_json());
    let other = |n: &str, e: &Value| {
        let ours = namesake::is_our_server_json(e);
        // Another tool calls its server `hippo`.
        !(ours && ours_by_name(n))
            && (ours || namesake::runs_us(e) != namesake::Runs::No || ours_by_name(n) && n != OLD_NAME)
    };
    let say = |n: &str, e: &Value, scope: &str, at: &str| {
        if !ours_by_name(n) && namesake::runs_us(e) == namesake::Runs::Maybe {
            return format!(
                "an entry called `{}`{at} mentions hippo-mem, look at it yourself",
                crate::shell::seen(n)
            );
        }
        let how = shell_path(Path::new(&crate::shell::seen(n)));
        format!(
            "an entry called `{}` is there{at}, not written by setup; to remove it: claude mcp remove --scope {scope} {how}",
            crate::shell::seen(n)
        )
    };
    let mut out: Vec<String> = record["mcpServers"]
        .as_object()
        .into_iter()
        .flatten()
        .filter(|(n, e)| other(n, e))
        .map(|(n, e)| say(n, e, "user", ""))
        .collect();
    if ask && !claude_json().exists() && claude_server(NAME, true) == Some(false) {
        out.push(say(NAME, &Value::Null, "user", ""));
    }
    for (dir, p) in record["projects"].as_object().into_iter().flatten() {
        let at = format!(" for {} only", crate::shell::seen(dir));
        let servers = p["mcpServers"].as_object().into_iter().flatten();
        let named = servers.filter(|(n, e)| other(n, e) || namesake::is_our_server_json(e));
        out.extend(named.map(|(n, e)| say(n, e, "local", &at) + " (in that folder)"));
    }
    out
}

/// Every name under which Claude Code has our server, those up to 0.25
/// included. Without its record and if `ask`, `claude` is asked for the usual ones.
fn our_servers(ask: bool) -> Vec<String> {
    let file = claude_json();
    if file.exists() {
        let config = read_config(&file);
        let servers = config["mcpServers"].as_object().into_iter().flatten();
        return servers
            .filter(|(n, e)| namesake::is_our_name(n) && namesake::is_our_server_json(e))
            .map(|(n, _)| n.clone())
            .collect();
    }
    let usual = [NAME, OLD_NAME, OLD_OTHER_NAME].into_iter().filter(|_| ask);
    usual.filter(|n| claude_server(n, true) == Some(true)).map(String::from).collect()
}

/// Whether Claude Code is used on this computer.
pub fn claude_here() -> bool {
    claude_dir().exists() || claude_json().exists() || !matches!(claude(), Err(None))
}

pub fn claude_code(o: Options, download: impl FnOnce() -> Result<()>) -> Result<()> {
    let exe = this_exe()?;
    let path = settings_path();
    // Which name ours has or gets, and whether there is one to remove.
    let owner = |n: &str| claude_server(n, !o.dry_run);
    let theirs = owner(OLD_NAME) == Some(false);
    let name = server_name(owner);
    let old: Vec<String> = our_servers(!o.dry_run).into_iter().filter(|n| *n != name).collect();
    let add = !o.remove && !o.no_hooks;
    let mut specs = claude_specs(&exe);
    let before = read_config(&path);
    let most = crate::whole::MOST;
    if let Some(n) = o.all_notes.filter(|n| *n > most && !o.remove) {
        println!("    --all-notes {n}: {most} tokens are the most; set to {most}");
    }
    if o.no_hooks {
        for flag in for_claude(o.all_notes, o.first_note, o.newest) {
            println!("    {flag} needs the hooks: with --no-hooks nothing of it is set up");
        }
    }
    // `setup` without an agent has said it with what it is going to do.
    if let Some(l) = default_told(o.all_notes, &before).filter(|_| add && !o.many) {
        println!("    {l}");
    }
    let limit = budget_for(o.all_notes, &before);
    let newest = o.newest.unwrap_or_else(|| newest_notes(&before));
    give_all(&mut specs, &exe, limit, newest);
    if add && newest && (o.newest.is_some() || o.all_notes == Some(0)) && !o.many {
        println!("    {}", newest_told(limit));
    }
    ask_server(&mut specs, &exe, o.first_note.unwrap_or_else(|| first_note(&read_config(&path))));
    if add && o.first_note == Some(true) {
        println!("    {}", first_note_told());
    }
    // Taking them out, as they are set up: to tell whether anything else changed since.
    if !add {
        specs.retain(|s| s.event != SESSION_END.0);
        if !before["hooks"][SESSION_END.0].is_null() {
            specs.extend(self::specs(&exe, &[SESSION_END]));
        }
        if has_look(&before) {
            specs.extend(look_specs(&name));
        }
    }
    let mut no_look = None;
    if add {
        match looks(&read_config(&path), &name) {
            Ok(l) => specs.extend(l),
            Err(why) => no_look = (!o.many).then_some(why),
        }
    }
    let hooks = claude_hooks(&path, specs);
    let settings = || match plan(&path, &[&hooks], add, add) {
        // Claude Code's own file stays where it is.
        Ok(Plan::Delete) => Ok(Plan::Write("{}\n".into())),
        // Not there, or not to be read, and nothing says that ours is in it.
        Err(_) if o.remove && !names_us(&path) => Ok(Plan::Unchanged),
        p => p.map_err(|e| anyhow::anyhow!("{}", by_hand(&path, &e, &[&hooks], add, add))),
    };
    let planned = settings();
    let still_there = || claude_server(&name, false) == Some(true) || record_unreadable();
    let nothing_of_ours = o.remove
        && ((theirs || !old.is_empty()) && owner(&name).is_none()
            || read_config(&claude_json()).is_object() && !still_there());
    let moved = if o.remove { None } else { elsewhere(&name, &exe) };
    // What somebody added to it (`env`) comes along, also from an earlier name.
    let wanted = {
        let record = read_config(&claude_json());
        let of = |n: &str| record["mcpServers"].get(n).filter(|e| namesake::is_our_server_json(e));
        let from = of(&name).or_else(|| old.iter().find_map(|n| of(n)));
        for_us(from.unwrap_or(&json!({"type": "stdio", "args": ["serve"], "env": {}})), &exe)
    };
    let mcp_args = |verb: &str| -> Vec<String> {
        match verb {
            "add" => add_args(&name, &wanted),
            _ => ["mcp", "remove", "--scope", "user", &name].into_iter().map(String::from).collect(),
        }
    };
    let remove_old = |n: &str| ["mcp", "remove", "--scope", "user", n].map(String::from);
    let (verb, done) = if o.remove { ("remove", "removed") } else { ("add", "added") };
    let others = if o.remove { not_by_setup(!o.dry_run) } else { vec![] };
    if theirs {
        let ours = if o.remove { String::new() } else { format!("; ours goes in as `{name}`") };
        println!(
            "    Claude Code's MCP server called `hippo` is another tool's (or one you added); left as it is{ours}"
        );
    }
    say_others(&path, o.remove);
    if add {
        let settings = read_config(&path);
        for (event, _) in CLAUDE_EVENTS {
            for c in by_somebody(&settings, event) {
                let c = crate::secrets::redact(c).0;
                println!(
                    "    a {event} hook that setup did not write runs hippo-mem too, and stays beside ours: {}",
                    crate::shell::seen(&c)
                );
            }
        }
    }

    if o.dry_run {
        if let Some(was) = &moved {
            println!(
                "would move the MCP server `{name}` from {} to {} (claude mcp remove, then {})",
                server_program(was),
                exe.display(),
                if is_plain(&wanted) { "add" } else { "add-json" }
            );
        } else if let Some(why) = record_broken().filter(|_| !o.remove) {
            println!("MCP server: {why}; it is to be put right first");
        } else if !nothing_of_ours {
            println!("would run: claude {}", mcp_args(verb).join(" "));
        }
        for n in &old {
            println!("would run: claude {}", remove_old(n).join(" "));
        }
        others.iter().for_each(|l| println!("MCP server: {l}"));
        match planned? {
            Plan::Write(s) => println!("would write {}:\n{s}", path.display()),
            _ => println!("{}", unchanged(&path)),
        }
        if let Some(why) = no_look {
            println!("{why}");
        }
        return Ok(());
    }

    let models = !o.remove && !o.many;
    if models {
        println!("1/3 models: checking{}", first_run());
        download()?;
    }
    let step = if models { "2/3" } else { "1/2" };
    let wrong = record_of_wrong_kind().filter(|_| !o.remove);
    let ran = match nothing_of_ours || moved.is_some() || wrong.is_some() {
        true => None,
        false => Some(run_claude(&mcp_args(verb), CHANGE)),
    };
    let undone = if o.remove { "removed" } else { "registered" };
    let by_yourself = || match o.remove {
        true => format!("claude {}", mcp_args(verb).iter().map(|w| word(w)).collect::<Vec<_>>().join(" ")),
        false => add_by_hand(&name, &wanted),
    };
    // What is left for the user to run, when `claude` could not be.
    let mut left = Vec::new();
    let none = |but: String| match others.is_empty() {
        true => println!("{step} MCP server: {}", if but.is_empty() { "was not registered" } else { &but }),
        false => println!("{step} MCP server: none that setup wrote"),
    };
    // An earlier one of ours is in the record: then the new one is too, or was not added.
    let seen = || {
        let servers = recorded();
        claude_registered(&name, &exe)
            || record_broken().is_none() && old.iter().all(|n| servers[n].is_null())
    };
    match ran {
        None if wrong.is_some() => {
            println!("{step} MCP server: NOT registered: {}", wrong.unwrap_or_default());
            say_mend();
            left.push(format!("{} setup claude-code", crate::onboard::command_name()));
        }
        None if moved.is_some() => {
            let was = moved.unwrap_or_default();
            match move_server(&name, &was, &exe) {
                Ok(note) => {
                    println!(
                        "{step} MCP server: moved from {} to {}; the rest of the entry stays",
                        server_program(&was),
                        exe.display()
                    );
                    note.iter().for_each(|n| println!("    {n}"));
                }
                Err(why) => {
                    println!("{step} MCP server: NOT moved to {}: {why}", exe.display());
                    if claude_server(&name, false).is_some() {
                        left.push(format!("claude {}", remove_old(&name).join(" ")));
                    }
                    left.push(by_yourself());
                    match record_broken() {
                        None => println!("    `hippo-mem setup claude-code` once more tries the same again"),
                        Some(_) => say_mend(),
                    }
                    if left.len() > 1 && left[1].contains(" from `") {
                        println!(
                            "    By hand: copy the values of `env` first, the first command below deletes them"
                        );
                    }
                }
            }
        }
        None => none(String::new()),
        Some(Ok(out)) if out.status.success() && (o.remove || seen()) => {
            println!("{step} MCP server: {done} at user scope")
        }
        Some(Ok(out)) => {
            let msg =
                String::from_utf8_lossy(&out.stderr).to_string() + &String::from_utf8_lossy(&out.stdout);
            if msg.contains("already exists") {
                println!("{step} MCP server: already registered");
            } else if !o.remove && claude_registered(&name, &exe) {
                println!("{step} MCP server: {done} at user scope");
            } else {
                let exe = claude().map(|c| c.exe.display().to_string()).unwrap_or_default();
                let said = one_line(&msg);
                match record_broken() {
                    Some(why) if o.remove && !still_there() => println!(
                        "{step} MCP server: could not be asked ({exe}: {said}); {why}; hippo-mem is not named in it"
                    ),
                    _ if o.remove && !still_there() => {
                        none(format!("not registered any more ({exe}: {said})"))
                    }
                    why => {
                        let why = why.map_or_else(String::new, |w| format!("; {w}"));
                        println!("{step} MCP server: NOT {undone}, {exe} failed: {said}{why}");
                        left.push(by_yourself());
                    }
                }
            }
        }
        // Without `claude`, its own record still says whether anything is to be done.
        Some(Err(e)) if o.remove && !still_there() => match record_broken() {
            Some(why) => {
                println!("{step} MCP server: could not be asked ({e}); {why}; hippo-mem is not named in it")
            }
            None => none(String::new()),
        },
        Some(Err(_)) if !o.remove && claude_registered(&name, &exe) => {
            println!("{step} MCP server: already registered")
        }
        Some(Err(e)) if e.kind() == ErrorKind::TimedOut => {
            println!("{step} MCP server: perhaps not {undone}, {e}");
            println!(
                "    `claude mcp list` says whether `{name}` is there; if that is as it should be, all is done"
            );
            left.push(by_yourself());
        }
        Some(Err(e)) => {
            let why = record_broken().map_or_else(String::new, |w| format!("; {w}"));
            println!("{step} MCP server: NOT {undone}, {e}{why}");
            left.push(by_yourself());
        }
    }
    // `uninstall` names them at its end.
    if !o.many {
        others.iter().for_each(|l| println!("    {l}"));
    }
    // After ours is there under the new name: a failure above leaves the old
    // one working.
    // Not while ours is not there under its name.
    let there = left.is_empty() || o.remove;
    for n in old.iter().filter(|_| there) {
        let ran = run_claude(&remove_old(n), CHANGE);
        let gone = match record_broken() {
            None if claude_json().exists() => recorded()[n].is_null(),
            // Without a record, `claude` is believed.
            None => ran.is_ok_and(|out| out.status.success()),
            Some(_) => false,
        };
        match gone {
            true => println!("    removed the server's old name, `{n}`"),
            false => {
                let why = record_broken().map_or_else(String::new, |w| format!(": {w}"));
                println!("    could not remove the server's old name, `{n}`{why}");
                left.push(format!("claude {}", remove_old(n).join(" ")));
            }
        }
    }
    // Read again: the download can take minutes, and Claude Code writes to
    // this file too (a permission granted meanwhile).
    let step = if models { "3/3" } else { "2/2" };
    let write = |p: Plan| match apply(&path, &p) {
        Ok(()) => Ok(p),
        Err(e) => Err(anyhow::anyhow!("{}", by_hand(&path, &e, &[&hooks], add, add))),
    };
    let broken = match settings().and_then(write) {
        Ok(Plan::Unchanged) => {
            println!("{step} hooks: {}", unchanged(&path));
            None
        }
        Ok(_) => {
            let what = if o.remove { "removed from" } else { "added to" };
            println!("{step} hooks: {what} {}", path.display());
            None
        }
        Err(e) => {
            println!("{step} hooks: NOT {done}, see below");
            Some(e)
        }
    };
    if let Some(why) = no_look {
        println!("    {why}");
    }
    if !left.is_empty() {
        let then = if o.remove { "" } else { ", then start a new session" };
        println!("\nOne step is left. Run this where `claude` is found{then}:\n    {}", left.join("\n    "));
        let too = broken.map_or_else(String::new, |e| format!("\n{e:#}"));
        if o.remove {
            let record = claude_json().display().to_string();
            println!(
                "Or, with Claude Code closed, take that entry out of \"mcpServers\" in {record} yourself."
            );
            bail!("{record}: the MCP server is still to be removed ({}){too}", left.join("; "));
        }
        bail!("Claude Code is not finished: its MCP server is still to be {done}{too}");
    }
    if let Some(e) = broken {
        return Err(e);
    }
    if !o.remove {
        let next =
            "Start a new Claude Code session; hippo now recalls on every prompt and keeps what you tell it.";
        if o.many { println!("    next: {next}") } else { println!("\nDone. {next}") }
    }
    Ok(())
}

/// Our hooks in Claude Code's settings.
fn claude_hooks(path: &Path, specs: Vec<HookSpec>) -> Part {
    let edit = Edit::Json(Box::new(move |v, add| with_nested_hooks(v, &specs, add)));
    Part { label: "hooks", path: path.to_path_buf(), edit }
}

/// Claude Code's own record is broken: what to do first.
fn say_mend() {
    println!("    Put that file right first, then run `hippo-mem setup claude-code` again");
    let copies = claude_json().with_file_name("backups");
    if copies.is_dir() {
        println!("    Claude Code keeps copies of it in {}", copies.display());
    }
}

/// `s` as one word of a shell command.
fn word(s: &str) -> String {
    if s.contains([' ', '\'', '"']) || (cfg!(windows) && s.contains('\\')) {
        shell_path(Path::new(s))
    } else {
        s.to_string()
    }
}

/// Whether Claude Code's own record already runs this binary as `name`.
fn claude_registered(name: &str, exe: &Path) -> bool {
    let entry = &read_config(&claude_json())["mcpServers"][name];
    namesake::is_our_server_json(entry) && place(entry).is(exe)
}

/// Where the program of a server entry is.
#[derive(Debug, PartialEq)]
enum Place {
    /// Links followed.
    At(PathBuf),
    Gone,
    /// A name that PATH here does not find.
    NotOnPath,
    /// It holds a variable, or is a path from some folder.
    Unknown,
}

impl Place {
    fn is(&self, exe: &Path) -> bool {
        matches!(self, Place::At(p) if p == exe) || *self == Place::Unknown
    }
}

/// The program of a server entry as it is written there.
fn server_program(entry: &Value) -> &str {
    entry["command"].as_str().or_else(|| entry["command"][0].as_str()).unwrap_or_default()
}

fn place(entry: &Value) -> Place {
    let said = server_program(entry);
    let there = |p: PathBuf| {
        let p = dunce::canonicalize(&p).or_else(|_| dunce::canonicalize(p.with_extension("exe"))).ok()?;
        p.is_file().then_some(p)
    };
    if said.is_empty() || said.contains(['$', '%']) {
        return Place::Unknown;
    }
    if !said.contains(['/', '\\']) {
        let path = std::env::var_os("PATH").unwrap_or_default();
        return std::env::split_paths(&path)
            .find_map(|d| there(d.join(said)))
            .map_or(Place::NotOnPath, Place::At);
    }
    let p = PathBuf::from(said);
    if p.is_relative() && !said.starts_with('~') {
        return Place::Unknown;
    }
    there(p).map_or(Place::Gone, Place::At)
}

/// Our entry in Claude Code's record as `name`, if it runs another program than `exe`.
fn elsewhere(name: &str, exe: &Path) -> Option<Value> {
    let entry = recorded().get(name).cloned().unwrap_or_default();
    (namesake::is_our_server_json(&entry) && !place(&entry).is(exe)).then_some(entry)
}

/// Whether an entry holds nothing but what `claude mcp add` writes for us.
fn is_plain(entry: &Value) -> bool {
    let none = |v: &Value| v.is_null() || v.as_object().is_some_and(|m| m.is_empty());
    entry.as_object().is_none_or(|m| {
        m.iter().all(|(k, v)| match k.as_str() {
            "type" => v == "stdio",
            "command" => true,
            "args" => *v == json!(["serve"]),
            "env" => none(v),
            _ => false,
        })
    })
}

/// `entry` for this program, with all else that is in it.
fn for_us(entry: &Value, exe: &Path) -> Value {
    let mut e = entry.clone();
    e["command"] = json!(exe.display().to_string());
    e
}

/// What `claude` is told to add `entry` as `name`.
fn add_args(name: &str, entry: &Value) -> Vec<String> {
    let mut out: Vec<String> = if is_plain(entry) {
        ["mcp", "add", "--transport", "stdio", "--scope", "user", name, "--"].map(String::from).into()
    } else {
        ["mcp", "add-json", "--scope", "user", name].map(String::from).into()
    };
    match is_plain(entry) {
        true => out.extend([server_program(entry).to_string(), "serve".into()]),
        false => out.push(entry.to_string()),
    }
    out
}

/// The same for a person to run. What `env` holds can be secret and is not printed, but the entry
/// of ours that has it is named.
fn add_by_hand(name: &str, entry: &Value) -> String {
    let mut e = entry.clone();
    let servers = recorded();
    let has = |n: &&String| servers[n.as_str()]["env"] == entry["env"];
    let names = servers.as_object().into_iter().flat_map(|m| m.keys());
    let mut ours = names.filter(|n| ours_by_name(n)).filter(has);
    let from = ours.clone().find(|n| *n == name).or_else(|| ours.next()).map_or(name, |n| n.as_str());
    for (k, v) in e["env"].as_object_mut().into_iter().flatten() {
        if *v != "" {
            // Nobody is sent to a file that is broken.
            *v = json!(match servers.is_object() {
                true => format!("<{k} from `{from}` in {}>", claude_json().display()),
                false => format!("<{k}>"),
            });
        }
    }
    let words = add_args(name, &e);
    let json = !is_plain(&e);
    let last = words.len() - 1;
    let quoted = |(i, w): (usize, &String)| match json && i == last {
        true => format!("'{}'", w.replace('\'', r"'\''")),
        false => word(w),
    };
    format!("claude {}", words.iter().enumerate().map(quoted).collect::<Vec<_>>().join(" "))
}

/// Our entry `name` gets this program in place of another, by `claude`, which has no word for
/// that: it is taken out and added anew. Meanwhile, and if anything fails, one of ours is there: a
/// spare one under the next free name, or the old one again. What was done says the record alone:
/// `claude` can do its work and then hang or fail. Err: why, and how it is now.
fn move_server(name: &str, old: &Value, exe: &Path) -> std::result::Result<Option<String>, String> {
    let new = for_us(old, exe);
    let record = recorded;
    let is = |r: &Value, n: &str, e: &Value| {
        let env = |v: &Value| v["env"].as_object().cloned().unwrap_or_default();
        r[n]["command"] == e["command"] && r[n]["args"] == e["args"] && env(&r[n]) == env(e)
    };
    let run = |args: Vec<String>, done: &dyn Fn(&Value) -> bool| -> std::result::Result<(), String> {
        let ran = run_claude(&args, CHANGE);
        if record_broken().is_none() && done(&record()) {
            return Ok(());
        }
        let out = ran.map_err(|e| e.to_string())?;
        let said = String::from_utf8_lossy(&out.stderr).to_string() + &String::from_utf8_lossy(&out.stdout);
        Err(format!("`claude mcp {}` failed: {}", args[1], one_line(&said)))
    };
    let add = |n: &str, e: &Value| run(add_args(n, e), &|r| is(r, n, e));
    let remove = |n: &str| {
        let args = ["mcp", "remove", "--scope", "user", n].map(String::from);
        run(args.into(), &|r| r.is_object() && r[n].is_null())
    };
    let taken = record();
    let spare =
        (2..).map(|i| format!("{NAME}-{i}")).find(|n| n != name && taken[n].is_null()).unwrap_or_default();
    // How it is after a failure. The spare one goes only if `name` is seen to be right.
    let after = |why: String| {
        if let Some(broken) = record_broken() {
            return format!("{why}. {broken}, so nobody can say whether hippo-mem is still in it");
        }
        let now = record();
        let right = is(&now, name, old) || is(&now, name, &new);
        if right && !now[&spare].is_null() {
            let _ = remove(&spare);
        }
        let now = record();
        let runs = crate::shell::seen(server_program(&now[name]));
        let too = if now[&spare].is_null() { "" } else { ", and a spare one is there too" };
        let too = too.replace("a spare one", &format!("`{spare}`"));
        match (now[name].is_null(), now[&spare].is_null()) {
            (false, _) => format!("{why}. It still runs {runs}{too}"),
            (true, false) => format!(
                "{why}. It is called `{spare}` now and runs {}; its arguments and `env` are in that entry",
                crate::shell::seen(server_program(&now[&spare]))
            ),
            (true, true) => format!("{why}. No entry is seen in {}", claude_json().display()),
        }
    };
    add(&spare, &new).map_err(after)?;
    remove(name).map_err(after)?;
    if let Err(why) = add(name, &new) {
        if record()[name].is_null() {
            let _ = add(name, old);
        }
        return Err(after(why));
    }
    match remove(&spare) {
        Ok(()) => Ok(None),
        Err(why) if record_broken().is_some() => Err(after(why)),
        // Two of ours do no harm, and the next setup takes the spare one out.
        Err(why) => Ok(Some(format!("`{spare}`, which stood in for it, is still there: {why}"))),
    }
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
    OpenCode,
    Windsurf,
    Antigravity,
    Kiro,
    Amp,
    QwenCode,
}

pub const AGENTS: [Agent; 15] = [
    Agent::ClaudeDesktop,
    Agent::Cursor,
    Agent::Gemini,
    Agent::Codex,
    Agent::VsCode,
    Agent::Zed,
    Agent::Copilot,
    Agent::Factory,
    Agent::Cline,
    Agent::OpenCode,
    Agent::Windsurf,
    Agent::Antigravity,
    Agent::Kiro,
    Agent::Amp,
    Agent::QwenCode,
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
type TextEdit = Box<dyn Fn(&str, bool) -> Result<String>>;

/// How one file changes: a transform of its JSON or of its text (`add` = put
/// hippo in, otherwise take it out), or a whole text file.
enum Edit {
    Json(JsonEdit),
    /// The text of a TOML or JSONC file, changed where hippo's entry is.
    InPlace(TextEdit),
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

/// The label of a file that setup only ever takes our hooks out of.
const EARLIER_HOOKS: &str = "earlier hooks";
/// The label of a config beside the one in use, only ever cleared of ours.
const LEFTOVER: &str = "other config";

/// A config beside the one in use, with ours taken out of it. Setup leaves one
/// that it cannot read; removing says so.
fn leftover(path: PathBuf, take_out: fn(&str) -> Result<String>) -> Part {
    let edit = move |t: &str, add: bool| match take_out(t) {
        Err(_) if add => Ok(t.to_string()),
        r => r,
    };
    Part { label: LEFTOVER, path, edit: Edit::InPlace(Box::new(edit)) }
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

/// The name for our server among the ones a config has: `hippo-mem`, unless that
/// is another tool's. `owner(name)`: None when there is no such entry,
/// otherwise whether it is ours.
fn server_name(owner: impl Fn(&str) -> Option<bool>) -> String {
    let free = |n: &String| owner(n) != Some(false);
    let numbered = (2..).map(|i| format!("{NAME}-{i}"));
    std::iter::once(NAME.to_string()).chain(numbered).find(free).unwrap()
}

/// `server_name` in a JSON config whose servers are under `key`.
fn json_server_name(config: &Value, key: &str) -> String {
    server_name(|n| config[key].get(n).map(namesake::is_our_server_json))
}

/// Config with our server under `key` set to `entry`, or removed when `entry`
/// is None. Ours under an earlier name goes; a server called `hippo` that is
/// not ours stays.
pub fn with_server(mut config: Value, key: &str, entry: Option<Value>) -> Value {
    let name = json_server_name(&config, key);
    let mine: Vec<String> = config[key]
        .as_object()
        .into_iter()
        .flatten()
        .filter(|(n, e)| ours_by_name(n) && namesake::is_our_server_json(e))
        .map(|(n, _)| n.clone())
        .collect();
    if entry.is_none() && mine.is_empty() {
        return config;
    }
    if !config.is_object() {
        config = json!({});
    }
    let obj = config.as_object_mut().unwrap();
    let servers = obj.entry(key).or_insert_with(|| json!({}));
    if !servers.is_object() {
        *servers = json!({});
    }
    let servers = servers.as_object_mut().unwrap();
    // What the user added to it (`env`) stays, also under its earlier name.
    let from = servers.get(&name).or_else(|| servers.get(mine.first()?)).and_then(Value::as_object);
    let mut whole = from.cloned().unwrap_or_default();
    for n in mine.iter().filter(|n| entry.is_none() || **n != name) {
        servers.shift_remove(n);
    }
    if let Some(e) = entry {
        whole.extend(keeping_args(&e, &Value::Object(whole.clone())));
        servers.insert(name, Value::Object(whole));
    }
    if servers.is_empty() {
        obj.remove(key);
    }
    config
}

/// The fields of `entry`, with the arguments that ours had in the config: what the
/// user added there (`--db`) stays, as without it the agent would read another store.
/// OpenCode has program and arguments in one list. Not what the server can't start with.
fn keeping_args(entry: &Value, had: &Value) -> serde_json::Map<String, Value> {
    let serves = |from: usize| {
        move |v: &&Value| {
            let words =
                v.as_array().map(|a| a.iter().skip(from).map(Value::as_str).collect::<Option<Vec<_>>>());
            words.flatten().is_some_and(|w| crate::serves(&w))
        }
    };
    let mut e = entry.as_object().cloned().unwrap_or_default();
    if let (Some(now), Some(was)) = (e.get_mut("args"), had.get("args").filter(serves(0))) {
        *now = was.clone();
    }
    let was = had.get("command").filter(serves(1)).and_then(Value::as_array);
    if let (Some(Value::Array(now)), Some(was)) = (e.get_mut("command"), was) {
        now.truncate(1);
        now.extend(was.iter().skip(1).cloned());
    }
    e
}

/// The names setup gives our server; one the user added under another name
/// is theirs to keep.
fn ours_by_name(name: &str) -> bool {
    namesake::is_our_name(name)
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
        let name = server_name(|n| servers.get(n).map(toml_is_ours));
        for n in our_toml_servers(servers).into_iter().filter(|n| *n != name) {
            // What the user added there (`env`, timeouts) comes along.
            if let Some(e) = servers.remove(&n).filter(|_| !servers.contains_key(&name)) {
                servers.insert(&name, e);
            }
        }
        if !servers.contains_key(&name) {
            servers.insert(&name, Item::Table(Table::new()));
        }
        let h = servers[&name]
            .as_table_mut()
            .with_context(|| format!("mcp_servers.{name} is not a table; not touching it"))?;
        if h.get("command").and_then(Item::as_str) != Some(exe.as_str()) {
            h.insert("command", value(exe));
        }
        let args_ok = h
            .get("args")
            .and_then(Item::as_array)
            .and_then(|a| a.iter().map(|v| v.as_str()).collect::<Option<Vec<_>>>())
            .is_some_and(|a| crate::serves(&a));
        if !args_ok {
            h.insert("args", value(Array::from_iter(["serve"])));
        }
    } else if let Some(servers) = doc.get_mut("mcp_servers").and_then(Item::as_table_like_mut) {
        let mine = our_toml_servers(servers);
        for n in &mine {
            servers.remove(n);
        }
        if servers.is_empty() && !mine.is_empty() {
            doc.remove("mcp_servers");
        }
    }
    // The mark some editors put first is not TOML's to write.
    let bom = if text.starts_with('\u{feff}') { "\u{feff}" } else { "" };
    Ok(format!("{bom}{doc}"))
}

fn toml_is_ours(entry: &toml_edit::Item) -> bool {
    let args = entry.get("args").and_then(|a| a.as_array());
    let args: Vec<&str> = args.into_iter().flatten().filter_map(|v| v.as_str()).collect();
    namesake::is_our_server(entry.get("command").and_then(|c| c.as_str()), &args)
}

fn our_toml_servers(servers: &dyn toml_edit::TableLike) -> Vec<String> {
    let ours = servers.iter().filter(|(n, e)| ours_by_name(n) && toml_is_ours(e));
    ours.map(|(n, _)| n.to_string()).collect()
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
            Self::OpenCode => "OpenCode",
            Self::Windsurf => "Windsurf (Devin)",
            Self::Antigravity => "Antigravity",
            Self::Kiro => "Kiro",
            Self::Amp => "Amp",
            Self::QwenCode => "Qwen Code",
        }
    }

    /// The name `hippo-mem setup` takes.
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
            Self::OpenCode => "opencode",
            Self::Windsurf => "windsurf",
            Self::Antigravity => "antigravity",
            Self::Kiro => "kiro",
            Self::Amp => "amp",
            Self::QwenCode => "qwen",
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
        // The name our server has, or gets, in this config: the rules use it.
        let name_in = |path: &Path, key: &str| json_server_name(&read_config(path), key);
        // For the files people write by hand: only hippo's entry changes.
        let kept = |path: PathBuf, keys: Keys| {
            let entry = server_entry(&exe, json!({}));
            let edit = move |t: &str, add: bool| keeping_server(t, keys, add.then_some(&entry));
            Part { label: "MCP server", path, edit: Edit::InPlace(Box::new(edit)) }
        };
        let block = |path: PathBuf, config: &Path, key: &str| Part {
            label: "rules",
            path,
            edit: Edit::Block(rules(&name_in(config, key))),
        };
        match self {
            Self::OpenCode => opencode_parts(&exe),
            Self::Windsurf => {
                let dir = devin_dir();
                let config = dir.join("mcp_config.json");
                let rules = block(dir.join("AGENTS.md"), &config, "mcpServers");
                let mut v = vec![kept(config, &["mcpServers"]), rules];
                // What the editor itself reads, apart from Devin Local.
                let editor = user_home().join(".codeium").join("windsurf");
                if editor.is_dir() {
                    v.push(kept(editor.join("mcp_config.json"), &["mcpServers"]));
                }
                v
            }
            Self::Antigravity => {
                let dir = user_home().join(".gemini").join("config");
                let config = dir.join("mcp_config.json");
                let rules = block(dir.join("AGENTS.md"), &config, "mcpServers");
                vec![kept(config, &["mcpServers"]), rules]
            }
            Self::Amp => {
                let dir = user_home().join(".config").join("amp");
                let jsonc = dir.join("settings.jsonc");
                let json = dir.join("settings.json");
                let (config, other) = if jsonc.exists() { (jsonc, Some(json)) } else { (json, None) };
                let rules = block(dir.join("AGENTS.md"), &config, "amp.mcpServers");
                let mut v = vec![kept(config, &["amp.mcpServers"]), rules];
                // From before there was a `settings.jsonc`: ours goes from it.
                v.extend(
                    other
                        .filter(|p| p.exists())
                        .map(|p| leftover(p, |t| keeping_server(t, &["amp.mcpServers"], None))),
                );
                v
            }
            Self::Kiro => {
                let dir = env_dir("KIRO_HOME", || user_home().join(".kiro"));
                let config = dir.join("settings").join("mcp.json");
                let name = name_in(&config, "mcpServers");
                let steering = format!("<!-- Written by `hippo-mem setup kiro`. -->\n\n{}\n", rules(&name));
                vec![
                    kept(config, &["mcpServers"]),
                    Part {
                        label: "hooks",
                        path: dir.join("hooks").join(format!("{NAME}.json")),
                        edit: Edit::Text(kiro_hooks(&exe)),
                    },
                    Part {
                        label: "rules",
                        path: dir.join("steering").join("hippo-mem.md"),
                        edit: Edit::Text(steering),
                    },
                ]
            }
            Self::QwenCode => {
                let dir = env_dir("QWEN_HOME", || user_home().join(".qwen"));
                let path = dir.join("settings.json");
                let specs = factory_specs(&exe);
                let edit = move |t: &str, add: bool| keeping_hooks(t, &specs, add);
                vec![
                    kept(path.clone(), &["mcpServers"]),
                    Part { label: "hooks", path, edit: Edit::InPlace(Box::new(edit)) },
                ]
            }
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
                        edit: Edit::InPlace(Box::new(move |t, add| with_codex_server(t, &e, add))),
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
                Part {
                    label: "rules",
                    path: zed_dir().join("AGENTS.md"),
                    edit: Edit::Block(rules(&name_in(&zed_dir().join("settings.json"), "context_servers"))),
                },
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
                    path: copilot().join("hooks").join(format!("{OLD_OTHER_NAME}.json")),
                    edit: Edit::Json(Box::new({
                        let exe = exe.clone();
                        move |v, add| with_copilot_hooks(v, &exe, add)
                    })),
                },
                // Where they were up to 0.12.0: taken out, or both would run.
                Part {
                    label: EARLIER_HOOKS,
                    path: copilot().join("hooks").join("hippo.json"),
                    edit: Edit::Json(Box::new(|v, _| with_flat_hooks(v, &[]))),
                },
                // Read by Copilot CLI and VS Code's Copilot agent in every session.
                Part {
                    label: "rules",
                    path: copilot().join("instructions").join("hippo.instructions.md"),
                    edit: Edit::Text(format!(
                        "---\napplyTo: \"**\"\n---\n\n<!-- Written by `hippo-mem setup copilot`. -->\n\n{}\n",
                        rules(&name_in(&copilot().join("mcp-config.json"), "mcpServers"))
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
            Self::Windsurf => {
                "Restart Windsurf / Devin. hippo-mem works there through its MCP tools; this setup adds no hooks."
            }
            Self::Antigravity => "Restart Antigravity. hippo-mem works there through its MCP tools.",
            Self::Amp => "Restart Amp. hippo-mem works there through its MCP tools.",
            Self::Kiro => {
                "Restart Kiro. Its CLI (V3) also runs hippo-mem's hooks, so it recalls on every prompt; the IDE uses the MCP tools."
            }
            Self::QwenCode => "Restart Qwen Code; hippo-mem now recalls on every prompt.",
            Self::OpenCode => {
                "Restart OpenCode. It runs no hooks of hippo-mem's: recall and saving go through the MCP tools."
            }
            Self::Gemini => "Restart Gemini CLI to load hippo-mem.",
            Self::VsCode => "Restart VS Code (or run MCP: List Servers) and start hippo-mem when asked.",
            Self::Zed => {
                "Zed picks up settings changes on its own. Zed has no hooks: its rules file (AGENTS.md) asks the agent to call recall."
            }
            Self::ClaudeDesktop => "Restart Claude Desktop to load hippo-mem.",
        }
    }
}

/// Where a config's MCP servers are, as a path of keys.
pub type Keys = &'static [&'static str];

/// `text` of a JSON file with our server among those under `keys` set to
/// `entry`, or taken out. Only that entry's text changes; fields the user
/// added to it stay, and so does a server called `hippo` that is not ours.
pub fn keeping_server(text: &str, keys: &[&str], entry: Option<&Value>) -> Result<String> {
    let config = jsonc::parse(text).context("not valid JSON; not touching it")?;
    let servers = keys.iter().try_fold(&config, |v, k| v.get(k)).unwrap_or(&Value::Null);
    let name = server_name(|n| servers.get(n).map(namesake::is_our_server_json));
    let mut out = text.to_string();
    let mine = servers.as_object().into_iter().flatten();
    for (n, _) in mine.filter(|(n, e)| ours_by_name(n) && namesake::is_our_server_json(e)) {
        if entry.is_none() || *n != name {
            out = jsonc::remove(&out, &[keys, &[n.as_str()]].concat())?;
        }
    }
    let Some(entry) = entry else {
        // Nothing but hippo was in it: the file goes, as with the others.
        let emptied = out != text && out.trim() == "{}";
        return Ok(if emptied { String::new() } else { out });
    };
    let mut path = [keys, &[name.as_str()]].concat();
    match servers.get(&name) {
        Some(had @ Value::Object(_)) => {
            for (field, value) in &keeping_args(entry, had) {
                path.push(field);
                out = jsonc::set(&out, &path, value)?;
                path.pop();
            }
        }
        _ => {
            // Ours under its earlier name: what the user added there comes along.
            let earlier = servers.as_object().into_iter().flatten();
            let mut earlier = earlier.filter(|(n, e)| ours_by_name(n) && namesake::is_our_server_json(e));
            let mut whole = earlier.next().and_then(|(_, e)| e.as_object().cloned()).unwrap_or_default();
            whole.extend(keeping_args(entry, &Value::Object(whole.clone())));
            out = jsonc::set(&out, &path, &Value::Object(whole))?;
        }
    }
    Ok(out)
}

/// `text` of a Claude-style settings file (`{"hooks": {event: [{"hooks":
/// [handler]}]}}`) with hippo's hooks taken out, then (if `add`) the given ones
/// put in. Only our own text changes, comments included.
fn keeping_hooks(text: &str, specs: &[HookSpec], add: bool) -> Result<String> {
    let mut out = text.to_string();
    // One at a time: each removal moves what comes after it.
    while let Some(path) = our_hook_in(&jsonc::parse(&out).context("not valid JSON; not touching it")?) {
        out = jsonc::remove(&out, &path.iter().map(String::as_str).collect::<Vec<_>>())?;
    }
    if !add {
        let emptied = out != text && out.trim() == "{}";
        return Ok(if emptied { String::new() } else { out });
    }
    for s in specs {
        let mut group = serde_json::Map::new();
        if let Some(m) = s.matcher {
            group.insert("matcher".into(), json!(m));
        }
        group.insert("hooks".into(), json!([s.handler]));
        out = jsonc::prepend(&out, &["hooks", s.event], &Value::Object(group))?;
    }
    Ok(out)
}

/// The path to the first hook of ours: to its group if nothing else is in that.
fn our_hook_in(config: &Value) -> Option<Vec<String>> {
    for (event, groups) in config["hooks"].as_object()? {
        for (g, group) in groups.as_array().into_iter().flatten().enumerate() {
            let Some(handlers) = group["hooks"].as_array() else { continue };
            let Some(h) = handlers.iter().position(is_ours) else { continue };
            let mut path = vec!["hooks".to_string(), event.clone(), g.to_string()];
            if handlers.len() > 1 {
                path.extend(["hooks".to_string(), h.to_string()]);
            }
            return Some(path);
        }
    }
    None
}

/// Kiro's own hook file, `~/.kiro/hooks/*.json`, read by its CLI (V3).
fn kiro_hooks(exe: &Path) -> String {
    let hook = |trigger: &str, arg: &str| {
        json!({
            "name": format!("{NAME}-{arg}"),
            "description": "Written by `hippo-mem setup kiro`; removed by `hippo-mem setup kiro --remove`.",
            "trigger": trigger,
            "action": {"type": "command", "command": hook_command(exe, arg, None)},
            "timeout": 15
        })
    };
    let hooks = [hook("SessionStart", "session-start"), hook("UserPromptSubmit", "prompt")];
    format!("{:#}\n", json!({"version": "v1", "hooks": hooks}))
}

/// Where Devin keeps the user's config.
fn devin_dir() -> PathBuf {
    if cfg!(windows) {
        app_config_dir().join("devin")
    } else {
        env_dir("XDG_CONFIG_HOME", || user_home().join(".config")).join("devin")
    }
}

/// OpenCode's global config folder, on every OS.
fn opencode_dir() -> PathBuf {
    env_dir("OPENCODE_CONFIG_DIR", || {
        env_dir("XDG_CONFIG_HOME", || user_home().join(".config")).join("opencode")
    })
}

/// The files OpenCode merges there, the one that wins first.
const OPENCODE_FILES: [&str; 3] = ["opencode.jsonc", "opencode.json", "config.json"];

/// Where a config of OpenCode names its servers: `mcp.servers` (2.x) if it
/// has that, else `mcp` (1.x, which 2.x reads as well).
fn opencode_keys(config: &Value) -> Keys {
    let native = &config["mcp"]["servers"];
    if native.is_object() && native.get("type").is_none() { &["mcp", "servers"] } else { &["mcp"] }
}

/// The servers a config of OpenCode names, under either key.
fn opencode_servers(config: &Value) -> impl Iterator<Item = (&String, &Value)> {
    let both = [&config["mcp"], &config["mcp"]["servers"]];
    both.into_iter().filter_map(Value::as_object).flatten()
}

fn opencode_parts(exe: &Path) -> Vec<Part> {
    let dir = opencode_dir();
    let entry = json!({"type": "local", "command": [exe.display().to_string(), "serve"]});
    let has_ours = |p: &&PathBuf| {
        opencode_servers(&read_config(p)).any(|(n, e)| ours_by_name(n) && namesake::is_our_server_json(e))
    };
    let files: Vec<PathBuf> = OPENCODE_FILES.iter().map(|f| dir.join(f)).collect();
    let main = files.iter().find(has_ours).or_else(|| files.iter().find(|p| p.exists()));
    let main = main.cloned().unwrap_or_else(|| dir.join("opencode.json"));
    fn take_out(text: &str) -> Result<String> {
        let one = keeping_server(text, &["mcp"], None)?;
        if one.is_empty() { Ok(one) } else { keeping_server(&one, &["mcp", "servers"], None) }
    }
    let edit = move |text: &str, add: bool| {
        if !add {
            return take_out(text);
        }
        keeping_server(text, opencode_keys(&jsonc::parse(text).unwrap_or_default()), Some(&entry))
    };
    let mut parts =
        vec![Part { label: "MCP server", path: main.clone(), edit: Edit::InPlace(Box::new(edit)) }];
    for other in files.into_iter().filter(|p| *p != main && p.exists()) {
        parts.push(leftover(other, take_out));
    }
    // OpenCode reads `~/.claude/CLAUDE.md` only while there is no AGENTS.md
    // of its own: making one would hide the user's rules from it.
    let agents = dir.join("AGENTS.md");
    if agents.exists() || !user_home().join(".claude").join("CLAUDE.md").exists() {
        let v = read_config(&main);
        let servers = opencode_keys(&v).iter().try_fold(&v, |v, k| v.get(k));
        let name = server_name(|n| servers?.get(n).map(namesake::is_our_server_json));
        parts.push(Part { label: "rules", path: agents, edit: Edit::Block(rules(&name)) });
    }
    parts
}

/// What a project's own OpenCode config says that wins over the global one,
/// looked for from `from` up to the repository's root.
fn opencode_project(from: &Path) -> Vec<String> {
    let mut out = Vec::new();
    let files = ["opencode.jsonc", "opencode.json", ".opencode/opencode.jsonc", ".opencode/opencode.json"];
    let global = opencode_dir();
    for dir in from.ancestors() {
        for path in files.iter().map(|f| dir.join(f)).filter(|p| p.parent() != Some(global.as_path())) {
            let off = |e: &Value| e["enabled"] == false || e["disabled"] == true;
            let config = read_config(&path);
            if opencode_servers(&config)
                .any(|(n, e)| n == NAME && (off(e) || !namesake::is_our_server_json(e)))
            {
                out.push(format!(
                    "{} sets a server called `hippo-mem` for this project, which wins over the global one",
                    path.display()
                ));
            }
        }
        if dir.join(".git").exists() {
            break;
        }
    }
    out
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

/// A JSON config (comments allowed), or null if there is none to read.
fn read_config(path: &Path) -> Value {
    std::fs::read_to_string(path).ok().and_then(|s| jsonc::parse(&s).ok()).unwrap_or(Value::Null)
}

/// Every MCP server key an agent here uses.
const SERVER_KEYS: [&str; 4] = ["mcpServers", "servers", "context_servers", "amp.mcpServers"];

/// What another tool of the same name has in the file at `path`, for setup
/// and doctor to say: (a server called `hippo` that is not ours, its hooks).
fn others_in(path: &Path) -> (bool, Vec<String>) {
    if path.extension().is_some_and(|e| e == "toml") {
        let doc = std::fs::read_to_string(path).ok().and_then(|s| s.parse::<toml_edit::DocumentMut>().ok());
        let theirs =
            doc.as_ref().and_then(|d| d.get("mcp_servers")?.get("hippo")).is_some_and(|e| !toml_is_ours(e));
        return (theirs, Vec::new());
    }
    let v = read_config(path);
    let named = SERVER_KEYS.iter().filter_map(|k| v[*k].get("hippo"));
    let mut named = named.chain(v["mcp"].get("hippo")).chain(v["mcp"]["servers"].get("hippo"));
    let theirs = named.any(|e| !namesake::is_our_server_json(e));
    (theirs, namesake::their_hooks(&v))
}

/// Say what setup found of the other tool in `path` and left alone.
fn say_others(path: &Path, removing: bool) {
    let (server, hooks) = others_in(path);
    let p = path.display();
    if server {
        let ours = if removing { "" } else { "; ours goes in as `hippo-mem`" };
        println!(
            "    {p}: the MCP server called `hippo` is another tool's (or one you added); left as it is{ours}"
        );
    }
    if let Some(c) = hooks.first() {
        println!(
            "    {p}: hooks of another tool called `hippo` (`{c}`) left as they are; see `hippo-mem doctor`"
        );
    }
}

fn parse_json(path: &Path, text: Option<&str>) -> Result<Value> {
    match text {
        Some(s) => {
            jsonc::parse(s).with_context(|| format!("{} is not valid JSON; not touching it", path.display()))
        }
        None => Ok(json!({})),
    }
}

/// The text of a JSON file that is to hold `after`: only what changes in it is
/// written anew.
fn rewritten(old: Option<&str>, after: &Value) -> Result<String> {
    match old {
        Some(t) if !t.trim().is_empty() => Ok(line_endings_of(old, jsonc::hold(t, after)?)),
        _ => Ok(line_endings_of(old, serde_json::to_string_pretty(after)? + "\n")),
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

/// What is to happen to the file at `path`. Taking hippo out, the copy from before
/// it was in (`back_up`) is written back, but only over what setup makes of it.
fn plan(path: &Path, parts: &[&Part], add_mcp: bool, add_hooks: bool) -> Result<Plan> {
    let text = read_text(path)?;
    let plan = planned(path, parts, text.as_deref(), add_mcp, add_hooks)?;
    let backup = sibling(path, "hippo-backup");
    // All of hippo's goes from it: by a removal, or by `--no-hooks` from a file of hooks.
    let all = !add_hooks && (!add_mcp || parts.iter().all(|p| p.hooks()));
    let removing = all && plan != Plan::Unchanged;
    // A file that setup writes whole has nothing of the user's.
    if !removing || matches!(parts[0].edit, Edit::Text(_)) || !backup.exists() || holds_ours(&backup) {
        return Ok(plan);
    }
    let (Some(now), Ok(Some(old)), Ok(exe)) = (text, read_text(&backup), this_exe()) else { return Ok(plan) };
    // Byte for byte, or the user has changed something, and then nothing comes
    // back that they may have taken out. With the hooks, or as `--no-hooks` does.
    let now = with_program(path, &now, &exe);
    let as_set_up = |hooks: bool| {
        planned(path, parts, Some(&old), true, hooks).is_ok_and(|p| match p {
            Plan::Write(s) => s == now,
            _ => false,
        })
    };
    Ok(if as_set_up(true) || as_set_up(false) { Plan::Write(old) } else { plan })
}

/// `text` with the program that hippo's entries in it run replaced by `exe`: setup
/// may have been run from another path.
fn with_program(path: &Path, text: &str, exe: &Path) -> String {
    let mut found = Vec::new();
    let toml = path.extension().is_some_and(|e| e == "toml");
    if toml {
        if let Ok(doc) = text.parse::<toml_edit::DocumentMut>()
            && let Some(servers) = doc.get("mcp_servers").and_then(toml_edit::Item::as_table_like)
        {
            for name in our_toml_servers(servers) {
                let command = servers.get(&name).and_then(|e| e.get("command")).and_then(|c| c.as_str());
                found.extend(command.map(str::to_string));
            }
        }
    } else if let Ok(v) = jsonc::parse(text) {
        programs(&v, &mut found);
    }
    let quoted = |s: &str| {
        let s = Value::from(s).to_string();
        s[1..s.len() - 1].to_string()
    };
    found.iter().fold(text.to_string(), |text, other| {
        if toml {
            // TOML has a path with backslashes, as on Windows, in single quotes.
            let written = |s: &str| toml_edit::Value::from(s).to_string();
            return text.replace(&written(other), &written(&exe.display().to_string()));
        }
        // As the path of a server, and as the first word of a hook's command.
        let as_command = shell_path(exe);
        text.replace(
            &format!("\"{}\"", quoted(other)),
            &format!("\"{}\"", quoted(&exe.display().to_string())),
        )
        .replace(&quoted(&format!("{other}{MARK}")), &quoted(&format!("{as_command}{MARK}")))
    })
}

/// The programs that hippo's servers and hooks in `v` run, as they are written there.
fn programs(v: &Value, found: &mut Vec<String>) {
    if let Some(command) = v["command"].as_str() {
        if namesake::is_our_server_json(v) {
            found.push(command.to_string());
        } else if namesake::is_our_hook(command)
            && let Some((program, _)) = command.rsplit_once(MARK)
        {
            found.push(program.to_string());
        }
    }
    let within = v.as_object().into_iter().flat_map(|o| o.values());
    for v in within.chain(v.as_array().into_iter().flatten()) {
        programs(v, found);
    }
}

/// Apply every part that touches `path` to `text`, what is in it.
fn planned(path: &Path, parts: &[&Part], text: Option<&str>, add_mcp: bool, add_hooks: bool) -> Result<Plan> {
    let text = text.map(str::to_string);
    let add = |p: &Part| if p.hooks() { add_hooks } else { add_mcp };
    match &parts[0].edit {
        Edit::Text(content) => {
            let ours =
                |t: &str| t.contains("Written by `hippo-mem setup") || t.contains("Written by `hippo setup");
            Ok(match (add(parts[0]), &text) {
                (true, Some(t)) if !ours(t) => {
                    bail!(
                        "{} was not written by hippo-mem setup; not touching it (rename it and run setup again)",
                        path.display()
                    )
                }
                (false, Some(t)) if !ours(t) => Plan::Unchanged,
                (true, Some(t)) if t == content => Plan::Unchanged,
                (true, _) => Plan::Write(content.clone()),
                (false, Some(_)) => Plan::Delete,
                (false, None) => Plan::Unchanged,
            })
        }
        Edit::Block(block) => {
            let before = text.clone().unwrap_or_default();
            let after = with_block(&before, block, add(parts[0]));
            Ok(match &text {
                Some(t) if *t == after => Plan::Unchanged,
                None if after.is_empty() => Plan::Unchanged,
                Some(_) if after.trim().is_empty() => Plan::Delete,
                _ => Plan::Write(after),
            })
        }
        Edit::InPlace(_) => {
            let mut after = text.clone().unwrap_or_default();
            for p in parts {
                if let Edit::InPlace(f) = &p.edit {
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
                    let ours = f(json!({}), add(p))["hooks"].take();
                    let ours = ours.as_object().into_iter().flat_map(|h| h.keys());
                    if let Some(why) = wrong_event(&before, ours.map(String::as_str)) {
                        bail!("{}: {why}; not touching it", path.display());
                    }
                }
            }
            if after == before {
                return Ok(Plan::Unchanged);
            }
            // Something else is where a map of servers or hooks belongs.
            let full = |v: &Value| match v {
                Value::Array(a) => !a.is_empty(),
                v => !v.is_null() && !v.is_object(),
            };
            let kinds = SERVER_KEYS.iter().chain(&["hooks"]);
            if let Some(k) = kinds.copied().find(|k| full(&before[*k]) && after[*k] != before[*k]) {
                bail!("{}: `{k}` is not an object; not touching it", path.display());
            }
            let new = rewritten(text.as_deref(), &after).with_context(|| path.display().to_string())?;
            // Not where a comment of the user's is left.
            let bare = new.split_whitespace().collect::<String>() == "{}";
            Ok(if bare && text.is_some() { Plan::Delete } else { Plan::Write(new) })
        }
    }
}

fn is_json(path: &Path) -> bool {
    path.extension().is_some_and(|e| e == "json" || e == "jsonc")
}

/// `settings.json` -> `settings.json.<suffix>`, next to it.
fn sibling(path: &Path, suffix: &str) -> PathBuf {
    let mut name = path.file_name().unwrap_or_default().to_os_string();
    name.push(".");
    name.push(suffix);
    path.with_file_name(name)
}

/// A copy of `path` as it is before a change. The one from before hippo was in
/// it is never overwritten with one that has hippo's entries.
fn back_up(path: &Path) -> Result<()> {
    let backup = sibling(path, "hippo-backup");
    if holds_ours(path) && backup.exists() && !holds_ours(&backup) {
        println!("    kept {}, the copy from before hippo was in it", backup.display());
        return Ok(());
    }
    std::fs::copy(path, &backup)
        .with_context(|| format!("copying {} to {}", path.display(), backup.display()))?;
    println!("    backed up {} to {}", path.display(), backup.display());
    Ok(())
}

/// Whether hippo's entries are in the file at `path` (or in a copy of it).
/// One that cannot be read as what it is counts if it names `hippo-mem`.
pub fn holds_ours(path: &Path) -> bool {
    let text = String::from_utf8_lossy(&std::fs::read(path).unwrap_or_default()).into_owned();
    let name = path.file_name().unwrap_or_default().to_string_lossy();
    let name = name.trim_end_matches(".hippo-backup");
    if text.contains(BLOCK_START) || text.contains("Written by `hippo") {
        return true;
    }
    if name.ends_with(".toml") {
        return text.parse::<toml_edit::DocumentMut>().map_or_else(
            |_| text.contains(NAME),
            |d| {
                let servers = d.get("mcp_servers").and_then(toml_edit::Item::as_table_like);
                servers.is_some_and(|s| !our_toml_servers(s).is_empty())
            },
        );
    }
    if !is_json(Path::new(name)) {
        return false;
    }
    let Ok(v) = jsonc::parse(&text) else { return text.contains(NAME) };
    let mut maps = SERVER_KEYS.iter().map(|k| &v[*k]).chain([&v["mcp"], &v["mcp"]["servers"]]);
    has_our_hooks(&v)
        || maps.any(|m| {
            let mut servers = m.as_object().into_iter().flatten();
            servers.any(|(n, e)| ours_by_name(n) && namesake::is_our_server_json(e))
        })
}

const OTHER_TEXT: &str = "it holds other text than hippo-mem writes now";

/// Whether a file that setup writes whole holds something else than it writes now.
fn other_text(path: &Path, parts: &[&Part]) -> bool {
    let now = read_text(path).ok().flatten();
    matches!((&parts[0].edit, now), (Edit::Text(ours), Some(t)) if t != *ours)
}

/// Back up, then replace atomically (or delete).
fn apply(path: &Path, plan: &Plan) -> Result<()> {
    if *plan == Plan::Unchanged {
        return Ok(());
    }
    if path.exists() {
        back_up(path)?;
    }
    match plan {
        Plan::Write(s) => {
            if let Some(dir) = path.parent() {
                std::fs::create_dir_all(dir).with_context(|| format!("making {}", dir.display()))?;
            }
            let tmp = sibling(path, "hippo-tmp");
            // A hook script is executable.
            crate::private::replace(path, &tmp, s, s.starts_with("#!"))
                .with_context(|| format!("writing {}", path.display()))?;
        }
        // Of a link, the file it leads to is emptied: deleting only the link
        // would leave hippo in that file.
        Plan::Delete if std::fs::symlink_metadata(path)?.is_symlink() => {
            let empty = if is_json(path) { "{}\n" } else { "" };
            crate::private::replace(path, &sibling(path, "hippo-tmp"), empty, false)
                .with_context(|| format!("writing {}", path.display()))?;
        }
        Plan::Delete => std::fs::remove_file(path).with_context(|| format!("deleting {}", path.display()))?,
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

/// What to say of a file that stays as it is.
fn unchanged(path: &Path) -> String {
    let what = if path.exists() { "needs no change" } else { "is not there; nothing to do" };
    format!("{} {what}", path.display())
}

/// What becomes of one file: its path, what of ours is in it, its parts.
type Planned<'a> = (&'a Path, String, Vec<&'a Part>, Plan);

/// What becomes of each file of an agent, and what is left to do by hand in
/// those that cannot be changed: one broken file does not keep the others.
fn plans(parts: &[Part], add: bool, add_hooks: bool) -> (Vec<Planned<'_>>, Vec<String>) {
    let (mut plans, mut left, mut no_server) = (Vec::new(), Vec::new(), false);
    for (path, ps) in by_file(parts) {
        let labels: Vec<&str> = ps.iter().map(|p| p.label).collect();
        match plan(path, &ps, add, add_hooks) {
            Ok(p) => plans.push((path, labels.join(" and "), ps, p)),
            // Not to be read, and nothing in it says that hippo is there.
            Err(_) if !add && !names_us(path) => {}
            Err(e) => {
                no_server |= labels.contains(&"MCP server");
                left.push(by_hand(path, &e, &ps, add, add_hooks));
            }
        }
    }
    if add && no_server {
        // They ask the agent to call a server that it would not have.
        plans.retain(|(_, what, ..)| what != "rules");
    }
    (plans, left)
}

/// Whether the file at `path` names hippo, or cannot be read to tell.
fn names_us(path: &Path) -> bool {
    match std::fs::read(path) {
        Ok(b) => String::from_utf8_lossy(&b).to_lowercase().contains("hippo"),
        Err(e) => e.kind() != std::io::ErrorKind::NotFound,
    }
}

/// Whether the `hippo-mem` between them in a line of settings is a folder. A path that ends in it
/// is the program only if that is there, is a `command`, or is told to do something.
fn folder(before: &str, after: &str) -> bool {
    if after.starts_with(['/', '\\']) {
        return true;
    }
    if !before.ends_with(['/', '\\']) {
        return false;
    }
    let from = before.rfind(['"', '\'', '`', '(', '=', ' ']).map_or(0, |i| i + 1);
    let path = format!("{}{NAME}", &before[from..]);
    if Path::new(&path).is_dir() {
        return true;
    }
    let there = Path::new(&path).is_file();
    let told = after.trim_start_matches(['"', '\'', ',', ' ']);
    let field = before[..from].trim_end_matches(['"', '\'', ' ', ':', '=', '[']);
    !(there || ["serve", "hook"].iter().any(|w| told.starts_with(w)) || field.ends_with("command"))
}

/// What the entries of a settings file run that name hippo-mem: for each text of a program or its
/// arguments, whether it is one that runs us.
type Runs = std::collections::HashMap<String, namesake::Runs>;

fn runs(path: &Path, text: &str) -> Runs {
    fn walk(v: &Value, out: &mut Runs) {
        if let Some(m) = v.as_object() {
            for (said, ours) in namesake::programs(v) {
                if said.contains(NAME) || namesake::runs_our_hook(&said) {
                    let known = out.entry(said).or_default();
                    *known = ours.max(*known);
                }
            }
            m.values().for_each(|v| walk(v, out));
        }
        v.as_array().into_iter().flatten().for_each(|v| walk(v, out));
    }
    let mut out = Runs::new();
    walk(&config_value(path, text), &mut out);
    out
}

/// What a settings file holds; null if it can't be read.
fn config_value(path: &Path, text: &str) -> Value {
    if path.extension().is_some_and(|e| e == "toml") {
        text.parse::<toml_edit::DocumentMut>().map(|d| toml_json(d.as_item())).unwrap_or_default()
    } else {
        jsonc::parse(text).unwrap_or_default()
    }
}

/// The texts, lists and tables of a TOML file as JSON; the rest is null.
fn toml_json(i: &toml_edit::Item) -> Value {
    use toml_edit::{Item, Value as V};
    fn of(v: &V) -> Value {
        match v {
            V::String(s) => json!(s.value()),
            V::Array(a) => a.iter().map(of).collect(),
            V::InlineTable(t) => Value::Object(t.iter().map(|(k, v)| (k.to_string(), of(v))).collect()),
            _ => Value::Null,
        }
    }
    match i {
        Item::Value(v) => of(v),
        Item::Table(t) => Value::Object(t.iter().map(|(k, v)| (k.to_string(), toml_json(v))).collect()),
        Item::ArrayOfTables(a) => {
            a.iter().map(|t| toml_json(&Item::Table(t.clone()))).collect::<Vec<_>>().into()
        }
        Item::None => Value::Null,
    }
}

/// The text in quotes around byte `at` of a line, without its escapes.
fn quoted(l: &str, at: usize) -> Option<String> {
    let mut open: Option<(usize, char)> = None;
    let mut escaped = false;
    for (i, c) in l.char_indices() {
        match open {
            _ if escaped => escaped = false,
            Some((_, '"')) if c == '\\' => escaped = true,
            Some((from, q)) if c == q => {
                if from < at && at < i {
                    let inner = &l[from + 1..i];
                    let plain = || inner.to_string();
                    return Some(match q {
                        '"' => serde_json::from_str(&l[from..=i]).unwrap_or_else(|_| plain()),
                        _ => plain(),
                    });
                }
                open = None;
            }
            None if i > at => return None,
            None if ['"', '\''].contains(&c) => open = Some((i, c)),
            _ => {}
        }
    }
    None
}

/// Where `l` names hippo-mem from `from` on: no name that only begins alike, no folder, not the
/// plugin. With `old`, also its tools under the server's old names.
fn mention(l: &str, from: usize, old: bool, runs: &Runs) -> Option<usize> {
    let new = l.match_indices(NAME).map(|x| x.0).filter(|at| *at >= from).find(|at| {
        let (before, after) = (&l[..*at], &l[at + NAME.len()..]);
        let plugin = l[*at..].starts_with(PLUGIN) || before.ends_with(&PLUGIN[..PLUGIN.len() - NAME.len()]);
        !plugin
            && !namesake::goes_on(after)
            && match quoted(l, *at).and_then(|q| runs.get(&q)) {
                Some(ours) => *ours != namesake::Runs::No,
                None => !folder(before, after),
            }
    });
    let olds = ["mcp__hippo__", "mcp__hippo-mcp"].into_iter().filter(|_| old);
    let olds = olds.filter_map(|t| l[from..].find(t).map(|i| from + i));
    // `my.sh && /x/hippo hook stop`, from before the new name.
    let hook = l.match_indices(" hook ").map(|x| x.0).filter(|at| *at >= from).find(|at| {
        quoted(l, *at).is_some_and(|q| !q.contains(NAME) && runs.get(&q) == Some(&namesake::Runs::Yes))
    });
    new.into_iter().chain(olds).chain(hook).min()
}

/// The lines in which `ours` finds something, looking from a byte on. Of a long one, the pieces around what it finds.
fn lines_with(text: &str, ours: impl Fn(&str, usize) -> Option<usize>) -> Vec<String> {
    const MOST: usize = 130;
    let mut out = Vec::new();
    for (i, l) in text.lines().enumerate().filter(|(_, l)| ours(l, 0).is_some()) {
        let l = crate::secrets::redact(l.trim()).0.replace(char::is_control, " ");
        let mut from = 0;
        while let Some(at) = ours(&l, from).filter(|_| out.len() < 9) {
            let whole = l.chars().count() <= MOST;
            let start = match whole {
                true => 0,
                false => l[from..at].char_indices().rev().take(50).last().map_or(at, |(b, _)| from + b),
            };
            let end = l[start..].char_indices().nth(MOST).map_or(l.len(), |(b, _)| start + b);
            let (before, after) =
                (if start > 0 { "..." } else { "" }, if end < l.len() { "..." } else { "" });
            out.push(format!("\n        line {}: {before}{}{after}", i + 1, &l[start..end]));
            from = end;
        }
    }
    out
}

/// What still names hippo-mem in the settings of the agents once `setup` is taken out, and
/// is not its own: an entry somebody added by hand or under another name, a permission.
/// `known`: whether a file was named already.
pub fn others_with_us(known: impl Fn(&Path) -> bool) -> Vec<String> {
    let Ok(exe) = this_exe() else { return Vec::new() };
    let mut files: Vec<PathBuf> = AGENTS.iter().flat_map(|a| a.parts(&exe)).map(|p| p.path).collect();
    files.push(settings_path());
    // `setup cline` says to add it there by hand.
    let code = app_config_dir().join("Code").join("User").join("globalStorage");
    files.push(code.join("saoudrizwan.claude-dev").join("settings").join("cline_mcp_settings.json"));
    if let Ok(here) = std::env::current_dir() {
        let own = [
            ".mcp.json",
            ".claude/settings.json",
            ".claude/settings.local.json",
            ".cursor/mcp.json",
            ".vscode/mcp.json",
            ".codex/config.toml",
            ".gemini/settings.json",
        ];
        files.extend(own.map(|f| here.join(f)));
    }
    files.retain(|p| (is_json(p) || p.extension().is_some_and(|e| e == "toml")) && !known(p));
    files.sort();
    files.dedup();
    // Another tool's server can be called `hippo` as well.
    let old = claude_server(OLD_NAME, false) != Some(false);
    files
        .iter()
        .filter_map(|p| {
            let text = std::fs::read(p).ok()?;
            let text = String::from_utf8_lossy(&text);
            let runs = runs(p, &text);
            let found = lines_with(&text, |l, from| mention(l, from, old, &runs));
            (!found.is_empty()).then(|| format!("{}{}", p.display(), found[..found.len().min(8)].concat()))
        })
        .collect()
}

/// Why a file stays as it is, and what the user has to do there: the text to
/// add, or the lines that name hippo.
fn by_hand(path: &Path, e: &anyhow::Error, ps: &[&Part], add_mcp: bool, add_hooks: bool) -> String {
    let why = format!("{e:#}");
    let p = path.display().to_string();
    let why = if why.contains(&p) { why } else { format!("{p}: {why}") };
    if !add_mcp {
        let bytes = std::fs::read(path).unwrap_or_default();
        let text = String::from_utf8_lossy(&bytes);
        let ours =
            lines_with(&text, |l, from| l[from..].to_ascii_lowercase().find("hippo").map(|i| from + i));
        let more = if ours.len() > 8 { "\n        ..." } else { "" };
        return format!(
            "{why}\n      Take hippo's entries out of it yourself{}{}{more}",
            if ours.is_empty() { "" } else { ":" },
            ours.iter().take(8).map(String::as_str).collect::<String>()
        );
    }
    // The same edits applied to an empty file.
    let (mut entry, mut text) = (json!({}), String::new());
    for p in ps {
        let add = if p.hooks() { add_hooks } else { add_mcp };
        match &p.edit {
            Edit::Json(f) => entry = f(entry, add),
            Edit::InPlace(f) if is_json(path) => text = f(&text, add).unwrap_or(text),
            _ => {}
        }
    }
    if let Some(v) = jsonc::parse(&text).ok().filter(|v| *v != json!({})) {
        entry = v;
    }
    match serde_json::to_string_pretty(&entry) {
        Ok(s) if entry != json!({}) => format!("{why}\nAdd this to it yourself:\n{s}"),
        _ => why,
    }
}

pub fn agent(agent: Agent, o: Options, download: impl FnOnce() -> Result<()>) -> Result<()> {
    let exe = this_exe()?;
    let parts = agent.parts(&exe);
    let (add_mcp, add_hooks) = (!o.remove, !o.remove && !o.no_hooks);
    let (mut plans, mut left) = plans(&parts, !o.remove, add_hooks);
    for (path, ..) in &plans {
        say_others(path, o.remove);
    }
    // A file with nothing of ours to take out is not worth a line.
    plans.retain(|(_, what, _, plan)| {
        ![EARLIER_HOOKS, LEFTOVER].contains(&what.as_str()) || *plan != Plan::Unchanged
    });
    if agent == Agent::OpenCode && !o.remove {
        for l in std::env::current_dir().map(|d| opencode_project(&d)).unwrap_or_default() {
            println!("    {l}");
        }
        if !parts.iter().any(|p| p.label == "rules") {
            println!(
                "    no AGENTS.md made: OpenCode reads your ~/.claude/CLAUDE.md only while it has none of its own"
            );
        }
    }
    if !o.remove && !o.many {
        for flag in for_claude(o.all_notes, o.first_note, o.newest) {
            println!("    {flag} is for Claude Code only: nothing of it is set up for {}", agent.name());
        }
    }
    let finished = |left: Vec<String>| match left.is_empty() {
        true => Ok(()),
        false => Err(anyhow::anyhow!("{}", left.join("\n"))),
    };
    if o.dry_run {
        for (path, _, ps, plan) in &plans {
            match plan {
                Plan::Unchanged => println!("{}", unchanged(path)),
                Plan::Write(s) => println!("would write {}:\n{s}", path.display()),
                Plan::Delete if other_text(path, ps) => {
                    println!("would delete {} ({OTHER_TEXT}; a copy is kept beside it)", path.display())
                }
                Plan::Delete => println!("would delete {} (nothing else left in it)", path.display()),
            }
        }
        return finished(left);
    }
    let models = !o.remove && !o.many;
    let total = plans.len() + usize::from(models);
    let mut step = 0;
    if models {
        step += 1;
        println!("{step}/{total} models: checking{}", first_run());
        download()?;
    }
    for (path, what, ps, _) in &plans {
        step += 1;
        // Planned again: the download can take minutes, and the agent may
        // have written to its file meanwhile.
        let more = other_text(path, ps);
        let plan = plan(path, ps, add_mcp, add_hooks).and_then(|p| apply(path, &p).map(|()| p));
        let plan = match &plan {
            Ok(p) => p,
            Err(e) => {
                println!("{step}/{total} {} {what}: {} NOT changed, see below", agent.name(), path.display());
                left.push(by_hand(path, e, ps, add_mcp, add_hooks));
                continue;
            }
        };
        let done = match (plan, o.remove) {
            (Plan::Unchanged, _) if !path.exists() => "is not there; nothing to do".to_string(),
            (Plan::Unchanged, _) => "needs no change".to_string(),
            (Plan::Delete, _) if more => {
                format!("deleted ({OTHER_TEXT}; a copy is {})", sibling(path, "hippo-backup").display())
            }
            (Plan::Delete, _) => "deleted (hippo was all that was in it)".to_string(),
            (Plan::Write(_), false) => "written".to_string(),
            (Plan::Write(_), true) => "hippo removed".to_string(),
        };
        println!("{step}/{total} {} {what}: {} {done}", agent.name(), path.display());
    }
    if !left.is_empty() {
        return finished(left);
    }
    if !o.remove {
        let next = agent.after_note();
        if o.many { println!("    next: {next}") } else { println!("\nDone. {next}") }
    }
    Ok(())
}

/// What would change in an agent's files, and those left for the user.
#[derive(Default)]
pub struct Preview {
    pub lines: Vec<String>,
    pub left: Vec<String>,
}

/// What `setup` (or, with `remove`, taking it out) would do to `agent`'s
/// files, one line each; none when there is nothing to do.
pub fn preview(agent: Agent, remove: bool, no_hooks: bool) -> Result<Preview> {
    let parts = agent.parts(&this_exe()?);
    let mut out = Vec::new();
    let (plans, left) = plans(&parts, !remove, !remove && !no_hooks);
    for (path, _, ps, plan) in plans {
        let what: Vec<&str> = ps.iter().map(|p| p.label).filter(|l| !no_hooks || *l != "hooks").collect();
        let leftover = ps[0].label == LEFTOVER;
        let what = if what == [EARLIER_HOOKS] {
            "the hooks of an earlier version".to_string()
        } else if leftover {
            "MCP server".to_string()
        } else {
            what.join(" and ")
        };
        let p = path.display();
        out.push(match plan {
            Plan::Unchanged => continue,
            Plan::Delete if other_text(path, &ps) => {
                format!("delete {p} ({OTHER_TEXT}; a copy is kept beside it)")
            }
            Plan::Delete => format!("delete {p} (nothing but hippo's {what} is in it)"),
            Plan::Write(_) if remove || leftover => format!("take hippo's {what} out of {p}"),
            Plan::Write(_) if ps[0].label == EARLIER_HOOKS => format!("take {what} out of {p}"),
            Plan::Write(_) if path.exists() => format!("add the {what} to {p}"),
            Plan::Write(_) => format!("create {p} with the {what}"),
        });
    }
    Ok(Preview { lines: out, left })
}

/// Whether Claude Code has the plugin, and no hooks of ours in its settings.
pub fn plugin_only() -> bool {
    let settings = read_config(&settings_path());
    has_plugin(&settings) && !has_our_hooks(&settings)
}

/// What `setup` without an agent says to an option of `for_claude` then.
pub fn plugin_has_one(flag: &str) -> String {
    let (why, flag) = match flag {
        FIRST_NOTE => ("whose hooks do not ask the server", flag.to_string()),
        _ => ("whose one session start hook has no room for the notes", format!("{flag} N")),
    };
    format!(
        "Claude Code has the hippo-mem plugin, {why}. Nothing of it is set up; to have it, remove the plugin and \
         run `hippo-mem setup claude-code {flag}`"
    )
}

/// `preview` for Claude Code.
/// `tokens`, `first`, `newest`: `--all-notes`, `--first-note` and `--newest-notes` as given.
pub fn claude_preview(
    remove: bool,
    no_hooks: bool,
    tokens: Option<usize>,
    first: Option<bool>,
    newest: Option<bool>,
) -> Result<Preview> {
    let exe = this_exe()?;
    let path = settings_path();
    let before = read_config(&path);
    // The plugin has them already.
    if !remove && has_plugin(&before) && !has_our_hooks(&before) {
        return Ok(Preview::default());
    }
    let name = server_name(|n| claude_server(n, true));
    let ours = our_servers(true);
    let add = !remove && !no_hooks;
    let mut specs = claude_specs(&exe);
    let limit = budget_for(tokens, &before);
    let kept = newest.unwrap_or_else(|| newest_notes(&before));
    give_all(&mut specs, &exe, limit, kept);
    ask_server(&mut specs, &exe, first.unwrap_or_else(|| first_note(&before)));
    if add && let Ok(l) = looks(&before, &name) {
        specs.extend(l);
    }
    // As `claude_code` does: with `--no-hooks`, ours go.
    let hooks = [claude_hooks(&path, specs)];
    let (plans, mut left) = plans(&hooks, add, add);
    let mut out = Vec::new();
    let p = path.display();
    let wrong = record_of_wrong_kind();
    // `claude` is asked all the same.
    let but = record_broken().map_or_else(String::new, |why| format!("; but {why}, so that may fail"));
    if remove {
        out.extend(ours.iter().map(|n| format!("remove the MCP server `{n}` (claude mcp remove)")));
        match wrong {
            _ if !record_unreadable() => {}
            Some(why) => left.push(by_hand(&claude_json(), &anyhow::anyhow!(why), &[], false, false)),
            None => out.push(format!("remove the MCP server `{name}` (claude mcp remove{but})")),
        }
    } else if let Some(why) = wrong {
        left.push(format!("{why}, so the MCP server can't be registered; put that file right first"));
    } else if let Some(was) = elsewhere(&name, &exe) {
        out.push(format!(
            "move the MCP server `{name}` from {} to {} (claude mcp remove, then add)",
            server_program(&was),
            exe.display()
        ));
    } else if !claude_registered(&name, &exe) {
        let absent = claude().err().map_or_else(String::new, |why| {
            format!("; {}, so you will be given the command to run", no_claude(why))
        });
        out.push(format!("register the MCP server `{name}` (claude mcp add{absent}{but})"));
    }
    if !remove {
        let old = ours.iter().filter(|n| **n != name);
        out.extend(old.map(|n| format!("remove our MCP server under its other name, `{n}`")));
    }
    if plans.iter().any(|x| x.3 != Plan::Unchanged) {
        out.push(match (remove, path.exists()) {
            (true, _) => format!("take hippo's hooks out of {p}"),
            (false, true) => format!("add the hooks to {p}"),
            (false, false) => format!("create {p} with the hooks"),
        });
        out.extend(default_told(tokens, &before).filter(|_| add));
        if add {
            out.extend(options_told(tokens, first, newest.or((tokens == Some(0)).then_some(kept)), limit));
        }
    }
    Ok(Preview { lines: out, left })
}

/// Antigravity's folders in `~/.gemini`.
const ANTIGRAVITY: [&str; 2] = ["config", "antigravity"];

/// Whether `~/.gemini` holds nothing but Antigravity's; None: it is not there.
fn only_antigravity(dir: &Path) -> Option<bool> {
    let names: Vec<_> = std::fs::read_dir(dir).ok()?.flatten().map(|e| e.file_name()).collect();
    Some(!names.is_empty() && names.iter().all(|n| ANTIGRAVITY.iter().any(|a| n == a)))
}

/// Whether `agent` is used on this computer: it keeps a folder of settings.
pub fn installed(agent: Agent) -> bool {
    let home = user_home();
    let dirs = match agent {
        Agent::ClaudeDesktop => vec![app_config_dir().join("Claude")],
        Agent::Cursor => vec![home.join(".cursor")],
        // Antigravity keeps its own folders in Gemini CLI's.
        Agent::Gemini => return only_antigravity(&home.join(".gemini")) == Some(false),
        Agent::Codex => vec![env_dir("CODEX_HOME", || home.join(".codex"))],
        Agent::VsCode => vec![app_config_dir().join("Code").join("User")],
        Agent::Zed => vec![zed_dir()],
        Agent::Copilot => vec![env_dir("COPILOT_HOME", || home.join(".copilot"))],
        Agent::Factory => vec![home.join(".factory")],
        Agent::Cline => {
            vec![env_dir("CLINE_DIR", || home.join(".cline")), home.join("Documents").join("Cline")]
        }
        Agent::OpenCode => vec![opencode_dir()],
        Agent::Windsurf => vec![devin_dir(), home.join(".codeium").join("windsurf")],
        Agent::Antigravity => ANTIGRAVITY.map(|d| home.join(".gemini").join(d)).to_vec(),
        Agent::Kiro => vec![env_dir("KIRO_HOME", || home.join(".kiro"))],
        Agent::Amp => vec![home.join(".config").join("amp")],
        Agent::QwenCode => vec![env_dir("QWEN_HOME", || home.join(".qwen"))],
    };
    dirs.iter().any(|d| d.is_dir())
}

/// The copies setup kept of files it changed, which are still there.
pub fn backups() -> Vec<PathBuf> {
    beside("hippo-backup")
}

/// What a setup that was stopped left half written.
pub fn unfinished() -> Vec<PathBuf> {
    beside("hippo-tmp")
}

fn beside(suffix: &str) -> Vec<PathBuf> {
    let Ok(exe) = this_exe() else { return Vec::new() };
    let mut out: Vec<PathBuf> =
        AGENTS.iter().flat_map(|a| a.parts(&exe)).map(|p| sibling(&p.path, suffix)).collect();
    out.push(sibling(&settings_path(), suffix));
    out.retain(|p| p.exists());
    out.sort();
    out.dedup();
    out
}

/// How one piece of an integration looks on disk.
pub enum Status {
    Ok,
    /// hippo is there but not as setup would write it now.
    Stale,
    /// It can't work: `doctor` exits with 1.
    Broken,
    Off,
}

/// The program that our server in an agent's file runs, if it is not there.
fn program_gone(p: &Part) -> Option<String> {
    if !p.label.starts_with("MCP server") {
        return None;
    }
    let text = std::fs::read_to_string(&p.path).ok()?;
    let v = config_value(&p.path, &text);
    let keys = SERVER_KEYS.iter().chain(&["mcp_servers"]).map(|k| &v[*k]);
    let mut all = keys.chain([&v["mcp"], &v["mcp"]["servers"]]).filter_map(Value::as_object).flatten();
    let gone = |(n, e): &(&String, &Value)| {
        ours_by_name(n) && namesake::is_our_server_json(e) && place(e) == Place::Gone
    };
    all.find(gone).map(|(_, e)| crate::shell::seen(server_program(e)))
}

/// What `hippo-mem doctor` reports about every agent installed here (one whose
/// config directory exists).
pub fn agents_status() -> Vec<(Status, String)> {
    let Ok(exe) = this_exe() else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for a in AGENTS {
        let parts = a.parts(&exe);
        if !installed(a) {
            continue;
        }
        if a == Agent::OpenCode {
            let here = std::env::current_dir().map(|d| opencode_project(&d)).unwrap_or_default();
            out.extend(here.into_iter().map(|l| (Status::Stale, format!("{} project: {l}", a.name()))));
        }
        for p in parts.iter().filter(|p| p.label != LEFTOVER) {
            let what = format!("{} {}", a.name(), p.label);
            if p.label == EARLIER_HOOKS {
                if plan(&p.path, &[p], false, false).is_ok_and(|x| x != Plan::Unchanged) {
                    out.push((
                        Status::Stale,
                        format!(
                            "{} hooks: {} holds the ones of an earlier version; run `hippo-mem setup {}`",
                            a.name(),
                            p.path.display(),
                            a.arg()
                        ),
                    ));
                }
                continue;
            }
            if let Some(gone) = program_gone(p) {
                out.push((
                    Status::Broken,
                    format!(
                        "{what}: its program is gone ({gone}), named in {}. To mend it: {} setup {}",
                        p.path.display(),
                        crate::onboard::command_name(),
                        a.arg()
                    ),
                ));
                continue;
            }
            // Taking hippo out would change the file: some of it is there.
            let present = plan(&p.path, &[p], false, false).is_ok_and(|x| x != Plan::Unchanged);
            match plan(&p.path, &[p], true, true) {
                Ok(Plan::Unchanged) => out.push((Status::Ok, format!("{what}: {}", p.path.display()))),
                Ok(_) if present => out.push((
                    Status::Stale,
                    format!(
                        "{what}: {} differs from what setup writes (an earlier version, or another binary?); run `hippo-mem setup {}`",
                        p.path.display(),
                        a.arg()
                    ),
                )),
                Ok(_) => out.push((Status::Off, format!("{what}: not set up (`hippo-mem setup {}`)", a.arg()))),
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
    fn the_second_look_asks_the_server_by_its_name() {
        let exe = Path::new("/opt/bin/hippo");
        let theirs = json!({"type": "mcp_tool", "server": "scanner", "tool": "look"});
        let mine = json!({"hooks": {"PostToolUse": [{"matcher": "Write", "hooks": [theirs]}]}});
        let mut specs = claude_specs(exe);
        specs.extend(look_specs(NAME));
        let once = with_nested_hooks(mine.clone(), &specs, true);
        assert_eq!(with_nested_hooks(once.clone(), &specs, true), once, "setup must be idempotent");
        let h = &once["hooks"]["PostToolUseFailure"][0]["hooks"][0];
        assert_eq!((h["server"].as_str(), h["tool"].as_str()), (Some(NAME), Some("look")));
        assert_eq!(h["input"]["event"], "PostToolUseFailure");
        assert_eq!(with_hooks(once, exe, false), mine, "remove restores the original");
        assert_eq!(version_of("2.1.358 (Claude Code)\n"), Some((2, 1, 358)));
        assert!(version_of("2.1.117 (Claude Code)") < Some(MCP_HOOKS_SINCE) && version_of("ok").is_none());
    }

    #[test]
    fn mcp_server_entry_is_added_and_removed_cleanly() {
        let exe = Path::new("/opt/bin/hippo");
        let mine = json!({"theme": "dark", "mcpServers": {"github": {"command": "gh-mcp"}}});
        let added = with_mcp_server(mine.clone(), exe, true);
        assert_eq!(added["mcpServers"]["hippo-mem"]["args"][0], "serve");
        assert_eq!(added["mcpServers"]["github"]["command"], "gh-mcp");
        assert_eq!(with_mcp_server(added.clone(), exe, true), added);
        assert_eq!(with_mcp_server(added, exe, false), mine);
        let old =
            json!({"mcpServers": {"hippo": {"command": "/old/hippo", "args": ["serve"], "env": {"A": "1"}}}});
        let new = with_mcp_server(old, exe, true);
        assert_eq!(new["mcpServers"]["hippo-mem"]["env"]["A"], "1", "{new}");
        assert!(new["mcpServers"].get("hippo").is_none(), "{new}");
        assert_eq!(with_mcp_server(json!({}), exe, false), json!({}));
    }

    #[test]
    fn the_end_of_a_session_is_hooked_only_while_sessions_are_read() {
        let exe = Path::new("/usr/local/bin/hippo");
        let plain = with_hooks(json!({"model": "opus"}), exe, true);
        assert!(plain["hooks"].get("SessionEnd").is_none());
        TEST_CAPTURE.set(true);
        let on = with_hooks(plain.clone(), exe, true);
        assert_eq!(on["hooks"]["SessionEnd"].as_array().unwrap().len(), 1);
        assert_eq!(with_hooks(on.clone(), exe, true), on, "not twice");
        TEST_CAPTURE.set(false);
        assert_eq!(with_hooks(on.clone(), exe, true), plain);
        assert_eq!(with_hooks(on, exe, false), json!({"model": "opus"}));
    }

    #[test]
    fn capture_on_and_off_leaves_all_other_hooks_as_they_are() {
        let exe = Path::new("/usr/local/bin/hippo");
        let theirs = json!({"hooks": [{"type": "command", "command": "~/bin/bye.sh"}]});
        for mine in [json!({}), json!({"hooks": {"SessionEnd": [theirs]}})] {
            let mut all = claude_specs(exe);
            all.extend(look_specs(NAME));
            let set_up = with_nested_hooks(mine.clone(), &all, true);
            let on = with_session_end(set_up.clone(), exe, true);
            let ends = on["hooks"]["SessionEnd"].as_array().unwrap();
            assert_eq!(ends.last().unwrap()["hooks"][0]["command"], "/usr/local/bin/hippo hook session-end");
            for e in ["PostToolUse", "PostToolUseFailure", "PreToolUse", "Stop"] {
                assert_eq!(on["hooks"][e], set_up["hooks"][e], "{e}");
            }
            assert_eq!(with_session_end(on.clone(), exe, true), on, "not twice");
            assert_eq!(with_session_end(on.clone(), exe, false), set_up);
            assert_eq!(with_session_end(set_up.clone(), exe, false), set_up);
            // `hippo-mem setup --remove` knows it, whether capture is on or not.
            assert_eq!(with_nested_hooks(on, &[], false), mine);
        }
    }

    #[test]
    fn all_notes_gets_the_hooks_it_needs_and_keeps_them() {
        let exe = Path::new("/opt/bin/hippo-mem");
        let set = |old: Value, tokens: usize| {
            let mut s = claude_specs(exe);
            give_all(&mut s, exe, tokens, false);
            with_nested_hooks(old, &s, true)
        };
        let mine = json!({"hooks": {"SessionStart": [{"hooks": [{"type": "command", "command": "date"}]}]}});
        let plain = set(mine.clone(), 0);
        assert_eq!((all_notes(&plain), starts(&plain).len()), (Some(0), 1), "off is written");
        let on = set(plain.clone(), 24_000);
        assert_eq!((all_notes(&on), starts(&on).len()), (Some(24_000), crate::whole::hooks(24_000)));
        assert!(starts(&on)[1].ends_with("hook session-start --all-notes 24000 --part 2"));
        assert_eq!(set(on.clone(), all_notes(&on).unwrap()), on, "set up again");
        assert_eq!(set(on.clone(), 2_000), set(plain.clone(), 2_000), "fewer");
        assert_eq!(set(on.clone(), 0), plain, "off");
        assert_eq!(with_nested_hooks(on, &[], false), mine);
    }

    /// Every hook of a new setup names the program as a shell reads it, and is known again.
    #[test]
    fn the_hooks_for_all_notes_are_quoted() {
        let (exe, word) = match cfg!(windows) {
            true => (r"C:\Program Files\hippo\hippo-mem.exe", r#""C:/Program Files/hippo/hippo-mem.exe""#),
            false => ("/opt/my tools/hippo-mem", r#""/opt/my tools/hippo-mem""#),
        };
        let mut s = claude_specs(Path::new(exe));
        let tokens = budget_for(None, &Value::Null);
        give_all(&mut s, Path::new(exe), tokens, false);
        let on = with_nested_hooks(json!({}), &s, true);
        let head = format!("{word} hook session-start --all-notes 4000");
        assert_eq!(starts(&on), [head.clone(), format!("{head} --part 2"), format!("{head} --part 3")]);
        assert!(starts(&on).into_iter().all(namesake::is_our_hook));
        assert_eq!((parts_missing(&on), budget_for(None, &on)), (None, 4_000));
        let set = |n: usize| {
            json!({"hooks": {"SessionStart": [{"hooks": [{"type": "command",
            "command": format!("{word} hook session-start --all-notes {n}")}]}]}})
        };
        assert_eq!([0, 1_500, 24_000].map(|n| budget_for(None, &set(n))), [0, 1_500, 24_000], "kept");
        assert_eq!((budget_for(Some(0), &on), budget_for(Some(90_000), &on)), (0, 24_000), "as given");
        assert_eq!(with_nested_hooks(on, &[], false), json!({}));
    }

    #[test]
    fn first_note_stands_in_the_prompt_hook_until_it_is_turned_off() {
        let exe = Path::new("/opt/bin/hippo-mem");
        let set = |old: &Value, on: Option<bool>| {
            let mut s = claude_specs(exe);
            ask_server(&mut s, exe, on.unwrap_or_else(|| first_note(old)));
            with_nested_hooks(old.clone(), &s, true)
        };
        let mine = json!({"hooks": {"UserPromptSubmit": [{"hooks": [{"type": "command", "command": "date --first-note"}]}]}});
        let plain = set(&mine, None);
        assert!(
            !first_note(&plain) && plain.to_string().contains("hippo-mem hook prompt\""),
            "off by default"
        );
        let on = set(&plain, Some(true));
        assert!(first_note(&on) && on.to_string().contains("hippo-mem hook prompt --first-note\""), "{on}");
        assert_eq!(set(&on, None), on, "set up again");
        assert_eq!(set(&on, Some(false)), plain, "off");
        // Written by hand with a value.
        let by_hand = |v: &str| -> Value {
            serde_json::from_str(
                &on.to_string().replace("prompt --first-note", &format!("prompt --first-note{v}")),
            )
            .unwrap()
        };
        for (v, is) in
            [("=true", true), ("=1", true), ("=on", true), ("=false", false), ("=0", false), ("=x", false)]
        {
            assert_eq!(first_note(&by_hand(v)), is, "{v}");
            assert_eq!(set(&by_hand(v), None), if is { on.clone() } else { plain.clone() }, "{v}");
        }
        assert!(first_word("--first-notes").is_none() && said("0") == Some(false) && said("").is_none());
        assert_eq!(with_nested_hooks(on, &[], false), mine);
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
            added.contains("[mcp_servers.hippo-mem]\ncommand = \"/opt/bin/hippo\"\nargs = [\"serve\"]"),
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
        assert_eq!(added.trim(), "[mcp_servers.hippo-mem]\ncommand = \"/opt/bin/hippo\"\nargs = [\"serve\"]");
        assert_eq!(with_codex_server(&added, exe, false).unwrap(), "");
        // An env table the user added survives a re-run with a new binary.
        let edited = format!("{added}\n[mcp_servers.hippo-mem.env]\nHIPPO_HOME = \"/data\"\n");
        let moved = with_codex_server(&edited, Path::new("/new/hippo"), true).unwrap();
        let doc: toml_edit::DocumentMut = moved.parse().unwrap();
        assert_eq!(doc["mcp_servers"]["hippo-mem"]["command"].as_str(), Some("/new/hippo"));
        assert_eq!(doc["mcp_servers"]["hippo-mem"]["env"]["HIPPO_HOME"].as_str(), Some("/data"));
        // And one it added under our earlier name.
        let old = moved
            .replace("[mcp_servers.hippo-mem", "[mcp_servers.hippo")
            .replace("[mcp_servers.hippo]\n", "[mcp_servers.hippo]\nstartup_timeout_sec = 60\n");
        let new = with_codex_server(&old, exe, true).unwrap();
        let doc: toml_edit::DocumentMut = new.parse().unwrap();
        assert!(doc["mcp_servers"].get("hippo").is_none(), "{new}");
        assert_eq!(doc["mcp_servers"]["hippo-mem"]["env"]["HIPPO_HOME"].as_str(), Some("/data"), "{new}");
        assert_eq!(doc["mcp_servers"]["hippo-mem"]["startup_timeout_sec"].as_integer(), Some(60), "{new}");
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
        assert_eq!(g["mcpServers"]["hippo-mem"]["command"], "/opt/bin/hippo");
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
        let exe = Path::new("/opt/bin/hippo");
        let f = with_copilot_hooks(json!({}), exe, true);
        assert_eq!(with_copilot_hooks(f.clone(), exe, true), f, "idempotent");
        assert_eq!(with_copilot_hooks(f.clone(), exe, false), json!({}));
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
            assert_eq!(added[key]["hippo-mem"]["command"], "/opt/bin/hippo");
            assert_eq!(added[key]["hippo-mem"]["args"], json!(["serve"]));
            for (k, v) in extra.as_object().unwrap() {
                assert_eq!(&added[key]["hippo-mem"][k], v);
            }
            assert_eq!(with_server(added.clone(), key, Some(entry)), added);
            assert_eq!(with_server(added, key, None), mine);
        }
        // What the user added behind `serve` stays, also where the program moved.
        let own = json!(["serve", "--db", "/my.db"]);
        for name in ["hippo-mem", "hippo"] {
            let had =
                json!({"mcpServers": {name: {"command": "/old/hippo-mem", "args": own, "env": {"A": "1"}}}});
            let now = &with_server(had.clone(), "mcpServers", Some(server_entry(exe, json!({}))));
            let text = keeping_server(&had.to_string(), &["mcpServers"], Some(&server_entry(exe, json!({}))));
            for e in [now, &jsonc::parse(&text.unwrap()).unwrap()].map(|c| &c["mcpServers"]["hippo-mem"]) {
                assert_eq!((&e["args"], &e["env"]["A"]), (&own, &json!("1")), "{e}");
                assert_eq!(e["command"], "/opt/bin/hippo");
            }
        }
        // With these the server would not start.
        for args in [json!(["serve", "--db"]), json!(["serve", "--gone-flag"]), json!(["serve", "serve"])] {
            let had = json!({"mcpServers": {"hippo-mem": {"command": "/opt/bin/hippo-mem", "args": args}}});
            let now = with_server(had, "mcpServers", Some(server_entry(exe, json!({}))));
            assert_eq!(now["mcpServers"]["hippo-mem"]["args"], json!(["serve"]));
        }
        let had = r#"{"mcp": {"hippo-mem": {"type": "local", "command": ["/old/hippo-mem", "serve", "--db", "/my.db"]}}}"#;
        let entry = json!({"type": "local", "command": ["/opt/bin/hippo", "serve"]});
        let now = jsonc::parse(&keeping_server(had, &["mcp"], Some(&entry)).unwrap()).unwrap();
        assert_eq!(now["mcp"]["hippo-mem"]["command"], json!(["/opt/bin/hippo", "serve", "--db", "/my.db"]));
        let codex = "[mcp_servers.hippo-mem]\ncommand = \"/old/hippo-mem\"\nargs = [\"serve\", \"--db\", \"/my.db\"]\n";
        let now = with_codex_server(codex, exe, true).unwrap();
        assert!(
            now.contains(r#"args = ["serve", "--db", "/my.db"]"#) && now.contains("/opt/bin/hippo"),
            "{now}"
        );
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
            // The same with the line ends of Windows.
            let (mine, block) = (mine.replace('\n', "\r\n") + "last\r\n", "Call recall.\nTwice.");
            let added = with_block(&mine, block, true);
            assert_eq!(added.matches('\n').count(), added.matches("\r\n").count(), "{added:?}");
            assert_eq!(with_block(&added, block, true), added, "idempotent");
            assert_eq!(with_block(&added, block, false), mine);
        }
    }

    #[test]
    fn rules_block_is_found_after_another_tools_block() {
        let theirs = "<!-- hippo:start -->\nRun `hippo context`.\n<!-- hippo:end -->\n";
        let added = with_block(theirs, "Call recall.", true);
        assert_eq!(with_block(&added, "Call recall.", true), added, "idempotent");
        assert_eq!(with_block(&added, "", false).trim_end(), theirs.trim_end());
        assert_eq!(with_block(theirs, "", false), theirs);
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
        assert_eq!(plan(&part.path, &[&part], false, false).unwrap(), Plan::Unchanged);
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

    #[cfg(unix)]
    #[test]
    fn a_link_with_nothing_but_hippo_in_it_is_emptied() {
        let dir = std::env::temp_dir().join(format!("hippo-setup-link-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("real.json"), "{\"hooks\":1}").unwrap();
        std::os::unix::fs::symlink(dir.join("real.json"), dir.join("settings.json")).unwrap();
        apply(&dir.join("settings.json"), &Plan::Delete).unwrap();
        assert_eq!(std::fs::read_to_string(dir.join("real.json")).unwrap(), "{}\n");
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn empty_lists_of_the_users_stay() {
        let exe = Path::new("/opt/bin/hippo");
        let mine = json!({"hooks": {"Empty": [], "Stop": [{"matcher": "x", "hooks": []}]}});
        let on = with_hooks(mine.clone(), exe, true);
        assert_eq!(on["hooks"]["Empty"], json!([]));
        assert_eq!(on["hooks"]["Stop"][0], mine["hooks"]["Stop"][0]);
        assert_eq!(with_hooks(on, exe, false), mine);
        let mine = json!({"version": 1, "hooks": {"stop": []}});
        assert_eq!(with_cursor_hooks(with_cursor_hooks(mine.clone(), exe, true), exe, false), mine);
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
        let Plan::Write(s) = plan(&path, &refs, true, true).unwrap() else { panic!() };
        assert!(s.contains("// comment") && s.contains("hook prompt"), "{s}");
        std::fs::write(&path, s).unwrap();
        let Plan::Write(s) = plan(&path, &refs, false, false).unwrap() else { panic!("a comment is left") };
        assert!(s.contains("// comment") && !s.contains("hippo"), "{s}");
        std::fs::write(&path, "{ \"a\": ").unwrap();
        assert!(plan(&path, &refs, true, true).is_err(), "what is no JSON is left alone");
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
