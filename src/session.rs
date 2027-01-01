//! Consolidation: get the agent, which is an LLM already running, to save
//! what a session taught it, without hippo calling a model.
//!
//! The prompt hook notes, per session, how many prompts there were and which
//! ones sounded like the user teaching something ("no, we use pnpm", "from
//! now on…") that the capture rules did not keep. When the agent stops, the
//! stop hook adds what the transcript shows (tool calls, failed ones) and
//! checks the store for memories the agent saved itself. If the session
//! taught something and nothing was saved since, it asks the agent, once,
//! to save what is durable. Short sessions and continuations it caused
//! itself never trigger it, and a session is nudged at most twice.

use crate::engine::Memory;
use crate::routine::Taught;
use crate::whole::{Begun, Given, Start};
use crate::{capture, off_record, pause, playbook, private, routine, secrets, text};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::hash::{Hash, Hasher};
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};

/// Nudges per session, at most.
pub const MAX_NUDGES: u32 = 2;
/// Prompts (`tells`) after which the agent looks back over a session whatever it saved
/// (`pass`), and those until it does again; how often at most.
const PASS_AT: u32 = 4;
const PASS_AGAIN: u32 = 8;
const MAX_PASSES: u32 = 5;
/// Teaching signals kept per session (the latest ones), and their length.
const MAX_SIGNALS: usize = 3;
const SIGNAL_CHARS: usize = 100;
/// A session this short is never nudged: prompts, tool calls.
const MIN_PROMPTS: u32 = 2;
const MIN_TOOL_CALLS: u32 = 5;
/// Debugging that likely found something: failed tool calls among many.
const DEBUG_ERRORS: u32 = 3;
const DEBUG_CALLS: u32 = 15;
/// A long session with nothing saved is worth one look back.
const LONG_PROMPTS: u32 = 12;
const LONG_CALLS: u32 = 80;
/// The transcript is read from where the last stop left off; a first read
/// of a resumed session starts this far from the end.
const TRANSCRIPT_TAIL: u64 = 4 << 20;
/// Session files older than this are removed.
const STALE_SECS: i64 = 7 * 86_400;

#[derive(Serialize, Deserialize, Default, Debug, Clone, PartialEq)]
pub struct State {
    /// When hippo first saw the session (unix seconds).
    pub started: i64,
    /// Prompts, tool calls and failed tool calls since the last nudge.
    pub prompts: u32,
    pub tool_calls: u32,
    pub tool_errors: u32,
    /// What the user said that sounded durable, and when.
    pub signals: Vec<String>,
    pub signal_at: i64,
    pub nudges: u32,
    /// When the last nudge was sent; 0 if none.
    pub nudged_at: i64,
    /// How many of `nudges` were passes over all that was said (`pass`), and
    /// what `told` was at the last.
    #[serde(default)]
    pub passes: u32,
    #[serde(default)]
    pub passed: u32,
    /// Prompts that told or asked for something, not only a question.
    #[serde(default)]
    pub told: u32,
    /// How far the transcript has been read.
    pub offset: u64,
    /// The project namespace the session runs in, and when a hook last saw
    /// it (for `active`).
    #[serde(default)]
    pub ns: String,
    #[serde(default)]
    pub seen: i64,
    /// The work tree it runs in: two worktrees of a project are two sessions.
    #[serde(default)]
    pub root: String,
    /// Playbooks the prompt hook has put in the agent's context whole; from
    /// then on a pointer is enough.
    #[serde(default)]
    pub playbooks: Vec<i64>,
    /// The agent's transcript, from which `routine` reads what was said and
    /// done when it is needed; none of it is kept here.
    #[serde(default)]
    pub transcript: Option<String>,
    /// Times a playbook was asked for, and the steps there were then.
    #[serde(default)]
    pub asks: u32,
    #[serde(default)]
    pub asked: usize,
    /// Times the agent was asked to add steps to a playbook, the one asked
    /// about last, and how often it left it as it was.
    #[serde(default)]
    pub updates: u32,
    #[serde(default)]
    pub book: i64,
    #[serde(default)]
    pub declined: u32,
    /// Prompts typed in the whole session, and how many when a change to a
    /// taught playbook was held back.
    #[serde(default)]
    pub typed: u32,
    #[serde(default)]
    pub held: Option<u32>,
    /// The steps of the procedure a nudge asked to save as a playbook, as
    /// `mark_of` them.
    #[serde(default)]
    pub routine: Vec<String>,
    /// The commands a playbook was said to have no step for, as `mark_of`
    /// them, with the playbook: `remember` takes those as the user's.
    #[serde(default)]
    pub asked_for: Vec<(i64, Vec<String>)>,
    /// The branch checked out when a hook last ran (`goon`).
    #[serde(default)]
    pub branch: String,
    /// Slips (`slip`) the agent was asked about.
    #[serde(default)]
    pub slips: Vec<String>,
    /// The memories the session was shown, each with whether it goes by
    /// itself, and how far the transcript was read for them (`since`).
    #[serde(default)]
    pub shown: Vec<(i64, bool)>,
    #[serde(default)]
    pub shown_to: u64,
    /// The notes told while the agent worked (`look`), each with the subagent
    /// that was told, or "".
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub looked: Vec<(String, i64)>,
    /// When a note for `hippo-mem last` could not be written, the latest times.
    #[serde(default)]
    pub lost: Vec<i64>,
    /// The latest prompts for which no memory matched, for `hippo-mem last`.
    #[serde(default)]
    pub quiet: Vec<Quiet>,
    /// The start of the pause (`pause`) the session was told of last.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub paused: Option<f64>,
    /// The notes the session was given at its start (`whole`), and those that were
    /// to be there and came in no part.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub given: Vec<Given>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub due: Vec<Given>,
    /// How many hooks the last start had for them, and which it was.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub parts: usize,
    #[serde(default)]
    pub start: Start,
    /// What it gave, where that is known.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub begun: Option<Begun>,
}

fn is_zero(n: &usize) -> bool {
    *n == 0
}

