//! Which project a folder belongs to, and the name its memories are kept
//! under.
//!
//! Up to 0.15 a project was the name of the folder holding `.git`. So a git
//! worktree started with an empty memory, and two unrelated repositories in
//! folders of the same name shared one. Now a project is a *repository*: its
//! git directory, which all its worktrees have in common, told apart from
//! others by three things read from files (git is run in one rare case, `begun`):
//!
//! - where the git directory is,
//! - its birth: creation time and inode, which a renamed or moved folder keeps,
//! - the address of `origin`, without scheme, user or password, which another
//!   clone has too.
//!
//! The name stays the plain folder name while nobody else has it. A second
//! repository of that name gets a longer one ("acme/shop"). Which repository
//! has which name is written down in the database (`project_dirs`) at first
//! sight and then stays, whatever becomes of the folder or the remote.
//!
//! A path alone says nothing: a repository made where another was is the same
//! one only if something in it says so (`proof`): the same `origin`, a commit
//! that was seen in the first, the same first line in git's log, or that it is
//! older than the last that was heard of the first. A copy of any kind has one of
//! these; a repository made or cloned later has none. Else it gets a name and a
//! memory of its own, and the user is told how to take the other's over. What
//! was written down of the first then goes by a path of its own (`past`).
//!
//! Memories from before are never moved on a guess. Where the name a folder
//! used to have now belongs to somebody else (or, for a worktree, is no
//! longer used), what was saved under it up to then is still shown there
//! (`View`), except memories recorded as saved from another repository.
//! What is saved from now on is kept apart. The user is told, and `hippo
//! project` sorts the rest.
//!
//! Older versions of hippo ignore the two tables and go on using the folder
//! name: nothing is lost, but they do not see what is under a longer name.

use crate::mcp::GLOBAL;
use anyhow::Result;
use rusqlite::{Connection, OptionalExtension, Transaction, TransactionBehavior, params};
use std::collections::HashSet;
use std::path::{Component, Path, PathBuf};

/// The namespace of memories made outside any repository.
pub const DEFAULT: &str = "default";

const SCHEMA: &str = "
CREATE TABLE IF NOT EXISTS project_dirs (
    root      TEXT PRIMARY KEY,
    git       TEXT NOT NULL,
    birth     TEXT NOT NULL,
    remote    TEXT NOT NULL,
    base      TEXT NOT NULL,
    was       TEXT NOT NULL,
    alias     TEXT NOT NULL,
    namespace TEXT NOT NULL,
    told      INTEGER NOT NULL DEFAULT 0
);
CREATE TABLE IF NOT EXISTS project_names (
    namespace TEXT PRIMARY KEY,
    upto      INTEGER NOT NULL
);
CREATE TABLE IF NOT EXISTS project_marks (
    root  TEXT NOT NULL,
    kind  TEXT NOT NULL,
    value TEXT NOT NULL,
    at    INTEGER NOT NULL,
    PRIMARY KEY (root, kind, value)
);
";

// ------------------------------------------------------------ what is on disk

/// A work tree, and the repository it is of.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Place {
    /// The folder holding `.git`, without symlinks.
    pub root: PathBuf,
    /// The git directory all worktrees of the repository share.
    pub git: PathBuf,
    /// Creation time and inode of `git`; empty where the system has neither.
    pub birth: String,
    /// `origin`, as `address` has it; empty without one.
    pub remote: String,
    /// The plain name of the repository: its main folder's.
    pub base: String,
    /// The name older versions gave this folder: its own.
    pub was: String,
    /// The same when the folder was reached through a symlink; else empty.
    pub alias: String,
}

fn lower_name(p: &Path) -> Option<String> {
    p.file_name().map(|f| f.to_string_lossy().to_lowercase())
}

/// `p` without its `.` and `..` (git writes "../../.git").
fn tidy_path(p: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for c in p.components() {
        match c {
            Component::CurDir => {}
            Component::ParentDir => {
                out.pop();
            }
            c => out.push(c),
        }
    }
    out
}

fn canonical(p: &Path) -> Option<PathBuf> {
    dunce::canonicalize(p).ok()
}

/// The path a git file names, from `from`.
fn follow(from: &Path, to: &str) -> PathBuf {
    let p = tidy_path(&from.join(to.trim()));
    canonical(&p).unwrap_or(p)
}

/// The folder holding `.git` around `dir`.
pub fn root_of(dir: &Path) -> Option<&Path> {
    dir.ancestors().find(|d| d.join(".git").exists())
}

/// The git directory of the worktree at `root`, and the one it shares with
/// the repository's other worktrees (the same, for a main one). None when
/// `.git` leads nowhere, or to a repository that does not know the worktree:
/// a `.git` file someone packed into a download must not open another
/// project's memory.
pub(crate) fn git_dirs(root: &Path) -> Option<(PathBuf, PathBuf)> {
    let dot = root.join(".git");
    if dot.is_dir() {
        let d = canonical(&dot).unwrap_or(dot);
        return Some((d.clone(), d));
    }
    let s = std::fs::read_to_string(&dot).ok()?;
    let own = follow(root, s.trim().strip_prefix("gitdir:")?);
    if !own.is_dir() {
        return None;
    }
    let Ok(common) = std::fs::read_to_string(own.join("commondir")) else {
        // A submodule, whose git directory says where it is checked out, or
        // `git init --separate-git-dir`: not the `.git` of another folder.
        let config = std::fs::read_to_string(own.join("config")).unwrap_or_default();
        let elsewhere = match setting(&config, "core", "worktree") {
            Some(w) => {
                let w = follow(&own, &w);
                w.join(".git").exists() && canonical(&w) != canonical(root)
            }
            None => own.file_name().is_some_and(|n| n == ".git") && own.parent() != Some(root),
        };
        return (!elsewhere).then(|| (own.clone(), own));
    };
    let back = follow(&own, &std::fs::read_to_string(own.join("gitdir")).ok()?);
    // Gone: the worktree was moved by hand, and git has not noticed yet.
    if back.exists() && canonical(&back) != canonical(&dot) {
        return None;
    }
    let common = follow(&own, &common);
    common.is_dir().then_some((own, common))
}

/// The main folder's name of the repository whose shared git directory is
/// `git`, seen from one of its linked worktrees.
fn main_name(git: &Path, config: &str) -> Option<String> {
    let name = lower_name(git)?;
    // A submodule's says where its work tree is.
    if let Some(w) = setting(config, "core", "worktree") {
        return lower_name(&follow(git, &w));
    }
    match name.strip_suffix(".git") {
        // shop/.git, or a bare repository beside its worktrees: shop/.bare.
        _ if name.starts_with('.') => lower_name(git.parent()?),
        Some(n) => Some(n.to_string()),
        None => Some(name),
    }
}

/// Creation time and inode: together they outlast a rename, and no other
/// folder has them.
fn birth(p: &Path) -> String {
    let Ok(m) = std::fs::metadata(p) else { return String::new() };
    let Some(t) = m.created().ok().and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()) else {
        return String::new();
    };
    #[cfg(unix)]
    let ino = std::os::unix::fs::MetadataExt::ino(&m);
    #[cfg(not(unix))]
    let ino = 0;
    format!("{}-{ino}", t.as_nanos())
}

/// The last value of `key` in section `[section]` of a git config.
fn setting(config: &str, section: &str, key: &str) -> Option<String> {
    let mut here = false;
    let mut out = None;
    for l in config.lines().map(str::trim) {
        if let Some(s) = l.strip_prefix('[') {
            here = s.split(']').next().is_some_and(|s| s.trim().eq_ignore_ascii_case(section));
        } else if here
            && let Some((k, v)) = l.split_once('=')
            && k.trim().eq_ignore_ascii_case(key)
        {
            out = Some(v.trim().trim_matches('"').to_string());
        }
    }
    out.filter(|v| !v.is_empty())
}

/// The address of `origin`, or of the only remote there is.
fn remote(config: &str) -> String {
    let url = setting(config, "remote \"origin\"", "url").or_else(|| {
        let mut names = config.lines().filter_map(|l| l.trim().strip_prefix('[')?.strip_suffix(']'));
        let only = names.by_ref().find(|n| n.starts_with("remote "))?;
        if names.any(|n| n.starts_with("remote ")) { None } else { setting(config, only, "url") }
    });
    url.and_then(|u| address(&u)).unwrap_or_default()
}

