//! Byte encoding for index snapshots: a namespace's search index saved next
//! to the database, so a short-lived process (a hook) can load a large
//! namespace without tokenising every memory again. Little-endian, with
//! lengths up front, and a checksum of every byte at the end; any mismatch,
//! truncation or damage reads as "no snapshot".

use std::fs::File;
use std::io::{self, BufReader, BufWriter, Read, Write};
use std::path::{Path, PathBuf};

pub const MAGIC: &[u8; 8] = b"HIPPOIX3";

/// Where `ns`'s snapshot lives for the database at `db`: a folder beside it,
/// one file per namespace (its name hex-encoded, so any namespace is a valid
/// file name).
pub fn path(db: &Path, ns: &str) -> PathBuf {
    let mut dir = db.as_os_str().to_owned();
    dir.push("-index");
    let hex: String = ns.bytes().map(|b| format!("{b:02x}")).collect();
    PathBuf::from(dir).join(format!("{hex}.v2.idx"))
}

/// Where hippo 0.4.1 kept the snapshot at `path`, in an older format (the
/// new name keeps the two versions from overwriting each other's files).
pub fn legacy(path: &Path) -> PathBuf {
    path.with_extension("").with_extension("idx")
}

/// Temporary files of writes that never finished (the process was killed,
/// the disk filled up) are removed once they are this old.
const STALE_TMP: std::time::Duration = std::time::Duration::from_secs(3600);

/// Write `path` atomically through `fill`: readers see the old file or the
/// new one, never half of either.
pub fn write_atomic(
    path: &Path,
    fill: impl FnOnce(&mut Enc<BufWriter<File>>) -> io::Result<()>,
) -> io::Result<()> {
    if let Some(dir) = path.parent() {
        crate::private::create_dir_all(dir)?;
    }
    remove_stale_tmp(path);
    // Unique per process and per call, so two writers never share a file.
    static N: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let n = N.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let tmp = path.with_extension(format!("tmp{}-{n}", std::process::id()));
    let res = crate::private::create(&tmp).and_then(|f| {
        let mut e = Enc::new(BufWriter::with_capacity(1 << 20, f));
        fill(&mut e)?;
        e.finish()?;
        e.w.into_inner().map_err(io::IntoInnerError::into_error)?.sync_all()
    });
    match res.and_then(|()| std::fs::rename(&tmp, path)) {
        Ok(()) => Ok(()),
        Err(e) => {
            let _ = std::fs::remove_file(&tmp);
            Err(e)
        }
    }
}

/// Leftovers of `write_atomic` for `path` (`<name>.tmp<pid>-<n>`) older than
/// `STALE_TMP`. Best effort.
fn remove_stale_tmp(path: &Path) {
    let (Some(dir), Some(stem)) = (path.parent(), path.file_stem().and_then(|s| s.to_str())) else {
        return;
    };
    let prefix = format!("{stem}.tmp");
    let Ok(entries) = std::fs::read_dir(dir) else { return };
    for e in entries.flatten() {
        let old = e.metadata().and_then(|m| m.modified()).ok().and_then(|t| t.elapsed().ok());
        if e.file_name().to_str().is_some_and(|n| n.starts_with(&prefix))
            && old.is_some_and(|a| a > STALE_TMP)
        {
            let _ = std::fs::remove_file(e.path());
        }
    }
}

pub fn open(path: &Path) -> io::Result<Dec<BufReader<File>>> {
    Ok(Dec::new(BufReader::with_capacity(1 << 20, File::open(path)?)))
}

/// A running checksum of a byte stream, independent of how the stream is
/// split into writes. Each 8-byte word goes through a bijective step
/// (rotate, xor, multiply by an odd constant), so changing any one word
/// always changes the sum.
#[derive(Default)]
struct Sum {
    h: u64,
    pend: [u8; 8],
    n: usize,
}