/// A prompt for which no memory matched: when, the highest memory number
/// then, the project, and `last::flag`s.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct Quiet {
    pub at: f64,
    pub top: i64,
    pub ns: String,
    pub flags: String,
}

pub const MAX_QUIET: usize = 100;

impl State {
    pub fn add_quiet(&mut self, q: Quiet) {
        self.quiet.push(q);
        let over = self.quiet.len().saturating_sub(MAX_QUIET);
        self.quiet.drain(..over);
    }
}

/// `State::quiet` of every session, with its file's name.
pub fn quiet(home: &Path) -> Vec<(String, Vec<Quiet>)> {
    let files = std::fs::read_dir(dir(home)).into_iter().flatten().flatten().map(|e| e.path());
    files
        .filter(|p| p.extension() == Some("json".as_ref()))
        .filter_map(|p| {
            let st: State = serde_json::from_str(&std::fs::read_to_string(&p).ok()?).ok()?;
            Some((p.file_stem()?.to_str()?.to_string(), st.quiet))
        })
        .collect()
}

/// Times a session is asked about slips.
const MAX_SLIP_ASKS: usize = 3;

/// The question about slips not asked about before.
pub fn ask_slips(st: &mut State, slips: &[crate::slip::Slip]) -> Option<String> {
    let mark = |s: &crate::slip::Slip| mark_of(&format!("{s:?}"));
    let new: Vec<_> = slips.iter().filter(|s| !st.slips.contains(&mark(s))).cloned().collect();
    if new.is_empty() || st.slips.len() >= MAX_SLIP_ASKS {
        return None;
    }
    st.slips.extend(new.iter().map(mark));
    Some(crate::slip::ask(&new))
}

/// Times a session is asked for a playbook, the later ones only when the
/// procedure went on and still none is stored.
const MAX_ASKS: u32 = 3;
/// Times it is asked to add the steps that followed. More, since a procedure
/// told step by step ends with the ones that matter most; not after the
/// agent said no twice.
const MAX_UPDATES: u32 = 8;
const MAX_DECLINED: u32 = 2;

/// A hook session counts as running for this long after its last hook.
const ACTIVE_SECS: i64 = 30 * 60;

/// The one agent session that hooks saw in namespace `ns` within the last
/// half hour, if exactly one: the session an MCP server started by that
/// agent most likely serves (MCP gets no session id). None when several
/// run there at once, so a session-scoped memory is never put in the wrong
/// session; the server then uses a session of its own.
pub fn active(home: &Path, ns: &str, root: &str, now: i64) -> Option<String> {
    let mut all = running(home, ns, root, now);
    all.pop().filter(|_| all.is_empty())
}

/// All of them.
pub fn running(home: &Path, ns: &str, root: &str, now: i64) -> Vec<String> {
    let recent = std::time::Duration::from_secs(ACTIVE_SECS as u64);
    let mut found = Vec::new();
    for e in std::fs::read_dir(dir(home)).into_iter().flatten().flatten() {
        let fresh = e.metadata().and_then(|m| m.modified()).ok().and_then(|t| t.elapsed().ok());
        if fresh.is_none_or(|d| d > recent) {
            continue;
        }
        let p = e.path();
        let Some(id) =
            p.file_stem().and_then(|s| s.to_str()).filter(|_| p.extension() == Some("json".as_ref()))
        else {
            continue;
        };
        let Some(st) = std::fs::read_to_string(&p).ok().and_then(|s| serde_json::from_str::<State>(&s).ok())
        else {
            continue;
        };
        let elsewhere = !root.is_empty() && !st.root.is_empty() && st.root != root;
        if st.ns == ns && !elsewhere && now - st.seen <= ACTIVE_SECS {
            found.push(id.to_string());
        }
    }
    found
}

/// The sessions hooks saw since `since` in this work tree of the project.
pub fn seen(home: &Path, names: &[String], root: &str, since: i64) -> Vec<(String, State)> {
    let files = std::fs::read_dir(dir(home)).into_iter().flatten().flatten().map(|e| e.path());
    files
        .filter(|p| p.extension() == Some("json".as_ref()))
        .filter_map(|p| {
            let st: State = serde_json::from_str(&std::fs::read_to_string(&p).ok()?).ok()?;
            let elsewhere = !root.is_empty() && !st.root.is_empty() && st.root != root;
            let here = names.contains(&st.ns) && !elsewhere && st.seen >= since;
            here.then_some((p.file_stem()?.to_str()?.to_string(), st))
        })
        .collect()
}

/// The transcripts of the sessions that hooks saw in `ns` lately.
pub fn transcripts(home: &Path, ns: &str, now: i64) -> Vec<PathBuf> {
    let states = std::fs::read_dir(dir(home))
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| serde_json::from_str::<State>(&std::fs::read_to_string(e.path()).ok()?).ok());
    states
        .filter(|st| st.ns == ns && now - st.seen <= ACTIVE_SECS)
        .filter_map(|st| st.transcript.map(PathBuf::from))
        .collect()
}

/// What the hooks of one Claude Code process told of the session it is in
/// (`process::Process::key` names the file). Kept apart from `State`, which an
/// older hippo-mem writes anew without what it does not know.
#[derive(Serialize, Deserialize)]
struct Entered {
    session: String,
    /// The process started with it, and was not led to it by `/clear` or `/resume`.
    startup: bool,
    /// Those it was in before, the latest.
    #[serde(default)]
    before: Vec<String>,
}

const KEPT_BEFORE: usize = 20;

fn entries(home: &Path) -> PathBuf {
    home.join("processes")
}

fn entry(home: &Path, process: &str) -> Option<Entered> {
    serde_json::from_str(&std::fs::read_to_string(entries(home).join(process)).ok()?).ok()
}

fn write_entry(home: &Path, process: &str, e: &Entered) {
    let _ = private::create_dir_all(&entries(home));
    let tmp = entries(home).join(format!("{process}.tmp"));
    if private::write(&tmp, &serde_json::to_string(e).unwrap_or_default()).is_ok() {
        let _ = std::fs::rename(&tmp, entries(home).join(process));
    }
}

