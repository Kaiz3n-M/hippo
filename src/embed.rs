//! Sentence embeddings on CPU with Model2Vec static models: a token lookup
//! and a mean, no transformer pass. About a millisecond per memory.

use anyhow::{Context, Result};
use model2vec_rs::model::StaticModel;
use rayon::prelude::*;
use std::path::{Path, PathBuf};

pub const DEFAULT_MODEL: &str = "minishlab/potion-base-8M";

pub trait Embedder: Send + Sync {
    /// Stable identifier stored next to each vector, so a model change
    /// triggers re-embedding instead of silently mixing spaces.
    fn id(&self) -> &str;
    /// L2-normalised vectors, one per input.
    fn embed(&self, texts: &[String]) -> Vec<Vec<f32>>;

    fn embed_one(&self, text: &str) -> Vec<f32> {
        self.embed(&[text.to_string()]).pop().unwrap_or_default()
    }
}

pub struct Model2Vec {
    id: String,
    model: StaticModel,
}

impl Model2Vec {
    /// `repo_or_path` is a Hugging Face repo id (downloaded once, then cached)
    /// or a local folder holding tokenizer.json, model.safetensors, config.json.
    pub fn load(repo_or_path: &str, cache: &Path) -> Result<Self> {
        let dir = resolve(repo_or_path, cache)?;
        let model = StaticModel::from_pretrained(&dir, None, Some(true), None)
            .with_context(|| format!("loading embedding model from {}", dir.display()))?;
        Ok(Self { id: repo_or_path.to_string(), model })
    }
}

impl Embedder for Model2Vec {
    fn id(&self) -> &str {
        &self.id
    }

    fn embed(&self, texts: &[String]) -> Vec<Vec<f32>> {
        self.model.encode(texts)
    }
}

pub const FILES: [&str; 3] = ["config.json", "tokenizer.json", "model.safetensors"];

/// One revision of a repo's `FILES`, each with its checksum.
pub struct Pin {
    pub repo: &'static str,
    pub revision: &'static str,
    pub sha256: [&'static str; 3],
}

/// Whether the user forbids downloads of models, by the variable that Hugging Face's own
/// tools go by. It counts for those from elsewhere too.
pub fn offline() -> bool {
    std::env::var("HF_HUB_OFFLINE")
        .is_ok_and(|v| ["1", "on", "yes", "true"].contains(&v.trim().to_ascii_lowercase().as_str()))
}

/// Whether a model is available without a download.
pub fn is_available(repo_or_path: &str, cache: &Path) -> bool {
    Path::new(repo_or_path).is_dir() || complete(&cache.join(repo_or_path.replace('/', "__")))
}

/// Whether `dir` has all of `FILES`, with weights as long as their own header
/// says: a file cut short (a crash, a full disk, a copy) would otherwise leave
/// hippo on keywords for good, since what is there is never downloaded again.
fn complete(dir: &Path) -> bool {
    FILES.iter().all(|f| dir.join(f).is_file()) && whole(&dir.join(FILES[2])).unwrap_or(false)
}

fn whole(weights: &Path) -> Option<bool> {
    use std::io::Read;
    let mut f = std::fs::File::open(weights).ok()?;
    let len = f.metadata().ok()?.len();
    let mut n = [0u8; 8];
    f.read_exact(&mut n).ok()?;
    let n = u64::from_le_bytes(n);
    if n > len {
        return Some(false);
    }
    let mut head = vec![0u8; n as usize];
    f.read_exact(&mut head).ok()?;
    let head: serde_json::Map<String, serde_json::Value> = serde_json::from_slice(&head).ok()?;
    let ends = head.values().filter_map(|t| t.get("data_offsets")?.get(1)?.as_u64());
    Some(8 + n + ends.max().unwrap_or(0) == len)
}

/// A local folder as is; otherwise a Hugging Face repo id, fetched once into
/// `cache`. Downloads trust the operating system's certificates, so they also
/// work behind TLS-inspecting corporate proxies.
pub fn resolve(repo_or_path: &str, cache: &Path) -> Result<PathBuf> {
    fetch(repo_or_path, cache, None)
}

/// `resolve`, taking `pin`'s revision of its repo and nothing else for it.
pub fn resolve_pinned(repo_or_path: &str, cache: &Path, pin: &Pin) -> Result<PathBuf> {
    fetch(repo_or_path, cache, Some(pin).filter(|p| p.repo == repo_or_path))
}

/// `name` or `owner/name`, as Hugging Face allows them: no path begins with a
/// dot, a slash, "~" or a drive letter and passes for one.
fn is_repo_id(s: &str) -> bool {
    let part = |p: &str| {
        !p.is_empty()
            && !p.starts_with(['.', '-'])
            && p.bytes().all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b))
    };
    s.split('/').count() <= 2 && s.split('/').all(part)
}