/// What a remote's URL says about which repository it is: "host/owner/name",
/// the same for https and ssh. Never its user, password, port or query, any
/// of which can be a secret. A folder is given as its path.
pub fn address(url: &str) -> Option<String> {
    let url = url.trim();
    let (host, path) = if let Some((scheme, rest)) = url.split_once("://") {
        let (host, path) = rest.split_once('/')?;
        if scheme.eq_ignore_ascii_case("file") {
            return address(&format!("/{path}"));
        }
        (host, path)
    } else if Path::new(url).is_absolute() || url.starts_with('/') {
        let p = url.trim_end_matches('/');
        return (!p.is_empty()).then(|| p.to_string());
    } else {
        // git@github.com:acme/shop.git; not C:\src\shop, nor ../shop.
        let (host, path) = url.split_once(':').filter(|(h, _)| h.len() > 1 && !h.contains(['/', '\\']))?;
        match path.rsplit_once('@') {
            // user:password@host:path
            Some((_, rest)) if !host.contains('@') => rest.split_once(':')?,
            _ => (host, path),
        }
    };
    let host = host.rsplit('@').next()?.split(':').next()?;
    let path = path.split(['?', '#']).next()?.trim_matches('/');
    let path = path.strip_suffix(".git").unwrap_or(path).trim_end_matches('/');
    (!host.is_empty() && !path.is_empty() && !path.contains('@'))
        .then(|| format!("{host}/{path}").to_lowercase())
}

/// The work tree around `dir`, or None outside any repository.
pub fn locate(dir: &Path) -> Option<Place> {
    let real = canonical(dir).unwrap_or_else(|| dir.to_path_buf());
    let root = root_of(&real)?.to_path_buf();
    let was = lower_name(&root)?;
    let alias = root_of(dir).and_then(lower_name).filter(|n| *n != was).unwrap_or_default();
    let Some((own, git)) = git_dirs(&root) else {
        // `.git` leads nowhere we can read: a project of its own.
        let git = root.join(".git");
        return Some(Place {
            birth: birth(&git),
            git,
            remote: String::new(),
            base: was.clone(),
            was,
            alias,
            root,
        });
    };
    let config = std::fs::read_to_string(git.join("config")).unwrap_or_default();
    let base = if own == git { None } else { main_name(&git, &config) }.unwrap_or_else(|| was.clone());
    Some(Place { birth: birth(&git), remote: remote(&config), git, base, was, alias, root })
}

/// The first line of a repository's log of what its HEAD was at. Every copy has it,
/// however it was made.
#[derive(Debug, PartialEq)]
struct Log {
    /// The commit and the time: no other repository begins with both.
    value: String,
    commit: String,
    time: i64,
    /// Whether it is the very first: git forgets lines after 90 days.
    whole: bool,
}

fn first_log(git: &Path) -> Option<Log> {
    use std::io::{BufRead, Read};
    let mut line = Vec::new();
    let f = std::fs::File::open(git.join("logs").join("HEAD")).ok()?;
    std::io::BufReader::new(f.take(8192)).read_until(b'\n', &mut line).ok()?;
    let line = String::from_utf8_lossy(&line);
    // "<before> <after> A Name <mail> 1766000000 +0100\tcommit (initial): ..."
    let who = line.split('\t').next()?;
    let (before, rest) = who.split_once(' ')?;
    let commit = rest.split(' ').next()?.to_string();
    let time: i64 = who.trim_end().rsplit(' ').nth(1)?.parse().ok()?;
    let whole = before.bytes().all(|b| b == b'0');
    Some(Log { value: format!("{commit} {time}"), commit, time, whole })
}

/// Since when the repository is there, by its files: what is saved before is not about
/// it. The git directory is made anew by a copy, so the log counts too, and a file that
/// git writes once, whose time most ways to copy keep.
fn began(p: &Place) -> Option<i64> {
    let written = |f: &str| {
        let t = std::fs::metadata(p.git.join(f)).ok()?.modified().ok()?;
        i64::try_from(t.duration_since(std::time::UNIX_EPOCH).ok()?.as_secs()).ok()
    };
    let log = first_log(&p.git).map(|l| l.time);
    [made(&p.birth), log, written("description")].into_iter().flatten().min()
}

/// Whether only its first commit can say how old `p` is: git's log of it is cut or gone,
/// and it is not a clone, whose commits are older than itself.
fn asks_git(p: &Place) -> bool {
    p.remote.is_empty() && first_log(&p.git).is_none_or(|l| !l.whole) && crate::stale::head(&p.root).is_some()
}

/// `began`, and by the first commit where that is needed; git is asked once.
fn begun(conn: &Connection, p: &Place) -> Result<Option<i64>> {
    let t = began(p);
    if !asks_git(p) {
        return Ok(t);
    }
    let root = path_text(&p.root);
    let q = "SELECT at FROM project_marks WHERE root = ?1 AND kind = 'first' AND value = ?2";
    let known = conn
        .prepare_cached(q)
        .and_then(|mut s| s.query_row([&root, &p.birth], |r| r.get::<_, i64>(0)).optional());
    let first = match known.ok().flatten() {
        Some(t) => t,
        None => {
            let t = crate::stale::first_commit(&p.root)?;
            let q =
                "INSERT OR REPLACE INTO project_marks (root, kind, value, at) VALUES (?1, 'first', ?2, ?3)";
            let _ = conn.execute(q, params![root, p.birth, t]);
            t
        }
    };
    Ok(Some(t.map_or(first, |t| t.min(first))))
}

// -------------------------------------------------------- what is written down

#[derive(Clone, Debug)]
struct Row {
    root: PathBuf,
    git: PathBuf,
    birth: String,
    remote: String,
    base: String,
    was: String,
    ns: String,
}

impl Row {
    /// Whether the repository is still where it was.
    fn alive(&self) -> bool {
        let b = birth(&self.git);
        self.git.exists() && (b.is_empty() || self.birth.is_empty() || b == self.birth)
    }
}

/// What says that a repository is the one that was written down.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Proof {
    /// Nothing, or it is another for certain.
    No,
    /// git did not answer: to be asked again, and nobody's memories vanish meanwhile.
    Unsure,
    /// It was there before the last that was heard of the other.
    Likely,
    Sure,
}

/// Whether `p`, which is not the git directory of `r`, is the same repository: a copy, or
/// cloned again.
fn proof(conn: &Connection, all: &[Row], r: &Row, p: &Place) -> Result<Proof> {
    let both = !r.remote.is_empty() && !p.remote.is_empty();
    if both && r.remote == p.remote {
        return Ok(Proof::Sure);
    }
    let marks = marks(conn, &r.root)?;
    let of = |kind: &'static str| marks.iter().filter(move |m| m.0 == kind);
    let log = first_log(&p.git);
    let then = of("log").next();
    if log.as_ref().zip(then).is_some_and(|(l, t)| l.value == t.1) {
        return Ok(Proof::Sure);
    }
    let mut commits: Vec<String> = of("head").map(|m| m.1.clone()).collect();
    commits.extend(saved_at(conn, r, p)?);
    // Two addresses: a new owner, if the rest of them is one name. Else both may have come
    // from one template, and the commit that the first began with says nothing.
    let name = |a: &str| a.rsplit('/').next().map(str::to_string);
    if both && name(&r.remote) != name(&p.remote) {
        match then.and_then(|t| t.1.split(' ').next()) {
            Some(first) => commits.retain(|c| c != first),
            None => commits.clear(),
        }
    }
    if !crate::stale::had(&p.git, &commits).is_empty() {
        return Ok(Proof::Sure);
    }
    if then.is_some_and(|t| t.2 != 0) && log.is_some_and(|l| l.whole) {
        return Ok(Proof::No);
    }
    // With another address only in the same folder: it may have been changed there.
    if both && (r.git != p.git || !holds(conn, &r.ns)?) {
        return Ok(Proof::No);
    }
    if !holds(conn, &r.ns)? {
        return Ok(Proof::Likely);
    }
    let Some(last) = last(conn, all, r, &marks)? else { return Ok(Proof::No) };
    Ok(match began(p) {
        Some(t) if t < last => Proof::Likely,
        _ if !asks_git(p) => Proof::No,
        _ => match begun(conn, p) {
            Ok(t) if t.is_some_and(|t| t < last) => Proof::Likely,
            Ok(_) => Proof::No,
            Err(_) => Proof::Unsure,
        },
    })
}

