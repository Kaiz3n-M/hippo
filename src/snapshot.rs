//! Byte encoding for index snapshots: a namespace's search index saved next
//! to the database, so a short-lived process (a hook) can load a large
//! namespace without tokenising every memory again. Little-endian, with
//! lengths up front; any mismatch or truncation reads as "no snapshot".

use std::fs::File;
use std::io::{self, BufReader, BufWriter, Read, Write};
use std::path::{Path, PathBuf};

pub const MAGIC: &[u8; 8] = b"HIPPOIX1";

/// Where `ns`'s snapshot lives for the database at `db`: a folder beside it,
/// one file per namespace (its name hex-encoded, so any namespace is a valid
/// file name).
pub fn path(db: &Path, ns: &str) -> PathBuf {
    let mut dir = db.as_os_str().to_owned();
    dir.push("-index");
    let hex: String = ns.bytes().map(|b| format!("{b:02x}")).collect();
    PathBuf::from(dir).join(format!("{hex}.idx"))
}

/// Write `path` atomically through `fill`: readers see the old file or the
/// new one, never half of either.
pub fn write_atomic(
    path: &Path,
    fill: impl FnOnce(&mut Enc<BufWriter<File>>) -> io::Result<()>,
) -> io::Result<()> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let tmp = path.with_extension(format!("tmp{}", std::process::id()));
    let res = File::create(&tmp).and_then(|f| {
        let mut e = Enc(BufWriter::with_capacity(1 << 20, f));
        fill(&mut e)?;
        e.0.into_inner().map_err(io::IntoInnerError::into_error)?.sync_all()
    });
    match res.and_then(|()| std::fs::rename(&tmp, path)) {
        Ok(()) => Ok(()),
        Err(e) => {
            let _ = std::fs::remove_file(&tmp);
            Err(e)
        }
    }
}

pub fn open(path: &Path) -> io::Result<Dec<BufReader<File>>> {
    Ok(Dec(BufReader::with_capacity(1 << 20, File::open(path)?)))
}

pub struct Enc<W: Write>(pub W);

impl<W: Write> Enc<W> {
    pub fn raw(&mut self, b: &[u8]) -> io::Result<()> {
        self.0.write_all(b)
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
pub struct Dec<R: Read>(pub R);

/// Longest string or array accepted, so a corrupt length cannot ask for
/// all of memory.
const MAX_LEN: usize = 1 << 34;

impl<R: Read> Dec<R> {
    pub fn bytes<const N: usize>(&mut self) -> Option<[u8; N]> {
        let mut b = [0u8; N];
        self.0.read_exact(&mut b).ok()?;
        Some(b)
    }
    pub fn at_end(&mut self) -> bool {
        matches!(self.0.read(&mut [0u8; 1]), Ok(0))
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
        (&mut self.0).take(n as u64).read_to_end(&mut b).ok()?;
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
        let mut e = Enc(Vec::new());
        e.u32(7).unwrap();
        e.str("héllo").unwrap();
        e.f32s([1.5, -2.0].into_iter()).unwrap();
        e.u32s([3u32, 4].into_iter()).unwrap();
        e.i64(-9).unwrap();
        let mut d = Dec(&e.0[..]);
        assert_eq!(d.u32(), Some(7));
        assert_eq!(d.string().as_deref(), Some("héllo"));
        assert_eq!(d.f32s(), Some(vec![1.5, -2.0]));
        assert_eq!(d.u32s(), Some(vec![3, 4]));
        assert_eq!(d.i64(), Some(-9));
        assert!(d.at_end());
        let mut d = Dec(&e.0[..e.0.len() - 1]);
        d.u32();
        d.string();
        d.f32s();
        d.u32s();
        assert_eq!(d.i64(), None);
    }

    #[test]
    fn one_file_per_namespace_beside_the_database() {
        let p = path(Path::new("/x/memory.db"), "my/proj");
        assert_eq!(p, PathBuf::from("/x/memory.db-index/6d792f70726f6a.idx"));
    }
}