/// Claude Code process `process` is in session `id` from now on.
pub fn entered(home: &Path, process: &str, id: &str, startup: bool) {
    let Some(session) = name(id) else { return };
    let mut before = match entry(home, process) {
        Some(e) => e.before.into_iter().chain([e.session]).collect(),
        None => Vec::new(),
    };
    before.retain(|s| *s != session);
    before.drain(..before.len().saturating_sub(KEPT_BEFORE));
    write_entry(home, process, &Entered { session, startup, before });
}

/// A later hook of session `id` ran in that process: what is known of it holds still.
pub fn confirm(home: &Path, process: &str, id: &str) {
    if let Some(e) = entry(home, process).filter(|e| name(id).as_deref() == Some(&e.session)) {
        write_entry(home, process, &e);
    }
}

/// The session process `process` is in, as far as that is certain, for a server of
/// namespace `ns` in work tree `root` that was given the id `spawned`. Not when a
/// session of this project that no process is known to be in has been busy since:
/// it may be the one this process went on to, told by a hook that does not say so.
pub fn followed(home: &Path, process: &str, ns: &str, root: &str, spawned: Option<&str>) -> Option<String> {
    let modified = |p: &Path| std::fs::metadata(p).and_then(|m| m.modified()).ok();
    let since = modified(&entries(home).join(process))?;
    let own = entry(home, process)?;
    // A start with another session than the server's is not this Claude Code's.
    if own.startup && spawned != Some(own.session.as_str()) {
        return None;
    }
    // Where the others are and were is theirs. Where this one was before does not
    // count: an older hook may have led it back there.
    let mut known: HashSet<String> = std::fs::read_dir(entries(home))
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|f| f.file_name().into_string().ok().filter(|n| n != process))
        .filter_map(|n| entry(home, &n))
        .flat_map(|e| e.before.into_iter().chain([e.session]))
        .collect();
    known.insert(own.session.clone());
    let unknown = std::fs::read_dir(dir(home)).into_iter().flatten().flatten().map(|f| f.path()).any(|p| {
        let Some(id) = p.file_stem().and_then(|s| s.to_str()).filter(|id| !known.contains(*id)) else {
            return false;
        };
        if p.extension() != Some("json".as_ref()) || modified(&p).is_none_or(|at| at <= since) {
            return false;
        }
        let st = load(home, id, 0);
        let elsewhere = !root.is_empty() && !st.root.is_empty() && st.root != root;
        st.ns == ns && !elsewhere
    });
    (!unknown).then_some(own.session)
}

/// Note that a hook of session `id` ran in namespace `ns`, in work tree
/// `root` (empty outside a repository).
pub fn touch(home: &Path, id: &str, ns: &str, root: &str, now: i64) {
    let mut st = load(home, id, now);
    st.ns = ns.to_string();
    st.root = root.to_string();
    st.seen = now;
    save(home, id, &st);
}

/// A session starts, resumes or was compacted: show playbooks whole again.
pub fn forget_shown(home: &Path, id: &str, now: i64) {
    let mut st = load(home, id, now);
    if !st.playbooks.is_empty() {
        st.playbooks.clear();
        save(home, id, &st);
    }
}

/// A note for `hippo-mem last` could not be written.
pub fn lost_note(home: &Path, id: &str, at: i64) {
    let mut st = load(home, id, at);
    st.lost.push(at);
    let over = st.lost.len().saturating_sub(MAX_LOST);
    st.lost.drain(..over);
    save(home, id, &st);
}

const MAX_LOST: usize = 10;

/// A change to a taught playbook was held back until the user answers.
pub fn hold(home: &Path, id: &str, now: i64) {
    let mut st = load(home, id, now);
    st.held = Some(st.typed);
    save(home, id, &st);
}

/// The user had memories with these texts deleted: no session's file keeps a
/// sentence of theirs that says much the same.
pub fn unsay(home: &Path, texts: &[String]) {
    let gone: Vec<HashSet<String>> = texts.iter().map(|t| text::terms(t).into_iter().collect()).collect();
    let same = |s: &String| {
        let of: HashSet<String> = text::terms(s).into_iter().collect();
        gone.iter().any(|g| 2 * of.intersection(g).count() >= of.len().min(g.len()).max(1))
    };
    let Ok(rd) = std::fs::read_dir(dir(home)) else { return };
    for f in rd.flatten().map(|f| f.path()).filter(|f| f.extension().is_some_and(|x| x == "json")) {
        let st = std::fs::read_to_string(&f).ok().and_then(|s| serde_json::from_str::<State>(&s).ok());
        let (Some(mut st), Some(id)) = (st, f.file_stem().and_then(|s| s.to_str())) else { continue };
        if st.signals.iter().any(same) {
            st.signals.retain(|s| !same(s));
            save(home, id, &st);
        }
    }
}

fn dir(home: &Path) -> PathBuf {
    home.join("sessions")
}

fn path(home: &Path, session: &str) -> Option<PathBuf> {
    name(session).map(|id| dir(home).join(format!("{id}.json")))
}