/// What was noted of the repository at `root` (`note`): kind, value, number.
fn marks(conn: &Connection, root: &Path) -> Result<Vec<(String, String, i64)>> {
    if !conn.prepare_cached("SELECT 1 FROM sqlite_master WHERE name = 'project_marks'")?.exists([])? {
        return Ok(vec![]);
    }
    let mut s = conn.prepare_cached("SELECT kind, value, at FROM project_marks WHERE root = ?1")?;
    let v = s.query_map([path_text(root)], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))?;
    Ok(v.collect::<rusqlite::Result<_>>()?)
}

/// The commits at which memories that name code were saved in `r`. Not what was saved
/// since `p` is in its folder, which may be of `p`.
fn saved_at(conn: &Connection, r: &Row, p: &Place) -> Result<Vec<String>> {
    if !conn.prepare_cached("SELECT 1 FROM sqlite_master WHERE name = 'memory_code'")?.exists([])? {
        return Ok(vec![]);
    }
    let upto = if r.root == p.root { made(&p.birth).unwrap_or(i64::MAX) } else { i64::MAX };
    let mut s = conn.prepare_cached(
        "SELECT c.commit_sha FROM memory_code c JOIN memories m ON m.id = c.id
         WHERE c.root = ?1 AND c.commit_sha IS NOT NULL AND m.created_at <= ?2
         GROUP BY c.commit_sha ORDER BY max(c.id) DESC LIMIT 50",
    )?;
    let v = s.query_map(params![path_text(&r.root), upto], |r| r.get(0))?;
    Ok(v.collect::<rusqlite::Result<_>>()?)
}

/// When something was last heard of `r`: a session in it, or a memory.
fn last(conn: &Connection, all: &[Row], r: &Row, marks: &[(String, String, i64)]) -> Result<Option<i64>> {
    let seen = marks.iter().filter(|m| m.0 == "seen").map(|m| m.2).max();
    // What is under its name may come from another clone that is still there.
    let saved: Option<i64> = if all.iter().any(|o| o.ns == r.ns && o.git != r.git && o.alive()) {
        crate::stale::migrate(conn)?;
        conn.query_row(
            "SELECT max(m.created_at) FROM memories m JOIN memory_code c ON c.id = m.id
             WHERE m.namespace = ?1 AND c.root = ?2",
            params![r.ns, path_text(&r.root)],
            |r| r.get(0),
        )?
    } else {
        conn.query_row("SELECT max(created_at) FROM memories WHERE namespace = ?1", [&r.ns], |r| r.get(0))?
    };
    Ok(seen.max(saved))
}

/// How many of the commits that HEAD was at are kept.
const HEADS: i64 = 20;

/// Write down what will tell this repository from another (`proof`): where its HEAD is,
/// how its log begins, and that it was seen. A few small files and one query; a write
/// only after a commit, or an hour.
pub fn note(conn: &Connection, p: &Project) -> Result<()> {
    let Some(place) = &p.place else { return Ok(()) };
    let Some(p) = locate(&place.root).filter(|p| known(conn, p).is_some()) else { return Ok(()) };
    let now = crate::last::clock() as i64;
    let had = marks(conn, &p.root)?;
    let head = crate::stale::head(&p.root);
    let log = first_log(&p.git);
    let old = had.iter().find(|m| m.0 == "log");
    let new_log = log.filter(|l| old.is_none_or(|o| o.1 != l.value && (l.whole || o.2 == 0)));
    let new_head = head.filter(|h| !had.iter().any(|m| m.0 == "head" && m.1 == *h));
    let seen = had.iter().any(|m| m.0 == "seen" && (now - 3600..=now).contains(&m.2));
    if seen && new_log.is_none() && new_head.is_none() {
        return Ok(());
    }
    let tx = Transaction::new_unchecked(conn, TransactionBehavior::Immediate)?;
    tx.execute_batch(SCHEMA)?;
    let root = path_text(&p.root);
    let put = |kind: &str, value: &str, at: i64| {
        tx.execute(
            "INSERT OR REPLACE INTO project_marks (root, kind, value, at) VALUES (?1, ?2, ?3, ?4)",
            params![root, kind, value, at],
        )
    };
    put("seen", "", now)?;
    if let Some(h) = &new_head {
        put("head", h, now)?;
    }
    if let Some(l) = &new_log {
        tx.execute("DELETE FROM project_marks WHERE root = ?1 AND kind = 'log'", [&root])?;
        put("log", &l.value, l.whole.into())?;
    }
    tx.execute(
        "DELETE FROM project_marks WHERE root = ?1 AND kind = 'head' AND rowid NOT IN (SELECT rowid
         FROM project_marks WHERE root = ?1 AND kind = 'head' ORDER BY at DESC, rowid DESC LIMIT ?2)",
        params![root, HEADS],
    )?;
    tx.commit()?;
    Ok(())
}

/// Whether the git directory that was at `then` is the one at `now`: the same
/// place, or moved from there with its birth. Windows gives no inode, and two
/// folders can be made at one moment: there only one that is gone has moved.
pub fn moved((then, was): (&Path, &str), (now, is): (&Path, &str)) -> bool {
    then == now || !was.is_empty() && was == is && (!was.ends_with("-0") || !then.exists())
}

/// Where a repository was whose folder another has taken: a path that no work
/// tree can have.
fn past(root: &Path, birth: &str) -> PathBuf {
    root.join(format!("{PAST}{birth}"))
}

const PAST: &str = ".git#";

/// A root as it is shown.
fn at(root: &Path) -> String {
    let was = root.file_name().is_some_and(|n| n.to_string_lossy().starts_with(PAST));
    let root = if was { root.parent().unwrap_or(root) } else { root };
    let root = root.display().to_string();
    if crate::inject::key(Some(&root.replace('\\', "/"))).is_some() {
        return "a folder whose name reads like an instruction".into();
    }
    crate::shell::seen(&root)
}

/// When a folder was made, by its `birth`.
fn made(birth: &str) -> Option<i64> {
    let nanos: i128 = birth.split('-').next()?.parse().ok()?;
    i64::try_from(nanos / 1_000_000_000).ok()
}

/// Two repositories that each name a remote, and not the same.
fn differ(a: &str, b: &str) -> bool {
    !a.is_empty() && !b.is_empty() && a != b
}

fn has_tables(conn: &Connection) -> Result<bool> {
    Ok(conn
        .prepare_cached("SELECT 1 FROM sqlite_master WHERE type = 'table' AND name = 'project_names'")?
        .exists([])?)
}

fn rows(conn: &Connection) -> Result<Vec<Row>> {
    if !has_tables(conn)? {
        return Ok(vec![]);
    }
    let mut s = conn.prepare_cached(
        "SELECT root, git, birth, remote, base, was, namespace FROM project_dirs ORDER BY rowid",
    )?;
    let v = s
        .query_map([], |r| {
            Ok(Row {
                root: r.get::<_, String>(0)?.into(),
                git: r.get::<_, String>(1)?.into(),
                birth: r.get(2)?,
                remote: r.get(3)?,
                base: r.get(4)?,
                was: r.get(5)?,
                ns: r.get(6)?,
            })
        })?
        .collect::<rusqlite::Result<_>>()?;
    Ok(v)
}

fn path_text(p: &Path) -> String {
    p.to_string_lossy().into_owned()
}

/// The project a folder belongs to.
#[derive(Clone, Debug)]
pub struct Project {
    pub ns: String,
    pub place: Option<Place>,
}

