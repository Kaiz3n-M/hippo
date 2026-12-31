//! Which notes a message brings in, chosen by the server that runs already
//! (`--first-note`, off by default; eval/first).
//!
//! The prompt hook is a program of its own and has no sentence encoders: it finds
//! a long message's notes by shared words, and most notes a report needs share
//! few. The server has the encoders. So the hook asks it, over a socket in hippo's
//! own folder, and begins its own choice at the same time. Notes in the answer end
//! that (`Late`); if the hook is done first, it waits `WAIT` more. Without a server
//! nothing is waited for.
//!
//! Of the hook's own choice stay the rules for a step of the message and, where no
//! note is near enough, the best one and other rules in it (`with_own`). Where
//! few of the notes near the message have a known conversation (imported ones
//! have none) it leaves the choice to the hook, and so where the hook has a way of
//! its own: questions about a time or the past, and those whose best note would not
//! pass the hook's checks. Which notes there is room for the hook decides, by what
//! it really shows (`ROOM`).

use crate::engine::{Engine, Hit, Memory, lock};
#[cfg(unix)]
use crate::private;
use crate::rerank::Reranker;
use crate::{
    brief, change, engine, hook, inject, lang, many, off_record, origin, playbook, secrets, stack, when,
};
use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::path::Path;
#[cfg(unix)]
use std::path::PathBuf;
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant};

/// How long the hook waits for an answer when it has chosen itself: all that a
/// server that hangs can cost.
pub const WAIT: Duration = Duration::from_millis(12);

/// How often it looks for the answer while it loads.
pub const LOOK: Duration = Duration::from_millis(1);

/// Characters of a message that are searched with.
const CLIP: usize = 6000;
/// Looked at: so many of the nearest, and of those that share the most words.
const NEAREST: usize = 60;
const WORDS: usize = 30;
/// The places whose mean nearness is what this store gives this message anyway;
/// the same by shared words.
const USUAL: std::ops::Range<usize> = 5..25;
const USUAL_WORDS: std::ops::Range<usize> = 3..10;
/// Places in its conversation at which a note's neighbours speak for it, and
/// how many of the project's nearest they are counted among.
const APART: usize = 3;
const TOP: usize = 15;
/// Of so many of them the conversation has to be known, or the prompt hook's
/// own choice stands: imported notes have none.
const KNOWN: usize = 5;
/// The best note has to reach this; the others may be so much less sure.
const LINE: f32 = -1.5;
const BEHIND: f32 = 1.5;
/// Most notes, and their characters with some for each line's beginning.
const MOST: usize = 8;
pub const ROOM: usize = 1500;
pub const LINE_CHARS: usize = 40;
/// Most ids that are taken from an answer: those, and rules of the hook's own.
#[cfg(unix)]
const TAKEN: usize = 2 * MOST;

/// How surely a note is needed. `near`: the encoders' mean cosine. `beside`: how
/// much nearer than the usual its two nearest neighbours in the conversation
/// are. `among`: how many of its neighbours are among the project's nearest.
/// `words`: the shared words beyond the usual, for the message's length.
fn sure(near: f32, beside: f32, among: usize, words: f32, memories: usize) -> f32 {
    30.31 * near
        + 55.23 * beside
        + 1.432 * (1.0 + among as f32).ln()
        + 0.636 * words
        + 0.716 * (memories.max(1) as f32).ln()
        - 21.24
}

/// What this program and the server have to have in common: two builds that choose
/// or ask in another way do not take each other's word, even of the same version.
const BUILD: u64 = fnv(fnv(0xcbf2_9ce4_8422_2325, include_bytes!("first.rs")), include_bytes!("hook.rs"));

const fn fnv(mut n: u64, bytes: &[u8]) -> u64 {
    let mut i = 0;
    while i < bytes.len() {
        n = (n ^ bytes[i] as u64).wrapping_mul(0x0000_0100_0000_01b3);
        i += 1;
    }
    n
}

/// How a hook and a server that belong together are known: by the version, the
/// build and the `settings` that both search with.
pub fn like(settings: &str) -> String {
    format!("{} {BUILD:016x} {settings}", env!("CARGO_PKG_VERSION"))
}

/// What the hook asks, in one line.
#[cfg(unix)]
#[derive(Serialize, Deserialize)]
struct Question {
    like: String,
    session: String,
    prompt: String,
    /// Not for notes, but whether it chooses at all (`Can`), for `doctor`.
    #[serde(default)]
    state: bool,
}

/// The answer, in one line: numbers only.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub enum Choice {
    /// The hook is to choose as it would without a server.
    Yours,
    /// No note is near enough: of the hook's own choice only the best, and rules.
    Best,
    /// These, best first, with their scores.
    These(Vec<(i64, f32)>),
}

/// Whether the server chooses in this project.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq)]
pub enum Can {
    Choose,
    /// Its encoders are not there, or have not read all notes yet.
    Loading,
    /// The project has too few notes to say what is usual.
    Few,
    /// Too few of them come from a known conversation.
    Imported,
    /// Not all of its encoders could be loaded: it won't choose before it is started anew.
    Failed,
}

/// Whether the server is asked about this message at all.
pub fn asks(prompt: &str) -> bool {
    let p = prompt.trim();
    let query: String = p.chars().take(hook::QUERY_CHARS).collect();
    !p.starts_with(['/', '!'])
        && lang::of(&query).is_none()
        && lang::of(p).is_none()
        && lang::word_count(p) >= 3
        && !many::asks_many(&query)
        && !looks_back(p)
}

/// Whether a short message is a question about a time or the past, which the hook
/// answers by when notes were saved and by what they replaced. A long one it reads
/// without that, and a report that says "was" is no such question.
fn looks_back(p: &str) -> bool {
    if Engine::reads_long(p) {
        return false;
    }
    let time = when::parse(p, engine::now());
    time.as_ref().is_some_and(|(_, rest)| engine::is_generic(rest))
        || !when::parts(p).is_empty()
        || (is_question(p) && (time.is_some() || change::asks_past(p)))
}

/// One sentence that begins as a question does, or as a request to be told.
fn is_question(p: &str) -> bool {
    const ASKS: [&str; 22] = [
        "what", "which", "who", "whom", "whose", "where", "when", "why", "how", "did", "do", "does", "was",
        "were", "is", "are", "has", "have", "had", "any", "anything", "since",
    ];
    const TELL: [&str; 6] =
        ["can you tell", "could you tell", "can you remind", "could you remind", "tell me", "remind me"];
    let p = p.trim_end_matches(['?', '.', '!', ' ']).to_lowercase();
    let one = !p.contains(['?', '!', '\n', ';']) && !p.contains(". ");
    let first = p.split(|c: char| !c.is_alphanumeric()).find(|w| !w.is_empty()).unwrap_or("");
    one && (ASKS.contains(&first) || TELL.iter().any(|t| p.starts_with(t)))
}

/// Whether a server of any project may be running: no need to look further else.
pub fn may_run(home: &Path) -> bool {
    cfg!(unix)
        && std::fs::read_dir(home.join("run")).is_ok_and(|mut d| d.next().is_some())
        && ours(&home.join("run"))
}