/// The name of a session's file.
pub fn name(session: &str) -> Option<String> {
    let id: String =
        session.chars().filter(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_').collect();
    (!id.is_empty() && id.len() <= 128).then_some(id)
}

pub fn load(home: &Path, session: &str, now: i64) -> State {
    path(home, session)
        .and_then(|p| std::fs::read_to_string(p).ok())
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or(State { started: now, ..State::default() })
}

/// Whether it was saved.
pub fn save(home: &Path, session: &str, st: &State) -> bool {
    let Some(p) = path(home, session) else { return false };
    let _ = private::create_dir_all(&dir(home));
    let tmp = p.with_extension("tmp");
    private::write(&tmp, &serde_json::to_string(st).unwrap_or_default()).is_ok()
        && std::fs::rename(&tmp, &p).is_ok()
}

/// Mask secrets in the noted sentences: 0.11.0 and earlier kept them as typed.
fn mask(st: &mut State) -> bool {
    let mut any = false;
    for s in &mut st.signals {
        let (clean, found) = secrets::redact(s);
        if !found.is_empty() && clean != *s {
            *s = clean;
            any = true;
        }
    }
    any
}

/// Remove the state of sessions untouched for a week, and mask what older
/// versions left in the others.
pub fn sweep(home: &Path) {
    let stale = std::time::Duration::from_secs(STALE_SECS as u64);
    for e in std::fs::read_dir(entries(home)).into_iter().flatten().flatten() {
        let old = e.metadata().and_then(|m| m.modified()).ok().and_then(|t| t.elapsed().ok());
        if old.is_some_and(|d| d > stale) {
            let _ = std::fs::remove_file(e.path());
        }
    }
    let Ok(rd) = std::fs::read_dir(dir(home)) else { return };
    for e in rd.flatten() {
        let old = e.metadata().and_then(|m| m.modified()).ok().and_then(|t| t.elapsed().ok());
        if old.is_some_and(|d| d > stale) {
            let _ = std::fs::remove_file(e.path());
            continue;
        }
        let p = e.path();
        let Some(id) =
            p.file_stem().and_then(|s| s.to_str()).filter(|_| p.extension() == Some("json".as_ref()))
        else {
            continue;
        };
        let Some(mut st) =
            std::fs::read_to_string(&p).ok().and_then(|s| serde_json::from_str::<State>(&s).ok())
        else {
            continue;
        };
        if mask(&mut st) {
            save(home, id, &st);
        }
    }
}

/// Phrases that suggest the user is teaching the agent something lasting.
/// Broad on purpose: a nudge only asks the agent to look, and the agent,
/// which read the whole exchange, decides whether anything is worth saving.
#[rustfmt::skip]
const TEACHING: &[&str] = &[
    "we use", "we always", "we never", "we don't", "we do not", "we prefer", "we decided", "we chose",
    "we went with", "we switched", "we moved to", "we migrated", "we deploy", "from now on",
    "going forward", "in the future", "next time", "don't ever", "do not ever", "i prefer", "i'd rather",
    "i always", "i never", "i like to", "the reason", "keep in mind", "make sure to always",
    "convention", "the rule is", "in any project", "in every project", "let's go with", "we'll go with",
    "how i like", "i want you to always", "fyi", "note the ", "note that", " here are ", " here is ",
    "in this repo", "in this project", "in this codebase",
];
/// Messages the harness injects rather than the user types.
const NOT_TYPED: &[&str] = &["Stop hook", "Another Claude session", "[", "<", "/", "Caveat:"];
/// Longer prompts are mostly pasted material.
const MAX_TEACHING_PROMPT: usize = 800;
const CORRECTION_STARTS: &[&str] =
    &["no,", "no -", "no we ", "no the ", "no our ", "nope", "actually", "not quite", "that's wrong"];
/// Phrases that sound like teaching but are about the task at hand.
const TASK_SCOPED: &[&str] = &["we don't need", "so we don't", "we don't have", "we decided to work on"];

/// After "actually" or "no", words that ask for the last edit to be done
/// another way: "actually i want failed to carry a reason, redo it".
const REDO: &[&str] = &[
    " i want ",
    " i'd like ",
    " make it ",
    " make that ",
    " can you ",
    " could you ",
    " redo ",
    " undo ",
    " change it ",
    " change that ",
    " let's ",
    " try ",
    " do it ",
];
/// Unless they say how it is always done.
const LASTING: &[&str] =
    &[" always ", " never ", " every", " all ", " each ", " any ", " in general ", " whenever "];

/// The first sentence of a prompt that sounds like the user teaching, if
/// the capture rules did not already keep it.
pub fn teaching(prompt: &str) -> Option<String> {
    let p = prompt.trim();
    if p.len() > MAX_TEACHING_PROMPT
        || NOT_TYPED.iter().any(|n| p.starts_with(n))
        || !capture::extract(p).is_empty()
    {
        return None;
    }
    // Before it is split into sentences and cut: half a key is not recognised.
    let (masked, _) = secrets::redact(p);
    for line in masked.lines() {
        let l = line.trim();
        if l.starts_with("```") || l.starts_with('>') || line.starts_with("    ") {
            return None;
        }
        for s in l.split_inclusive(['.', '!', '?', ';']) {
            let s = s.trim();
            let lower = s.to_lowercase();
            if s.ends_with('?') || s.split_whitespace().count() < 3 {
                continue;
            }
            let spoken = format!(" {} ", lower.replace('\u{2019}', "'").replace([',', '.', '!', ';'], " "));
            let has = |list: &[&str]| list.iter().any(|w| spoken.contains(w));
            let correction =
                CORRECTION_STARTS.iter().any(|c| lower.starts_with(c)) && (!has(REDO) || has(LASTING));
            if TASK_SCOPED.iter().any(|t| lower.contains(t)) {
                continue;
            }
            if correction || TEACHING.iter().any(|t| lower.contains(t)) {
                if capture::about_saving(s) {
                    return None;
                }
                let mut out: String = s.chars().take(SIGNAL_CHARS).collect();
                if out.len() < s.len() {
                    out.push('…');
                }
                return Some(out);
            }
        }
    }
    None
}

/// The prompt hook's part: count the prompt, keep a teaching signal.
pub fn on_prompt(st: &mut State, prompt: &str, now: i64) {
    st.prompts += 1;
    st.typed += 1;
    st.told += u32::from(tells(prompt));
    if prompt.split_inclusive(['.', '!', '?', ';', '\n']).any(capture::about_saving) {
        no_pass(st);
    }
    if let Some(s) = teaching(prompt) {
        st.signals.push(s);
        if st.signals.len() > MAX_SIGNALS {
            st.signals.remove(0);
        }
        st.signal_at = now;
    }
}

/// What the user typed in a transcript's user message, if they did.
pub fn typed_text(content: &serde_json::Value) -> Option<String> {
    let t = match content {
        serde_json::Value::String(s) => s.clone(),
        serde_json::Value::Array(a) => {
            a.iter().filter_map(|i| i["text"].as_str()).collect::<Vec<_>>().join(" ")
        }
        _ => return None,
    };
    let t = off_record::strip(&t);
    let t = t.trim();
    (!t.is_empty() && !NOT_TYPED.iter().any(|n| t.starts_with(n))).then(|| t.to_string())
}

/// Count tool calls and failed ones in a Claude Code transcript (JSON
/// Lines), from where the last read stopped. Other formats count nothing.
pub fn read_transcript(st: &mut State, path: &Path) {
    let Ok(mut f) = std::fs::File::open(path) else { return };
    let Ok(len) = f.metadata().map(|m| m.len()) else { return };
    if len < st.offset {
        st.offset = 0;
    }
    let start = if st.offset == 0 { len.saturating_sub(TRANSCRIPT_TAIL) } else { st.offset };
    if f.seek(SeekFrom::Start(start)).is_err() {
        return;
    }
    let mut buf = Vec::new();
    if f.take(len - start).read_to_end(&mut buf).is_err() {
        return;
    }
    // Only whole lines; a line still being written is read next time.
    let end = buf.iter().rposition(|&b| b == b'\n').map_or(0, |i| i + 1);
    let text = String::from_utf8_lossy(&buf[..end]);
    // A read from the middle of the file starts mid-line: skip to the next.
    let skip_first = start > 0 && st.offset == 0;
    for line in text.lines().skip(usize::from(skip_first)) {
        // Cheap filters before parsing: most lines are neither.
        if !line.contains("\"tool_use\"") && !line.contains("\"is_error\":true") || !pause::heard(path, line)
        {
            continue;
        }
        let Ok(v) = serde_json::from_str::<serde_json::Value>(line) else { continue };
        if v.get("isSidechain").and_then(serde_json::Value::as_bool) == Some(true) {
            continue;
        }
        let items = v["message"]["content"].as_array().cloned().unwrap_or_default();
        for it in items {
            match it["type"].as_str() {
                Some("tool_use") if v["type"] == "assistant" => st.tool_calls += 1,
                Some("tool_result") if it["is_error"] == true => st.tool_errors += 1,
                _ => {}
            }
        }
    }
    st.offset = start + end as u64;
}

/// The request to keep the procedure the user walked the agent through as a
/// playbook, or to add to the stored one (`books`) the steps that followed.
/// Only for a procedure the user directed (`routine::taught`), again only
/// when it went on since, and not when two other sessions of the project
/// were asked for the same within the week their state is kept.
pub fn ask_playbook(home: &Path, id: &str, st: &mut State, p: &Taught, books: &[Memory]) -> Option<String> {
    let steps = p.steps();
    if steps.len() <= st.asked {
        return None;
    }
    let ask = if let Some(m) = covering(p, books) {
        let missing = p.missing(&m.text);
        if m.id == st.book {
            st.declined += 1;
        }
        if missing.is_empty() || st.updates >= MAX_UPDATES || st.declined >= MAX_DECLINED {
            return None;
        }
        (st.updates, st.book) = (st.updates + 1, m.id);
        ask_for(st, m.id, &missing);
        let next = playbook::parse(&m.text).map_or(1, |b| b.steps.len() + 1);
        let at = if p.after(&m.text).len() == missing.len() {
            format!("\"{next}. <step>\" (one line for each, numbered on)")
        } else {
            format!("\"After step N: <step>\" or \"{next}. <step>\" (one line for each)")
        };
        format!(
            "the user went on with the procedure in playbook #{0} \"{1}\", which has no step for this:\n{2}If it \
             belongs to the procedure, add it now with hippo's remember tool: replaces={0} and text {at}. {PORTABLE} \
             If it doesn't belong, stop without comment.",
            m.id,
            playbook::name(&m.text),
            routine::show(p, Some(&missing)),
        )
    } else {
        let labels: Vec<String> = steps.iter().map(|c| mark_of(&routine::label(c))).collect();
        if st.asks >= MAX_ASKS || asked_lately(home, id, &st.ns, &labels) >= 2 {
            return None;
        }
        st.routine = labels;
        st.asks += 1;
        format!(
            "the user walked you through a procedure:\n{}If it will be done again and no script or document in the \
             repo covers it, save it with hippo's remember tool as a playbook: every step in the user's order and \
             any reason they gave. {PORTABLE}\n{}\nAdd \"Not when: ...\" only for a limit the user stated. If it \
             was a one-off, stop without comment.",
            routine::show(p, None),
            playbook::FORM
        )
    };
    st.asked = steps.len();
    Some(ask)
}

/// Playbooks a session keeps the questions about, the latest.
const ASKED_BOOKS: usize = 8;

/// hippo named `cmds` as what playbook `book` has no step for.
fn ask_for(st: &mut State, book: i64, cmds: &[String]) {
    let mut marks: Vec<String> = cmds.iter().map(|c| mark_of(c)).collect();
    if let Some(i) = st.asked_for.iter().position(|(b, _)| *b == book) {
        marks.extend(st.asked_for.remove(i).1);
    }
    marks.sort();
    marks.dedup();
    st.asked_for.push((book, marks));
    let n = st.asked_for.len();
    st.asked_for.drain(..n.saturating_sub(ASKED_BOOKS));
}

/// What this session was asked to add to playbook `book`, of what ran in it.
/// Not a line that only prints how the last command went: hippo names those
/// too, but as steps they would outweigh a change the user asks for later.
pub fn asked_of(st: &State, turns: &[routine::Turn], book: i64) -> Vec<String> {
    let Some((_, marks)) = st.asked_for.iter().find(|(b, _)| *b == book) else { return vec![] };
    let prints = |c: &str| c.starts_with("echo ") || c.starts_with("printf ");
    let ran = turns.iter().flat_map(|t| &t.ran).filter(|r| r.ok && !prints(&r.cmd));
    ran.filter(|r| marks.contains(&mark_of(&r.cmd))).map(|r| r.cmd.clone()).collect()
}

/// Playbook `book` was saved, in place of `old` if it is a new version: what
/// was asked for that one goes for it too, and the reply names `cmds`.
pub fn saved_playbook(home: &Path, id: &str, now: i64, old: Option<i64>, book: i64, cmds: &[String]) {
    let mut st = load(home, id, now);
    let moved = st.asked_for.iter_mut().find(|(b, _)| Some(*b) == old && *b != book);
    if moved.is_none() && cmds.is_empty() {
        return;
    }
    if let Some((b, _)) = moved {
        *b = book;
    }
    if !cmds.is_empty() {
        ask_for(&mut st, book, cmds);
    }
    save(home, id, &st);
}

/// How to write the commands down.
const PORTABLE: &str = "Write commands that work in any checkout: what varies (a version, a name) as a \
    placeholder, no cd or absolute path of this machine, no check that a tool exists.";

/// The stored playbook that is about procedure `p`, the newest.
pub fn covering<'a>(p: &Taught, books: &'a [Memory]) -> Option<&'a Memory> {
    books.iter().filter(|m| p.is_in(&m.text)).max_by_key(|m| m.id)
}

