//! A sentence encoder on CPU, for one thing only: which memories are closest
//! to what an agent asked, when `recall` shows more than what matches (see
//! `Engine::recall_asked`). `gte-small` is a 12-layer BERT whose vector is the
//! mean over its tokens; it runs on the reranker's encoder (`rerank`). It
//! never decides what matches, and hooks don't load it.
//!
//! Each memory's vector is in its row (`enc`, one byte per number), with a tag
//! for the model and the form of the text (`enc_model`). It is made in the
//! background right after the server saves a memory, and for those saved by a
//! process without the model or by an older hippo (`fill`). A trigger in the database
//! deletes it when the memory's text, key or tags change, whoever changes
//! them, so a vector never outlives what it was made of. Until every memory
//! in scope has one, `recall` orders the close ones as it does without the
//! model.

use crate::embed::{self, Pin};
use crate::playbook;
use crate::rerank::{Config, Encoder, Seqs, WordTable, clip};
use crate::secrets;
use anyhow::{Context, Result, anyhow, ensure};
use candle_core::safetensors::MmapedSafetensors;
use candle_core::{DType, Device};
use candle_nn::VarBuilder;
use rusqlite::{Connection, params};
use std::collections::HashMap;
use std::path::Path;
use tokenizers::{Tokenizer, TruncationParams};

pub const DEFAULT_ENCODER: &str = "thenlper/gte-small";

/// The files of `DEFAULT_ENCODER`, as downloaded: one revision, checked.
pub const PIN: Pin = Pin {
    repo: DEFAULT_ENCODER,
    revision: "17e1f347d17fe144873b1201da91788898c639cd",
    sha256: [
        "00273cdfb3e05c7304d180270bdef8adae45023e7bdfc396338bdd815943dc59",
        "da0e79933b9ed51798a3ae27893d3c5fa4a201126cef75586296df9b4d2c62a0",
        "9a1eb90bbac323ea08aa5629b624fe6ae75db121b904799c2266a1e2c2de22d2",
    ],
};

/// The form of the text that is encoded (`text_of`); a new one gets a new
/// number, and every vector is made again.
const FORM: &str = "k1";

/// Below this cosine between a question and the closest memory, by
/// `DEFAULT_ENCODER`, nothing stored is about it. Picked on development data
/// (eval/quiet): it lost 1 in 90 replies that held the answer in small stores,
/// fewer in large ones, and silenced half and a fifth of the off-topic ones.
const FAR: f32 = 0.79;

/// Texts per forward pass.
const BATCH: usize = 32;

/// What makes sentence vectors (`Sentences`; tests have their own).
pub trait Encode: Send + Sync {
    /// What marks a stored vector as this model's, of the text it reads now.
    fn tag(&self) -> &str;
    /// One vector of length 1 per text.
    fn encode(&self, texts: &[&str]) -> Result<Vec<Vec<f32>>>;
    /// The similarity below which a memory is not even close. Every model has
    /// its own scale; none where it isn't known.
    fn far(&self) -> f32 {
        f32::NEG_INFINITY
    }
}

pub struct Sentences {
    tag: String,
    far: f32,
    bert: Encoder,
    tokenizer: Tokenizer,
    device: Device,
}