/// The project around `dir`. A repository seen for the first time gets its
/// name here; afterwards this is one lookup.
pub fn resolve(conn: &Connection, dir: &Path) -> Project {
    let Some(mut place) = locate(dir) else { return Project { ns: DEFAULT.into(), place: None } };
    let ns = match known(conn, &place) {
        Some((ns, alias)) => {
            place.alias = alias;
            ns
        }
        // A database that can't be written (read-only, or locked) still gets
        // the right name for this run, unless another process is just
        // choosing it.
        None => register(conn, &place).unwrap_or_else(|_| {
            rows(conn)
                .and_then(|r| choose(conn, &r, &place))
                .map_or_else(|_| place.base.clone(), |(ns, _)| ns)
        }),
    };
    Project { ns, place: Some(place) }
}

/// Whether namespace `ns` is one repository's alone, as far as is known.
pub fn is_one(conn: &Connection, ns: &str) -> bool {
    let sql = "SELECT COUNT(DISTINCT git) FROM project_dirs WHERE namespace = ?1";
    conn.query_row(sql, [ns], |r| r.get::<_, i64>(0)).is_ok_and(|n| n <= 1)
}

/// Whether another repository was made in the folder within the seconds in which Windows
/// gives a new folder the creation time of the one that had its name: the log of each
/// begins with something else.
fn replaced(conn: &Connection, root: &Path, p: &Place) -> bool {
    let whole = |m: &(String, String, i64)| m.0 == "log" && m.2 != 0;
    let marks = marks(conn, root).unwrap_or_default();
    let Some(was) = marks.iter().find(|m| whole(m)) else { return false };
    first_log(&p.git).is_some_and(|l| l.whole && l.value != was.1)
}

/// The name of `p` when nothing about it changed since it was written down.
/// And the other name its folder was reached by, if any.
fn known(conn: &Connection, p: &Place) -> Option<(String, String)> {
    conn.prepare_cached(
        "SELECT namespace, alias FROM project_dirs WHERE root = ?1 AND git = ?2 AND birth = ?3 AND remote = ?4
         AND (?5 = '' OR alias = ?5)",
    )
    .ok()?
    .query_row(params![path_text(&p.root), path_text(&p.git), p.birth, p.remote, p.alias], |r| {
        Ok((r.get(0)?, r.get(1)?))
    })
    .ok()
    .filter(|_| !replaced(conn, &p.root, p))
}

/// The name for a repository, given those written down, and whether that is to last.
fn choose(conn: &Connection, rows: &[Row], p: &Place) -> Result<(String, bool)> {
    // The same git directory, wherever it is now.
    let here = |r: &&Row| {
        r.birth == p.birth && moved((&r.git, &r.birth), (&p.git, &p.birth)) && !replaced(conn, &r.root, p)
    };
    if let Some(r) = rows.iter().find(here) {
        return Ok((r.ns.clone(), true));
    }
    // The same place, and a new git directory: cloned again or restored, or another
    // repository that took the place of the first. Where the system does not
    // say when a folder was made, its remote may only have a new address.
    let unknown = |r: &Row| r.birth.is_empty() || p.birth.is_empty();
    let mut best: Option<(Proof, &Row)> = None;
    for r in rows.iter().filter(|r| r.git == p.git) {
        let is = if unknown(r) { Proof::Sure } else { proof(conn, rows, r, p)? };
        if is > best.map_or(Proof::No, |b| b.0) {
            best = Some((is, r));
        }
    }
    if let Some((is, r)) = best {
        return Ok((r.ns.clone(), is != Proof::Unsure));
    }
    // Another clone. Only under the same name: projects started from one
    // template have its remote too.
    let at = Path::new(&p.remote);
    let twin = |r: &&Row| {
        r.base == p.base
            && !p.remote.is_empty()
            && (r.remote == p.remote
                || at.is_absolute() && (r.git == at || r.git == at.join(".git") || r.root == at))
    };
    if let Some(r) = rows.iter().find(twin) {
        return Ok((r.ns.clone(), true));
    }
    // One whose folders are all gone: moved to another disk, say. Time alone says little
    // where several of that name are gone, as on a new computer: then the one that was
    // in folders of the same names.
    let gone = |r: &Row| !rows.iter().any(|o| o.ns == r.ns && o.alive());
    let begins = first_log(&p.git).map(|l| l.value);
    let mut best: Option<((Proof, bool, usize), &Row)> = None;
    for r in rows {
        let log = |m: &(String, String, i64)| m.0 == "log" && Some(&m.1) == begins.as_ref();
        if r.base != p.base && !(begins.is_some() && marks(conn, &r.root)?.iter().any(log)) || !gone(r) {
            continue;
        }
        let is = proof(conn, rows, r, p)?;
        let rank = (is, holds(conn, &r.ns)?, alike(&r.root, &p.root));
        if is > Proof::No && best.is_none_or(|b| rank > b.0) {
            best = Some((rank, r));
        }
    }
    if let Some((rank, r)) = best {
        return Ok((r.ns.clone(), rank.0 != Proof::Unsure));
    }
    for name in names(&p.base, &p.remote, &p.git) {
        // A longer name someone already used by hand is not taken.
        let free = !rows.iter().any(|r| r.ns == name) && (name == p.base || !holds(conn, &name)?);
        if free && name != GLOBAL && name != DEFAULT {
            return Ok((name, true));
        }
    }
    unreachable!("names never ends")
}

/// How many folders, from the last, have the same name in both paths.
fn alike(a: &Path, b: &Path) -> usize {
    a.components().rev().zip(b.components().rev()).take_while(|(a, b)| a == b).count()
}

fn holds(conn: &Connection, ns: &str) -> Result<bool> {
    Ok(conn.prepare_cached("SELECT 1 FROM memories WHERE namespace = ?1 LIMIT 1")?.exists([ns])?)
}

/// Names for a repository, shortest first: "shop", "acme/shop" (the remote's
/// owner), "work/shop" (the folder around it), "shop-2", "shop-3"...
fn names(base: &str, remote: &str, git: &Path) -> impl Iterator<Item = String> {
    let owner = (!remote.starts_with('/') && !Path::new(remote).is_absolute())
        .then(|| remote.rsplit('/').nth(1).filter(|_| remote.matches('/').count() > 1))
        .flatten()
        .map(str::to_string);
    let home = crate::setup::user_home();
    // A submodule's git directory is in that of the repository around it.
    let around = git.ancestors().skip(1).find(|d| d.file_name().is_some_and(|n| n == ".git"));
    let folder = match (around, lower_name(git)) {
        (Some(d), _) => d.parent(),
        (None, Some(n)) if n.starts_with('.') => git.parent().and_then(Path::parent),
        _ => git.parent(),
    }
    .filter(|d| canonical(&home).as_deref() != Some(*d))
    .and_then(lower_name);
    let long: Vec<String> = [owner, folder]
        .into_iter()
        .flatten()
        .filter(|o| o != base)
        .map(|o| format!("{}/{base}", o.replace(char::is_whitespace, "-")))
        .collect();
    let base = base.to_string();
    std::iter::once(base.clone()).chain(long).chain((2..).map(move |n| format!("{base}-{n}")))
}

/// Write `p` down, under the name it gets.
fn register(conn: &Connection, p: &Place) -> Result<String> {
    let tx = Transaction::new_unchecked(conn, TransactionBehavior::Immediate)?;
    tx.execute_batch(SCHEMA)?;
    // Memories from before, under a name nobody has claimed yet: it goes to
    // the repository most of them were saved from, not to the one that
    // happens to be opened first.
    for other in earlier(&tx, p)? {
        settle(&tx, &other)?;
    }
    let ns = settle(&tx, p)?;
    tx.commit()?;
    Ok(ns)
}

fn settle(conn: &Connection, p: &Place) -> Result<String> {
    if let Some((ns, _)) = known(conn, p) {
        return Ok(ns);
    }
    let all = rows(conn)?;
    let (ns, lasts) = choose(conn, &all, p)?;
    if lasts {
        write(conn, &all, p, &ns)?;
    }
    Ok(ns)
}