/// Whether a folder is one, the user's own, and closed to others: whoever could
/// put a socket there would read the messages and choose the notes.
#[cfg(unix)]
fn ours(dir: &Path) -> bool {
    closed(dir, user())
}

/// The same for the user with this number.
#[cfg(unix)]
fn closed(dir: &Path, user: u32) -> bool {
    use std::os::unix::fs::MetadataExt;
    std::fs::symlink_metadata(dir).is_ok_and(|m| m.is_dir() && m.uid() == user && m.mode() & 0o077 == 0)
}

#[cfg(not(unix))]
fn ours(_: &Path) -> bool {
    true
}

#[cfg(unix)]
fn user() -> u32 {
    unsafe extern "C" {
        fn geteuid() -> u32;
    }
    // SAFETY: it takes nothing and cannot fail.
    unsafe { geteuid() }
}

/// Where the servers of this database and project are to be found: the folder, how
/// their names begin, and what follows for those `like` this program. Short: a
/// socket's whole path has some 100 bytes.
#[cfg(unix)]
fn place(home: &Path, db: &Path, ns: &str, like: &str) -> (PathBuf, String, String) {
    let hash = |bytes: &mut dyn Iterator<Item = u8>| {
        bytes.fold(0x811c_9dc5_u32, |n, b| (n ^ u32::from(b)).wrapping_mul(0x0100_0193))
    };
    let db = std::fs::canonicalize(db).unwrap_or_else(|_| db.to_path_buf());
    let of = db.as_os_str().as_encoded_bytes().iter().copied().chain([0]).chain(ns.bytes());
    let name = format!("{:08x}", hash(&mut { of }));
    (home.join("run"), name, format!("{:04x}-", hash(&mut like.bytes()) & 0xffff))
}

#[cfg(unix)]
mod wire {
    use super::*;
    use std::io::{BufRead, BufReader, ErrorKind, Read, Write};
    use std::os::unix::fs::FileTypeExt;
    use std::os::unix::net::{SocketAddr, UnixListener, UnixStream};
    use std::time::SystemTime;

    /// Longest line that is read of a question, and of an answer.
    const MOST: u64 = 4_000_000;
    const MOST_BACK: usize = 16_384;
    /// So long a server that did not answer in time is asked after the others.
    const SILENT: Duration = Duration::from_secs(60);
    /// How long `doctor` waits for each server.
    const PATIENT: Duration = Duration::from_millis(1000);

    /// Takes the socket away when the server ends.
    pub struct Listening(PathBuf);

    impl Listening {
        #[cfg(test)]
        pub fn path(&self) -> PathBuf {
            self.0.clone()
        }
    }

    impl Drop for Listening {
        fn drop(&mut self) {
            let _ = std::fs::remove_file(&self.0);
            let _ = std::fs::remove_file(silent(&self.0));
        }
    }

    /// The note that a server did not answer in time, beside its socket.
    fn silent(path: &Path) -> PathBuf {
        let mut p = path.as_os_str().to_owned();
        p.push("~");
        p.into()
    }

    fn is_socket(path: &Path) -> bool {
        std::fs::symlink_metadata(path).is_ok_and(|m| m.file_type().is_socket())
    }

    /// A socket that this user made: another's is not asked.
    fn made_by(path: &Path, user: u32) -> bool {
        use std::os::unix::fs::MetadataExt;
        is_socket(path) && std::fs::symlink_metadata(path).is_ok_and(|m| m.uid() == user)
    }

    /// Take all sockets and notes of servers out of `dir`, whose they are and whether
    /// anybody listens or not. Nothing else: the folder may hold more.
    pub fn clear(dir: &Path) {
        for f in std::fs::read_dir(dir).into_iter().flatten().flatten() {
            if process(&f.path()).is_some() {
                let _ = std::fs::remove_file(f.path());
            }
        }
    }

    /// The process that a socket or a note beside one is named after.
    fn process(path: &Path) -> Option<i32> {
        let name = path.file_name()?.to_str()?;
        let (of, pid) = name.trim_end_matches('~').split_once('-')?;
        (of.len() == 12 && of.bytes().all(|b| b.is_ascii_hexdigit())).then(|| pid.parse().ok()).flatten()
    }

    /// Connect, or fail at once: a full queue is none to wait in. Linux lets a
    /// blocking caller stand there without an end.
    fn connect(path: &Path) -> std::io::Result<UnixStream> {
        let s = socket2::Socket::new(socket2::Domain::UNIX, socket2::Type::STREAM, None)?;
        s.set_nonblocking(true)?;
        s.connect(&socket2::SockAddr::unix(path)?)?;
        s.set_nonblocking(false)?;
        Ok(UnixStream::from(std::os::fd::OwnedFd::from(s)))
    }

    /// Answer the prompt hooks of this project from now on, on a thread of its
    /// own. None where that cannot be: the hooks then go on alone.
    pub fn listen(
        home: &Path,
        db: &Path,
        ns: &str,
        like: &str,
        can: impl Fn() -> Can + Send + 'static,
        answer: impl Fn(&str, &str) -> Choice + Send + 'static,
    ) -> Option<Listening> {
        let (dir, name, own) = place(home, db, ns, like);
        private::create_dir_all(&dir).ok()?;
        if !ours(&dir) {
            return None;
        }
        sweep(&dir);
        let path = dir.join(format!("{name}{own}{}", std::process::id()));
        if is_socket(&path) {
            let _ = std::fs::remove_file(&path);
        }
        let l = UnixListener::bind(&path).ok()?;
        let kept = Listening(path);
        let like = like.to_string();
        let serve = move || {
            for s in l.incoming() {
                match s {
                    Ok(s) => _ = one(s, &like, &can, &answer),
                    // Out of files, say: not again at once.
                    Err(_) => std::thread::sleep(Duration::from_millis(50)),
                }
            }
        };
        std::thread::Builder::new().name("first".into()).spawn(serve).ok()?;
        Some(kept)
    }

    fn one(
        mut s: UnixStream,
        like: &str,
        can: &impl Fn() -> Can,
        answer: &impl Fn(&str, &str) -> Choice,
    ) -> Option<()> {
        s.set_read_timeout(Some(Duration::from_millis(200))).ok()?;
        s.set_write_timeout(Some(Duration::from_millis(200))).ok()?;
        let mut line = String::new();
        BufReader::new((&s).take(MOST)).read_line(&mut line).ok()?;
        let q: Question = serde_json::from_str(&line).ok()?;
        // Whoever asked while this process was suspended has gone on alone.
        s.set_nonblocking(true).ok()?;
        if matches!(s.read(&mut [0; 1]), Ok(0)) {
            return None;
        }
        s.set_nonblocking(false).ok()?;
        let said = match (q.like == like, q.state) {
            (true, true) => serde_json::to_string(&can()),
            (true, false) => serde_json::to_string(&answer(&q.session, &q.prompt)),
            _ => serde_json::to_string(&Choice::Yours),
        };
        s.write_all((said.ok()? + "\n").as_bytes()).ok()
    }