fn fetch(repo_or_path: &str, cache: &Path, pin: Option<&Pin>) -> Result<PathBuf> {
    let local = Path::new(repo_or_path);
    if local.is_dir() {
        return Ok(local.to_path_buf());
    }
    // What looks like a path is never asked for on the network.
    anyhow::ensure!(
        is_repo_id(repo_or_path) && !local.exists(),
        "there is no model folder {repo_or_path}: give a folder that holds {}, or a Hugging Face name such as \
         {DEFAULT_MODEL}",
        FILES.join(", ")
    );
    let dir = cache.join(repo_or_path.replace('/', "__"));
    if complete(&dir) {
        return Ok(dir);
    }
    anyhow::ensure!(!offline(), "model {repo_or_path} is not on disk, and HF_HUB_OFFLINE is set");
    if whole(&dir.join(FILES[2])) != Some(true) {
        let _ = std::fs::remove_file(dir.join(FILES[2]));
    }
    eprintln!("hippo-mem: downloading model {repo_or_path} (once) to {}", dir.display());
    let revision = pin.map_or("main", |p| p.revision);
    let from = format!("https://huggingface.co/{repo_or_path}/resolve/{revision}");
    let files: Vec<_> = FILES.iter().enumerate().map(|(i, f)| (*f, pin.map(|p| p.sha256[i]))).collect();
    download(&from, &dir, &files)?;
    Ok(dir)
}

/// The folder `dir` with all of `files` (name and checksum), each checked:
/// what somebody put there is taken only if it is the very file expected.
/// What is missing comes from `host`; None without one.
pub fn fetch_set(dir: &Path, files: &[(&str, &str)], host: Option<&str>) -> Result<Option<PathBuf>> {
    let missing: Vec<_> = files.iter().filter(|f| !dir.join(f.0).is_file()).collect();
    // Some 170 MB, at each start of a server: all files at once.
    files.par_iter().filter(|f| dir.join(f.0).is_file()).try_for_each(|(f, want)| {
        let got = sha256(&dir.join(f))?;
        anyhow::ensure!(got == *want, "{} is not the file expected (SHA-256 {got})", dir.join(f).display());
        Ok(())
    })?;
    if !missing.is_empty() {
        let Some(host) = host.filter(|_| !offline()) else { return Ok(None) };
        eprintln!("hippo-mem: downloading the encoders (once) to {}", dir.display());
        download(host, dir, &missing.iter().map(|f| (f.0, Some(f.1))).collect::<Vec<_>>())?;
    }
    Ok(Some(dir.to_path_buf()))
}

/// The first of `files` that is there and is not what its checksum says.
pub fn unexpected(dir: &Path, files: &[(&str, &str)]) -> Option<PathBuf> {
    let there = files.par_iter().map(|(f, want)| (dir.join(f), want)).filter(|(p, _)| p.is_file());
    there.find_first(|(p, want)| !sha256(p).is_ok_and(|got| got == **want)).map(|x| x.0)
}

