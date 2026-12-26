//! Tests of several processes writing to one database at once, on a disk as
//! slow as asked for: a SQLite VFS that passes everything on to the system's
//! own and sleeps in each sync. `measure` prints the numbers in eval/lock.

use crate::engine::{Engine, Expiry, NewMemory};
use rusqlite::ffi;
use std::os::raw::c_int;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::time::{Duration, Instant};

/// Milliseconds one sync takes, on top of the real one (half to one and a
/// half times that).
static SYNC_MS: AtomicU64 = AtomicU64::new(0);

/// The methods of an open file, with those they stand in front of.
#[repr(C)]
struct Slow {
    methods: ffi::sqlite3_io_methods,
    real: *const ffi::sqlite3_io_methods,
}

static REAL: OnceLock<usize> = OnceLock::new();

unsafe extern "C" fn open(
    vfs: *mut ffi::sqlite3_vfs,
    name: ffi::sqlite3_filename,
    file: *mut ffi::sqlite3_file,
    flags: c_int,
    out: *mut c_int,
) -> c_int {
    let _ = vfs;
    unsafe {
        let real = *REAL.get().unwrap() as *mut ffi::sqlite3_vfs;
        let rc = (*real).xOpen.unwrap()(real, name, file, flags, out);
        if rc == ffi::SQLITE_OK && !(*file).pMethods.is_null() {
            let real = (*file).pMethods;
            let mut methods = *real;
            methods.xSync = Some(sync);
            // Freed by nobody: a few hundred bytes per open file of a test.
            (*file).pMethods = Box::into_raw(Box::new(Slow { methods, real })).cast();
        }
        rc
    }
}

unsafe extern "C" fn sync(file: *mut ffi::sqlite3_file, flags: c_int) -> c_int {
    let ms = SYNC_MS.load(Relaxed);
    if ms > 0 {
        std::thread::sleep(Duration::from_micros(ms * (500 + u64::from(rand() % 1000))));
    }
    unsafe {
        let slow = (*file).pMethods.cast::<Slow>();
        (*(*slow).real).xSync.unwrap()(file, flags)
    }
}

fn rand() -> u32 {
    let mut n = 0u32;
    unsafe { ffi::sqlite3_randomness(4, (&raw mut n).cast()) };
    n
}

/// Every database opened by this process from now on is on the slow disk.
fn slow_disk(ms: u64) {
    SYNC_MS.store(ms, Relaxed);
    REAL.get_or_init(|| unsafe {
        ffi::sqlite3_initialize();
        let real = ffi::sqlite3_vfs_find(std::ptr::null());
        let mut vfs = *real;
        vfs.zName = c"slow".as_ptr();
        vfs.pNext = std::ptr::null_mut();
        vfs.xOpen = Some(open);
        assert_eq!(ffi::sqlite3_vfs_register(Box::into_raw(Box::new(vfs)), 1), ffi::SQLITE_OK);
        real as usize
    });
}

fn var(name: &str, or: u64) -> u64 {
    std::env::var(name).ok().and_then(|v| v.parse().ok()).unwrap_or(or)
}

fn busy(x: &anyhow::Error) -> bool {
    x.chain().any(|c| {
        c.downcast_ref::<rusqlite::Error>().and_then(|e| e.sqlite_error_code())
            == Some(rusqlite::ErrorCode::DatabaseBusy)
    })
}

/// What `writer` does per round: a save, sometimes a change or a deletion,
/// and a recall, like `concurrent_writers_stay_in_sync`. One line per write:
/// its kind, its microseconds, and whether it was refused.
#[test]
#[ignore = "one process of `measure`"]
fn writer() {
    let Ok(db) = std::env::var("LOCK_DB") else { return };
    slow_disk(var("LOCK_SYNC_MS", 0));
    let (who, rounds) = (var("LOCK_WHO", 0), var("LOCK_ROUNDS", 60));
    let mut e = Engine::open(Path::new(&db), None).unwrap();
    let mut mine: Vec<i64> = Vec::new();
    let mut out = String::new();
    let mut took = |kind: &str, t: Instant, r: Result<(), anyhow::Error>| {
        let refused = match r {
            Ok(()) => 0,
            Err(x) if busy(&x) => 1,
            Err(x) => panic!("{x:#}"),
        };
        out.push_str(&format!("LOCK {kind} {} {refused}\n", t.elapsed().as_micros()));
    };
    for i in 0..rounds {
        let text = format!("Worker {who} note {i} about topic{}", i % 7);
        let key = (i % 5 == 0).then(|| format!("k{}", i % 3));
        let t = Instant::now();
        let r = e.remember("d", &text, key.as_deref(), &[], None);
        took("save", t, r.map(|o| mine.push(o.id)));
        if i % 6 == 0 && !mine.is_empty() {
            let id = mine[mine.len() / 2];
            let t = Instant::now();
            let r = e.forget(id);
            took("forget", t, r.map(|_| ()));
        }
        let t = Instant::now();
        let r = e.recall(&["d"], &format!("topic{}", i % 7), 3);
        took("recall", t, r.map(|_| ()));
        std::thread::sleep(Duration::from_millis(var("LOCK_PAUSE_MS", 0)));
    }
    print!("{out}");
}