impl Sum {
    fn word(&mut self, w: u64) {
        self.h = (self.h.rotate_left(5) ^ w).wrapping_mul(0x517c_c1b7_2722_0a95);
    }
    fn feed(&mut self, mut b: &[u8]) {
        while self.n > 0 && !b.is_empty() {
            self.pend[self.n] = b[0];
            self.n += 1;
            b = &b[1..];
            if self.n == 8 {
                self.n = 0;
                self.word(u64::from_le_bytes(self.pend));
            }
        }
        if b.is_empty() {
            return;
        }
        let (words, rest) = b.as_chunks::<8>();
        for w in words {
            self.word(u64::from_le_bytes(*w));
        }
        self.pend[..rest.len()].copy_from_slice(rest);
        self.n = rest.len();
    }
    /// The sum so far, with the length of a trailing partial word.
    fn value(&self) -> u64 {
        let mut s = Sum { h: self.h, ..Default::default() };
        let mut last = [0u8; 8];
        last[..self.n].copy_from_slice(&self.pend[..self.n]);
        s.word(u64::from_le_bytes(last));
        s.word(self.n as u64);
        s.h
    }
}

pub struct Enc<W: Write> {
    pub w: W,
    sum: Sum,
}

impl<W: Write> Enc<W> {
    pub fn new(w: W) -> Self {
        Enc { w, sum: Sum::default() }
    }
    pub fn raw(&mut self, b: &[u8]) -> io::Result<()> {
        self.sum.feed(b);
        self.w.write_all(b)
    }
    /// End the stream with the checksum of everything written before it.
    pub fn finish(&mut self) -> io::Result<()> {
        let v = self.sum.value();
        self.raw(&v.to_le_bytes())
    }
    pub fn u8(&mut self, v: u8) -> io::Result<()> {
        self.raw(&[v])
    }
    pub fn u32(&mut self, v: u32) -> io::Result<()> {
        self.raw(&v.to_le_bytes())
    }
    pub fn u64(&mut self, v: u64) -> io::Result<()> {
        self.raw(&v.to_le_bytes())
    }
    pub fn i64(&mut self, v: i64) -> io::Result<()> {
        self.raw(&v.to_le_bytes())
    }
    pub fn f32(&mut self, v: f32) -> io::Result<()> {
        self.raw(&v.to_le_bytes())
    }
    pub fn str(&mut self, s: &str) -> io::Result<()> {
        self.u64(s.len() as u64)?;
        self.raw(s.as_bytes())
    }
    pub fn u32s(&mut self, v: impl ExactSizeIterator<Item = u32>) -> io::Result<()> {
        self.u64(v.len() as u64)?;
        for x in v {
            self.raw(&x.to_le_bytes())?;
        }
        Ok(())
    }
    pub fn f32s(&mut self, v: impl ExactSizeIterator<Item = f32>) -> io::Result<()> {
        self.u64(v.len() as u64)?;
        for x in v {
            self.raw(&x.to_le_bytes())?;
        }
        Ok(())
    }
}

/// Reads what `Enc` wrote; `None` on any shortfall or nonsense.
pub struct Dec<R: Read> {
    r: R,
    sum: Sum,
}

/// Longest string or array accepted, so a corrupt length cannot ask for
/// all of memory.
const MAX_LEN: usize = 1 << 34;