impl Sentences {
    /// `repo_or_path`: `DEFAULT_ENCODER`, or a local folder (or repo) with a
    /// BERT whose sentence vector is the mean over its tokens.
    pub fn load(repo_or_path: &str, cache: &Path) -> Result<Self> {
        let dir = embed::resolve_pinned(repo_or_path, cache, &PIN)?;
        let device = Device::Cpu;
        let config: Config = serde_json::from_str(&std::fs::read_to_string(dir.join("config.json"))?)
            .context("sentence encoder config.json")?;
        ensure!(
            config.hidden_act == "gelu",
            "sentence encoder: unsupported activation {}",
            config.hidden_act
        );
        let mut tokenizer = Tokenizer::from_file(dir.join("tokenizer.json")).map_err(|e| anyhow!("{e}"))?;
        tokenizer.with_padding(None);
        tokenizer
            .with_truncation(Some(TruncationParams { max_length: 128, ..Default::default() }))
            .map_err(|e| anyhow!("{e}"))?;
        let file = dir.join("model.safetensors");
        // SAFETY: the file is only read, and is not modified while mapped.
        let (vb, st) = unsafe {
            (
                VarBuilder::from_mmaped_safetensors(&[&file], DType::F32, &device)?,
                MmapedSafetensors::new(&file)?,
            )
        };
        let word = WordTable {
            st,
            name: "embeddings.word_embeddings.weight".into(),
            vocab: config.vocab_size,
            hidden: config.hidden_size,
        };
        let bert = Encoder::load(vb, &config, word)?;
        let far = if repo_or_path == DEFAULT_ENCODER { FAR } else { f32::NEG_INFINITY };
        Ok(Self { tag: format!("{repo_or_path}+{FORM}"), far, bert, tokenizer, device })
    }
}

impl Encode for Sentences {
    fn tag(&self) -> &str {
        &self.tag
    }

    fn far(&self) -> f32 {
        self.far
    }

    fn encode(&self, texts: &[&str]) -> Result<Vec<Vec<f32>>> {
        let mut out = Vec::with_capacity(texts.len());
        for chunk in texts.chunks(BATCH) {
            let chunk: Vec<&str> = chunk.iter().map(|t| clip(t)).collect();
            let enc = self.tokenizer.encode_batch(chunk, true).map_err(|e| anyhow!("{e}"))?;
            let lens: Vec<usize> = enc.iter().map(|e| e.len()).collect();
            let ids: Vec<u32> = enc.iter().flat_map(|e| e.get_ids().iter().copied()).collect();
            let seqs = Seqs::new(lens, self.bert.heads, self.bert.hidden);
            let h = self.bert.hidden;
            let states = self.bert.forward(&ids, &vec![0; ids.len()], &seqs, false, &self.device)?;
            let states = states.flatten_all()?.to_vec1::<f32>()?;
            for (&n, &from) in seqs.lens.iter().zip(&seqs.starts) {
                let mut v = vec![0f32; h];
                for row in states[from * h..(from + n) * h].chunks_exact(h) {
                    for (a, b) in v.iter_mut().zip(row) {
                        *a += b;
                    }
                }
                let norm = v.iter().map(|x| x * x).sum::<f32>().sqrt().max(f32::MIN_POSITIVE);
                v.iter_mut().for_each(|x| *x /= norm);
                out.push(v);
            }
        }
        Ok(out)
    }
}

/// The text of a memory that is encoded: its key's words, which say what (or
/// whose) fact it is when the text does not, then the text. Without the
/// secrets an older hippo stored: a vector must not hold one either.
fn text_of(text: &str, key: Option<&str>, tags: &[String]) -> String {
    let c = secrets::redact_memory(text, key, tags);
    match c.key {
        Some(k) => format!("{}: {}", k.replace(['.', '_', '-', ':', '/'], " "), c.text),
        None => c.text,
    }
}

/// One byte per number, the largest at 127. The length is not kept: vectors
/// are only compared by angle.
fn to_bytes(v: &[f32]) -> Vec<u8> {
    let most = v.iter().fold(0f32, |m, x| m.max(x.abs())).max(f32::MIN_POSITIVE);
    v.iter().map(|x| (x / most * 127.0).round() as i8 as u8).collect()
}

/// The vector columns, for databases of hippo 0.12 and earlier, and what
/// deletes a vector when its text changes. The trigger is in the database, so
/// an older hippo that masks a secret or edits a memory runs it too.
pub const SCHEMA: &str = "
ALTER TABLE memories ADD COLUMN enc BLOB;
ALTER TABLE memories ADD COLUMN enc_model TEXT;
CREATE TRIGGER IF NOT EXISTS memories_enc_update
AFTER UPDATE OF text, key, tags ON memories
WHEN OLD.enc IS NOT NULL
    AND (NEW.text IS NOT OLD.text OR NEW.key IS NOT OLD.key OR NEW.tags IS NOT OLD.tags) BEGIN
    UPDATE memories SET enc = NULL, enc_model = NULL WHERE id = NEW.id;