/// Notes imported in one go beside the writers.
#[test]
#[ignore = "one process of `measure`"]
fn importer() {
    let Ok(db) = std::env::var("LOCK_DB") else { return };
    slow_disk(var("LOCK_SYNC_MS", 0));
    let mut e = Engine::open(Path::new(&db), None).unwrap();
    let texts: Vec<String> = (0..var("LOCK_IMPORT", 0))
        .map(|i| format!("Imported note {i} says that part{i} is of kind{}", i % 97))
        .collect();
    let t = Instant::now();
    for part in texts.chunks(512) {
        let news: Vec<NewMemory> = part
            .iter()
            .map(|t| NewMemory {
                ns: "d",
                text: t,
                key: None,
                tags: &[],
                replaces: None,
                created_at: None,
                expiry: Expiry::never(),
            })
            .collect();
        e.remember_many(&news).unwrap();
    }
    println!("LOCK import {} 0", t.elapsed().as_micros());
}

fn temp(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("hippo-lock-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

/// LOCK_WRITERS processes at once on a disk of LOCK_SYNC_MS.
#[test]
#[ignore = "measures; see eval/lock"]
fn measure() {
    let dir = temp("measure");
    let db = dir.join("m.db");
    Engine::open(&db, None).unwrap();
    let t = Instant::now();
    let import = var("LOCK_IMPORT", 0);
    let procs: Vec<_> = (0..var("LOCK_WRITERS", 3) + u64::from(import > 0))
        .map(|w| {
            let what = if import > 0 && w == 0 { "contention::importer" } else { "contention::writer" };
            std::process::Command::new(std::env::current_exe().unwrap())
                .args(["--exact", what, "--ignored", "--nocapture"])
                .env("LOCK_DB", &db)
                .env("LOCK_WHO", w.to_string())
                .stdout(std::process::Stdio::piped())
                .spawn()
                .unwrap()
        })
        .collect();
    let mut took: std::collections::BTreeMap<String, Vec<(f64, bool)>> = Default::default();
    let mut saved = 0;
    for p in procs {
        let o = p.wait_with_output().unwrap();
        assert!(o.status.success());
        for l in String::from_utf8_lossy(&o.stdout).lines() {
            // The harness may print its own words before the first.
            let Some((_, l)) = l.split_once("LOCK ") else { continue };
            let f: Vec<&str> = l.split(' ').collect();
            let refused = f[2] == "1";
            saved += usize::from(f[0] == "save" && !refused);
            took.entry(f[0].into()).or_default().push((f[1].parse::<f64>().unwrap() / 1e3, refused));
        }
    }
    let all = t.elapsed().as_secs_f64();
    for (kind, mut v) in took {
        v.sort_by(|a, b| a.0.total_cmp(&b.0));
        let no: Vec<f64> = v.iter().filter(|x| x.1).map(|x| x.0).collect();
        println!(
            "RESULT {kind} n={} p50={:.1} p99={:.1} max={:.1} refused={} first_refusal_after={:.0} total_s={all:.1}",
            v.len(),
            v[v.len() / 2].0,
            v[v.len() * 99 / 100].0,
            v[v.len() - 1].0,
            no.len(),
            no.first().unwrap_or(&0.0)
        );
    }
    // What was said to be saved is there: every id was given out once, and
    // nothing refused left a row.
    let c = rusqlite::Connection::open(&db).unwrap();
    let ids: i64 =
        c.query_row("SELECT seq FROM sqlite_sequence WHERE name = 'memories'", [], |r| r.get(0)).unwrap();
    assert_eq!(ids as usize, saved + import as usize);
    let _ = std::fs::remove_dir_all(&dir);
}