fn write(conn: &Connection, all: &[Row], p: &Place, ns: &str) -> Result<()> {
    let root = path_text(&p.root);
    // Up to here, memories under these names may be anybody's.
    let last: i64 = conn.query_row("SELECT coalesce(max(id), 0) FROM memories", [], |r| r.get(0))?;
    for n in [ns, &p.was, &p.alias].into_iter().filter(|n| !n.is_empty()) {
        conn.execute(
            "INSERT OR IGNORE INTO project_names (namespace, upto) VALUES (?1, ?2)",
            params![n, last],
        )?;
    }
    // What older versions wrote down as they were called: through a link, or
    // on Windows with other slashes. From here on a folder has one spelling.
    let code = conn.prepare("SELECT 1 FROM sqlite_master WHERE name = 'memory_code'")?.exists([])?;
    if code {
        let mut s = conn.prepare("SELECT DISTINCT root FROM memory_code WHERE root != ?1")?;
        let others = s.query_map([&root], |r| r.get(0))?.collect::<rusqlite::Result<Vec<String>>>()?;
        for o in others.iter().filter(|o| canonical(Path::new(o)).as_ref() == Some(&p.root)) {
            conn.execute("UPDATE memory_code SET root = ?1 WHERE root = ?2", [&root, o])?;
        }
    }
    // Another repository had this folder: what is known of that one stays, and
    // is no longer about the folder.
    if let Some(o) = all.iter().find(|o| o.root == p.root)
        && o.ns != ns
        && (!(o.birth == p.birth && moved((&o.git, &o.birth), (&p.git, &p.birth)))
            || replaced(conn, &o.root, p))
    {
        let to = past(&o.root, &o.birth);
        reroot(conn, &o.root, &to)?;
        let git = if o.git == p.git { &to } else { &o.git };
        conn.execute(
            "UPDATE OR REPLACE project_dirs SET root = ?1, git = ?2 WHERE root = ?3",
            params![path_text(&to), path_text(git), root],
        )?;
        crate::confirmed::taken(conn, &o.root);
    }
    // A pause is not lost with the name, where this may be the project that was paused.
    if !all.iter().any(|o| o.ns == ns) {
        let may_be =
            |o: &&Row| o.root == p.root || o.base == p.base && !differ(&o.remote, &p.remote) && !o.alive();
        let from: Vec<&str> = all.iter().filter(may_be).map(|o| o.ns.as_str()).collect();
        crate::pause::carry(conn, &from, ns)?;
    }
    // It is back, or has been given the other's memory.
    for o in all.iter().filter(|o| o.ns == ns && o.root == past(&p.root, &o.birth)) {
        reroot(conn, &o.root, &p.root)?;
        conn.execute("DELETE FROM project_dirs WHERE root = ?1", [path_text(&o.root)])?;
    }
    // Moved: the place it was at is no longer its.
    for r in
        all.iter().filter(|r| r.root != p.root && r.git != p.git && r.birth == p.birth && !p.birth.is_empty())
    {
        if !r.root.exists() && r.was == p.was {
            conn.execute("DELETE FROM project_dirs WHERE root = ?1", [path_text(&r.root)])?;
            reroot(conn, &r.root, &p.root)?;
        }
    }
    // A further worktree has nothing to tell that its project was not told,
    // but for memories of its own from before.
    let heard = conn
        .prepare("SELECT 1 FROM project_dirs WHERE namespace = ?1 AND git = ?2 AND told != 0")?
        .exists(params![ns, path_text(&p.git)])?;
    let told = heard && (p.was == p.base || !holds(conn, &p.was)?);
    conn.execute(
        "INSERT OR REPLACE INTO project_dirs (root, git, birth, remote, base, was, alias, namespace, told)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
        params![root, path_text(&p.git), p.birth, p.remote, p.base, p.was, p.alias, ns, told],
    )?;
    if let Some(r) = all.iter().find(|r| r.root == p.root) {
        released(conn, &r.ns, last)?;
    }
    // Whoever has the name this folder used to have has something new to hear.
    conn.execute(
        "UPDATE project_dirs SET told = 0 WHERE namespace != ?1 AND namespace IN (?2, ?3)",
        params![ns, p.was, p.alias],
    )?;
    Ok(())
}

/// What was noted as saved or shared at `from` is so at `to`.
fn reroot(conn: &Connection, from: &Path, to: &Path) -> Result<()> {
    for table in ["memory_code", "team_repos", "project_marks"] {
        if conn.prepare_cached("SELECT 1 FROM sqlite_master WHERE name = ?1")?.exists([table])? {
            let q = format!("UPDATE OR REPLACE {table} SET root = ?1 WHERE root = ?2");
            conn.execute(&q, [path_text(to), path_text(from)])?;
        }
    }
    Ok(())
}

/// Whether the repository at `root` is not the one that was written down for
/// it, and no hippo has run in it yet.
pub fn unmet(conn: &Connection, root: &Path) -> bool {
    let Some(p) = locate(root) else { return false };
    let other =
        |r: &Row| r.root == p.root && !r.birth.is_empty() && !p.birth.is_empty() && r.birth != p.birth;
    rows(conn).is_ok_and(|all| all.iter().any(other))
}

/// Where another repository was in this folder before: since when `p` is there,
/// and the other's name. What happened in the folder before is not about `p`.
pub fn since(conn: &Connection, p: &Project) -> Option<(i64, String)> {
    let place = p.place.as_ref()?;
    let all = rows(conn).ok()?;
    let Some(o) = all.iter().rev().find(|o| o.root == past(&place.root, &o.birth)) else {
        return View::of(conn, p).ok()??.lost.map(|(n, since)| (since, n));
    };
    // One that is older was somewhere else while the other was here.
    let last = last(conn, &all, o, &marks(conn, &o.root).ok()?).ok()?;
    Some((begun(conn, place).ok()?.max(last)?, o.ns.clone()))
}

/// When no folder has the name `ns` any more, all that is under it so far is
/// from those that had it.
fn released(conn: &Connection, ns: &str, last: i64) -> Result<()> {
    conn.execute(
        "UPDATE project_names SET upto = ?2 WHERE namespace = ?1
         AND NOT EXISTS (SELECT 1 FROM project_dirs WHERE namespace = ?1)",
        params![ns, last],
    )?;
    Ok(())
}

/// The repositories that memories under `p`'s plain name were recorded as
/// saved from, if they outnumber those from `p` and nobody has the name yet.
fn earlier(conn: &Connection, p: &Place) -> Result<Vec<Place>> {
    let taken = conn.prepare("SELECT 1 FROM project_dirs WHERE namespace = ?1")?.exists([&p.base])?;
    if taken {
        return Ok(vec![]);
    }
    let mut found: Vec<(String, i64)> = conn
        .prepare(
            "SELECT c.root, count(*) FROM memories m JOIN memory_code c ON c.id = m.id
             WHERE m.namespace = ?1 GROUP BY c.root ORDER BY 2 DESC LIMIT 50",
        )?
        .query_map([&p.base], |r| Ok((r.get(0)?, r.get(1)?)))?
        .collect::<rusqlite::Result<_>>()?;
    let shares = conn.prepare("SELECT 1 FROM sqlite_master WHERE name = 'team_repos'")?.exists([])?;
    if shares {
        let root = conn
            .query_row("SELECT root FROM team_repos WHERE namespace = ?1", [&p.base], |r| {
                r.get::<_, String>(0)
            })
            .optional()?;
        found.extend(root.map(|r| (r, 1)));
    }
    let same = |a: &Place, b: &Place| {
        moved((&a.git, &a.birth), (&b.git, &b.birth)) || a.remote == b.remote && !a.remote.is_empty()
    };
    let mut places: Vec<(Place, i64)> = Vec::new();
    let mut mine = 0;
    for (root, n) in found {
        // Only where the folder's own name led there, not `--namespace`.
        let Some(o) = locate(Path::new(&root)).filter(|o| o.root == Path::new(&root) || o.was == p.base)
        else {
            continue;
        };
        if o.base != p.base {
            continue;
        }
        if same(&o, p) {
            mine += n;
        } else if let Some(x) = places.iter_mut().find(|x| same(&x.0, &o)) {
            x.1 += n;
        } else {
            places.push((o, n));
        }
    }
    places.sort_by_key(|x| -x.1);
    if places.first().is_none_or(|x| x.1 <= mine) {
        return Ok(vec![]);
    }
    Ok(places.into_iter().map(|x| x.0).collect())
}

// --------------------------------------------------- what a project gets to see