END;
";

/// A memory without a vector: id, text, key, tags as stored.
pub type Bare = (i64, String, Option<String>, String);

/// Up to `n` live notes with an id below `before` that have no vector of
/// `tag`, newest first (playbooks are not among the close ones).
fn bare(c: &Connection, tag: &str, before: i64, n: usize) -> Result<Vec<Bare>> {
    let mut s = c.prepare_cached(&format!(
        "SELECT id, text, key, tags FROM memories
         WHERE id < ?1 AND superseded_by IS NULL AND enc_model IS NOT ?2 AND NOT {}
         ORDER BY id DESC LIMIT ?3",
        playbook::SQL
    ))?;
    let rows =
        s.query_map(params![before, tag, n as i64], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)))?;
    Ok(rows.collect::<rusqlite::Result<_>>()?)
}

/// Encode `rows` and store their vectors, each only if its row still says
/// what was encoded: it may have been edited, masked or forgotten meanwhile.
pub fn store(c: &Connection, model: &dyn Encode, rows: &[Bare]) -> Result<()> {
    if rows.is_empty() {
        return Ok(());
    }
    let texts: Vec<String> = rows
        .iter()
        .map(|(_, text, key, tags)| {
            let tags: Vec<String> = tags.split(',').filter(|t| !t.is_empty()).map(str::to_string).collect();
            text_of(text, key.as_deref(), &tags)
        })
        .collect();
    let vecs = model.encode(&texts.iter().map(String::as_str).collect::<Vec<_>>())?;
    let kind = rusqlite::TransactionBehavior::Immediate;
    let tx = c.is_autocommit().then(|| rusqlite::Transaction::new_unchecked(c, kind)).transpose()?;
    {
        let mut s = c.prepare_cached(
            "UPDATE memories SET enc = ?1, enc_model = ?2
             WHERE id = ?3 AND text = ?4 AND key IS ?5 AND tags = ?6",
        )?;
        for ((id, text, key, tags), v) in rows.iter().zip(vecs) {
            s.execute(params![to_bytes(&v), model.tag(), id, text, key, tags])?;
        }
    }
    tx.map_or(Ok(()), |tx| tx.commit())?;
    Ok(())
}

/// Give every live note that lacks one its vector, newest first, on a
/// connection of its own: a batch is encoded with no lock held, written in a
/// moment, and followed by a rest as long as it took, so that hooks, recalls
/// and whatever else runs here get their turn. Returns how many it did.
pub fn fill(db: &Path, model: &dyn Encode) -> Result<usize> {
    const AT_ONCE: usize = 16;
    let c = Connection::open(db)?;
    c.busy_timeout(std::time::Duration::from_secs(5))?;
    c.execute_batch("PRAGMA secure_delete = ON; PRAGMA synchronous = NORMAL")?;
    let (mut before, mut n) = (i64::MAX, 0);
    loop {
        let t = std::time::Instant::now();
        let rows = bare(&c, model.tag(), before, AT_ONCE)?;
        let Some(last) = rows.last() else { return Ok(n) };
        before = last.0;
        store(&c, model, &rows)?;
        n += rows.len();
        std::thread::sleep(t.elapsed());
    }
}

/// The vectors of a namespace's memories, as read from the database.
#[derive(Default)]
pub struct Vectors {
    dim: usize,
    /// Memory id -> (its row's `rev`, position in `data`).
    at: HashMap<i64, (i64, usize)>,
    data: Vec<i8>,
    /// One over the length of each vector.
    scale: Vec<f32>,
}

impl Vectors {
    /// Whether it holds memory `id` as of `rev`.
    pub fn has(&self, id: i64, rev: i64) -> bool {
        self.at.get(&id).is_some_and(|x| x.0 == rev)
    }