impl<R: Read> Dec<R> {
    pub fn new(r: R) -> Self {
        Dec { r, sum: Sum::default() }
    }
    pub fn bytes<const N: usize>(&mut self) -> Option<[u8; N]> {
        let mut b = [0u8; N];
        self.r.read_exact(&mut b).ok()?;
        self.sum.feed(&b);
        Some(b)
    }
    /// Whether the checksum `Enc::finish` wrote comes next, and then the end.
    pub fn finish(&mut self) -> bool {
        let want = self.sum.value();
        self.bytes::<8>().is_some_and(|b| u64::from_le_bytes(b) == want)
            && matches!(self.r.read(&mut [0u8; 1]), Ok(0))
    }
    pub fn u8(&mut self) -> Option<u8> {
        self.bytes::<1>().map(|b| b[0])
    }
    pub fn u32(&mut self) -> Option<u32> {
        self.bytes().map(u32::from_le_bytes)
    }
    pub fn i64(&mut self) -> Option<i64> {
        self.bytes().map(i64::from_le_bytes)
    }
    pub fn f32(&mut self) -> Option<f32> {
        self.bytes().map(f32::from_le_bytes)
    }
    pub fn len(&mut self) -> Option<usize> {
        let n = usize::try_from(u64::from_le_bytes(self.bytes()?)).ok()?;
        (n <= MAX_LEN).then_some(n)
    }
    fn chunk(&mut self, n: usize) -> Option<Vec<u8>> {
        let mut b = Vec::new();
        (&mut self.r).take(n as u64).read_to_end(&mut b).ok()?;
        self.sum.feed(&b);
        (b.len() == n).then_some(b)
    }
    pub fn string(&mut self) -> Option<String> {
        let n = self.len()?;
        String::from_utf8(self.chunk(n)?).ok()
    }
    /// An array of 4-byte values, read a block at a time.
    fn words<T>(&mut self, from: fn([u8; 4]) -> T) -> Option<Vec<T>> {
        let n = self.len()?;
        let mut out = Vec::with_capacity(n.min(1 << 24));
        let mut left = n;
        while left > 0 {
            let m = left.min(1 << 16);
            let b = self.chunk(m * 4)?;
            out.extend(b.as_chunks::<4>().0.iter().map(|c| from(*c)));
            left -= m;
        }
        Some(out)
    }
    pub fn u32s(&mut self) -> Option<Vec<u32>> {
        self.words(u32::from_le_bytes)
    }
    pub fn f32s(&mut self) -> Option<Vec<f32>> {
        self.words(f32::from_le_bytes)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trips_and_rejects_truncation() {
        let mut e = Enc::new(Vec::new());
        e.u32(7).unwrap();
        e.str("héllo").unwrap();
        e.f32s([1.5, -2.0].into_iter()).unwrap();
        e.u32s([3u32, 4].into_iter()).unwrap();
        e.i64(-9).unwrap();
        e.finish().unwrap();
        let read = |b: &[u8]| {
            let mut d = Dec::new(b);
            let v = (d.u32(), d.string(), d.f32s(), d.u32s(), d.i64());
            (v, d.finish())
        };
        let want = (Some(7), Some("héllo".to_string()), Some(vec![1.5, -2.0]), Some(vec![3, 4]), Some(-9));
        assert_eq!(read(&e.w), (want.clone(), true));
        // Truncated, or with anything after the checksum.
        assert!(!read(&e.w[..e.w.len() - 1]).1);
        assert!(!read(&[&e.w[..], &[0]].concat()).1);
        // Any one byte changed, even where the structure still parses.
        for i in 0..e.w.len() {
            let mut b = e.w.clone();
            b[i] ^= 0x10;
            assert!(!read(&b).1, "flip at byte {i} went unnoticed");
        }
    }

    #[test]
    fn checksum_ignores_how_the_stream_is_split() {
        let data: Vec<u8> = (0..100u8).collect();
        let mut whole = Sum::default();
        whole.feed(&data);
        for cut in [0, 1, 3, 8, 13, 99] {
            let mut parts = Sum::default();
            parts.feed(&data[..cut]);
            for b in data[cut..].chunks(5) {
                parts.feed(b);
            }
            assert_eq!(parts.value(), whole.value());
        }
    }

    #[test]
    fn leftovers_of_unfinished_writes_are_cleaned_up() {
        let dir = std::env::temp_dir().join(format!("hippo-snaptmp-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let p = path(&dir.join("m.db"), "d");
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        let old = p.with_extension("tmp1-0");
        let recent = p.with_extension("tmp2-0");
        for f in [&old, &recent] {
            std::fs::write(f, b"partial").unwrap();
        }
        let f = File::options().write(true).open(&old).unwrap();
        f.set_modified(std::time::SystemTime::now() - 2 * STALE_TMP).unwrap();
        write_atomic(&p, |e| e.u32(1)).unwrap();
        assert!(!old.exists() && recent.exists() && p.is_file());
        let mut d = open(&p).unwrap();
        assert!(d.u32() == Some(1) && d.finish());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn one_file_per_namespace_beside_the_database() {
        let p = path(Path::new("/x/memory.db"), "my/proj");
        assert_eq!(p, PathBuf::from("/x/memory.db-index/6d792f70726f6a.v2.idx"));
        assert_eq!(legacy(&p), PathBuf::from("/x/memory.db-index/6d792f70726f6a.idx"));
    }
}