    /// Take away what servers left that were killed. Not the socket of one that
    /// only takes nothing now, which is refused in the same words on macOS.
    fn sweep(dir: &Path) {
        for f in std::fs::read_dir(dir).into_iter().flatten().flatten() {
            let p = f.path();
            let Some(pid) = process(&p) else { continue };
            let left = if is_socket(&p) {
                !crate::embed::alive(pid)
                    && connect(&p).is_err_and(|e| e.kind() == ErrorKind::ConnectionRefused)
            } else {
                p.to_string_lossy().ends_with('~') && !crate::embed::alive(pid)
            };
            if left {
                let _ = std::fs::remove_file(p);
            }
        }
    }

    /// The sockets of this project's servers whose names begin so, those first that
    /// answered, of these the newest.
    fn servers(dir: &Path, name: &str) -> Vec<PathBuf> {
        servers_of(dir, name, user())
    }

    pub(super) fn servers_of(dir: &Path, name: &str, user: u32) -> Vec<PathBuf> {
        let made = |p: &Path| std::fs::symlink_metadata(p).and_then(|m| m.modified()).ok();
        let quiet = |p: &Path| {
            made(&silent(p)).is_some_and(|t| SystemTime::now().duration_since(t).is_ok_and(|d| d < SILENT))
        };
        let mut all: Vec<_> = std::fs::read_dir(dir)
            .into_iter()
            .flatten()
            .flatten()
            .filter(|f| f.file_name().to_string_lossy().starts_with(name))
            .map(|f| f.path())
            .filter(|p| process(p).is_some() && made_by(p, user))
            .map(|p| (!quiet(&p), made(&p), p))
            .collect();
        all.sort();
        all.into_iter().rev().map(|x| x.2).collect()
    }

    fn put(to: &Path, line: &[u8], most: Duration) -> Option<UnixStream> {
        let mut s = connect(to).ok()?;
        s.set_write_timeout(Some(most)).ok()?;
        s.write_all(line).ok()?;
        Some(s)
    }

    /// What the servers of this project say of themselves, and how many there are
    /// of another version or with other settings. Err: why there can be none.
    pub fn running(
        home: &Path,
        db: &Path,
        ns: &str,
        like: &str,
    ) -> Result<(Vec<Option<Can>>, usize), String> {
        let (dir, name, own) = place(home, db, ns, like);
        if std::fs::symlink_metadata(&dir).is_ok() {
            if !ours(&dir) {
                return Err(format!("{} is no folder that only you can open", dir.display()));
            }
            let test = dir.join(format!(".{}", std::process::id()));
            if let Err(e) = private::write(&test, "") {
                return Err(format!("{} can't be written: {e}", dir.display()));
            }
            let _ = std::fs::remove_file(test);
        }
        if SocketAddr::from_pathname(dir.join(format!("{name}{own}{}", std::process::id()))).is_err() {
            return Err(format!("the path of {} is too long", home.display()));
        }
        let q = Question { like: like.into(), session: String::new(), prompt: String::new(), state: true };
        let line = serde_json::to_string(&q).unwrap_or_default() + "\n";
        let ask = |p: &PathBuf| {
            let from = put(p, line.as_bytes(), PATIENT)?;
            let mut a = Asked { from, got: vec![], path: p.clone() };
            serde_json::from_slice(&a.line(Instant::now() + PATIENT)??).ok()
        };
        let mine = servers(&dir, &format!("{name}{own}"));
        let others = servers(&dir, &name).iter().filter(|p| !mine.contains(p) && connect(p).is_ok()).count();
        // One that was killed is none; one whose queue is full is there.
        let there = |p: &&PathBuf| process(p).is_some_and(crate::embed::alive);
        let all: Vec<Option<Can>> = mine.iter().filter(there).map(ask).collect();
        // None to be found: it may be that none can be. Some disks have no sockets (exFAT).
        if all.is_empty()
            && others == 0
            && std::fs::symlink_metadata(&dir).is_ok()
            && let Err(e) = try_socket(&dir)
        {
            return Err(format!("no socket can be made in {}: {e}", dir.display()));
        }
        Ok((all, others))
    }

    /// Make a socket in `dir` as a server does, and take it away again.
    fn try_socket(dir: &Path) -> std::io::Result<()> {
        // No server's name, and shorter than one.
        let path = dir.join(format!(".s{}", std::process::id()));
        let _ = std::fs::remove_file(&path);
        UnixListener::bind(&path)?;
        std::fs::remove_file(&path)
    }

    /// A question that is asked.
    pub struct Asked {
        from: UnixStream,
        got: Vec<u8>,
        path: PathBuf,
    }

    /// Ask the server of this project; None if there is none. On a thread that is
    /// left behind if need be: a long message does not fit into the queue of a
    /// server that takes nothing.
    pub fn ask(home: &Path, db: &Path, ns: &str, like: &str, session: &str, prompt: &str) -> Option<Asked> {
        let q = Question { like: like.into(), session: session.into(), prompt: prompt.into(), state: false };
        let line = serde_json::to_string(&q).ok()? + "\n";
        let (dir, name, own) = place(home, db, ns, like);
        if !ours(&dir) {
            return None;
        }
        let (done, asked) = std::sync::mpsc::channel();
        let ask = move || {
            let from = servers(&dir, &format!("{name}{own}")).into_iter().find_map(|path| {
                let from = put(&path, line.as_bytes(), WAIT);
                if from.is_none() {
                    let _ = private::write(&silent(&path), "");
                }
                Some(Asked { from: from?, got: vec![], path })
            });
            let _ = done.send(from);
        };
        std::thread::Builder::new().spawn(ask).ok()?;
        asked.recv_timeout(WAIT).ok().flatten()
    }

    impl Asked {
        /// What notes that this server was silent.
        pub fn silent(&self) -> impl Fn() + Send + use<> {
            let p = silent(&self.path);
            move || _ = private::write(&p, "")
        }

        /// The answer, if it comes before `until`. None: not yet.
        pub fn answer(&mut self, until: Instant) -> Option<Choice> {
            let c = self.line(until)?.and_then(|l| serde_json::from_slice(&l).ok());
            Some(match c.unwrap_or(Choice::Yours) {
                Choice::These(mut ids) => {
                    ids.truncate(TAKEN);
                    if ids.is_empty() { Choice::Yours } else { Choice::These(ids) }
                }
                c => c,
            })
        }

        /// The line it sends, if it comes before `until`; Some(None) if none will.
        fn line(&mut self, until: Instant) -> Option<Option<Vec<u8>>> {
            let mut buf = [0; 4096];
            loop {
                if self.got.ends_with(b"\n") {
                    return Some(Some(self.got.clone()));
                }
                if self.got.len() > MOST_BACK {
                    return Some(None);
                }
                let left = until.saturating_duration_since(Instant::now()).max(Duration::from_micros(200));
                // macOS refuses this once the server has answered and hung up: then
                // reading does not wait anyway.
                let _ = self.from.set_read_timeout(Some(left));
                match self.from.read(&mut buf) {
                    Ok(0) => return Some(None),
                    Ok(n) => self.got.extend_from_slice(&buf[..n]),
                    Err(e) if e.kind() == ErrorKind::Interrupted => {}
                    Err(e) if matches!(e.kind(), ErrorKind::WouldBlock | ErrorKind::TimedOut) => return None,
                    Err(_) => return Some(None),
                }
                if Instant::now() >= until && !self.got.ends_with(b"\n") {
                    return None;
                }
            }
        }
    }
}

