//! Sentence embeddings on CPU with Model2Vec static models: a token lookup
//! and a mean, no transformer pass. About a millisecond per memory.

use anyhow::{Context, Result};
use model2vec_rs::model::StaticModel;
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

/// Whether a model is available without a download.
pub fn is_available(repo_or_path: &str, cache: &Path) -> bool {
    Path::new(repo_or_path).is_dir()
        || FILES.iter().all(|f| cache.join(repo_or_path.replace('/', "__")).join(f).is_file())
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

fn fetch(repo_or_path: &str, cache: &Path, pin: Option<&Pin>) -> Result<PathBuf> {
    let local = Path::new(repo_or_path);
    if local.is_dir() {
        return Ok(local.to_path_buf());
    }
    let dir = cache.join(repo_or_path.replace('/', "__"));
    if FILES.iter().all(|f| dir.join(f).is_file()) {
        return Ok(dir);
    }
    eprintln!("hippo: downloading model {repo_or_path} (once) to {}", dir.display());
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
    for (f, want) in files.iter().filter(|f| dir.join(f.0).is_file()) {
        let got = sha256(&dir.join(f))?;
        anyhow::ensure!(got == *want, "{} is not the file expected (SHA-256 {got})", dir.join(f).display());
    }
    if !missing.is_empty() {
        let Some(host) = host else { return Ok(None) };
        eprintln!("hippo: downloading the encoders (once) to {}", dir.display());
        download(host, dir, &missing.iter().map(|f| (f.0, Some(f.1))).collect::<Vec<_>>())?;
    }
    Ok(Some(dir.to_path_buf()))
}

/// Download `files` of the address `from` into `dir`, checking those that
/// come with a checksum.
fn download(from: &str, dir: &Path, files: &[(&str, Option<&str>)]) -> Result<()> {
    crate::private::create_dir_all(dir)?;
    let tls = ureq::tls::TlsConfig::builder().root_certs(ureq::tls::RootCerts::PlatformVerifier).build();
    let agent: ureq::Agent = ureq::Agent::config_builder().tls_config(tls).build().into();
    // Several agents' servers may start at once after an update: each process
    // writes a file of its own, and what one left behind long ago goes.
    let mine = format!(".{}.part", std::process::id());
    let old = std::time::Duration::from_secs(3600);
    for e in std::fs::read_dir(dir)?.flatten() {
        let age = e.metadata().and_then(|m| m.modified()).ok().and_then(|t| t.elapsed().ok());
        if e.file_name().to_string_lossy().ends_with(".part") && age.is_some_and(|a| a > old) {
            let _ = std::fs::remove_file(e.path());
        }
    }
    for (f, sha256) in files {
        let url = format!("{from}/{f}");
        let mut resp = agent.get(&url).call().map_err(|e| anyhow::anyhow!("GET {url}: {e}"))?;
        let part = dir.join(format!("{f}{mine}"));
        let mut out = std::fs::File::create(&part)?;
        std::io::copy(&mut resp.body_mut().with_config().limit(1 << 30).reader(), &mut out)
            .with_context(|| format!("downloading {url}"))?;
        drop(out);
        if let Some(sha256) = sha256 {
            check(&part, sha256).with_context(|| format!("downloading {url}"))?;
        }
        std::fs::rename(&part, dir.join(f))?;
    }
    Ok(())
}

/// The SHA-256 of a file, read a piece at a time.
fn sha256(file: &Path) -> Result<String> {
    use sha2::{Digest, Sha256};
    let mut hash = Sha256::new();
    let mut f = std::fs::File::open(file)?;
    let mut piece = vec![0u8; 1 << 16];
    loop {
        match std::io::Read::read(&mut f, &mut piece)? {
            0 => return Ok(hash.finalize().iter().map(|b| format!("{b:02x}")).collect()),
            n => hash.update(&piece[..n]),
        }
    }
}

/// Refuse (and delete) a file that is not the one expected.
pub(crate) fn check(file: &Path, sha256: &str) -> Result<()> {
    let got = self::sha256(file)?;
    if got != sha256 {
        let _ = std::fs::remove_file(file);
        anyhow::bail!("not the file expected (SHA-256 {got}, not {sha256})");
    }
    Ok(())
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