/// What `Engine` shows a project of memories saved under a name it shares, or
/// shared, with another.
#[derive(Clone, Debug, PartialEq)]
pub struct View {
    pub ns: String,
    /// Names this folder, or its repository's main one, had before, which
    /// hold memories: read, never written.
    pub before: Vec<String>,
    /// Whether another project's folders had the name `ns` before.
    mixed: bool,
    /// Of `before`, a name that no repository has now, though this one got a longer
    /// name because of one that had it (up to 0.43 that one was forgotten when this
    /// took its folder); and since when this one is there. What is older is not shown.
    lost: Option<(String, i64)>,
}

impl View {
    /// The view of `p`, or None when no name was ever shared: the usual case.
    pub fn of(conn: &Connection, p: &Project) -> Result<Option<View>> {
        let Some(place) = &p.place else { return Ok(None) };
        if !has_tables(conn)? {
            return Ok(None);
        }
        let mixed = conn
            .prepare_cached("SELECT 1 FROM project_dirs WHERE (was = ?1 OR alias = ?1) AND namespace != ?1")?
            .exists([&p.ns])?;
        let all = rows(conn)?;
        // Of a repository that was in this folder, nothing is shown.
        let others: Vec<&Row> = all.iter().filter(|o| o.root == past(&place.root, &o.birth)).collect();
        let mut before: Vec<String> = Vec::new();
        // In a worktree, the main folder's too, which has what most sessions
        // saved. A bare repository has no such folder.
        let main = place.git.file_name().is_some_and(|f| f == ".git").then_some(&place.base);
        for n in [Some(&place.was), Some(&place.alias), main].into_iter().flatten() {
            let new = !n.is_empty()
                && *n != p.ns
                && !before.contains(n)
                && !others.iter().any(|o| o.ns == *n || o.was == *n);
            if new && n != GLOBAL && n != DEFAULT && holds(conn, n)? {
                before.push(n.clone());
            }
        }
        let given = |n: &&String| {
            **n == place.base
                && !all.iter().any(|r| r.ns == **n)
                && names(n, &place.remote, &place.git).skip(1).take(4).any(|l| l == p.ns)
        };
        let lost = match before.iter().find(given) {
            Some(n) => begun(conn, place).ok().flatten().map(|t| (n.clone(), t)),
            None => None,
        };
        // A commit from that time that it has: cloned again, and all of it is its own.
        let lost = match lost {
            Some((n, t)) if older(conn, place, &n, t)?.is_none() => None,
            l => l,
        };
        Ok((mixed || !before.is_empty()).then(|| View { ns: p.ns.clone(), before, mixed, lost }))
    }

    /// The live memories that `lost` keeps from this project, with their name.
    pub fn older(&self, conn: &Connection) -> Result<Vec<i64>> {
        self.lost.as_ref().map_or(Ok(vec![]), |(n, since)| live_before(conn, n, *since))
    }

    /// Live memories under these names that are not this project's to see.
    pub fn apart(&self, conn: &Connection) -> Result<HashSet<i64>> {
        let mut out = HashSet::new();
        if self.mixed {
            out.extend(foreign(conn, &self.ns, &self.ns)?);
        }
        out.extend(self.older(conn)?);
        for b in &self.before {
            out.extend(foreign(conn, b, &self.ns)?);
            // Saved by the name's owner since it has one; what this project
            // has its own copy or value of; and facts from manifests.
            let mut s = conn.prepare_cached(
                "SELECT m.id FROM memories m LEFT JOIN memory_code c ON c.id = m.id
                    LEFT JOIN project_dirs d ON d.root = c.root
                 WHERE m.namespace = ?1 AND m.superseded_by IS NULL AND (
                    m.id > (SELECT upto FROM project_names WHERE namespace = ?1) AND d.namespace IS NOT ?2
                    OR m.key >= 'manifest.' AND m.key < 'manifest/'
                    OR EXISTS (SELECT 1 FROM memories o WHERE o.namespace = ?2 AND o.superseded_by IS NULL
                               AND (o.key = m.key OR o.text = m.text)))",
            )?;
            for id in s.query_map([b, &self.ns], |r| r.get(0))? {
                out.insert(id?);
            }
        }
        Ok(out)
    }

    /// Whether memories under `ns` may be another project's.
    fn doubtful(&self, conn: &Connection, ns: &str) -> bool {
        conn.prepare_cached(
            "SELECT 1 FROM project_dirs WHERE namespace != ?2 AND (namespace = ?1 OR was = ?1 OR alias = ?1)",
        )
        .and_then(|mut s| s.exists([ns, &self.ns]))
        .unwrap_or(false)
    }

    /// Of `ids`, those saved under a name this project no longer has, that
    /// may be about another project; with that name.
    pub fn doubts(&self, conn: &Connection, ids: &[i64]) -> Vec<(i64, String)> {
        let names: Vec<&String> = self.before.iter().filter(|b| self.doubtful(conn, b)).collect();
        if names.is_empty() {
            return vec![];
        }
        let of = |id: i64| -> rusqlite::Result<(String, Option<String>)> {
            conn.prepare_cached(
                "SELECT m.namespace, d.namespace FROM memories m LEFT JOIN memory_code c ON c.id = m.id
                 LEFT JOIN project_dirs d ON d.root = c.root WHERE m.id = ?1",
            )?
            .query_row([id], |r| Ok((r.get(0)?, r.get(1)?)))
        };
        ids.iter()
            .filter_map(|&id| {
                let (ns, from) = of(id).ok()?;
                (names.contains(&&ns) && from.as_ref() != Some(&self.ns)).then_some((id, ns))
            })
            .collect()
    }
}

fn live_before(conn: &Connection, ns: &str, t: i64) -> Result<Vec<i64>> {
    let q = "SELECT id FROM memories WHERE namespace = ?1 AND superseded_by IS NULL AND created_at < ?2
             ORDER BY id";
    Ok(conn.prepare_cached(q)?.query_map(params![ns, t], |r| r.get(0))?.collect::<rusqlite::Result<_>>()?)
}

/// The live memories under `ns` from before `t`, since when `p` is there; None if `p` has a
/// commit that one of them was saved at, so that they are its own.
fn older(conn: &Connection, p: &Place, ns: &str, t: i64) -> Result<Option<Vec<i64>>> {
    crate::stale::migrate(conn)?;
    let mut s = conn.prepare_cached(
        "SELECT c.commit_sha FROM memories m JOIN memory_code c ON c.id = m.id
         WHERE m.namespace = ?1 AND m.created_at < ?2 AND c.commit_sha IS NOT NULL
         GROUP BY c.commit_sha ORDER BY max(m.id) DESC LIMIT 50",
    )?;
    let commits = s.query_map(params![ns, t], |r| r.get(0))?.collect::<rusqlite::Result<Vec<String>>>()?;
    if !crate::stale::had(&p.git, &commits).is_empty() {
        return Ok(None);
    }
    live_before(conn, ns, t).map(Some)
}

/// Live memories under `name` recorded as saved from a project other than
/// `me`, by a folder whose own name led to `name` (so not `--namespace`).
fn foreign(conn: &Connection, name: &str, me: &str) -> Result<Vec<i64>> {
    let mut s = conn.prepare_cached(
        "SELECT m.id FROM memories m JOIN memory_code c ON c.id = m.id JOIN project_dirs d ON d.root = c.root
         WHERE m.namespace = ?1 AND m.superseded_by IS NULL
           AND d.namespace != ?2 AND (d.was = ?1 OR d.alias = ?1)",
    )?;
    let v = s.query_map([name, me], |r| r.get(0))?.collect::<rusqlite::Result<_>>()?;
    Ok(v)
}

// ------------------------------------------------------------- names in a call

/// What an agent means by project `name` when it is in `p`. Agents call
/// their project by its folder's name: that is this one, even when another
/// repository has the name.
#[derive(Debug, PartialEq)]
pub enum Named {
    /// This project; with the longer name of another that has `name`.
    Here(Option<String>),
    Other(String),
}