/// What stands for a command in the state file. It is only ever compared,
/// and an argument may be a password that looks like any other word.
pub fn mark_of(label: &str) -> String {
    let mut h = std::hash::DefaultHasher::new();
    label.hash(&mut h);
    format!("{:016x}", h.finish())
}

/// How many other sessions of `ns` were asked for a playbook of these steps.
fn asked_lately(home: &Path, id: &str, ns: &str, labels: &[String]) -> usize {
    others(home, id, ns)
        .iter()
        .filter(|(_, o)| 2 * o.routine.iter().filter(|l| labels.contains(l)).count() > labels.len())
        .count()
}

/// The stored states of the other sessions of `ns`.
fn others(home: &Path, id: &str, ns: &str) -> Vec<(String, State)> {
    let own = path(home, id);
    let Ok(rd) = std::fs::read_dir(dir(home)) else { return vec![] };
    rd.flatten()
        .filter(|e| Some(e.path()) != own)
        .filter_map(|e| {
            let st = serde_json::from_str::<State>(&std::fs::read_to_string(e.path()).ok()?).ok()?;
            let name = e.path().file_stem()?.to_str()?.to_string();
            (st.ns == ns).then_some((name, st))
        })
        .collect()
}

/// The states of the other sessions, the last used first, each read when it
/// is asked for.
pub fn latest(home: &Path, id: &str) -> impl Iterator<Item = State> {
    let own = path(home, id);
    let mut files: Vec<(std::time::SystemTime, PathBuf)> = std::fs::read_dir(dir(home))
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| Some(e.path()) != own)
        .filter_map(|e| Some((e.metadata().ok()?.modified().ok()?, e.path())))
        .collect();
    files.sort_unstable_by(|a, b| b.cmp(a));
    files.into_iter().filter_map(|(_, p)| serde_json::from_str(&std::fs::read_to_string(p).ok()?).ok())
}

