//! The files of a project as they were read last. They are looked at again
//! with each memory that states a value, and seldom change between two: one
//! `stat` says whether a file did.

use super::{MAX_FILE, read};
use crate::{stale, versions};
use rayon::prelude::*;
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, SystemTime};

/// The most text kept, in bytes.
const KEPT: usize = 8 * 1024 * 1024;

/// What has to be the same for a file to be the same.
type Stamp = (u64, SystemTime, (i64, i64, u64));

/// A file's path, its text, and that in lower case.
pub type Text = (String, Arc<str>, Arc<str>);

/// A tracked file: its path, its kind, and its size in git's index.
pub type Tracked = (String, u8, u64);

#[derive(Default)]
struct Cache {
    root: PathBuf,
    files: HashMap<String, (Stamp, Arc<str>, Arc<str>)>,
    bytes: usize,
    list: Option<(Stamp, Arc<Vec<Tracked>>)>,
}

static CACHE: Mutex<Option<Cache>> = Mutex::new(None);

/// Files opened and bytes read, for the tests that count them.
#[cfg(test)]
pub static READ: [std::sync::atomic::AtomicUsize; 2] =
    [std::sync::atomic::AtomicUsize::new(0), std::sync::atomic::AtomicUsize::new(0)];

/// Do `f` with what is kept of `root`; only one project at a time is.
fn with<T>(root: &Path, f: impl FnOnce(&mut Cache) -> T) -> T {
    let mut c = CACHE.lock().unwrap_or_else(PoisonError::into_inner);
    let c = c.get_or_insert_with(Cache::default);
    if c.root != root {
        *c = Cache { root: root.to_path_buf(), ..Cache::default() };
    }
    f(c)
}

fn stamp(path: &Path) -> Option<Stamp> {
    let m = std::fs::symlink_metadata(path).ok().filter(|m| m.is_file())?;
    #[cfg(unix)]
    let more = {
        use std::os::unix::fs::MetadataExt;
        (m.ctime(), m.ctime_nsec(), m.ino())
    };
    #[cfg(not(unix))]
    let more = (0, 0, 0);
    Some((m.len(), m.modified().ok()?, more))
}

/// Written so lately that a second change could leave the same time.
fn fresh(s: &Stamp) -> bool {
    SystemTime::now().duration_since(s.1).map_or(true, |d| d < Duration::from_secs(2))
}

/// The tracked files `pick` makes of the index, unless it is the same index.
pub fn list(root: &Path, pick: impl FnOnce(Vec<Tracked>) -> Vec<Tracked>) -> Arc<Vec<Tracked>> {
    let Some(now) = stale::index(root).and_then(|i| stamp(&i)) else { return Arc::default() };
    if let Some(l) = with(root, |c| c.list.as_ref().filter(|l| l.0 == now).map(|l| l.1.clone())) {
        return l;
    }
    let mut all = Vec::new();
    stale::for_each_file(root, |p, size| {
        if size <= MAX_FILE
            && let Some(k) = read::kind(p)
            && versions::plain_path(p)
        {
            all.push((p.to_string(), k, size));
        }
    });
    let all = Arc::new(pick(all));
    if !fresh(&now) {
        with(root, |c| c.list = Some((now, all.clone())));
    }
    all
}

/// The texts of `files`, without those that are links or in a linked folder.
pub fn texts(root: &Path, files: &[&str]) -> Vec<Text> {
    // Asked once for each folder.
    let dirs: HashSet<&str> = files.iter().flat_map(|f| f.match_indices('/').map(|(i, _)| &f[..i])).collect();
    let linked: HashSet<&str> = dirs
        .into_iter()
        .filter(|d| std::fs::symlink_metadata(root.join(d)).map_or(true, |m| !m.is_dir()))
        .collect();
    let here: Vec<(&str, Stamp)> = files
        .iter()
        .filter(|f| !f.match_indices('/').any(|(i, _)| linked.contains(&f[..i])))
        .filter_map(|f| Some((*f, stamp(&root.join(f)).filter(|s| s.0 <= MAX_FILE)?)))
        .collect();
    let had: Vec<Option<Text>> = with(root, |c| {
        let get = |(f, s): &(&str, Stamp)| {
            let (_, t, low) = c.files.get(*f).filter(|k| k.0 == *s)?;
            Some((f.to_string(), t.clone(), low.clone()))
        };
        here.iter().map(get).collect()
    });
    let missing: Vec<&(&str, Stamp)> =
        here.iter().zip(&had).filter(|(_, h)| h.is_none()).map(|(f, _)| f).collect();
    let one = |(f, s): &&(&str, Stamp)| {
        let t = std::fs::read_to_string(root.join(f)).ok()?;
        #[cfg(test)]
        {
            use std::sync::atomic::Ordering::Relaxed;
            READ[0].fetch_add(1, Relaxed);
            READ[1].fetch_add(t.len(), Relaxed);
        }
        let low = t.to_ascii_lowercase();
        Some(((f.to_string(), Arc::from(t), Arc::from(low)), *s))
    };
    // Waking the threads costs more than reading a few files.
    let new: Vec<(Text, Stamp)> = if missing.len() < 32 {
        missing.iter().filter_map(one).collect()
    } else {
        missing.par_iter().filter_map(one).collect()
    };
    with(root, |c| {
        for ((f, t, low), s) in new.iter().filter(|(_, s)| !fresh(s)) {
            if let Some(old) = c.files.remove(f) {
                c.bytes -= 2 * old.1.len();
            }
            if c.bytes + 2 * t.len() <= KEPT {
                c.bytes += 2 * t.len();
                c.files.insert(f.clone(), (*s, t.clone(), low.clone()));
            }
        }
    });
    had.into_iter().flatten().chain(new.into_iter().map(|(t, _)| t)).collect()
}