    /// Read what is stored for `ids` (id, rev) of `ns`. One without a vector
    /// of `tag` stays out.
    pub fn read(&mut self, c: &Connection, ns: &str, tag: &str, ids: &[(i64, i64)]) -> Result<()> {
        if ids.len() > 64 {
            let want: HashMap<i64, i64> = ids.iter().copied().collect();
            let mut s = c.prepare_cached(
                "SELECT id, enc FROM memories WHERE namespace = ?1 AND superseded_by IS NULL AND enc_model = ?2",
            )?;
            let mut rows = s.query(params![ns, tag])?;
            while let Some(r) = rows.next()? {
                if let Some(rev) = want.get(&r.get(0)?) {
                    self.put(r.get(0)?, *rev, &r.get::<_, Vec<u8>>(1)?);
                }
            }
            return Ok(());
        }
        let mut s = c.prepare_cached("SELECT enc FROM memories WHERE id = ?1 AND enc_model = ?2")?;
        for &(id, rev) in ids {
            let mut rows = s.query(params![id, tag])?;
            if let Some(r) = rows.next()? {
                self.put(id, rev, &r.get::<_, Vec<u8>>(0)?);
            }
        }
        Ok(())
    }

    fn put(&mut self, id: i64, rev: i64, v: &[u8]) {
        if self.dim == 0 {
            self.dim = v.len();
        }
        if v.is_empty() || v.len() != self.dim {
            return;
        }
        let v: Vec<i8> = v.iter().map(|&b| b as i8).collect();
        let norm = v.iter().map(|&x| f32::from(x) * f32::from(x)).sum::<f32>().sqrt();
        let scale = 1.0 / norm.max(1.0);
        match self.at.get_mut(&id) {
            Some(x) => {
                x.0 = rev;
                self.data[x.1 * self.dim..(x.1 + 1) * self.dim].copy_from_slice(&v);
                self.scale[x.1] = scale;
            }
            None => {
                self.at.insert(id, (rev, self.scale.len()));
                self.data.extend_from_slice(&v);
                self.scale.push(scale);
            }
        }
    }

    /// How many vectors it holds, those of memories long gone too.
    pub fn len(&self) -> usize {
        self.at.len()
    }