/// Download `files` of the address `from` into `dir`, checking those that
/// come with a checksum. Several agents' servers start at once, and a session
/// can end long before a model is there: a file is written by one process at a
/// time (the others wait for it), and the next one goes on where it stopped.
fn download(from: &str, dir: &Path, files: &[(&str, Option<&str>)]) -> Result<()> {
    crate::private::create_dir_all(dir)?;
    let tls = ureq::tls::TlsConfig::builder().root_certs(ureq::tls::RootCerts::PlatformVerifier).build();
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .tls_config(tls)
        .timeout_connect(Some(STALL))
        .timeout_recv_response(Some(STALL))
        .build()
        .into();
    remove_dead_parts(dir);
    for (f, sha256) in files {
        let url = format!("{from}/{f}");
        one_file(&agent, &url, dir, f, *sha256).with_context(|| format!("downloading {url}"))?;
    }
    Ok(())
}

fn one_file(agent: &ureq::Agent, url: &str, dir: &Path, name: &str, sha: Option<&str>) -> Result<()> {
    use std::io::{Seek, SeekFrom};
    let (whole, part) = (dir.join(name), dir.join(format!("{name}.part")));
    let there = || -> Result<bool> {
        Ok(whole.is_file() && sha.map_or(Ok(true), |s| sha256(&whole).map(|got| got == s))?)
    };
    if there()? {
        return Ok(());
    }
    // Begun long ago: what the address holds may have changed since.
    let age = std::fs::metadata(&part).and_then(|m| m.modified()).ok().and_then(|t| t.elapsed().ok());
    let mut out =
        std::fs::OpenOptions::new().read(true).write(true).create(true).truncate(false).open(&part)?;
    // Held until this returns or the process ends, however it ends.
    if out.try_lock().is_err() {
        eprintln!("hippo-mem: another hippo is downloading {name}; waiting for it");
        out.lock()?;
    }
    if there()? {
        // Finished by another since the first look. An empty part is one that
        // was made here, after the other had given its own the name.
        if out.metadata()?.len() == 0 {
            let _ = std::fs::remove_file(&part);
        }
        return Ok(());
    }
    if age.is_some_and(|a| a > std::time::Duration::from_secs(7 * 86_400)) {
        out.set_len(0)?;
    }
    let mut have = out.metadata()?.len();
    let get = |from: u64| match from {
        0 => agent.get(url).call(),
        n => agent.get(url).header("range", format!("bytes={n}-")).call(),
    };
    let mut resp = match get(have) {
        // Nothing after what is there: it is all of it, or of something else.
        Err(ureq::Error::StatusCode(416)) => {
            have = 0;
            get(0)?
        }
        r => r?,
    };
    let goes_on = resp
        .headers()
        .get("content-range")
        .and_then(|v| v.to_str().ok())
        .is_some_and(|v| v.starts_with(&format!("bytes {have}-")));
    if have > 0 && resp.status().as_u16() == 206 && !goes_on {
        resp = get(0)?;
    }
    if !(resp.status().as_u16() == 206 && goes_on) {
        out.set_len(0)?;
    }
    out.seek(SeekFrom::End(0))?;
    copy(resp.into_body().into_with_config().limit(1 << 30).reader(), &mut out, STALL)?;
    if let Some(sha256) = sha {
        // Through the open file: Windows lets nobody else read a locked one.
        out.seek(SeekFrom::Start(0))?;
        let got = sha256_of(&mut out)?;
        if got != sha256 {
            out.set_len(0)?;
            anyhow::bail!("not the file expected (SHA-256 {got}, not {sha256})");
        }
    }
    std::fs::rename(&part, &whole)?;
    Ok(())
}

/// Versions up to 0.15.0 wrote `<name>.<pid>.part`, a new one in each process,
/// and left it when the process ended: those of processes that are gone go.
fn remove_dead_parts(dir: &Path) {
    let old = std::time::Duration::from_secs(86_400);
    for e in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        let name = e.file_name().to_string_lossy().into_owned();
        let pid = name.strip_suffix(".part").and_then(|n| n.rsplit_once('.')?.1.parse::<i32>().ok());
        let Some(pid) = pid.filter(|p| *p > 0) else { continue };
        let age = e.metadata().and_then(|m| m.modified()).ok().and_then(|t| t.elapsed().ok());
        if age.is_some_and(|a| a > old) || !alive(pid) {
            let _ = std::fs::remove_file(e.path());
        }
    }
}