pub fn named(conn: &Connection, p: &Project, name: &str) -> Named {
    // Agents write names with spaces around them or capitals of their own.
    let name = name.trim();
    let same = |a: &str| !a.is_empty() && a.to_lowercase() == name.to_lowercase();
    if same(&p.ns) {
        return Named::Here(None);
    }
    if same(GLOBAL) {
        return Named::Other(GLOBAL.into());
    }
    let Some(place) = &p.place else { return Named::Other(name.into()) };
    let all = rows(conn).unwrap_or_default();
    if [&place.was, &place.base, &place.alias].iter().any(|n| same(n)) {
        return Named::Here(all.iter().find(|r| same(&r.ns)).map(|r| long_name(&all, r)));
    }
    // The longer name of a repository that has a plain one.
    let taken = all.iter().any(|r| r.ns == name) || holds(conn, name).unwrap_or(true);
    match all.iter().find(|r| !taken && r.ns == r.base && same(&long_name(&all, r))) {
        Some(r) => Named::Other(r.ns.clone()),
        None => Named::Other(name.into()),
    }
}

/// A name for `r` that says which "shop" it is.
fn long_name(all: &[Row], r: &Row) -> String {
    let free = |n: &String| *n != r.base && !all.iter().any(|x| x.ns == *n);
    names(&r.base, &r.remote, &r.git).find(free).unwrap_or_default()
}

// ------------------------------------------------------------ telling the user

/// What the user should hear about where this project's memories are, or None.
pub fn news(conn: &Connection, p: &Project) -> Result<Option<String>> {
    let Some(place) = &p.place else { return Ok(None) };
    let all = rows(conn)?;
    let mut out: Vec<String> = Vec::new();
    let view = View::of(conn, p)?;
    let apart = match &view {
        Some(v) => v.apart(conn)?,
        None => HashSet::new(),
    };
    let ns = &p.ns;
    let told = crate::shell::told(ns);
    out.extend(not_shown(conn, p, &all, view.as_ref())?);
    let loose = loose(conn, place)?;
    if !loose.is_empty() {
        let ids: Vec<String> = loose.iter().map(i64::to_string).collect();
        let which = if ids.len() > 20 { "--loose".into() } else { ids.join(" ") };
        out.push(format!(
            "{} saved outside any repository while this folder was none: not shown here, as they may be about \
             another folder; `hippo-mem project move {}` makes them this project's",
            memories(loose.len()),
            which
        ));
    }
    for b in view.iter().flat_map(|v| &v.before) {
        let n = live(conn, b)?.iter().filter(|id| !apart.contains(id)).count();
        if n == 0 {
            continue;
        }
        let whose = if view.as_ref().is_some_and(|v| v.doubtful(conn, b)) {
            "they may be about either project"
        } else {
            "an older hippo kept this folder apart"
        };
        let or = crate::shell::given_option("--from", b).map(|f| format!(" or `hippo-mem project move {f}`"));
        out.push(format!(
            "still shown here: {} saved earlier under {} ({whose}); `hippo-mem project move <id>`{} makes them this \
             project's",
            memories(n),
            crate::shell::told(b),
            or.unwrap_or_default()
        ));
    }
    let from: Vec<i64> = if view.as_ref().is_some_and(|v| v.mixed) { foreign(conn, ns, ns)? } else { vec![] };
    if !from.is_empty() {
        out.push(format!(
            "shown only there from now on: {} under {told} saved from another repository of that name; \
             `hippo-mem project` lists what",
            memories(from.len())
        ));
    }
    let others: Vec<&Row> = all.iter().filter(|r| r.ns == *ns && r.root != place.root).collect();
    let begins = first_log(&place.git).map(|l| l.value);
    let copied = |r: &Row| {
        let log = |m: &(String, String, i64)| m.0 == "log" && Some(&m.1) == begins.as_ref();
        marks(conn, &r.root).is_ok_and(|m| m.iter().any(log))
    };
    let moved = !others.is_empty()
        && !live(conn, ns)?.is_empty()
        && others.iter().all(|r| {
            !r.alive()
                && r.git != place.git
                && r.birth != place.birth
                && (r.remote != place.remote || r.remote.is_empty())
                && !copied(r)
        });
    if moved {
        out.push(format!(
            "this repository was taken for the one that was at {}, which is gone; if it is another, \
             `hippo-mem project use <name>` keeps its memories apart",
            at(&others[0].root)
        ));
    }
    Ok((!out.is_empty()).then(|| out.join(". ")))
}

/// What another repository has that was here or has this one's name, and what is too old
/// to be of this one.
fn not_shown(conn: &Connection, p: &Project, all: &[Row], view: Option<&View>) -> Result<Vec<String>> {
    let Some(place) = &p.place else { return Ok(vec![]) };
    let mut out = Vec::new();
    let named = all.iter().find(|r| r.ns == place.base && r.ns != p.ns);
    if let Some(r) = named {
        let gone = !r.alive();
        out.push(format!(
            "this repository's memories are kept under {}, because {} is another repository ({}{}){}",
            crate::shell::told(&p.ns),
            crate::shell::told(&place.base),
            at(&r.root),
            if gone { ", gone now" } else { "" },
            if gone { take_over(live(conn, &r.ns)?.len(), &r.ns) } else { String::new() }
        ));
    }
    let mut heard: HashSet<&str> = named.iter().map(|r| r.ns.as_str()).chain([p.ns.as_str()]).collect();
    for o in all.iter().filter(|o| o.root == past(&place.root, &o.birth)) {
        let n = live(conn, &o.ns)?.len();
        if heard.insert(&o.ns) && n > 0 && !all.iter().any(|r| r.ns == o.ns && r.alive()) {
            out.push(format!(
                "another repository was in this folder before, {}{}",
                crate::shell::told(&o.ns),
                take_over(n, &o.ns)
            ));
        }
    }
    let older = view.map(|v| v.older(conn)).transpose()?.unwrap_or_default();
    if let Some((n, _)) = view.and_then(|v| v.lost.as_ref()).filter(|_| !older.is_empty()) {
        out.push(format!(
            "what is older than this repository under {} may be about another{}",
            crate::shell::told(n),
            take_over(older.len(), n)
        ));
    }
    Ok(out)
}

/// One line for a list or a search in a folder where memories are kept back, or None.
pub fn kept_back(conn: &Connection, p: &Project) -> Result<Option<String>> {
    if p.place.is_none() || !has_tables(conn)? {
        return Ok(None);
    }
    let all = rows(conn)?;
    let mut said = not_shown(conn, p, &all, View::of(conn, p)?.as_ref())?;
    said.retain(|s| s.contains(KEPT_BACK));
    Ok((!said.is_empty()).then(|| said.join(". ")))
}

const KEPT_BACK: &str = " not shown here; if it is the same project, ";

/// How to get the `n` memories under `ns`, which are not shown here.
fn take_over(n: usize, ns: &str) -> String {
    if n == 0 {
        return String::new();
    }
    let (is, them) = if n == 1 { ("is", "it") } else { ("are", "them") };
    format!(", and {} under it {is}{KEPT_BACK}{} takes {them} over", memories(n), use_command(ns))
}

/// The command that gives this repository the name `ns`, as it can be typed; or in words.
fn use_command(ns: &str) -> String {
    match crate::shell::given(ns) {
        Some(name) => format!("`hippo-mem project use {name}`"),
        None => "`hippo-mem project use` with that name, in quotes your shell leaves alone,".into(),
    }
}

/// `loose`, for the command that takes them all.
pub fn loose_ids(conn: &Connection, p: &Project) -> Result<Vec<i64>> {
    p.place.as_ref().map_or(Ok(vec![]), |p| loose(conn, p))
}

/// Memories kept under `default` that may have been saved in this folder
/// before it was a repository.
fn loose(conn: &Connection, p: &Place) -> Result<Vec<i64>> {
    let (Some(from), Some(to)) = (made(&birth(&p.root)), made(&p.birth)) else { return Ok(vec![]) };
    if p.git != p.root.join(".git") || from >= to {
        return Ok(vec![]);
    }
    let mut s = conn.prepare_cached(
        "SELECT id FROM memories WHERE namespace = ?1 AND superseded_by IS NULL
         AND created_at BETWEEN ?2 AND ?3 ORDER BY id",
    )?;
    Ok(s.query_map(params![DEFAULT, from, to], |r| r.get(0))?.collect::<rusqlite::Result<_>>()?)
}

fn memories(n: usize) -> String {
    format!("{n} {}", if n == 1 { "memory" } else { "memories" })
}