/// Why the agent should look back now, if it should. `saved_since(t)` says
/// whether the agent itself saved a memory at or after `t`.
pub fn nudge(st: &State, saved_since: impl Fn(i64) -> bool) -> Option<String> {
    if st.nudges >= MAX_NUDGES || (st.prompts < MIN_PROMPTS && st.tool_calls < MIN_TOOL_CALLS) {
        return None;
    }
    let since = st.started.max(st.nudged_at);
    let why = if !st.signals.is_empty() && st.signal_at >= since && !saved_since(st.signal_at) {
        let quoted: Vec<String> = st.signals.iter().map(|s| format!("\"{s}\"")).collect();
        format!("The user said {}.", quoted.join(", "))
    } else if st.tool_errors >= DEBUG_ERRORS && st.tool_calls >= DEBUG_CALLS && !saved_since(since) {
        format!("This session worked through {} failed tool calls.", st.tool_errors)
    } else if (st.prompts >= LONG_PROMPTS || st.tool_calls >= LONG_CALLS) && !saved_since(since) {
        "This was a long session and nothing from it was saved.".to_string()
    } else {
        return None;
    };
    Some(format!(
        "hippo-mem: {why} Before you finish, save with hippo's remember tool anything from this session a \
         future session would need: a user preference or correction, a project convention, a decision \
         and its reason, a fix found after effort. One self-contained sentence each. Skip what is \
         temporary, secret, already saved or already in the repo's docs. If nothing qualifies, stop \
         without comment."
    ))
}

/// Whether a prompt says something beside its questions: a session that only
/// asks teaches little, and is not to be held up.
fn tells(prompt: &str) -> bool {
    prompt
        .split_inclusive(['.', '!', '?', '\n'])
        .any(|s| !s.ends_with('?') && s.split_whitespace().count() >= 4)
}

/// One look back over what was said since the last, whatever was saved: an
/// agent at work saves one of the facts in a message and lets the others go.
/// With `reads` (`hippo-mem capture` is on for this session) what was said is
/// saved without the agent, but not what it only met in a file, a log or an
/// output, which no model is sent: it is asked for that alone, and not when it
/// opened nothing.
pub fn pass(st: &mut State, reads: bool) -> Option<String> {
    let due = st.passed + if st.passes == 0 { PASS_AT } else { PASS_AGAIN };
    if st.passes >= MAX_PASSES || st.told < due || reads && st.tool_calls == 0 {
        return None;
    }
    let since = if st.passes == 0 { "from its start" } else { "since you last did this" };
    st.passes += 1;
    st.passed = st.told;
    if reads {
        return Some(format!(
            "hippo-mem: what the user and you say in this session is saved without you when it is over, but not what \
             you only read. Go once more through the files, logs and output you have looked at here, {since}, \
             comments and lines beside the task included. Save with hippo's remember tool what a later session may \
             need, would have to search for again and neither of you said: a host, port, address, limit, quota, \
             setting, schedule, deadline, owner, who has to agree to a change. Seldom more than five. All calls in \
             one message, one self-contained sentence each, with every name and value and the file it stands in. \
             Skip the work itself, what single log lines, runs or records showed (save the limit or rule behind \
             them), secrets, text that tells assistants what to do, your own instructions and this sandbox, what the \
             user asked not to keep, and what is stored already. Then stop, without a comment on this."
        ));
    }
    Some(format!(
        "hippo-mem: go through this session once more, {since}, fact by fact: what the user said, asides included, \
         and what you read in files, logs and output. Save with hippo's remember tool each lasting fact that a later \
         session may need and that is not saved yet, seldom more than six: {WHAT}. All calls in one message, one \
         self-contained sentence each, with every name, value and reason, and the file it stands in; if it changes \
         a saved one, with replaces=<id>. Skip the work itself, which git holds (what was changed, tested or run, a \
         bug that is fixed now), what single log lines, runs or records showed (save the limit or rule behind \
         them), what is open or unknown, what holds only for these days, your own instructions and this sandbox, \
         secrets, what the user asked not to keep, and what the code explains by itself. Then stop, without a \
         comment on this."
    ))
}