/// Not on Windows: the hook goes on alone there.
#[cfg(not(unix))]
mod wire {
    use super::*;

    pub struct Listening;
    pub struct Asked;

    pub fn listen(
        _: &Path,
        _: &Path,
        _: &str,
        _: &str,
        _: impl Fn() -> Can + Send + 'static,
        _: impl Fn(&str, &str) -> Choice + Send + 'static,
    ) -> Option<Listening> {
        None
    }

    pub fn ask(_: &Path, _: &Path, _: &str, _: &str, _: &str, _: &str) -> Option<Asked> {
        None
    }

    pub fn running(_: &Path, _: &Path, _: &str, _: &str) -> Result<(Vec<Option<Can>>, usize), String> {
        Err("Windows".into())
    }

    impl Asked {
        pub fn answer(&mut self, _: Instant) -> Option<Choice> {
            None
        }

        pub fn silent(&self) -> impl Fn() + Send + use<> {
            || {}
        }
    }
}

pub use wire::{Asked, ask, listen};

#[cfg(unix)]
pub use wire::clear;

/// The answer that comes while the hook chooses itself. Notes in it end that:
/// the reranker, most of the hook's time, stops at once.
pub struct Late(Arc<(Mutex<Watched>, Condvar)>, Option<Arc<Reranker>>, Box<dyn Fn() + Send>);

#[derive(Default)]
struct Watched {
    answer: Option<Choice>,
    here: bool,
    over: bool,
}

impl Late {
    pub fn watch(mut asked: Asked, reranker: Option<Arc<Reranker>>) -> Self {
        let late = Late(Arc::default(), reranker, Box::new(asked.silent()));
        let (seen, reranker) = (late.0.clone(), late.1.clone());
        let look = move || {
            let answer = asked.answer(Instant::now() + crate::hook::PATIENCE);
            let Ok(mut w) = seen.0.lock() else { return };
            if let (false, Some(Choice::These(_)), Some(r)) = (w.over, &answer, &reranker) {
                r.stop(true);
            }
            (w.answer, w.here) = (answer, true);
            seen.1.notify_all();
        };
        // Without the thread the hook's own choice stands.
        let _ = std::thread::Builder::new().spawn(look);
        late
    }

    /// The hook has chosen, or was stopped: the answer, if there is one. A server
    /// that has none by now is asked after the others for a while.
    pub fn end(self) -> Option<Choice> {
        let w = self.0.0.lock().ok()?;
        let mut w = self.0.1.wait_timeout_while(w, WAIT, |w| !w.here).ok()?.0;
        w.over = true;
        self.1.iter().for_each(|r| r.stop(false));
        if !w.here {
            (self.2)();
        }
        w.answer.take()
    }
}

/// For `doctor`: whether it works here, and how. `off`: what turns it off.
pub fn state(home: &Path, db: &Path, ns: &str, like: &str, off: Option<&str>) -> (bool, String) {
    let alone = "the prompt hook chooses alone";
    let (ok, why) = match off {
        Some(why) => (true, format!("{alone} ({why})")),
        None if cfg!(windows) => (true, format!("{alone} (on Windows)")),
        None => match wire::running(home, db, ns, like) {
            Err(why) => (false, format!("{alone}: a server can't be asked, {why}")),
            Ok((all, others)) => {
                let n = |c: Option<Can>| all.iter().filter(|x| **x == c).count();
                if n(Some(Can::Choose)) > 0 {
                    let n = n(Some(Can::Choose));
                    (
                        true,
                        format!(
                            "chosen by the running server ({n} of this project answer now), except where the hook \
                         runs with HIPPO_FIRST_NOTE=0"
                        ),
                    )
                } else if n(Some(Can::Loading)) > 0 {
                    (true, format!("the running server is still loading; until then {alone}"))
                } else if n(Some(Can::Failed)) > 0 {
                    let what = "the running server could not load all of its sentence encoders";
                    let then = "`hippo-mem setup claude-code` fetches what is missing (a damaged file, named above, \
                                has to be deleted first); then start a new session of the agent";
                    (false, format!("{alone}: {what}. {then}"))
                } else if n(Some(Can::Few)) > 0 {
                    let few = USUAL.end + 1;
                    (true, format!("{alone}: below {few} notes in a project the server does not choose"))
                } else if n(Some(Can::Imported)) > 0 {
                    (
                        true,
                        format!(
                            "{alone}: hardly a note here comes from a known conversation (imported ones do not)"
                        ),
                    )
                } else if n(None) > 0 {
                    (false, format!("{alone}: the running server does not answer"))
                } else if others > 0 {
                    let other = "the running server is of another version or has other settings";
                    (
                        false,
                        format!("{alone}: {other}. A new session of the agent starts one like this program"),
                    )
                } else {
                    (
                        true,
                        format!(
                            "no server of this project takes questions now (none runs, or HIPPO_FIRST_NOTE=0 is set for \
                         it), so {alone}"
                        ),
                    )
                }
            }
        },
    };
    (ok, format!("notes with a message: {why}"))
}

/// Whether a server of this project answers prompt hooks now, whatever it says.
pub fn listens(home: &Path, db: &Path, ns: &str, like: &str) -> bool {
    may_run(home) && wire::running(home, db, ns, like).is_ok_and(|(all, _)| all.iter().any(Option::is_some))
}

/// Whether the server can choose in this scope at all, by numbers alone.
fn enough(e: &Engine, scope: &[String]) -> Can {
    let few = USUAL.end + 1;
    match (e.saved(scope, few), origin::known(e.conn(), scope, KNOWN)) {
        (n, _) if n < few => Can::Few,
        (_, n) if n < KNOWN => Can::Imported,
        _ => Can::Choose,
    }
}

/// The same with what is loaded, for `doctor`.
pub fn can(engine: &Mutex<Engine>, ns: &str) -> Can {
    let mut e = lock(engine);
    let scope = e.scope(ns);
    match enough(&e, &scope) {
        Can::Choose if e.encoders_failed => Can::Failed,
        Can::Choose if !e.reads_all(&hook::refs(&scope)).unwrap_or(false) => Can::Loading,
        c => c,
    }
}

