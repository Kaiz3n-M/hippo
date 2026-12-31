//! Which notes a message brings in, chosen by the server that runs already
//! (`HIPPO_FIRST_NOTE`, on by default; eval/first).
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
//! have none) it leaves the choice to the hook.

use crate::engine::{Engine, Hit, Memory, lock};
use crate::rerank::Reranker;
use crate::{brief, hook, inject, lang, many, off_record, origin, playbook, private, secrets, stack};
use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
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
const ROOM: usize = 1500;
const LINE_CHARS: usize = 40;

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

/// What the hook asks, in one line. The two may be of different versions while
/// hippo-mem is updated: then the hook goes on alone.
#[derive(Serialize, Deserialize)]
struct Question {
    version: String,
    session: String,
    prompt: String,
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

/// Whether the server is asked about this message at all.
pub fn asks(prompt: &str) -> bool {
    let p = prompt.trim();
    let query: String = p.chars().take(hook::QUERY_CHARS).collect();
    !p.starts_with(['/', '!'])
        && lang::of(&query).is_none()
        && lang::of(p).is_none()
        && lang::word_count(p) >= 3
        && !many::asks_many(&query)
}

/// Whether a server of any project may be running: no need to look further else.
pub fn may_run(home: &Path) -> bool {
    cfg!(unix) && std::fs::read_dir(home.join("run")).is_ok_and(|mut d| d.next().is_some())
}

/// Where the servers of this database and project are to be found: the folder,
/// and how their names begin. Short: a socket's whole path has some 100 bytes.
#[cfg(unix)]
fn place(home: &Path, db: &Path, ns: &str) -> (PathBuf, String) {
    let mut n: u32 = 0x811c_9dc5;
    let db = std::fs::canonicalize(db).unwrap_or_else(|_| db.to_path_buf());
    for b in db.as_os_str().as_encoded_bytes().iter().chain(&[0]).chain(ns.as_bytes()) {
        n = (n ^ u32::from(*b)).wrapping_mul(0x0100_0193);
    }
    (home.join("run"), format!("{n:08x}-"))
}

#[cfg(unix)]
mod wire {
    use super::*;
    use std::io::{BufRead, BufReader, Read, Write};
    use std::os::unix::net::{UnixListener, UnixStream};

    /// Longest line that is read.
    const MOST: u64 = 4_000_000;

    /// Takes the socket away when the server ends.
    pub struct Listening(PathBuf);

    impl Drop for Listening {
        fn drop(&mut self) {
            let _ = std::fs::remove_file(&self.0);
        }
    }

    /// Answer the prompt hooks of this project from now on, on a thread of its
    /// own. None where that cannot be: the hooks then go on alone.
    pub fn listen(
        home: &Path,
        db: &Path,
        ns: &str,
        answer: impl Fn(&str, &str) -> Choice + Send + 'static,
    ) -> Option<Listening> {
        let (dir, name) = place(home, db, ns);
        private::create_dir_all(&dir).ok()?;
        sweep(&dir);
        let path = dir.join(format!("{name}{}", std::process::id()));
        let _ = std::fs::remove_file(&path);
        let l = UnixListener::bind(&path).ok()?;
        let kept = Listening(path.clone());
        let serve = move || {
            for s in l.incoming() {
                let Ok(s) = s else { continue };
                let _ = one(s, &answer);
            }
        };
        std::thread::Builder::new().name("first".into()).spawn(serve).ok()?;
        Some(kept)
    }

    fn one(mut s: UnixStream, answer: &impl Fn(&str, &str) -> Choice) -> Option<()> {
        s.set_read_timeout(Some(Duration::from_millis(200))).ok()?;
        s.set_write_timeout(Some(Duration::from_millis(200))).ok()?;
        let mut line = String::new();
        BufReader::new((&s).take(MOST)).read_line(&mut line).ok()?;
        let q: Question = serde_json::from_str(&line).ok()?;
        let c = if q.version == env!("CARGO_PKG_VERSION") {
            answer(&q.session, &q.prompt)
        } else {
            Choice::Yours
        };
        s.write_all((serde_json::to_string(&c).ok()? + "\n").as_bytes()).ok()
    }

    /// Take away what servers left that were killed.
    fn sweep(dir: &Path) {
        for f in std::fs::read_dir(dir).into_iter().flatten().flatten() {
            if UnixStream::connect(f.path()).is_err_and(|e| e.kind() == std::io::ErrorKind::ConnectionRefused)
            {
                let _ = std::fs::remove_file(f.path());
            }
        }
    }