    /// Cosine of memory `id` and `q`, a vector of length 1.
    pub fn cosine(&self, id: i64, q: &[f32]) -> Option<f32> {
        let i = self.at.get(&id)?.1;
        let v = &self.data[i * self.dim..(i + 1) * self.dim];
        if q.len() != self.dim {
            return None;
        }
        // Sixteen running sums, which the compiler turns into SIMD.
        let ((cq, rq), (cv, rv)) = (q.as_chunks::<16>(), v.as_chunks::<16>());
        let mut acc = [0f32; 16];
        for (x, y) in cq.iter().zip(cv) {
            for k in 0..16 {
                acc[k] += x[k] * f32::from(y[k]);
            }
        }
        let rest: f32 = rq.iter().zip(rv).map(|(x, y)| x * f32::from(*y)).sum();
        Some((acc.iter().sum::<f32>() + rest) * self.scale[i])
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::engine::{Engine, NewMemory};
    use crate::mcp;
    use std::sync::{Arc, Mutex};

    /// Vectors by shared words, with a list of what was encoded.
    pub struct Fake {
        pub tag: String,
        pub seen: Mutex<Vec<String>>,
        /// The place of each word.
        words: Mutex<Vec<String>>,
    }

    impl Fake {
        pub fn new(tag: &str) -> Arc<Self> {
            Arc::new(Self { tag: tag.into(), seen: Mutex::default(), words: Mutex::default() })
        }
    }

    impl Encode for Fake {
        fn tag(&self) -> &str {
            &self.tag
        }

        fn far(&self) -> f32 {
            if self.tag == "with a floor" { 0.3 } else { f32::NEG_INFINITY }
        }

        fn encode(&self, texts: &[&str]) -> Result<Vec<Vec<f32>>> {
            self.seen.lock().unwrap().extend(texts.iter().map(|t| t.to_string()));
            let mut words = self.words.lock().unwrap();
            Ok(texts
                .iter()
                .map(|t| {
                    let mut v = vec![0f32; 512];
                    for w in crate::text::terms(t) {
                        let at = words.iter().position(|x| *x == w).unwrap_or_else(|| {
                            words.push(w);
                            words.len() - 1
                        });
                        v[at] += 1.0;
                    }
                    let n = v.iter().map(|x| x * x).sum::<f32>().sqrt().max(1e-6);
                    v.iter().map(|x| x / n).collect()
                })
                .collect())
        }
    }

    struct Dir(std::path::PathBuf);
    impl Drop for Dir {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }
    fn dir(name: &str) -> Dir {
        let d = std::env::temp_dir().join(format!("hippo-sentence-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        Dir(d)
    }

    fn vector(e: &Engine, id: i64) -> Option<Vec<u8>> {
        e.conn().query_row("SELECT enc FROM memories WHERE id = ?1", [id], |r| r.get(0)).unwrap()
    }

    fn lacking(e: &Engine) -> i64 {
        e.conn()
            .query_row("SELECT count(*) FROM memories WHERE superseded_by IS NULL AND enc IS NULL", [], |r| {
                r.get(0)
            })
            .unwrap()
    }

    /// The ids of the close memories, best first (nothing matches).
    fn close(e: &mut Engine, q: &str) -> Vec<i64> {
        e.params.tau_lex = 99.0;
        let (hits, close) = e.recall_asked(&["p"], q, 20, false).unwrap();
        assert!(hits.is_empty());
        close.iter().map(|h| h.memory.id).collect()
    }

    #[test]
    fn a_vector_lives_and_dies_with_its_text() {
        let d = dir("life");
        let db = d.0.join("t.db");
        let mut e = Engine::open(&db, None).unwrap();
        let fake = Fake::new("fake");
        let (tx, woken) = std::sync::mpsc::channel();
        e.set_encoder(fake.clone(), Some(tx));
        let a = e.remember("p", "Deploys run on Fly.io", Some("deploy.target"), &[], None).unwrap().id;
        let b = e.remember("p", "The office is in Turin", None, &["place".into()], None).unwrap().id;
        // A save only asks for its vector, which is made with the key's words.
        assert!(woken.try_recv().is_ok() && woken.try_recv().is_ok() && vector(&e, a).is_none());
        assert_eq!(fill(&db, fake.as_ref()).unwrap(), 2);
        assert!(fake.seen.lock().unwrap().iter().any(|t| t == "deploy target: Deploys run on Fly.io"));
        assert_eq!(vector(&e, a).unwrap().len(), 512);
        assert_eq!(close(&mut e, "target of the deploy")[0], a);

        // Whoever changes text, key or tags, an older hippo too, deletes it;
        // a change that is none, or of something else, does not.
        let other = Connection::open(&db).unwrap();
        for (sql, kept) in [
            ("UPDATE memories SET text = text, created_at = 5", true),
            ("UPDATE memories SET cues = 'where'", true),
            ("UPDATE memories SET text = 'The office moved to Milan' WHERE id = 2", false),
            ("UPDATE memories SET key = 'office.city' WHERE id = 2", false),
            ("UPDATE memories SET tags = 'x' WHERE id = 2", false),
        ] {
            other.execute(sql, []).unwrap();
            assert_eq!(vector(&e, b).is_some(), kept, "{sql}");
            // The next recall makes the one that is missing.
            fake.seen.lock().unwrap().clear();
            close(&mut e, "office city");
            assert!(vector(&e, b).is_some());
            assert_eq!(fake.seen.lock().unwrap().len(), if kept { 1 } else { 2 }, "{sql}");
        }
        assert_eq!(close(&mut e, "office city Milan")[0], b);

        // Replaced by key: the old one is not close any more. Forgotten: gone
        // with its row, and with everything it replaced.
        let c = e.remember("p", "Deploys run on Render", Some("deploy.target"), &[], None).unwrap().id;
        assert_eq!(close(&mut e, "target of the deploy"), [c, b]);
        let old = vector(&e, a).unwrap();
        e.forget(c).unwrap();
        assert_eq!(close(&mut e, "target of the deploy"), [b]);
        drop((other, e));
        let file = std::fs::read(&db).unwrap();
        assert!(!file.windows(old.len()).any(|w| w == old), "the vector is still in the file");
    }

    #[test]
    fn no_vector_holds_a_secret() {
        let d = dir("secret");
        let db = d.0.join("t.db");
        let tok = format!("ghp_{}", "aB3dE5fG7hJ9kL1mN3pQ5rS7tU9vW1xYz2A4");
        let mut e = Engine::open(&db, None).unwrap();
        let fake = Fake::new("fake");
        e.set_encoder(fake.clone(), None);
        let id = e.remember("p", &format!("The bot logs in with {tok}"), None, &[], None).unwrap().id;
        // One stored before redaction existed, in text, key and tags.
        let sql = "UPDATE memories SET text = 'The bot logs in with ' || ?1, key = 'bot.' || ?1, tags = ?1";
        e.conn().execute(sql, [&tok]).unwrap();
        assert_eq!(vector(&e, id), None);
        fill(&db, fake.as_ref()).unwrap();
        let before = vector(&e, id).unwrap();
        assert!(fake.seen.lock().unwrap().iter().all(|t| !t.contains("aB3d")), "{:?}", fake.seen);
        // Masking it (`hippo scan --apply`) deletes the vector all the same.
        let clean = secrets::redact_memory(&format!("The bot logs in with {tok}"), None, &[]);
        e.rewrite(&[(id, clean)]).unwrap();
        assert_eq!(vector(&e, id), None);
        drop(e);
        let file = std::fs::read(&db).unwrap();
        assert!(!file.windows(before.len()).any(|w| w == before));
    }

    #[test]
    fn an_old_database_is_filled_behind_the_scenes() {
        let d = dir("old");
        let db = d.0.join("t.db");
        let texts: Vec<String> = (0..60).map(|i| format!("Note {i} says word{i} and zebra")).collect();
        let mut e = Engine::open(&db, None).unwrap();
        let new = |text| NewMemory {
            ns: "p",
            text,
            key: None,
            tags: &[],
            replaces: None,
            created_at: None,
            expiry: Default::default(),
        };
        e.remember_many(&texts.iter().map(|t| new(t.as_str())).collect::<Vec<_>>()).unwrap();
        let book = "Playbook: Release\nWhen: releasing\n1. Tag it\n2. Push it";
        e.remember("p", book, Some("playbook.release"), &[], None).unwrap();
        // As hippo 0.12 left it: no column, no trigger.
        e.conn()
            .execute_batch(
                "DROP TRIGGER memories_enc_update; ALTER TABLE memories DROP COLUMN enc;
                 ALTER TABLE memories DROP COLUMN enc_model",
            )
            .unwrap();
        drop(e);
        let mut plain = Engine::open(&db, None).unwrap();
        let mut e = Engine::open(&db, None).unwrap();
        let (fake, (tx, woken)) = (Fake::new("fake"), std::sync::mpsc::channel());
        e.set_encoder(fake.clone(), Some(tx));
        // Until it is done: the order without the encoder, and nothing encoded
        // on the way.
        let q = "what does the zebra note about word17 say";
        assert_eq!(close(&mut e, q), close(&mut plain, q));
        assert!(fake.seen.lock().unwrap().is_empty() && woken.try_recv().is_ok());
        let reply = |e: &mut Engine| mcp::reply(e, &["p"], q, None, None).unwrap();
        assert_eq!(reply(&mut e), reply(&mut plain));
        // Then the encoder's. The playbook has none and is not close.
        assert_eq!(fill(&db, fake.as_ref()).unwrap(), 60);
        assert_eq!(fill(&db, fake.as_ref()).unwrap(), 0);
        assert_eq!(lacking(&e), 1);
        while woken.try_recv().is_ok() {}
        fake.seen.lock().unwrap().clear();
        let got = close(&mut e, q);
        assert_eq!((got.len(), got[0]), (20, 18));
        assert_eq!(*fake.seen.lock().unwrap(), [q]);
        assert!(woken.try_recv().is_err());
        // Another model: its own vectors, none of the old ones used.
        let other = Fake::new("other");
        e.set_encoder(other.clone(), None);
        assert_eq!(close(&mut e, q), close(&mut plain, q));
        assert_eq!(fill(&db, other.as_ref()).unwrap(), 60);
        assert_eq!(close(&mut e, q), got);
    }

    #[test]
    fn what_matches_does_not_depend_on_the_encoder() {
        let mut e = Engine::in_memory(None).unwrap();
        for t in ["The shop deploys to Fly.io", "The shop sells tea", "Tea is kept dry", "CI runs on Linux"] {
            e.remember("p", t, None, &[], None).unwrap();
        }
        for q in ["where does the shop deploy", "tea", "linux ci", "nothing like it"] {
            for wide in [false, true] {
                let ids = |e: &mut Engine| -> Vec<i64> {
                    e.recall_asked(&["p"], q, 20, wide).unwrap().0.iter().map(|h| h.memory.id).collect()
                };
                let before = ids(&mut e);
                e.set_encoder(Fake::new("fake"), None);
                assert_eq!(ids(&mut e), before, "{q}");
            }
        }
    }

    #[test]
    fn a_personal_memory_much_closer_than_the_projects_is_close() {
        let mut e = Engine::in_memory(None).unwrap();
        e.params.tau_lex = 99.0;
        for t in ["The dinner page lists tonight's menus", "Deploys run on Fly.io"] {
            e.remember("shop", t, None, &[], None).unwrap();
        }
        let ham =
            e.remember(mcp::GLOBAL, "User's Christmas dinner is ham and beans", None, &[], None).unwrap();
        let mut shown = |q: &str, encoder: bool| {
            if encoder {
                e.set_encoder(Fake::new("fake"), None);
            }
            let (_, close) = e.recall_asked(&["shop", mcp::GLOBAL], q, 20, false).unwrap();
            close.iter().any(|h| h.memory.id == ham.id)
        };
        let q = "what is there with ham for the Christmas dinner";
        // Only the encoder's word counts for that; a question that speaks of
        // the user needs none.
        assert!(!shown(q, false) && shown("what is my dinner at Christmas", false));
        assert!(shown(q, true));
        assert!(!shown("what does the dinner page list", true));
        assert!(!shown("where do deploys run", true));
    }

    #[test]
    fn exports_and_imports_carry_no_vector() {
        let mut e = Engine::in_memory(None).unwrap();
        e.set_encoder(Fake::new("fake"), None);
        e.remember("p", "The shop deploys to Fly.io", Some("deploy.target"), &[], None).unwrap();
        let mut out = Vec::new();
        crate::transfer::export(&mut e, None, &mut out).unwrap();
        assert!(!String::from_utf8(out.clone()).unwrap().contains("enc"));
        let mut to = Engine::in_memory(None).unwrap();
        let fake = Fake::new("fake");
        to.set_encoder(fake.clone(), None);
        crate::transfer::import(&mut to, out.as_slice(), None).unwrap();
        // Left to the next recall, which makes the few there are.
        assert_eq!(lacking(&to), 1);
        assert_eq!(close(&mut to, "target"), [1]);
        assert_eq!(lacking(&to), 0);
    }

    #[test]
    fn a_question_far_from_everything_gets_nothing_close() {
        for (tag, far) in [("with a floor", vec![]), ("fake", vec![1, 2])] {
            let mut e = Engine::in_memory(None).unwrap();
            e.set_encoder(Fake::new(tag), None);
            e.remember("p", "The shop deploys to Fly.io", None, &[], None).unwrap();
            e.remember("p", "Rent is due on Friday", None, &[], None).unwrap();
            // The floor is for the closest one: what follows it may be further.
            let near = close(&mut e, "where does the shop deploy");
            assert_eq!((near[0], near.len()), (1, 2), "{tag}");
            let mut got = close(&mut e, "capital of Peru");
            got.sort();
            assert_eq!(got, far, "{tag}");
            let r = mcp::reply(&mut e, &["p"], "capital of Peru", None, None).unwrap();
            assert_eq!(r == "no memory", far.is_empty(), "{r}");
            // Beside a match it has no say.
            e.params.tau_lex = 0.01;
            let (hits, close) = e.recall_asked(&["p"], "shop with Peru capital names", 20, false).unwrap();
            assert_eq!((hits.len(), close.len()), (1, 1), "{tag}");
        }
    }

    #[test]
    fn a_download_that_is_not_the_file_expected_is_refused() {
        let d = dir("pin");
        let f = d.0.join("x.part");
        std::fs::write(&f, "abc").unwrap();
        let abc = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";
        embed::check(&f, abc).unwrap();
        std::fs::write(&f, "abd").unwrap();
        assert!(embed::check(&f, abc).is_err() && !f.exists());
    }

    #[test]
    fn bytes_keep_the_angle() {
        let v: Vec<f32> = (0..384).map(|i| ((i * 37 % 101) as f32 - 50.0) / 900.0).collect();
        let n = embed::dot(&v, &v).sqrt();
        let v: Vec<f32> = v.iter().map(|x| x / n).collect();
        let c = Connection::open_in_memory().unwrap();
        c.execute_batch("CREATE TABLE memories (id, enc, enc_model, namespace, superseded_by)").unwrap();
        c.execute("INSERT INTO memories VALUES (1, ?1, 'm', 'p', NULL)", [to_bytes(&v)]).unwrap();
        let mut x = Vectors::default();
        x.read(&c, "p", "m", &[(1, 0), (2, 0)]).unwrap();
        assert!((x.cosine(1, &v).unwrap() - 1.0).abs() < 1e-3);
        assert!(x.has(1, 0) && !x.has(1, 9) && !x.has(2, 0) && x.cosine(2, &v).is_none());
    }

    /// Against the publisher's model in PyTorch (dev aid): `HIPPO_ENC_MODEL`,
    /// a model folder, and `HIPPO_ENC_REF`, `{"texts": [..], "vectors": [..]}`.
    /// `cargo test --release encoder_matches_the_reference -- --ignored --nocapture`
    #[test]
    #[ignore]
    fn encoder_matches_the_reference() {
        let m =
            Sentences::load(&std::env::var("HIPPO_ENC_MODEL").unwrap(), Path::new("/nonexistent")).unwrap();
        let file = std::fs::read_to_string(std::env::var("HIPPO_ENC_REF").unwrap()).unwrap();
        let v: serde_json::Value = serde_json::from_str(&file).unwrap();
        let texts: Vec<&str> = v["texts"].as_array().unwrap().iter().map(|t| t.as_str().unwrap()).collect();
        let want: Vec<Vec<f32>> = serde_json::from_value(v["vectors"].clone()).unwrap();
        let t = std::time::Instant::now();
        let got = m.encode(&texts).unwrap();
        let all = t.elapsed();
        let cos: Vec<f32> = got.iter().zip(&want).map(|(a, b)| embed::dot(a, b)).collect();
        let (mut one, mut bytes) = (vec![], 1f32);
        for (t, w) in texts.iter().zip(&want) {
            let at = std::time::Instant::now();
            let v = m.encode(&[t]).unwrap().pop().unwrap();
            one.push(at.elapsed().as_secs_f64() * 1e3);
            let b: Vec<f32> = to_bytes(&v).iter().map(|&b| f32::from(b as i8)).collect();
            bytes = bytes.min(embed::dot(&b, w) / embed::dot(&b, &b).sqrt());
        }
        one.sort_by(f64::total_cmp);
        println!(
            "{} texts: lowest cosine {:.7}, as bytes {bytes:.5}; {:.0} a second together, one alone p50 {:.1} ms p95 {:.1} ms",
            texts.len(),
            cos.iter().copied().fold(1.0, f32::min),
            texts.len() as f64 / all.as_secs_f64(),
            one[one.len() / 2],
            one[one.len() * 95 / 100],
        );
        assert!(cos.iter().all(|c| *c >= 0.9999));
    }
}