/// Whether a process may still run; true where that cannot be told.
pub(crate) fn alive(pid: i32) -> bool {
    #[cfg(unix)]
    {
        unsafe extern "C" {
            fn kill(pid: i32, sig: i32) -> i32;
        }
        // SAFETY: signal 0 is never delivered: kill(2) only looks the process up.
        let found = unsafe { kill(pid, 0) } == 0;
        // Refused: it is there, and somebody else's.
        found || std::io::Error::last_os_error().kind() == std::io::ErrorKind::PermissionDenied
    }
    #[cfg(not(unix))]
    {
        let _ = pid;
        true
    }
}

/// How long a download may stand still before it is given up.
const STALL: std::time::Duration = std::time::Duration::from_secs(30);

/// `from` into `to`, unless nothing comes for `stall`: a connection that died
/// without a word would hold up `setup` and the CLI for good. The read cannot
/// be interrupted, so it is on a thread of its own, left behind when it hangs.
fn copy(
    mut from: impl std::io::Read + Send + 'static,
    to: &mut std::fs::File,
    stall: std::time::Duration,
) -> Result<()> {
    let (tx, pieces) = std::sync::mpsc::sync_channel::<std::io::Result<Vec<u8>>>(4);
    std::thread::spawn(move || {
        loop {
            let mut piece = vec![0u8; 1 << 16];
            let r = from.read(&mut piece).map(|n| {
                piece.truncate(n);
                piece
            });
            let last = r.as_ref().map_or(true, Vec::is_empty);
            if tx.send(r).is_err() || last {
                return;
            }
        }
    });
    loop {
        match pieces.recv_timeout(stall) {
            Ok(Ok(p)) if p.is_empty() => return Ok(()),
            Ok(p) => std::io::Write::write_all(to, &p?)?,
            Err(_) => anyhow::bail!("nothing came for {} s", stall.as_secs()),
        }
    }
}

/// The SHA-256 of a file, read a piece at a time.
fn sha256(file: &Path) -> Result<String> {
    sha256_of(&mut std::fs::File::open(file)?)
}

fn sha256_of(f: &mut std::fs::File) -> Result<String> {
    use sha2::{Digest, Sha256};
    let mut hash = Sha256::new();
    let mut piece = vec![0u8; 1 << 16];
    loop {
        match std::io::Read::read(f, &mut piece)? {
            0 => return Ok(hash.finalize().iter().map(|b| format!("{b:02x}")).collect()),
            n => hash.update(&piece[..n]),
        }
    }
}

pub fn dot(a: &[f32], b: &[f32]) -> f32 {
    a.iter().zip(b).map(|(x, y)| x * y).sum()
}

/// `dot` with sixteen running sums, which the compiler turns into SIMD:
/// several times faster, but rounded differently, by at most
/// `dot_error(len) · |a| · |b|` away from the exact product (and so from `dot`).
pub fn dot_fast(a: &[f32], b: &[f32]) -> f32 {
    let (ca, ra) = a.as_chunks::<16>();
    let (cb, rb) = b.as_chunks::<16>();
    let mut acc = [0.0f32; 16];
    for (x, y) in ca.iter().zip(cb) {
        for i in 0..16 {
            acc[i] += x[i] * y[i];
        }
    }
    acc.iter().sum::<f32>() + ra.iter().zip(rb).map(|(x, y)| x * y).sum::<f32>()
}

/// Every row of `a` times every row of `b` (`dim` floats a row), row-major,
/// `a.len() / dim` by `b.len() / dim`. Large products go through a matrix
/// multiplication (Accelerate on macOS), small ones through `dot_fast`.
/// Either way each value is the exact product summed in some order, so it
/// is within `dot_error(dim) · |a_i| · |b_j|` of it, as `dot_fast` is.
pub fn dots(a: &[f32], b: &[f32], dim: usize) -> Vec<f32> {
    let (ra, rb) = (a.len() / dim.max(1), b.len() / dim.max(1));
    if dim == 0 || ra == 0 || rb == 0 {
        return vec![0.0; ra * rb];
    }
    if ra * rb * dim >= 1 << 20
        && let Ok(v) = matmul(&a[..ra * dim], &b[..rb * dim], ra, rb, dim)
    {
        return v;
    }
    let mut out = Vec::with_capacity(ra * rb);
    for x in a.chunks_exact(dim) {
        out.extend(b.chunks_exact(dim).map(|y| dot_fast(x, y)));
    }
    out
}