/// `news`, once per folder: None when it was told before.
pub fn take_news(conn: &Connection, p: &Project) -> Result<Option<String>> {
    let Some(place) = &p.place else { return Ok(None) };
    let root = path_text(&place.root);
    if !has_tables(conn)? {
        return Ok(None);
    }
    // 1: told by a hippo before 0.44, which knew nothing of what is kept back or loose.
    let told: Option<i64> = conn
        .prepare_cached("SELECT told FROM project_dirs WHERE root = ?1")?
        .query_row([&root], |r| r.get(0))
        .optional()?;
    let new = || Ok::<_, anyhow::Error>(kept_back(conn, p)?.is_some() || !loose(conn, place)?.is_empty());
    if !(told == Some(0) || told == Some(1) && new()?) {
        return Ok(None);
    }
    let n = news(conn, p)?;
    conn.execute("UPDATE project_dirs SET told = 2 WHERE root = ?1", [root])?;
    Ok(n)
}

fn live(conn: &Connection, ns: &str) -> Result<Vec<i64>> {
    let mut s =
        conn.prepare_cached("SELECT id FROM memories WHERE namespace = ?1 AND superseded_by IS NULL")?;
    let v = s.query_map([ns], |r| r.get(0))?.collect::<rusqlite::Result<_>>()?;
    Ok(v)
}

/// What `hippo-mem project` prints.
pub fn describe(conn: &Connection, p: &Project) -> Result<String> {
    let Some(place) = &p.place else {
        return Ok(format!(
            "not in a git repository: memories here are kept under {}\n",
            crate::shell::told(&p.ns)
        ));
    };
    let all = rows(conn)?;
    let plain = crate::shell::seen;
    let mut out = format!("project: {}\nfolder:  {}\n", plain(&p.ns), at(&place.root));
    if !place.remote.is_empty() {
        out.push_str(&format!("remote:  {}\n", plain(&place.remote)));
    }
    for r in all.iter().filter(|r| r.ns == p.ns && r.root != place.root && r.root.exists()) {
        out.push_str(&format!("also:    {}\n", at(&r.root)));
    }
    let mut seen = HashSet::new();
    for r in all.iter().filter(|r| r.ns != p.ns && r.base == place.base) {
        if seen.insert(&r.ns) {
            let gone = if r.alive() { "" } else { " (gone)" };
            out.push_str(&format!("not:     {} is {}{gone}\n", plain(&r.ns), at(&r.root)));
        }
    }
    let twins = all.iter().filter(|r| r.ns != p.ns && !place.remote.is_empty() && r.remote == place.remote);
    for r in twins {
        if seen.insert(&r.ns) || r.base == place.base {
            out.push_str(&format!(
                "same remote, kept apart: {} at {} (to share one memory: {})\n",
                plain(&r.ns),
                at(&r.root),
                match crate::shell::given(&r.ns) {
                    Some(name) => format!("hippo-mem project use {name}"),
                    None =>
                        "`hippo-mem project use`, with that name in quotes your shell leaves alone".into(),
                }
            ));
        }
    }
    if let Some(n) = news(conn, p)? {
        out.push_str(&format!("\n{}.\n", n.replace(". ", ".\n")));
    }
    out.push_str(&before_it(conn, p, place, &all)?);
    Ok(out)
}

/// The memories under the project's own name that are older than the repository. Up to
/// 0.43 another one in the folder left them, or it was cloned again or made anew: that
/// can't be told, so they are shown, and here is how to part them.
fn before_it(conn: &Connection, p: &Project, place: &Place, all: &[Row]) -> Result<String> {
    let Some(t) = begun(conn, place).ok().flatten() else { return Ok(String::new()) };
    let ids = older(conn, place, &p.ns, t)?.unwrap_or_default();
    // Only what has the name to itself: another clone's memories are no older for it.
    if ids.is_empty() || p.ns != place.base || all.iter().any(|r| r.ns == p.ns && r.git != place.git) {
        return Ok(String::new());
    }
    let mut free = None;
    for n in names(&place.base, &place.remote, &place.git).skip(1).take(4) {
        if !all.iter().any(|r| r.ns == n) && !holds(conn, &n)? {
            free = Some(n);
            break;
        }
    }
    let Some(free) = free else { return Ok(String::new()) };
    let shown: Vec<String> = ids.iter().take(20).map(|id| format!("#{id}")).collect();
    Ok(format!(
        "\n{} under this name {} older than the repository here, which is from {}: {}{}.\nIf another one was in this \
         folder before and they are about that, {} keeps them from this one.\n",
        memories(ids.len()),
        if ids.len() == 1 { "is" } else { "are" },
        crate::day::date(t),
        shown.join(" "),
        if ids.len() > 20 { " ..." } else { "" },
        use_command(&free)
    ))
}

/// Memories under `ns` that `foreign` leaves to another project: id, text and
/// that project.
pub fn elsewhere(conn: &Connection, ns: &str) -> Result<Vec<(i64, String, String)>> {
    let mut out = Vec::new();
    if !has_tables(conn)? {
        return Ok(out);
    }
    for id in foreign(conn, ns, ns)? {
        out.push(conn.query_row(
            "SELECT m.id, m.text, d.namespace FROM memories m JOIN memory_code c ON c.id = m.id
             JOIN project_dirs d ON d.root = c.root WHERE m.id = ?1",
            [id],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
        )?);
    }
    Ok(out)
}

/// What `movable` says of a memory that is there.
pub fn already(ns: &str) -> String {
    format!("is under {} already", crate::shell::told(ns))
}

/// Why memory `id` can't be moved to `ns`, if it can't.
pub fn movable(conn: &Connection, id: i64, ns: &str) -> Result<Option<String>> {
    let row: Option<(String, Option<String>, Option<i64>)> = conn
        .query_row("SELECT namespace, key, superseded_by FROM memories WHERE id = ?1", [id], |r| {
            Ok((r.get(0)?, r.get(1)?, r.get(2)?))
        })
        .optional()?;
    Ok(match row {
        None => Some("does not exist".into()),
        Some((_, _, Some(by))) => Some(format!("was replaced by #{by}")),
        Some((n, ..)) if n == ns => Some(already(ns)),
        Some((n, ..)) if n == GLOBAL => Some("is the user's own, for every project".into()),
        Some((_, Some(k), _)) => {
            let own: Option<i64> = conn
                .query_row(
                    "SELECT id FROM memories WHERE namespace = ?1 AND key = ?2 AND superseded_by IS NULL",
                    [ns, &k],
                    |r| r.get(0),
                )
                .optional()?;
            own.map(|o| format!("has the key [{k}], which #{o} has here: forget one of them first"))
        }
        _ => None,
    })
}

/// Keep this repository's memories under `name` from now on.
pub fn use_name(conn: &Connection, place: &Place, name: &str) -> Result<()> {
    let tx = Transaction::new_unchecked(conn, TransactionBehavior::Immediate)?;
    tx.execute_batch(SCHEMA)?;
    let all = rows(&tx)?;
    write(&tx, &all, place, name)?;
    for r in rows(&tx)?.iter().filter(|r| moved((&r.git, &r.birth), (&place.git, &place.birth))) {
        tx.execute(
            "UPDATE project_dirs SET namespace = ?1, told = 0 WHERE root = ?2",
            params![name, path_text(&r.root)],
        )?;
    }
    let last: i64 = tx.query_row("SELECT coalesce(max(id), 0) FROM memories", [], |r| r.get(0))?;
    for r in &all {
        released(&tx, &r.ns, last)?;
    }
    // What was saved under the name it leaves stays its own: the next
    // repository of that name must not get it.
    if let Some(r) = all.iter().find(|r| r.root == place.root && r.ns != name) {
        crate::stale::migrate(&tx)?;
        tx.execute(
            "INSERT OR IGNORE INTO memory_code (id, root, refs)
             SELECT id, ?1, '' FROM memories WHERE namespace = ?2
             AND NOT EXISTS (SELECT 1 FROM project_dirs WHERE namespace = ?2)",
            [&path_text(&place.root), &r.ns],
        )?;
    }
    tx.commit()?;
    Ok(())
}

#[cfg(test)]
mod tests;