/// The first search of a server reads index and vectors from the disk, some 70 ms
/// and more: done once the encoders are there, not at the first message. Not where
/// it would never choose: that costs memory.
pub fn warm(engine: &Mutex<Engine>, scope: &[String]) {
    if enough(&lock(engine), scope) != Can::Choose {
        return;
    }
    let nss: Vec<&str> = scope.iter().map(String::as_str).collect();
    // Loading takes some tenths of a second. A server whose encoders never come stops asking.
    for _ in 0..1000 {
        let all = lock(engine).nearest_beside(&nss, "what was decided before", |e| {
            e.recall(&nss, "what was decided before", 3)
        });
        if !matches!(all, Ok(None)) {
            return;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
}

/// The server's answer to the prompt hook.
pub fn answer(engine: &Mutex<Engine>, ns: &str, session: &str, prompt: &str) -> Choice {
    let mut e = lock(engine);
    if e.lost().is_some() || !asks(prompt) {
        return Choice::Yours;
    }
    // What was saved for one session only is found in that one.
    let before = e.session.replace(session.to_string());
    let c = choose(&mut e, ns, prompt);
    e.session = before;
    c.unwrap_or(Choice::Yours)
}

/// The notes for a message, best first.
fn choose(e: &mut Engine, ns: &str, prompt: &str) -> Result<Choice> {
    let scope = e.scope(ns);
    if enough(e, &scope) != Can::Choose {
        return Ok(Choice::Yours);
    }
    let nss = &hook::refs(&scope)[..];
    let whole = hook::long_query(prompt);
    let said: String = secrets::redact(&off_record::strip(&whole)).0.chars().take(CLIP).collect();
    let Some((order, own)) = e.nearest_beside(nss, &said, |e| hook::rules_of(e, ns, prompt.trim()))? else {
        return Ok(Choice::Yours);
    };
    if order.len() <= USUAL.end {
        return Ok(Choice::Yours);
    }
    let near: HashMap<i64, f32> = order.iter().map(|(s, id)| (*id, *s)).collect();
    let top: HashSet<i64> = order.iter().take(TOP).map(|x| x.1).collect();
    let mut words: Vec<(i64, f32)> = e.words(nss, &said)?;
    words.sort_by(|a, b| b.1.total_cmp(&a.1));
    let mean = |v: &mut dyn Iterator<Item = f32>, n: usize| v.sum::<f32>() / n as f32;
    let usual = mean(&mut order[USUAL].iter().map(|x| x.0), USUAL.len());
    let plain = mean(
        &mut words.iter().map(|x| x.1).skip(USUAL_WORDS.start).take(USUAL_WORDS.len()),
        USUAL_WORDS.len(),
    );
    let held: HashMap<i64, f32> = words.iter().copied().collect();
    let length = said.split_whitespace().map(str::to_lowercase).collect::<HashSet<_>>().len().max(1) as f32;

    let mut looked: Vec<i64> = order.iter().take(NEAREST).map(|x| x.1).collect();
    looked.extend(words.iter().take(WORDS).map(|x| x.0).filter(|id| near.contains_key(id)));
    let mut seen = HashSet::new();
    looked.retain(|id| seen.insert(*id));
    let from: HashMap<i64, String> = origin::sessions(e.conn(), &looked).into_iter().collect();
    if order.iter().take(TOP).filter(|x| from.contains_key(&x.1)).count() < KNOWN {
        return Ok(Choice::Yours);
    }
    let mut talks: HashMap<&str, Vec<i64>> = HashMap::new();
    for s in from.values() {
        if !talks.contains_key(s.as_str()) {
            let mut all = origin::from_session(e.conn(), s)?;
            all.sort_unstable();
            talks.insert(s, all);
        }
    }
    let mut out: Vec<(f32, i64)> = vec![];
    for id in &looked {
        let (mut beside, mut among) = (0.0, 0);
        if let Some(talk) = from.get(id).and_then(|s| talks.get(s.as_str())) {
            let at = talk.binary_search(id).unwrap_or(0);
            let by = talk[at.saturating_sub(APART)..talk.len().min(at + APART + 1)].iter();
            let by: Vec<i64> = by.copied().filter(|x| x != id && near.contains_key(x)).collect();
            let mut s: Vec<f32> = by.iter().map(|x| near[x]).collect();
            s.sort_by(|a, b| b.total_cmp(a));
            s.truncate(2);
            if !s.is_empty() {
                beside = s.iter().sum::<f32>() / s.len() as f32 - usual;
            }
            among = by.iter().filter(|x| top.contains(x)).count();
        }
        let w = (held.get(id).copied().unwrap_or(0.0) - plain) / length.sqrt();
        out.push((sure(near[id], beside, among, w, order.len()), *id));
    }
    out.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
    if out[0].0 < LINE {
        return Ok(Choice::Best);
    }
    let p = prompt.trim();
    if !Engine::reads_long(p)
        && e.not_asked(nss, &p.chars().take(hook::QUERY_CHARS).collect::<String>(), out[0].1)?
    {
        return Ok(Choice::Yours);
    }
    let near = out.iter().take(MOST).filter(|x| x.0 >= LINE - BEHIND).map(|x| x.1);
    let near = near.filter(|id| own.iter().all(|h| h.memory.id != *id));
    let ids: Vec<i64> = near.filter(|id| e.get(*id).is_some_and(|m| fits_here(&m))).collect();
    Ok(Choice::These(with_own(own, ids)))
}

/// `ids`, after the rules in the hook's own choice, which hold whatever else is
/// nearer; without any, the best of its own.
pub fn with_own(own: Vec<Hit>, ids: Vec<i64>) -> Vec<(i64, f32)> {
    let first = usize::from(ids.is_empty());
    let rule = |h: &Hit| brief::standing(&h.memory.text) >= 2.0;
    let own = own.into_iter().enumerate().filter(|(i, h)| *i < first || rule(h)).map(|x| x.1);
    let own = own.filter(|h| !ids.contains(&h.memory.id)).map(|h| (h.memory.id, h.score));
    own.chain(ids.iter().map(|id| (*id, hook::SURE))).collect()
}

/// Not what has a way of its own to the agent, nor what reads as an instruction.
fn fits_here(m: &Memory) -> bool {
    inject::of(m).is_none() && !playbook::is_memory(m) && !stack::is_fact(m.key.as_deref())
}

#[cfg(all(test, unix))]
mod tests {
    use super::wire::running;
    use super::*;

    const L: &str = "like";

    fn home(name: &str) -> PathBuf {
        let h = PathBuf::from(format!("/tmp/hippo-f{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&h);
        std::fs::create_dir_all(&h).unwrap();
        h
    }

    fn soon(ms: u64) -> Instant {
        Instant::now() + Duration::from_millis(ms)
    }

    #[test]
    fn the_hook_asks_the_server_of_its_project_and_waits_no_longer_than_it_wants() {
        let h = home("a");
        let db = h.join("memory.db");
        let ask = |ns: &str, p: &str| ask(&h, &db, ns, L, "s", p);
        assert!(!may_run(&h) && ask("p", "fix the invoice").is_none(), "no server");
        let answer = |session: &str, prompt: &str| {
            if prompt.starts_with("slow") {
                std::thread::sleep(Duration::from_millis(120));
            }
            Choice::These(vec![(session.len() as i64, prompt.len() as f32)])
        };
        let l = listen(&h, &db, "p", L, || Can::Choose, answer).unwrap();
        assert!(may_run(&h) && ask("q", "fix the invoice").is_none(), "another project's");
        let long = "a line \"quoted\"\n\u{1f514}".repeat(9_000);
        let got = ask("p", &long).unwrap().answer(soon(5_000));
        assert_eq!(got, Some(Choice::These(vec![(1, long.len() as f32)])));
        let mut slow = ask("p", "slow").unwrap();
        let at = Instant::now();
        assert_eq!(slow.answer(soon(20)), None);
        assert!(at.elapsed() < Duration::from_millis(100));
        assert_eq!(slow.answer(soon(5_000)), Some(Choice::These(vec![(1, 4.0)])), "it can still come");
        assert_eq!(running(&h, &db, "p", L), Ok((vec![Some(Can::Choose)], 0)));
        drop(l);
        assert!(ask("p", "fix the invoice").is_none(), "it has ended");
        let _ = std::fs::remove_dir_all(&h);
    }

    #[test]
    fn an_answer_that_comes_while_the_hook_chooses_is_taken_and_one_after_it_is_not() {
        let h = home("c");
        let db = h.join("memory.db");
        let _l = listen(
            &h,
            &db,
            "p",
            L,
            || Can::Choose,
            |_, prompt| {
                std::thread::sleep(Duration::from_millis(prompt.len() as u64));
                Choice::These(vec![(1, 2.0)])
            },
        );
        let ask = |ms: usize| Late::watch(ask(&h, &db, "p", L, "s", &"x".repeat(ms)).unwrap(), None);
        let (soon, late) = (ask(1), ask(3_000));
        for _ in 0..500 {
            std::thread::sleep(Duration::from_millis(10));
            if soon.0.0.lock().unwrap().here {
                break;
            }
        }
        assert_eq!(soon.end(), Some(Choice::These(vec![(1, 2.0)])));
        let at = Instant::now();
        assert_eq!(late.end(), None);
        assert!(at.elapsed() < Duration::from_millis(500), "it is hardly waited for");
        let _ = std::fs::remove_dir_all(&h);
    }

    #[test]
    fn a_server_that_was_killed_or_fails_costs_nothing() {
        let h = home("b");
        let db = h.join("memory.db");
        let (dir, name, own) = place(&h, &db, "p", L);
        private::create_dir_all(&dir).unwrap();
        let dead = dir.join(format!("{name}{own}{}", i32::MAX));
        drop(std::os::unix::net::UnixListener::bind(&dead).unwrap());
        assert!(dead.exists() && ask(&h, &db, "p", L, "s", "fix the invoice").is_none());
        let _l = listen(&h, &db, "p", L, || Can::Choose, |_, _| Choice::Yours).unwrap();
        assert!(!dead.exists(), "swept");
        assert_eq!(ask(&h, &db, "p", L, "s", "x").unwrap().answer(soon(5_000)), Some(Choice::Yours));
        let far = h.join("a".repeat(120));
        assert!(listen(&far, &db, "p", L, || Can::Choose, |_, _| Choice::Yours).is_none(), "too long a path");
        assert!(running(&far, &db, "p", L).is_err_and(|e| e.contains("too long")));
        let _ = std::fs::remove_dir_all(&h);
    }

    #[test]
    fn a_folder_that_takes_no_socket_is_said_to_take_none() {
        let h = home("n");
        let db = h.join("memory.db");
        let (dir, ..) = place(&h, &db, "p", L);
        private::create_dir_all(&dir).unwrap();
        assert!(running(&h, &db, "p", L).is_ok(), "no server, but there could be one");
        // Stands for a disk without sockets: files can be written, the socket not be made.
        std::fs::create_dir(dir.join(format!(".s{}", std::process::id()))).unwrap();
        let (ok, said) = state(&h, &db, "p", L, None);
        assert!(!ok && said.contains("no socket can be made in"), "{said}");
        // Where a server does answer, nothing is tried.
        let _l = listen(&h, &db, "p", L, || Can::Choose, |_, _| Choice::Yours).unwrap();
        assert!(running(&h, &db, "p", L).is_ok());
        let _ = std::fs::remove_dir_all(&h);
    }

    #[test]
    fn what_others_could_have_put_there_is_not_asked() {
        use std::os::unix::fs::PermissionsExt;
        let h = home("o");
        let db = h.join("memory.db");
        let (dir, name, own) = place(&h, &db, "p", L);
        let all = format!("{name}{own}");
        let open = |mode| std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(mode)).unwrap();
        private::create_dir_all(&dir).unwrap();
        // While the folder was open, another user planted a socket and lets a process of that number run.
        open(0o777);
        let planted = dir.join(format!("{all}{}", std::os::unix::process::parent_id()));
        let _evil = std::os::unix::net::UnixListener::bind(&planted).unwrap();
        std::fs::write(dir.join("a file of the user"), "").unwrap();
        assert!(ask(&h, &db, "p", L, "s", "x").is_none(), "an open folder is not used");
        assert!(listen(&h, &db, "p", L, || Can::Choose, |_, _| Choice::Yours).is_none());
        private::close(&h);
        assert!(ours(&dir) && !planted.exists() && dir.join("a file of the user").exists());
        assert!(ask(&h, &db, "p", L, "s", "x").is_none());
        // One made since then stays, however often it is closed again.
        let l = listen(&h, &db, "p", L, || Can::Choose, |_, _| Choice::Yours).unwrap();
        private::close(&h);
        assert!(l.path().exists() && ask(&h, &db, "p", L, "s", "x").is_some());
        // Another user's, by what the files say of their owner.
        assert_eq!(super::wire::servers_of(&dir, &all, user()), [l.path()]);
        assert!(super::wire::servers_of(&dir, &all, user() + 1).is_empty());
        assert!(closed(&dir, user()) && !closed(&dir, user() + 1));
        // hippo's own home is closed as a whole; its folder of sockets too.
        let own = h.join(".hippo");
        private::create_dir_all(&own.join("run")).unwrap();
        std::fs::set_permissions(own.join("run"), std::fs::Permissions::from_mode(0o755)).unwrap();
        private::close(&own);
        assert!(ours(&own.join("run")));
        let _ = std::fs::remove_dir_all(&h);
    }

    #[test]
    fn encoders_that_could_not_be_loaded_are_not_waited_for() {
        let mut e = store();
        let _ = std::fs::remove_dir_all(PathBuf::from(e.conn().path().unwrap()).parent().unwrap());
        let own = e.encoder().unwrap();
        e.set_encoder(own, None);
        let e = Mutex::new(e);
        assert_eq!(can(&e, "p"), Can::Loading);
        lock(&e).encoders_failed = true;
        assert_eq!(can(&e, "p"), Can::Failed);
    }

    #[test]
    fn what_is_not_for_the_server() {
        assert!(asks("Handle frost for the great bell") && asks("round totals half up"));
        for p in [
            "/clear now please",
            "! ls -la here",
            "do it",
            "Runde die Summen der Rechnung bitte kaufm\u{e4}nnisch",
        ] {
            assert!(!asks(p), "{p}");
        }
        let e = Mutex::new(Engine::in_memory(None).unwrap());
        assert_eq!(answer(&e, "p", "s", "how are invoice totals rounded?"), Choice::Yours, "no encoders");
    }

    #[test]
    fn rules_stay_and_the_best_only_where_no_note_is_near() {
        let hit = |id: i64, text: &str| Hit {
            memory: Memory { id, text: text.into(), key: None, tags: vec![], created_at: 0 },
            score: id as f32,
        };
        let own = || {
            vec![hit(1, "The page is written in Svelte"), hit(2, "Never push to main"), hit(3, "It is blue")]
        };
        assert_eq!(with_own(own(), vec![]), [(1, 1.0), (2, 2.0)]);
        assert_eq!(with_own(own(), vec![3, 7]), [(2, 2.0), (3, 0.0), (7, 0.0)]);
    }

    /// Forty notes of eight conversations, with three encoders that go by shared words.
    fn store() -> Engine {
        use crate::sentence::tests::Fake;
        static N: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
        let h = home(&format!("s{}", N.fetch_add(1, std::sync::atomic::Ordering::Relaxed)));
        let mut e = Engine::open(&h.join("memory.db"), Some(crate::engine::tests::fake())).unwrap();
        let things =
            ["invoice", "coupon", "refund", "newsletter", "checkout", "warehouse", "label", "search"];
        let says =
            ["is written in Svelte", "waits forty seconds", "goes to Lena", "has a queue", "logs to S3"];
        for (n, t) in things.iter().enumerate() {
            for s in says {
                let id = e.remember("p", &format!("The {t} page {s}"), None, &[], None).unwrap().id;
                origin::note(&e, id, Some(&format!("talk{n}")), 5, None);
            }
        }
        e.set_encoder(Fake::new("own"), None);
        e.set_further(Fake::new("further"));
        e
    }

    fn put(e: &mut Engine, text: &str) -> i64 {
        let id = e.remember("p", text, None, &[], None).unwrap().id;
        origin::note(e, id, Some("new"), 5, None);
        id
    }

    /// The server's choice for a message, and what the hook makes of it.
    fn both(e: Engine, prompt: &str) -> (Choice, String, Engine) {
        use crate::sentence::Place;
        let file = PathBuf::from(e.conn().path().unwrap());
        let (own, further) = (e.encoder().unwrap(), e.further().unwrap());
        // Gone after the first message: SQLite goes on with the open file.
        if file.exists() {
            crate::sentence::fill(&file, Place::Own, own.as_ref()).unwrap();
            crate::sentence::fill(&file, Place::Further, further.as_ref()).unwrap();
        }
        let e = Mutex::new(e);
        let c = answer(&e, "p", "s", prompt);
        let mut e = e.into_inner().unwrap();
        e.first = Some(c.clone());
        let out = hook::prompt(&mut e, "p", prompt, true, Instant::now() + hook::PATIENCE).unwrap();
        let _ = std::fs::remove_dir_all(file.parent().unwrap());
        (c, out, e)
    }

    #[test]
    fn the_server_chooses_in_the_store_of_these_tests() {
        let (c, out, _) = both(store(), "where is the coupon page written in Svelte");
        assert!(
            matches!(c, Choice::These(_)) && out.contains("The coupon page is written in Svelte"),
            "{c:?} {out}"
        );
    }

    #[test]
    fn a_long_note_that_is_nearest_is_shown_by_its_beginning_and_counted() {
        for n in [1600, 1900, 5000] {
            let mut e = store();
            let said = "Greenhouse sensors report soil moisture to the barn gateway. ";
            let id = put(&mut e, &said.repeat(n / said.len() + 1)[..n]);
            let (c, out, _) = both(e, "how do greenhouse sensors report soil moisture to the barn gateway");
            assert!(matches!(&c, Choice::These(v) if v[0].0 == id), "{n}: {c:?}");
            assert!(out.contains(&format!("#{id} [a note of {n} characters, not shown;")), "{n}: {out}");
            let lines = out.lines().filter(|l| l.starts_with('#'));
            assert!(lines.map(|l| l.chars().count()).sum::<usize>() <= ROOM, "{n}: {out}");
        }
    }

    #[test]
    fn where_nothing_of_the_choice_can_be_shown_the_hook_chooses() {
        for c in [vec![], vec![(9_999, 0.0)]] {
            let mut e = store();
            let ask = "where is the coupon page written in Svelte";
            let mut said = |c| {
                e.first = c;
                hook::prompt(&mut e, "p", ask, true, Instant::now() + hook::PATIENCE).unwrap()
            };
            let own = said(None);
            assert!(own.contains("The coupon page is written in Svelte"), "{own}");
            assert_eq!(said(Some(Choice::These(c))), own);
        }
    }

    #[test]
    fn questions_about_a_time_or_the_past_are_the_hooks() {
        for p in [
            "what did we decide last week?",
            "anything new since last week?",
            "what did we agree on last Wednesday?",
            "what did we decide about the refund last week?",
            "what did we use before Go for the refund worker?",
            "which did we ship first, the coupon page or the refund page?",
            "Can you tell me what we used before Go for the refund worker?",
        ] {
            assert!(!asks(p), "{p}");
        }
        // A report that only mentions one is none.
        for p in [
            "The refund page was slow yesterday. Find out why and fix it.",
            "Add a test for the old coupon page",
            "The refund page is slow again. Can you find out why?",
            "how does the coupon page work and what is it built with?",
        ] {
            assert!(asks(p), "{p}");
        }
    }

    #[test]
    fn the_checks_of_the_hook_hold_for_the_servers_choice() {
        let cat = || {
            let mut e = store();
            for does in ["sleeps", "eats", "purrs"] {
                put(&mut e, &format!("The office cat Miso {does}"));
            }
            e
        };
        let ask = "who is the vet of the office cat Miso?";
        let (c, out, _) = both(cat(), ask);
        assert!(c == Choice::Yours && !out.contains("Miso"), "{c:?} {out}");
        let mut e = cat();
        e.params.asked_check = false;
        let (c, _, _) = both(e, ask);
        assert!(matches!(c, Choice::These(_)), "turned off: {c:?}");
        let owner = || {
            let mut e = store();
            for is in ["is Priya", "sits in Turin", "writes the notes"] {
                put(&mut e, &format!("The release owner for the payments service {is}"));
            }
            e
        };
        let ask = "who is the release owner for the search service?";
        assert_eq!(both(owner(), ask).0, Choice::Yours);
        let mut e = owner();
        e.params.qualifier_check = false;
        assert!(matches!(both(e, ask).0, Choice::These(_)), "turned off");
    }

    #[test]
    fn an_answer_without_an_end_is_no_answer() {
        use std::io::{Read, Write};
        let h = home("d");
        let db = h.join("memory.db");
        for (n, slow) in [(65_536, 0), (1, 1)] {
            let l = listen(&h, &db, "p", L, || Can::Choose, |_, _| Choice::Yours).unwrap();
            let path = l.path();
            std::fs::remove_file(&path).unwrap();
            let bad = std::os::unix::net::UnixListener::bind(&path).unwrap();
            let t = std::thread::spawn(move || {
                let (mut s, _) = bad.accept().unwrap();
                let _ = s.read(&mut [0; 4096]);
                while s.write_all(&vec![b'x'; n]).is_ok() {
                    std::thread::sleep(Duration::from_millis(slow));
                }
            });
            let mut a = ask(&h, &db, "p", L, "s", "fix the invoice").unwrap();
            let (done, ended) = std::sync::mpsc::channel();
            std::thread::spawn(move || {
                let _ = done.send(a.answer(soon(50)));
            });
            let got = ended.recv_timeout(Duration::from_secs(3)).expect("it ends");
            assert!(matches!(got, None | Some(Choice::Yours)), "{got:?}");
            t.join().unwrap();
        }
        let _ = std::fs::remove_dir_all(&h);
    }

    #[test]
    fn doctor_says_whether_the_server_chooses_and_why_not() {
        let h = home("f");
        let db = h.join("memory.db");
        let doctor = |like: &str| state(&h, &db, "p", like, None);
        assert!(doctor(L).1.contains("no server of this project takes questions"));
        for (can, says) in [
            (Can::Choose, "chosen by the running server (1 "),
            (Can::Loading, "still loading"),
            (Can::Few, "below 26 notes"),
            (Can::Imported, "from a known conversation"),
            (Can::Failed, "could not load all"),
        ] {
            let _l = listen(&h, &db, "p", L, move || can, |_, _| Choice::Yours).unwrap();
            let (ok, said) = doctor(L);
            assert!(ok == (can != Can::Failed) && said.contains(says), "{said}");
            let (ok, said) = doctor("another build");
            assert!(
                !ok && said.contains("another version")
                    && ask(&h, &db, "p", "another build", "s", "x").is_none()
            );
        }
        let _l = listen(
            &h,
            &db,
            "p",
            L,
            || {
                std::thread::sleep(Duration::from_secs(3));
                Can::Choose
            },
            |_, _| Choice::Yours,
        );
        let (ok, said) = doctor(L);
        assert!(!ok && said.contains("does not answer"), "{said}");
        // A path that has room for this process and not for a number of ten digits.
        let (dir, name, own) = place(&h, &db, "p", L);
        let rest = format!("/run/{name}{own}{}", std::process::id()).len();
        let most = if cfg!(target_os = "linux") { 107 } else { 103 };
        let long = h.join("x".repeat(most - rest - h.as_os_str().len() - 1));
        let _m = listen(&long, &db, "p", L, || Can::Choose, |_, _| Choice::Yours).expect("it fits");
        assert!(state(&long, &db, "p", L, None).0);
        assert!(dir.exists());
        let _ = std::fs::remove_dir_all(&h);
    }

    #[test]
    fn a_run_folder_that_is_not_the_users_own_is_not_used() {
        use std::os::unix::fs::{PermissionsExt, symlink};
        let h = home("g");
        let db = h.join("memory.db");
        let (run, other) = (h.join("run"), h.join("other"));
        let spoil: [(&str, &dyn Fn()); 3] = [
            ("open to others", &|| {
                std::fs::create_dir(&run).unwrap();
                std::fs::set_permissions(&run, std::fs::Permissions::from_mode(0o777)).unwrap();
            }),
            ("a link", &|| {
                private::create_dir_all(&other).unwrap();
                std::fs::set_permissions(&other, std::fs::Permissions::from_mode(0o755)).unwrap();
                symlink(&other, &run).unwrap();
            }),
            ("a file", &|| std::fs::write(&run, "").unwrap()),
        ];
        for (what, make) in spoil {
            make();
            // Open again after `listen`, which may close a folder of the user's own.
            let l = listen(&h, &db, "p", L, || Can::Choose, |_, _| Choice::Best);
            if what == "open to others" {
                std::fs::set_permissions(&run, std::fs::Permissions::from_mode(0o777)).unwrap();
            } else {
                assert!(l.is_none(), "{what}");
            }
            assert!(!may_run(&h) && ask(&h, &db, "p", L, "s", "fix the invoice").is_none(), "{what}");
            let (ok, said) = state(&h, &db, "p", L, None);
            assert!(!ok && said.contains("only you can open"), "{what}: {said}");
            drop(l);
            private::close(&h);
            if what == "a link" {
                assert_eq!(std::fs::metadata(&other).unwrap().permissions().mode() & 0o777, 0o755);
            }
            let _ = std::fs::remove_dir_all(&run);
            let _ = std::fs::remove_file(&run);
        }
        let _ = std::fs::remove_dir_all(&h);
    }

    /// Fills the queue of a server that does not take what is asked.
    fn fill_queue(path: &Path) -> Vec<socket2::Socket> {
        let mut held = vec![];
        for _ in 0..200 {
            let s = socket2::Socket::new(socket2::Domain::UNIX, socket2::Type::STREAM, None).unwrap();
            s.set_nonblocking(true).unwrap();
            if s.connect(&socket2::SockAddr::unix(path).unwrap()).is_err() {
                return held;
            }
            held.push(s);
        }
        panic!("the queue has no end")
    }

    #[test]
    fn a_server_that_hangs_with_a_full_queue_holds_up_nobody() {
        let h = home("e");
        let db = h.join("memory.db");
        let these = || Choice::These(vec![(7, 0.0)]);
        let good = listen(&h, &db, "p", L, || Can::Choose, move |_, _| these()).unwrap();
        // The newer one takes nothing. Its process, this one's parent, is alive.
        let (dir, _, _) = place(&h, &db, "p", L);
        let name = good.path().file_name().unwrap().to_string_lossy().into_owned();
        let hung =
            dir.join(format!("{}-{}", name.split_once('-').unwrap().0, std::os::unix::process::parent_id()));
        std::thread::sleep(Duration::from_millis(20));
        // A short queue: a long one takes more files to fill than a test may open.
        let l = socket2::Socket::new(socket2::Domain::UNIX, socket2::Type::STREAM, None).unwrap();
        l.bind(&socket2::SockAddr::unix(&hung).unwrap()).unwrap();
        l.listen(4).unwrap();
        let ask = |h: PathBuf, db: PathBuf| {
            let late = Late::watch(ask(&h, &db, "p", L, "s", "fix the invoice")?, None);
            std::thread::sleep(Duration::from_millis(60));
            late.end()
        };
        let in_time = |what: &str, f: Box<dyn FnOnce() -> Option<Choice> + Send>| {
            let (done, ended) = std::sync::mpsc::channel();
            std::thread::spawn(move || {
                let _ = done.send(f());
            });
            ended.recv_timeout(Duration::from_secs(5)).unwrap_or_else(|_| panic!("{what} hangs"))
        };
        let (a, b) = (h.clone(), db.clone());
        in_time("the first question", Box::new(move || ask(a, b)));
        let (a, b) = (h.clone(), db.clone());
        assert_eq!(in_time("the next", Box::new(move || ask(a, b))), Some(these()), "the other one is asked");
        let held = fill_queue(&hung);
        let (a, b) = (h.clone(), db.clone());
        assert_eq!(in_time("a full queue", Box::new(move || ask(a, b))), Some(these()));
        let (a, b) = (h.clone(), db.clone());
        in_time(
            "doctor",
            Box::new(move || (!state(&a, &b, "p", L, None).1.is_empty()).then_some(Choice::Yours)),
        );
        let (a, b) = (h.clone(), db.clone());
        in_time(
            "the start of a server",
            Box::new(move || {
                listen(&a, &b, "q", L, || Can::Choose, |_, _| Choice::Yours).map(|_| Choice::Yours)
            }),
        );
        assert!(hung.exists(), "the socket of a live server stays");
        drop((l, held, good));
        let _ = std::fs::remove_dir_all(&h);
    }
}