    /// The servers of this project, newest first.
    fn servers(home: &Path, db: &Path, ns: &str) -> Vec<UnixStream> {
        let (dir, name) = place(home, db, ns);
        let mut all: Vec<_> = std::fs::read_dir(dir)
            .into_iter()
            .flatten()
            .flatten()
            .filter(|f| f.file_name().to_string_lossy().starts_with(&name))
            .map(|f| (f.metadata().and_then(|m| m.modified()).ok(), f.path()))
            .collect();
        all.sort();
        all.into_iter().rev().filter_map(|(_, p)| UnixStream::connect(p).ok()).collect()
    }

    /// How many run; None where none can be asked.
    pub fn running(home: &Path, db: &Path, ns: &str) -> Option<usize> {
        let (dir, name) = place(home, db, ns);
        std::os::unix::net::SocketAddr::from_pathname(dir.join(format!("{name}{}", u32::MAX))).ok()?;
        Some(servers(home, db, ns).len())
    }

    /// A question that is asked.
    pub struct Asked {
        from: UnixStream,
        got: Vec<u8>,
    }

    /// Ask the server of this project; None if there is none. On a thread that is
    /// left behind if need be: where many wait for a server that hangs, Linux lets
    /// the next one wait as well, without an end.
    pub fn ask(home: &Path, db: &Path, ns: &str, session: &str, prompt: &str) -> Option<Asked> {
        let q = Question {
            version: env!("CARGO_PKG_VERSION").into(),
            session: session.into(),
            prompt: prompt.into(),
        };
        let line = serde_json::to_string(&q).ok()? + "\n";
        let (home, db, ns) = (home.to_path_buf(), db.to_path_buf(), ns.to_string());
        let (done, asked) = std::sync::mpsc::channel();
        let ask = move || {
            let from = servers(&home, &db, &ns).into_iter().next().and_then(|mut from| {
                from.set_write_timeout(Some(WAIT)).ok()?;
                from.write_all(line.as_bytes()).ok()?;
                Some(Asked { from, got: vec![] })
            });
            let _ = done.send(from);
        };
        std::thread::Builder::new().spawn(ask).ok()?;
        asked.recv_timeout(WAIT).ok().flatten()
    }