fn matmul(a: &[f32], b: &[f32], ra: usize, rb: usize, dim: usize) -> candle_core::Result<Vec<f32>> {
    use candle_core::{Device, Tensor};
    let a = Tensor::from_slice(a, (ra, dim), &Device::Cpu)?;
    let b = Tensor::from_slice(b, (rb, dim), &Device::Cpu)?;
    a.matmul(&b.t()?)?.flatten_all()?.to_vec1::<f32>()
}

/// Bound on the relative rounding error of a float32 dot product of `len`
/// terms, summed in any order: `len · ε / (1 - len · ε)` (Higham), with
/// room to spare.
pub fn dot_error(len: usize) -> f32 {
    let u = f32::EPSILON;
    let g = (len as f32 + 2.0) * u;
    2.0 * g / (1.0 - g)
}

pub fn to_blob(v: &[f32]) -> Vec<u8> {
    v.iter().flat_map(|x| x.to_le_bytes()).collect()
}

pub fn from_blob(b: &[u8]) -> Vec<f32> {
    b.as_chunks::<4>().0.iter().map(|c| f32::from_le_bytes(*c)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::{Arc, Mutex};

    fn dir(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("hippo-embed-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn weights_cut_short_are_not_there() {
        let cache = dir("cut");
        let d = cache.join("a__b");
        std::fs::create_dir_all(&d).unwrap();
        let head = br#"{"__metadata__":{"x":"y"},"w":{"dtype":"F32","shape":[2],"data_offsets":[0,8]}}"#;
        let mut all = (head.len() as u64).to_le_bytes().to_vec();
        all.extend(head);
        all.extend([0u8; 8]);
        std::fs::write(d.join("config.json"), "{}").unwrap();
        std::fs::write(d.join("tokenizer.json"), "{}").unwrap();
        assert!(!is_available("a/b", &cache));
        std::fs::write(d.join("model.safetensors"), &all).unwrap();
        assert!(is_available("a/b", &cache));
        for cut in [0, 5, 40, all.len() - 1] {
            std::fs::write(d.join("model.safetensors"), &all[..cut]).unwrap();
            assert!(!is_available("a/b", &cache), "{cut}");
        }
        let _ = std::fs::remove_dir_all(&cache);
    }

    #[test]
    fn a_download_that_stands_still_is_given_up() {
        struct Hangs(u8);
        impl std::io::Read for Hangs {
            fn read(&mut self, b: &mut [u8]) -> std::io::Result<usize> {
                if self.0 == 0 {
                    std::thread::sleep(std::time::Duration::from_secs(60));
                }
                self.0 -= 1;
                b[0] = b'x';
                Ok(1)
            }
        }
        let d = dir("stall");
        let mut to = std::fs::File::create(d.join("f")).unwrap();
        let t = std::time::Instant::now();
        let r = copy(Hangs(3), &mut to, std::time::Duration::from_millis(200));
        assert!(r.unwrap_err().to_string().contains("nothing came"));
        assert!(t.elapsed() < std::time::Duration::from_secs(20));
        copy(&b", whole"[..], &mut to, std::time::Duration::from_secs(20)).unwrap();
        assert_eq!(std::fs::read_to_string(d.join("f")).unwrap(), "xxx, whole");
        let _ = std::fs::remove_dir_all(&d);
    }

    /// A host with one file that can end a connection early; what it was asked.
    fn host(body: &'static [u8], cut: Vec<usize>) -> (String, Arc<Mutex<Vec<String>>>) {
        use std::io::{Read, Write};
        let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let at = format!("http://{}", l.local_addr().unwrap());
        let asked = Arc::new(Mutex::new(Vec::new()));
        let log = asked.clone();
        std::thread::spawn(move || {
            let mut cut = cut.into_iter();
            for c in l.incoming() {
                let (mut c, mut req) = (c.unwrap(), Vec::new());
                while !req.ends_with(b"\r\n\r\n") {
                    let mut b = [0u8; 1];
                    if c.read(&mut b).unwrap_or(0) == 0 {
                        break;
                    }
                    req.push(b[0]);
                }
                let req = String::from_utf8_lossy(&req).to_lowercase();
                let range = req.lines().find_map(|l| l.strip_prefix("range: bytes=")).map(str::to_string);
                log.lock().unwrap().push(range.clone().unwrap_or_default());
                let from: usize = range.map_or(0, |r| r.trim_end_matches('-').parse().unwrap());
                let head = match from {
                    0 => "200 OK\r\n".to_string(),
                    n if n >= body.len() => "416 Range Not Satisfiable\r\n".to_string(),
                    n => format!(
                        "206 Partial Content\r\nContent-Range: bytes {n}-{}/{}\r\n",
                        body.len() - 1,
                        body.len()
                    ),
                };
                let rest = body.get(from..).unwrap_or_default();
                let sent = &rest[..cut.next().unwrap_or(rest.len()).min(rest.len())];
                let _ =
                    write!(c, "HTTP/1.1 {head}Content-Length: {}\r\nConnection: close\r\n\r\n", rest.len());
                let _ = c.write_all(sent);
            }
        });
        (at, asked)
    }

    const BODY: &[u8] = b"the weights of a model, all of them";
    const BODY_SHA: &str = "7871d5476d54749d68c2627a3d1532fcb00ed1c9d0e425a7ebce46b2811136e9";

    fn names(d: &Path) -> Vec<String> {
        let mut v: Vec<String> = std::fs::read_dir(d)
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        v.sort();
        v
    }

    #[test]
    fn a_download_cut_short_goes_on_where_it_stopped() {
        let d = dir("resume");
        let (at, asked) = host(BODY, vec![10, 5]);
        let get = || download(&at, &d, &[("m", Some(BODY_SHA))]);
        assert!(get().is_err() && get().is_err());
        assert_eq!((names(&d), std::fs::read(d.join("m.part")).unwrap().len()), (vec!["m.part".into()], 15));
        get().unwrap();
        assert_eq!(*asked.lock().unwrap(), ["", "10-", "15-"]);
        assert_eq!((names(&d), std::fs::read(d.join("m")).unwrap()), (vec!["m".into()], BODY.to_vec()));
        // There already: nobody is asked.
        get().unwrap();
        assert_eq!(asked.lock().unwrap().len(), 3);
        // What was begun is not the file: started over, and never taken as it is.
        std::fs::remove_file(d.join("m")).unwrap();
        std::fs::write(d.join("m.part"), "something else").unwrap();
        assert!(get().unwrap_err().to_string().contains("downloading"));
        assert!(!d.join("m").exists());
        get().unwrap();
        std::fs::remove_file(d.join("m")).unwrap();
        std::fs::write(d.join("m.part"), vec![b'x'; 99]).unwrap();
        get().unwrap();
        assert_eq!(std::fs::read(d.join("m")).unwrap(), BODY);
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn servers_that_start_together_download_once() {
        let d = dir("together");
        let (at, asked) = host(BODY, vec![]);
        std::thread::scope(|s| {
            for _ in 0..8 {
                s.spawn(|| download(&at, &d, &[("m", None)]).unwrap());
            }
        });
        assert_eq!((names(&d), asked.lock().unwrap().len()), (vec!["m".into()], 1));
        let _ = std::fs::remove_dir_all(&d);
    }

    #[cfg(unix)]
    #[test]
    fn parts_of_processes_that_are_gone_are_removed() {
        let d = dir("parts");
        let mut gone = std::process::Command::new("true").spawn().unwrap();
        gone.wait().unwrap();
        let mine = format!("m.{}.part", std::process::id());
        for n in [&format!("m.{}.part", gone.id()), &mine, "m.part", "m"] {
            std::fs::write(d.join(n), "x").unwrap();
        }
        remove_dead_parts(&d);
        assert_eq!(names(&d).len(), 3);
        assert!(d.join(&mine).exists() && d.join("m.part").exists());
        let _ = std::fs::remove_dir_all(&d);
    }
}