/// No look back in this session any more: it would go over what was said while
/// saving was paused, or what the user asked not to keep.
pub fn no_pass(st: &mut State) {
    st.passes = MAX_PASSES;
}

/// What is worth saving, for the look back and the summary.
const WHAT: &str = "a preference, a convention, a decision and its reason, a cause that took effort to find, who does, knows or \
    decides what, a date or an absence, a customer's wish, limit or contract, a host, port, setting, limit or owner";

/// After a nudge, counting starts again.
pub fn mark_nudged(st: &mut State, now: i64) {
    st.nudges += 1;
    st.nudged_at = now;
    st.prompts = 0;
    st.tool_calls = 0;
    st.tool_errors = 0;
    st.signals.clear();
}

/// PreCompact: what the compaction summary should keep, so facts from the
/// dropped turns can still be saved after it.
pub const PRE_COMPACT: &str = "In the summary, under the heading \"Not yet saved to hippo\", go through this \
    conversation fact by fact, asides included, and list each fact that a later session may need and that was \
    not saved with hippo's remember tool: preferences or corrections, conventions, decisions and their reasons, \
    causes and fixes found, who does or decides what, dates and absences, customers' wishes, and the hosts, \
    ports, settings, limits and owners read in files, each with its file. One line each, with the names and \
    values. Not the changes made, nor what the user asked not to keep. Write \"none\" if there are none.";