    impl Asked {
        /// The answer, if it comes before `until`. None: not yet.
        pub fn answer(&mut self, until: Instant) -> Option<Choice> {
            let mut buf = [0; 4096];
            loop {
                if self.got.ends_with(b"\n") {
                    return Some(serde_json::from_slice(&self.got).unwrap_or(Choice::Yours));
                }
                let left = until.saturating_duration_since(Instant::now()).max(Duration::from_micros(200));
                // macOS refuses this once the server has answered and hung up: then
                // reading does not wait anyway.
                let _ = self.from.set_read_timeout(Some(left));
                match self.from.read(&mut buf) {
                    Ok(0) => return Some(Choice::Yours),
                    Ok(n) => self.got.extend_from_slice(&buf[..n]),
                    Err(e) if e.kind() == std::io::ErrorKind::Interrupted => {}
                    Err(e)
                        if matches!(
                            e.kind(),
                            std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut
                        ) =>
                    {
                        return None;
                    }
                    Err(_) => return Some(Choice::Yours),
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
        _: impl Fn(&str, &str) -> Choice + Send + 'static,
    ) -> Option<Listening> {
        None
    }

    pub fn ask(_: &Path, _: &Path, _: &str, _: &str, _: &str) -> Option<Asked> {
        None
    }

    pub fn running(_: &Path, _: &Path, _: &str) -> Option<usize> {
        None
    }

    impl Asked {
        pub fn answer(&mut self, _: Instant) -> Option<Choice> {
            None
        }
    }
}

pub use wire::{Asked, ask, listen};

/// The answer that comes while the hook chooses itself. Notes in it end that:
/// the reranker, most of the hook's time, stops at once.
pub struct Late(Arc<(Mutex<Watched>, Condvar)>, Option<Arc<Reranker>>);

#[derive(Default)]
struct Watched {
    answer: Option<Choice>,
    here: bool,
    over: bool,
}

impl Late {
    pub fn watch(mut asked: Asked, reranker: Option<Arc<Reranker>>) -> Self {
        let late = Late(Arc::default(), reranker);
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

    /// The hook has chosen, or was stopped: the answer, if there is one.
    pub fn end(self) -> Option<Choice> {
        let w = self.0.0.lock().ok()?;
        let mut w = self.0.1.wait_timeout_while(w, WAIT, |w| !w.here).ok()?.0;
        w.over = true;
        self.1.iter().for_each(|r| r.stop(false));
        w.answer.take()
    }
}

/// For `doctor`: whether it works here, and how.
pub fn state(home: &Path, db: &Path, ns: &str, on: bool) -> (bool, String) {
    let what = "notes with a message";
    let alone = "the prompt hook chooses alone";
    if !on {
        return (true, format!("{what}: {alone} (HIPPO_FIRST_NOTE, or search without the encoders)"));
    }
    match wire::running(home, db, ns) {
        Some(0) => (true, format!("{what}: no server of this project runs now, so {alone}")),
        Some(n) => (true, format!("{what}: chosen by the running server ({n} of this project answer now)")),
        None => (
            cfg!(windows),
            if cfg!(windows) {
                format!("{what}: {alone} (on Windows)")
            } else {
                format!(
                    "{what}: {alone}: a server can't be asked, the path of {} is too long",
                    home.display()
                )
            },
        ),
    }
}

/// The first search of a server reads index and vectors from the disk, some 70 ms
/// and more: done once the encoders are there, not at the first message.
pub fn warm(engine: &Mutex<Engine>, scope: &[String]) {
    let nss: Vec<&str> = scope.iter().map(String::as_str).collect();
    // Loading takes a second or two. A server whose encoders never come stops asking.
    for _ in 0..100 {
        let all = lock(engine).nearest_beside(&nss, "what was decided before", |e| {
            e.recall(&nss, "what was decided before", 3)
        });
        if !matches!(all, Ok(None)) {
            return;
        }
        std::thread::sleep(Duration::from_millis(100));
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
    let chars = |m: &Memory| m.text.chars().count() + LINE_CHARS;
    let (mut ids, mut room) = (vec![], ROOM.saturating_sub(own.iter().map(|h| chars(&h.memory)).sum()));
    for (_, id) in out.iter().take(MOST).filter(|x| x.0 >= LINE - BEHIND) {
        if own.iter().any(|h| h.memory.id == *id) {
            continue;
        }
        let Some(m) = e.get(*id).filter(fits_here) else { continue };
        let n = chars(&m);
        if n <= room {
            room -= n;
            ids.push(*id);
        }
    }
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
        let ask = |ns: &str, p: &str| ask(&h, &db, ns, "s", p);
        assert!(!may_run(&h) && ask("p", "fix the invoice").is_none(), "no server");
        let answer = |session: &str, prompt: &str| {
            if prompt.starts_with("slow") {
                std::thread::sleep(Duration::from_millis(120));
            }
            Choice::These(vec![(session.len() as i64, prompt.len() as f32)])
        };
        let l = listen(&h, &db, "p", answer).unwrap();
        assert!(may_run(&h) && ask("q", "fix the invoice").is_none(), "another project's");
        let long = "a line \"quoted\"\n\u{1f514}".repeat(9_000);
        let got = ask("p", &long).unwrap().answer(soon(5_000));
        assert_eq!(got, Some(Choice::These(vec![(1, long.len() as f32)])));
        let mut slow = ask("p", "slow").unwrap();
        let at = Instant::now();
        assert_eq!(slow.answer(soon(20)), None);
        assert!(at.elapsed() < Duration::from_millis(100));
        assert_eq!(slow.answer(soon(5_000)), Some(Choice::These(vec![(1, 4.0)])), "it can still come");
        assert_eq!(running(&h, &db, "p"), Some(1));
        drop(l);
        assert!(ask("p", "fix the invoice").is_none(), "it has ended");
        let _ = std::fs::remove_dir_all(&h);
    }

    #[test]
    fn an_answer_that_comes_while_the_hook_chooses_is_taken_and_one_after_it_is_not() {
        let h = home("c");
        let db = h.join("memory.db");
        let _l = listen(&h, &db, "p", |_, prompt| {
            std::thread::sleep(Duration::from_millis(prompt.len() as u64));
            Choice::These(vec![(1, 2.0)])
        });
        let ask = |ms: usize| Late::watch(ask(&h, &db, "p", "s", &"x".repeat(ms)).unwrap(), None);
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
        let (dir, name) = place(&h, &db, "p");
        std::fs::create_dir_all(&dir).unwrap();
        let dead = dir.join(format!("{name}1"));
        drop(std::os::unix::net::UnixListener::bind(&dead).unwrap());
        assert!(dead.exists() && ask(&h, &db, "p", "s", "fix the invoice").is_none());
        let _l = listen(&h, &db, "p", |_, _| Choice::Yours).unwrap();
        assert!(!dead.exists(), "swept");
        assert_eq!(ask(&h, &db, "p", "s", "x").unwrap().answer(soon(5_000)), Some(Choice::Yours));
        let far = h.join("a".repeat(120));
        assert!(listen(&far, &db, "p", |_, _| Choice::Yours).is_none(), "too long a path");
        assert_eq!(running(&far, &db, "p"), None);
        let _ = std::fs::remove_dir_all(&h);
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
}