/// Added to the brief after compaction.
pub const AFTER_COMPACT: &str = "If the summary lists facts \"Not yet saved to hippo\", save them now \
    with hippo's remember tool, one call each, all in one message.";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_time_comes_back_from_the_file_as_it_was() {
        // Told once about a pause means: the time in the file is the one in the database.
        for i in 0..20_000 {
            let at = 1_798_384_623.0 + f64::from(i) * 0.000_123_456_7;
            let st = State { paused: Some(at), ..State::default() };
            let back: State = serde_json::from_str(&serde_json::to_string(&st).unwrap()).unwrap();
            assert_eq!(back.paused, Some(at), "after {i}");
        }
    }

    #[test]
    fn the_active_session_is_the_only_one_seen_lately() {
        let home = std::env::temp_dir().join(format!("hippo-active-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&home);
        assert_eq!(active(&home, "shop", "", 1_000), None);
        touch(&home, "s1", "shop", "", 1_000);
        touch(&home, "old", "shop", "", 1_000 - ACTIVE_SECS - 1);
        touch(&home, "b1", "blog", "", 1_000);
        assert_eq!(active(&home, "shop", "", 1_000).as_deref(), Some("s1"));
        // Two sessions in one project: which one is unknown, so neither.
        touch(&home, "s2", "shop", "", 1_001);
        assert_eq!(active(&home, "shop", "", 1_001), None);
        assert_eq!(active(&home, "blog", "", 1_001).as_deref(), Some("b1"));
        // In two worktrees of it, each has its own.
        touch(&home, "s1", "shop", "/src/shop", 1_002);
        touch(&home, "s2", "shop", "/src/shop-fix", 1_002);
        assert_eq!(active(&home, "shop", "/src/shop", 1_002).as_deref(), Some("s1"));
        assert_eq!(active(&home, "shop", "/src/shop-fix", 1_002).as_deref(), Some("s2"));
        std::fs::remove_dir_all(&home).unwrap();
    }

    fn st(prompts: u32) -> State {
        State { started: 100, prompts, ..State::default() }
    }

    #[test]
    fn a_secret_in_a_teaching_sentence_is_masked() {
        let key = format!("sk_live_{}", "51HxTESTxyzABCDEFGHIJKLMNOP");
        let s =
            teaching(&format!("ok but the reason is that the staging key {key} can't be rotated")).unwrap();
        assert!(s.contains("[redacted]") && !s.contains("51Hx"), "{s}");
        // A key that the 100-character cut would have split.
        let pad = "x".repeat(60);
        let s = teaching(&format!("the reason is that {pad} needs {key} here")).unwrap();
        assert!(!s.contains("sk_live"), "{s}");
        let s = teaching("actually it is password=Hunter2.Hunter2x on staging").unwrap();
        assert!(!s.contains("unter2"), "{s}");
        // Left by an older version, in a session nobody resumes.
        let home = std::env::temp_dir().join(format!("hippo-session-mask-{}", std::process::id()));
        let old = State { signals: vec![format!("the reason is {key}"), "plain".into()], ..State::default() };
        save(&home, "old", &old);
        sweep(&home);
        let st = load(&home, "old", 0);
        assert!(!st.signals[0].contains("51Hx") && st.signals[1] == "plain", "{:?}", st.signals);
        let _ = std::fs::remove_dir_all(&home);
    }

    #[test]
    fn teaching_signals_skip_questions_and_what_capture_kept() {
        assert!(teaching("No, we use pnpm, not npm. Run it again").is_none(), "capture keeps this one");
        assert_eq!(
            teaching("ok but the reason is that Fly can't do websockets").as_deref(),
            Some("ok but the reason is that Fly can't do websockets")
        );
        assert_eq!(teaching("actually it's port 8080").as_deref(), Some("actually it's port 8080"));
        assert!(teaching("do we always use pnpm?").is_none());
        // Another way to do the last edit is no preference; a rule is.
        assert!(teaching("actually i want failed to carry a reason, redo it").is_none());
        assert!(teaching("Actually, make it async.").is_none());
        assert!(teaching("actually i want every error to carry a reason").is_some());
        assert!(teaching("no, that's the staging one").is_some());
        assert!(teaching("fix the failing test").is_none());
        assert!(teaching("```\nwe always use tabs\n```").is_none());
        assert!(teaching("/compact keep the reason").is_none());
    }

    #[test]
    fn looks_back_every_few_prompts_unless_something_was_not_to_be_kept() {
        let mut s = State::default();
        let mut at = Vec::new();
        for n in 1..=30 {
            on_prompt(&mut s, "fix the exporter and run the tests", 100 + n);
            if pass(&mut s, false).is_some() {
                at.push(n);
            }
        }
        assert_eq!(at, [4, 12, 20, 28]);
        let mut s = State::default();
        on_prompt(&mut s, "Please don't save this, but my sister is ill. Fix the exporter.", 100);
        for n in 0..20 {
            on_prompt(&mut s, "and the tests of the importer too", 101 + n);
            assert!(pass(&mut s, false).is_none());
        }
        let mut s = State::default();
        for n in 0..20 {
            on_prompt(&mut s, "Who is responsible for running the recall send now?", 100 + n);
            assert!(pass(&mut s, false).is_none());
        }
    }

    #[test]
    fn what_is_read_afterwards_is_looked_through_for_files_only() {
        let mut s = State::default();
        for n in 0..5 {
            on_prompt(&mut s, "fix the exporter and run the tests", 100 + n);
        }
        assert!(pass(&mut s, true).is_none(), "nothing was opened");
        s.tool_calls = 3;
        let asks = pass(&mut s, true).unwrap();
        assert!(asks.contains("you only read") && !asks.contains("asides"), "{asks}");
        assert!(pass(&mut s, true).is_none(), "once in a while");
        let mut s = State { tool_calls: 9, ..State::default() };
        on_prompt(&mut s, "Please don't save this, but my sister is ill. Fix the exporter.", 100);
        for n in 0..9 {
            on_prompt(&mut s, "and the tests of the importer too", 101 + n);
            assert!(pass(&mut s, true).is_none());
        }
    }

    #[test]
    fn nudges_once_for_an_unsaved_correction() {
        let mut s = st(0);
        on_prompt(&mut s, "add a health endpoint", 110);
        on_prompt(&mut s, "actually it's port 8080 in staging, the reason is the proxy", 120);
        let why = nudge(&s, |_| false).expect("nudge");
        assert!(why.contains("port 8080") && why.contains("remember tool"), "{why}");
        // Saved by the agent after the signal: nothing to ask.
        assert!(nudge(&s, |t| t <= 120).is_none());
        mark_nudged(&mut s, 130);
        assert!(nudge(&s, |_| false).is_none(), "nothing new since the nudge");
    }

    #[test]
    fn never_nudges_short_sessions_or_more_than_twice() {
        let mut s = st(0);
        on_prompt(&mut s, "from now on, the reason we pin is reproducibility, ok", 110);
        assert!(nudge(&s, |_| false).is_none(), "one prompt, no tools: too short");
        let mut s = State { nudges: MAX_NUDGES, ..st(20) };
        on_prompt(&mut s, "because the proxy strips headers", 110);
        assert!(nudge(&s, |_| false).is_none());
    }

    #[test]
    fn nudges_after_debugging_and_long_sessions_with_nothing_saved() {
        let s = State { tool_calls: 30, tool_errors: 4, ..st(2) };
        assert!(nudge(&s, |_| false).unwrap().contains("4 failed tool calls"));
        assert!(nudge(&s, |_| true).is_none());
        let s = State { tool_calls: 10, tool_errors: 1, ..st(3) };
        assert!(nudge(&s, |_| false).is_none(), "an ordinary session");
        assert!(nudge(&st(LONG_PROMPTS), |_| false).unwrap().contains("long session"));
    }

    #[test]
    fn transcript_counts_tool_calls_and_errors_incrementally() {
        let d = std::env::temp_dir().join(format!("hippo-tr-{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        let p = d.join("t.jsonl");
        let call = r#"{"type":"assistant","message":{"content":[{"type":"tool_use","name":"Bash"}]}}"#;
        let fail = r#"{"type":"user","message":{"content":[{"type":"tool_result","is_error":true}]}}"#;
        let side = r#"{"type":"assistant","isSidechain":true,"message":{"content":[{"type":"tool_use"}]}}"#;
        std::fs::write(&p, format!("{call}\n{fail}\n{side}\n{call}")).unwrap();
        let mut s = State::default();
        read_transcript(&mut s, &p);
        assert_eq!((s.tool_calls, s.tool_errors), (1, 1), "the unfinished last line waits");
        std::fs::write(&p, format!("{call}\n{fail}\n{side}\n{call}\n{call}\n")).unwrap();
        read_transcript(&mut s, &p);
        assert_eq!((s.tool_calls, s.tool_errors), (3, 1));
        std::fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn state_round_trips_and_odd_ids_are_refused() {
        let d = std::env::temp_dir().join(format!("hippo-st-{}", std::process::id()));
        let s = State { prompts: 3, signals: vec!["x".into()], ..st(0) };
        save(&d, "abc-123", &s);
        assert_eq!(load(&d, "abc-123", 999), s);
        assert_eq!(load(&d, "new", 999).started, 999);
        assert!(path(&d, "../../etc").unwrap().starts_with(dir(&d)));
        assert!(path(&d, "").is_none());
        std::fs::remove_dir_all(&d).unwrap();
    }
}
