//! Cross-encoder reranking on CPU: a 22M-parameter BERT classifier reads the
//! question and each candidate memory together and scores whether the memory
//! answers it. Not a generative model; it runs on the top few candidates only.
//!
//! The encoder is written out here rather than taken from candle-transformers,
//! to cut its cost by more than half with the same numbers out (logits agree
//! to about 1e-5; with Accelerate, bit for bit with hippo 0.9.0's encoder):
//! - the pairs are packed, not padded: the dense layers, which are most of the
//!   arithmetic, see only real tokens. Pairs of a question with short memories
//!   vary a lot in length, so padding to the longest wasted about half the work;
//! - attention runs per sequence and head over its real tokens, straight from
//!   the packed projections, on all cores, summing in the order a matrix
//!   product does;
//! - the last layer computes only the first token of each sequence, the one
//!   the classifier reads (the sentence encoder reads them all);
//! - biases, GELU, residuals and layer norms run as fused in-place loops that
//!   the compiler vectorises, on all cores (the same arithmetic per row as on
//!   one, so the same numbers), instead of one allocating tensor op each;
//! - word embeddings are read from the mapped file as tokens need them, instead
//!   of copying the whole table into memory at load.
//! - a few pairs make a pass, and the passes run side by side;
//! - with Accelerate, big matrix products are cut into blocks of rows on
//!   several threads (see `mm`).
//!
//! Weights of one byte per number stay in the mapped file and are widened a
//! block at a time (see `Bytes`); the reranker's are floats in memory.

use crate::embed::resolve;
use anyhow::{Context, Result, anyhow, ensure};
use candle_core::safetensors::MmapedSafetensors;
use candle_core::{CpuStorage, CustomOp1, DType, Device, InplaceOp1, InplaceOp2, Layout, Shape, Tensor};
use candle_nn::{Linear, Module, VarBuilder, linear};
use rayon::prelude::*;
use safetensors::Dtype;
use serde::Deserialize;
use std::collections::HashMap;
use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use tokenizers::{Tokenizer, TruncationParams};

/// Pairs per forward pass. The passes run side by side, one on each core:
/// with all pairs in one pass, every step of every layer had to wait for the
/// slowest core. Packing makes the size matter little for the arithmetic.
const BATCH: usize = 4;
/// Text past this many bytes cannot fit in 128 tokens anyway; cut it before
/// tokenizing so a huge memory costs no more than a long one.
const MAX_BYTES: usize = 1000;

pub(crate) fn clip(s: &str) -> &str {
    if s.len() <= MAX_BYTES {
        return s;
    }
    let mut end = MAX_BYTES;
    while !s.is_char_boundary(end) {
        end -= 1;
    }
    &s[..end]
}

pub const DEFAULT_RERANKER: &str = "cross-encoder/ms-marco-MiniLM-L6-v2";

/// Scores kept for questions asked again (a server lives through a whole
/// session); the cache is emptied when it holds this many.
const CACHE_MAX: usize = 4096;

/// Scores by question, then memory text (as the reranker reads it).
#[derive(Default)]
struct ScoreCache {
    len: usize,
    by_query: HashMap<String, HashMap<String, f32>>,
}

impl ScoreCache {
    fn get(&self, query: &str, doc: &str) -> Option<f32> {
        self.by_query.get(query)?.get(doc).copied()
    }

    fn put(&mut self, query: &str, doc: &str, score: f32) {
        if self.len >= CACHE_MAX {
            *self = Self::default();
        }
        if self.by_query.entry(query.to_string()).or_default().insert(doc.to_string(), score).is_none() {
            self.len += 1;
        }
    }
}

pub struct Reranker {
    id: String,
    /// Set while its scores are not wanted any more: scoring then fails soon.
    stop: AtomicBool,
    cache: std::sync::Mutex<ScoreCache>,
    bert: Encoder,
    pooler: Linear,
    classifier: Linear,
    tokenizer: Tokenizer,
    device: Device,
}

impl Reranker {
    pub fn load(repo_or_path: &str, cache: &Path) -> Result<Self> {
        let dir = resolve(repo_or_path, cache)?;
        let device = Device::Cpu;
        let config: Config = serde_json::from_str(&std::fs::read_to_string(dir.join("config.json"))?)
            .context("reranker config.json")?;
        ensure!(config.hidden_act == "gelu", "reranker: unsupported activation {}", config.hidden_act);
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
            st: Arc::new(st),
            name: "bert.embeddings.word_embeddings.weight".into(),
            vocab: config.vocab_size,
            hidden: config.hidden_size,
        };
        let bert = Encoder::load(vb.pp("bert"), &config, word)?;
        let pooler = linear(config.hidden_size, config.hidden_size, vb.pp("bert.pooler.dense"))?;
        let classifier = linear(config.hidden_size, 1, vb.pp("classifier"))?;
        Ok(Self {
            id: repo_or_path.to_string(),
            stop: AtomicBool::new(false),
            cache: Default::default(),
            bert,
            pooler,
            classifier,
            tokenizer,
            device,
        })
    }

    pub fn id(&self) -> &str {
        &self.id
    }

    /// Give up what it scores now, and all until `false` comes.
    pub fn stop(&self, on: bool) {
        self.stop.store(on, Ordering::Relaxed);
    }

    /// Relevance logit of each document for the query; higher is better,
    /// around 0 is the model's own boundary between relevant and not.
    pub fn score(&self, query: &str, docs: &[&str]) -> Result<Vec<f32>> {
        let pairs: Vec<(&str, &str)> = docs.iter().map(|d| (query, *d)).collect();
        self.score_pairs(&pairs)
    }

    /// `score` for (query, document) pairs with different queries, in one pass.
    /// A pair scored before (the same question and text) is not scored again:
    /// a pair's score does not depend on the rest of its batch (but for the
    /// last bits, with Accelerate), so the cached score is the number scoring
    /// it again would give.
    pub fn score_pairs(&self, pairs: &[(&str, &str)]) -> Result<Vec<f32>> {
        let cache = || self.cache.lock().map_err(|_| anyhow!("reranker: cache poisoned"));
        let mut out: Vec<Option<f32>> = {
            let c = cache()?;
            pairs.iter().map(|(q, d)| c.get(q, d)).collect()
        };
        let todo: Vec<usize> = (0..pairs.len()).filter(|&i| out[i].is_none()).collect();
        let missing: Vec<(&str, &str)> = todo.iter().map(|&i| pairs[i]).collect();
        let scored = missing.par_chunks(BATCH).map(|c| self.score_batch(c)).collect::<Result<Vec<_>>>()?;
        let mut c = cache()?;
        for (&i, &l) in todo.iter().zip(scored.iter().flatten()) {
            out[i] = Some(l);
            c.put(pairs[i].0, pairs[i].1, l);
        }
        Ok(out.into_iter().flatten().collect())
    }

    fn score_batch(&self, pairs: &[(&str, &str)]) -> Result<Vec<f32>> {
        if pairs.is_empty() {
            return Ok(vec![]);
        }
        let pairs: Vec<(&str, &str)> = pairs.iter().map(|&(q, d)| (q, clip(d))).collect();
        let enc = self.tokenizer.encode_batch(pairs, true).map_err(|e| anyhow!("{e}"))?;
        let lens: Vec<usize> = enc.iter().map(|e| e.len()).collect();
        let ids: Vec<u32> = enc.iter().flat_map(|e| e.get_ids().iter().copied()).collect();
        let types: Vec<u32> = enc.iter().flat_map(|e| e.get_type_ids().iter().copied()).collect();
        let seqs = Seqs::new(lens, self.bert.heads, self.bert.hidden);
        let cls = self.bert.forward(&ids, &types, &seqs, true, &self.device, Some(&self.stop))?;
        let pooled = self.pooler.forward(&cls)?.tanh()?;
        let logits = self.classifier.forward(&pooled)?.squeeze(1)?;
        Ok(logits.to_vec1::<f32>()?)
    }
}

/// The parts of a BERT config.json the encoder needs.
#[derive(Deserialize)]
pub(crate) struct Config {
    pub vocab_size: usize,
    pub hidden_size: usize,
    num_hidden_layers: usize,
    num_attention_heads: usize,
    intermediate_size: usize,
    pub hidden_act: String,
    max_position_embeddings: usize,
    type_vocab_size: usize,
    layer_norm_eps: f64,
}

/// Where each sequence sits in a packed batch.
pub(crate) struct Seqs {
    pub lens: Vec<usize>,
    pub starts: Vec<usize>,
    heads: usize,
    head_dim: usize,
}

impl Seqs {
    pub fn new(lens: Vec<usize>, heads: usize, hidden: usize) -> Self {
        let starts = lens
            .iter()
            .scan(0, |s, &n| {
                *s += n;
                Some(*s - n)
            })
            .collect();
        Self { lens, starts, heads, head_dim: hidden / heads }
    }

    #[cfg(test)]
    fn tokens(&self) -> usize {
        self.lens.iter().sum()
    }
}

/// A weight matrix, [out, in].
pub(crate) enum Weight {
    Floats(Tensor),
    Bytes(Bytes),
}

/// Matrices of one byte per number and a scale a row, below one another. They
/// stay in the mapped file: as floats, the sentence encoders' would take four
/// times the memory (see eval/encoders3).
pub(crate) struct Bytes {
    st: Arc<MmapedSafetensors>,
    /// Name, rows, and what each row is multiplied by.
    parts: Vec<(String, usize, Vec<f32>)>,
    cols: usize,
}

impl Bytes {
    pub fn load(st: &Arc<MmapedSafetensors>, names: &[String], rows: usize, cols: usize) -> Result<Self> {
        let mut parts = Vec::with_capacity(names.len());
        for name in names {
            let view = st.get(name)?;
            ensure!(
                view.dtype() == Dtype::I8 && view.shape() == [rows, cols],
                "{name}: {:?} of shape {:?}, expected bytes of [{rows}, {cols}]",
                view.dtype(),
                view.shape()
            );
            parts.push((name.clone(), rows, floats(st, &format!("{name}.scale"), rows)?));
        }
        Ok(Self { st: st.clone(), parts, cols })
    }

    /// x w^T. A few rows of w at a time are widened to floats, which fit in a
    /// core's cache, and multiplied by candle, on every core. The arithmetic
    /// is that of the widened matrix, so there is nothing here that depends
    /// on the processor.
    fn mm(&self, x: &Tensor) -> Result<Tensor> {
        const FLOATS: usize = 1 << 16;
        let (n, k) = x.dims2()?;
        ensure!(k == self.cols, "{k} columns times {}", self.cols);
        let step = (FLOATS / k).max(8);
        let (mut blocks, mut out) = (Vec::new(), 0);
        for (name, rows, scale) in &self.parts {
            let view = self.st.get(name)?;
            let data = view.data();
            for from in (0..*rows).step_by(step) {
                let to = (from + step).min(*rows);
                blocks.push((out + from, &data[from * k..to * k], &scale[from..to]));
            }
            out += rows;
        }
        let done = blocks
            .into_par_iter()
            .map(|(at, w, scale)| {
                let w: Vec<f32> = w.iter().map(|&b| f32::from(b as i8)).collect();
                let w = Tensor::from_vec(w, (scale.len(), k), x.device())?;
                Ok((at, scale, x.matmul(&w.t()?)?))
            })
            .collect::<candle_core::Result<Vec<_>>>()?;
        let mut y = vec![0f32; n * out];
        for (at, scale, part) in &done {
            let (s, l) = part.storage_and_layout();
            let candle_core::Storage::Cpu(s) = &*s else { anyhow::bail!("not on the CPU") };
            for (to, from) in y.chunks_exact_mut(out).zip(slice(s, l)?.chunks_exact(scale.len())) {
                for ((y, x), u) in to[*at..].iter_mut().zip(from).zip(*scale) {
                    *y = x * u;
                }
            }
        }
        Ok(Tensor::from_vec(y, (n, out), x.device())?)
    }
}

/// A vector of the file as floats, whatever it is stored as.
fn floats(st: &MmapedSafetensors, name: &str, len: usize) -> Result<Vec<f32>> {
    let v = st.load(name, &Device::Cpu)?.to_dtype(DType::F32)?.to_vec1::<f32>()?;
    ensure!(v.len() == len, "{name}: {} numbers, expected {len}", v.len());
    Ok(v)
}

struct Layer {
    /// Query, key and value projections stacked: one matmul for all three.
    qkv: Weight,
    qkv_bias: Vec<f32>,
    attn_out: Weight,
    attn_out_bias: Vec<f32>,
    attn_norm: Norm,
    inter: Weight,
    inter_bias: Vec<f32>,
    out: Weight,
    out_bias: Vec<f32>,
    out_norm: Norm,
}

struct Norm {
    gamma: Vec<f32>,
    beta: Vec<f32>,
}

/// Word embeddings, read from the mapped file a row at a time. The table is
/// the largest weight: copying it at load cost about 130 MB of memory and,
/// in a hook (a new process on every prompt), part of the load time.
pub(crate) struct WordTable {
    pub st: Arc<MmapedSafetensors>,
    pub name: String,
    pub vocab: usize,
    pub hidden: usize,
}

impl WordTable {
    fn rows(&self, ids: &[u32], dev: &Device) -> Result<Tensor> {
        let view = self.st.get(&self.name)?;
        let h = self.hidden;
        ensure!(view.shape() == [self.vocab, h], "reranker: word embeddings of shape {:?}", view.shape());
        let width = match view.dtype() {
            Dtype::F32 => 4,
            Dtype::F16 | Dtype::BF16 => 2,
            Dtype::I8 => 1,
            d => anyhow::bail!("reranker: word embeddings in {d:?}"),
        };
        let data = view.data();
        let scales = match view.dtype() {
            Dtype::I8 => Some(self.st.get(&format!("{}.scale", self.name))?),
            _ => None,
        };
        let mut out = Vec::with_capacity(ids.len() * h);
        for &id in ids {
            let id = id as usize;
            ensure!(id < self.vocab, "reranker: token id {id} out of range");
            let row = &data[id * h * width..(id + 1) * h * width];
            match view.dtype() {
                Dtype::F32 => out.extend(row.as_chunks::<4>().0.iter().map(|b| f32::from_le_bytes(*b))),
                Dtype::I8 => {
                    let u = scales.as_ref().and_then(|s| s.data().as_chunks::<4>().0.get(id));
                    let u = f32::from_le_bytes(*u.context("a word without a scale")?);
                    out.extend(row.iter().map(|&b| f32::from(b as i8) * u))
                }
                Dtype::F16 => {
                    out.extend(row.as_chunks::<2>().0.iter().map(|b| half::f16::from_le_bytes(*b).to_f32()))
                }
                _ => {
                    out.extend(row.as_chunks::<2>().0.iter().map(|b| half::bf16::from_le_bytes(*b).to_f32()))
                }
            }
        }
        Ok(Tensor::from_vec(out, (ids.len(), h), dev)?)
    }
}

/// BERT encoder over packed tokens: rows of all sequences back to back.
/// The sentence encoder (`sentence`) runs on it too.
pub(crate) struct Encoder {
    word: WordTable,
    position: Tensor,
    /// MPNet counts positions from 2, past those of its padding, token 1,
    /// which has position 1 and is not counted (a text can spell it).
    mpnet: bool,
    token_type: Option<Tensor>,
    /// MPNet's relative positions: what attention adds to a score, by head
    /// and by how far the key is from the query (from -(`READS` - 1)).
    relative: Option<Vec<f32>>,
    embed_norm: candle_nn::LayerNorm,
    layers: Vec<Layer>,
    pub heads: usize,
    pub hidden: usize,
    eps: f32,
}

impl Encoder {
    pub fn load(vb: VarBuilder, c: &Config, word: WordTable) -> Result<Self> {
        let (h, m) = (c.hidden_size, c.intermediate_size);
        let vec = |t: Tensor| -> Result<Vec<f32>> { Ok(t.to_vec1::<f32>()?) };
        let norm = |vb: VarBuilder| -> Result<Norm> {
            Ok(Norm { gamma: vec(vb.get(h, "weight")?)?, beta: vec(vb.get(h, "bias")?)? })
        };
        let mut layers = vec![];
        for i in 0..c.num_hidden_layers {
            let l = vb.pp(format!("encoder.layer.{i}"));
            let a = l.pp("attention.self");
            let qkv = ["query", "key", "value"];
            let w =
                qkv.iter().map(|p| a.pp(p).get((h, h), "weight")).collect::<candle_core::Result<Vec<_>>>()?;
            let b = qkv.iter().map(|p| a.pp(p).get(h, "bias")).collect::<candle_core::Result<Vec<_>>>()?;
            let (ao, inter, out) =
                (l.pp("attention.output.dense"), l.pp("intermediate.dense"), l.pp("output.dense"));
            layers.push(Layer {
                qkv: Weight::Floats(Tensor::cat(&w, 0)?),
                qkv_bias: vec(Tensor::cat(&b, 0)?)?,
                attn_out: Weight::Floats(ao.get((h, h), "weight")?),
                attn_out_bias: vec(ao.get(h, "bias")?)?,
                attn_norm: norm(l.pp("attention.output.LayerNorm"))?,
                inter: Weight::Floats(inter.get((m, h), "weight")?),
                inter_bias: vec(inter.get(m, "bias")?)?,
                out: Weight::Floats(out.get((h, m), "weight")?),
                out_bias: vec(out.get(h, "bias")?)?,
                out_norm: norm(l.pp("output.LayerNorm"))?,
            });
        }
        let e = vb.pp("embeddings");
        Ok(Self {
            word,
            position: e.pp("position_embeddings").get((c.max_position_embeddings, h), "weight")?,
            mpnet: false,
            token_type: Some(e.pp("token_type_embeddings").get((c.type_vocab_size, h), "weight")?),
            relative: None,
            embed_norm: candle_nn::layer_norm(h, c.layer_norm_eps, e.pp("LayerNorm"))?,
            layers,
            heads: c.num_attention_heads,
            hidden: h,
            eps: c.layer_norm_eps as f32,
        })
    }

    /// The encoder of a file with one byte per weight (eval/encoders3/convert.py),
    /// which stays mapped: a BERT, or an MPNet.
    pub fn load_bytes(st: &Arc<MmapedSafetensors>, c: &Size) -> Result<Self> {
        let (h, m) = (c.hidden, 4 * c.hidden);
        let weight = |names: &[String], rows, cols| -> Result<Weight> {
            Ok(Weight::Bytes(Bytes::load(st, names, rows, cols)?))
        };
        let table = |name: &str, rows: usize, cols: usize| -> Result<Vec<f32>> {
            let b = Bytes::load(st, &[name.to_string()], rows, cols)?;
            let (view, scale) = (st.get(name)?, &b.parts[0].2);
            Ok(view.data().iter().enumerate().map(|(i, &x)| f32::from(x as i8) * scale[i / cols]).collect())
        };
        let norm = |name: String| -> Result<Norm> {
            Ok(Norm {
                gamma: floats(st, &format!("{name}.weight"), h)?,
                beta: floats(st, &format!("{name}.bias"), h)?,
            })
        };
        let (qkv, attn_out, attn_norm) = if c.mpnet {
            (["attn.q", "attn.k", "attn.v"], "attn.o", "LayerNorm")
        } else {
            (["self.query", "self.key", "self.value"], "output.dense", "output.LayerNorm")
        };
        let mut layers = Vec::with_capacity(c.layers);
        for i in 0..c.layers {
            let name = |of: &str| format!("encoder.layer.{i}.{of}");
            let qkv = qkv.map(|p| name(&format!("attention.{p}")));
            let mut qkv_bias = Vec::with_capacity(3 * h);
            for p in &qkv {
                qkv_bias.extend(floats(st, &format!("{p}.bias"), h)?);
            }
            layers.push(Layer {
                qkv: weight(&qkv.map(|p| format!("{p}.weight")), h, h)?,
                qkv_bias,
                attn_out: weight(&[name(&format!("attention.{attn_out}.weight"))], h, h)?,
                attn_out_bias: floats(st, &name(&format!("attention.{attn_out}.bias")), h)?,
                attn_norm: norm(name(&format!("attention.{attn_norm}")))?,
                inter: weight(&[name("intermediate.dense.weight")], m, h)?,
                inter_bias: floats(st, &name("intermediate.dense.bias"), m)?,
                out: weight(&[name("output.dense.weight")], h, m)?,
                out_bias: floats(st, &name("output.dense.bias"), h)?,
                out_norm: norm(name("output.LayerNorm"))?,
            });
        }
        let rows = READS + 2;
        let tensor = |v: Vec<f32>, rows: usize| Tensor::from_vec(v, (rows, h), &Device::Cpu);
        let n = norm("embeddings.LayerNorm".into())?;
        let one = |v: Vec<f32>| Tensor::from_vec(v, h, &Device::Cpu);
        Ok(Self {
            word: WordTable {
                st: st.clone(),
                name: "embeddings.word_embeddings.weight".into(),
                vocab: c.vocab,
                hidden: h,
            },
            position: tensor(table("embeddings.position_embeddings.weight", rows, h)?, rows)?,
            mpnet: c.mpnet,
            token_type: match c.mpnet {
                true => None,
                false => Some(tensor(table("embeddings.token_type_embeddings.weight", 2, h)?, 2)?),
            },
            relative: match c.mpnet {
                true => {
                    let t = table("encoder.relative_attention_bias.weight", BUCKETS, c.heads)?;
                    Some(relative(&t, c.heads))
                }
                false => None,
            },
            embed_norm: candle_nn::LayerNorm::new(one(n.gamma)?, one(n.beta)?, c.eps),
            layers,
            heads: c.heads,
            hidden: h,
            eps: c.eps as f32,
        })
    }

    /// Last hidden state of every packed token, [tokens, hidden], or with
    /// `first_only` of each sequence's first token, [sequences, hidden].
    pub fn forward(
        &self,
        ids: &[u32],
        types: &[u32],
        s: &Seqs,
        first_only: bool,
        dev: &Device,
        stop: Option<&AtomicBool>,
    ) -> Result<Tensor> {
        let mut pos: Vec<u32> = s.lens.iter().flat_map(|&n| 0..n as u32).collect();
        if self.mpnet {
            for (&start, &n) in s.starts.iter().zip(&s.lens) {
                let mut next = 1;
                for (p, &id) in pos[start..start + n].iter_mut().zip(&ids[start..start + n]) {
                    next += u32::from(id != 1);
                    *p = if id == 1 { 1 } else { next };
                }
            }
        }
        let mut x = self.word.rows(ids, dev)?;
        if let Some(t) = &self.token_type {
            x = (x + t.index_select(&Tensor::new(types, dev)?, 0)?)?;
        }
        let x = (x + self.position.index_select(&Tensor::new(pos.as_slice(), dev)?, 0)?)?;
        let mut x = self.embed_norm.forward(&x)?;
        let scale = 1.0 / (s.head_dim as f32).sqrt();
        let starts: Vec<u32> = s.starts.iter().map(|&s| s as u32).collect();
        let last = self.layers.len().saturating_sub(1);
        let relative = self.relative.as_deref();
        for (li, l) in self.layers.iter().enumerate() {
            ensure!(!stop.is_some_and(|s| s.load(Ordering::Relaxed)), "stopped");
            // The classifier reads each sequence's first token only: in the
            // last layer, only those rows need attention and the dense layers
            // (keys and values still come from every token).
            let cls_only = first_only && li == last;
            let qkv = mm(&x, &l.qkv)?;
            let ctx = qkv.apply_op1_no_bwd(&Attention { s, bias: &l.qkv_bias, relative, scale, cls_only })?;
            if cls_only {
                x = x.index_select(&Tensor::new(starts.as_slice(), dev)?, 0)?;
            }
            let a = mm(&ctx, &l.attn_out)?;
            a.inplace_op2(&x, &AddNorm { bias: &l.attn_out_bias, norm: &l.attn_norm, eps: self.eps })?;
            let i = mm(&a, &l.inter)?;
            i.inplace_op1(&BiasGelu(&l.inter_bias))?;
            let o = mm(&i, &l.out)?;
            o.inplace_op2(&a, &AddNorm { bias: &l.out_bias, norm: &l.out_norm, eps: self.eps })?;
            x = o;
        }
        Ok(x)
    }
}

/// The parts of a model's shape that `Encoder::load_bytes` needs.
pub(crate) struct Size {
    pub vocab: usize,
    pub hidden: usize,
    pub layers: usize,
    pub heads: usize,
    pub eps: f64,
    pub mpnet: bool,
}

/// Tokens of a text that are read.
pub(crate) const READS: usize = 128;

/// MPNet's relative positions fall in this many buckets, half of them for
/// keys after the query.
const BUCKETS: usize = 32;

/// The bucket of a key `d` tokens after its query (before it when negative):
/// one each up to 7 away, then wider and wider ones, the last from 91 on.
fn bucket(d: i32) -> usize {
    const HALF: usize = BUCKETS / 2;
    const EACH: usize = HALF / 2;
    let (side, n) = (if d > 0 { HALF } else { 0 }, d.unsigned_abs() as usize);
    if n < EACH {
        return side + n;
    }
    let far = (n as f32 / EACH as f32).ln() / (128.0 / EACH as f32).ln() * (HALF - EACH) as f32;
    side + (EACH + far as usize).min(HALF - 1)
}

/// `Encoder::relative` from the table of [buckets, heads].
fn relative(table: &[f32], heads: usize) -> Vec<f32> {
    let away = READS as i32 - 1;
    (0..heads).flat_map(|h| (-away..=away).map(move |d| table[bucket(d) * heads + h])).collect()
}

/// x w^T.
pub(crate) fn mm(x: &Tensor, w: &Weight) -> Result<Tensor> {
    match w {
        Weight::Floats(w) => mm_floats(x, w),
        Weight::Bytes(w) => w.mm(x),
    }
}

/// x w^T. Accelerate (macOS) runs a product on one of the chip's matrix units
/// whatever its size, so a big one is cut into blocks of rows multiplied on
/// several threads: about a quarter faster. A row of the product does not
/// depend on the other rows, so the numbers are the same. Elsewhere candle's
/// own matrix product already uses every core.
fn mm_floats(x: &Tensor, w: &Tensor) -> Result<Tensor> {
    #[cfg(target_os = "macos")]
    {
        const MIN_ROWS: usize = 128;
        let rows = x.dim(0)?;
        let blocks = (rows / MIN_ROWS).min(rayon::current_num_threads()).min(8);
        if blocks > 1 {
            let step = rows.div_ceil(blocks);
            let parts = (0..rows)
                .step_by(step)
                .collect::<Vec<_>>()
                .into_par_iter()
                .map(|a| x.narrow(0, a, step.min(rows - a))?.matmul(&w.t()?))
                .collect::<candle_core::Result<Vec<_>>>()?;
            return Ok(Tensor::cat(&parts, 0)?);
        }
    }
    Ok(x.matmul(&w.t()?)?)
}

fn op_err(msg: &str) -> candle_core::Error {
    candle_core::Error::Msg(msg.into())
}

fn slice<'a>(s: &'a CpuStorage, l: &Layout) -> candle_core::Result<&'a [f32]> {
    let (a, b) = l.contiguous_offsets().ok_or_else(|| op_err("reranker: non-contiguous tensor"))?;
    Ok(&s.as_slice::<f32>()?[a..b])
}

fn slice_mut<'a>(s: &'a mut CpuStorage, l: &Layout) -> candle_core::Result<&'a mut [f32]> {
    let (a, b) = l.contiguous_offsets().ok_or_else(|| op_err("reranker: non-contiguous tensor"))?;
    match s {
        CpuStorage::F32(v) => Ok(&mut v[a..b]),
        _ => Err(op_err("reranker: expected f32")),
    }
}

/// erf as a rational polynomial (Eigen's), within a few ulp of libm's and
/// free of branches, so it vectorises.
#[inline(always)]
fn erf(x: f32) -> f32 {
    let x = x.clamp(-4.0, 4.0);
    let x2 = x * x;
    let mut p = x2.mul_add(-2.726_142_3e-10, 2.770_681_4e-8);
    p = p.mul_add(x2, -2.101_024e-6);
    p = p.mul_add(x2, -5.692_506_4e-5);
    p = p.mul_add(x2, -7.349_906_3e-4);
    p = p.mul_add(x2, -2.954_6e-3);
    p = p.mul_add(x2, -1.609_603_3e-2);
    let mut q = x2.mul_add(-1.456_607_2e-5, -2.133_740_6e-4);
    q = q.mul_add(x2, -1.682_827e-3);
    q = q.mul_add(x2, -7.373_329e-3);
    q = q.mul_add(x2, -1.426_474e-2);
    x * p / q
}

/// e^x (Cephes' polynomial after range reduction), vectorisable.
#[inline(always)]
fn exp(x: f32) -> f32 {
    let x = x.clamp(-87.0, 88.0);
    let n = (x * std::f32::consts::LOG2_E).round();
    let r = n.mul_add(2.121_944_4e-4, n.mul_add(-0.693_359_4, x));
    let mut p = 1.987_569_1e-4f32;
    p = p.mul_add(r, 1.398_199_9e-3);
    p = p.mul_add(r, 8.333_452e-3);
    p = p.mul_add(r, 4.166_579_6e-2);
    p = p.mul_add(r, 1.666_666_5e-1);
    p = p.mul_add(r, 0.5);
    p = (p * r).mul_add(r, r) + 1.0;
    p * f32::from_bits(((n as i32 + 127) << 23) as u32)
}

/// A function compiled twice for x86-64: with AVX2 and FMA for the processors
/// that have them (nearly all since 2013), and for those that do not. A binary
/// for any x86-64 may not assume FMA, and there each `mul_add` is a call into
/// the C library for one number. Both round once, so the numbers are the same.
macro_rules! fused {
    ($(#[$doc:meta])* fn $name:ident($($a:ident: $t:ty),* $(,)?) $body:block) => {
        $(#[$doc])*
        fn $name($($a: $t),*) {
            #[inline(always)]
            fn plain($($a: $t),*) $body
            #[cfg(target_arch = "x86_64")]
            {
                #[target_feature(enable = "avx2,fma")]
                fn with_fma($($a: $t),*) {
                    plain($($a),*)
                }
                if is_x86_feature_detected!("avx2") && is_x86_feature_detected!("fma") {
                    // SAFETY: the processor has both.
                    return unsafe { with_fma($($a),*) };
                }
            }
            plain($($a),*)
        }
    };
}

/// Rows per task in the row-wise ops, which run on all cores: the same
/// arithmetic per row as one thread, so the same numbers.
const ROWS: usize = 16;

/// Largest value (the order doesn't matter for max); eight lanes so it vectorises.
#[inline(always)]
fn max(v: &[f32]) -> f32 {
    let (chunks, rest) = v.as_chunks::<8>();
    let mut m = [f32::NEG_INFINITY; 8];
    for c in chunks {
        for k in 0..8 {
            m[k] = m[k].max(c[k]);
        }
    }
    rest.iter().chain(&m).copied().fold(f32::NEG_INFINITY, f32::max)
}

/// Softmax in place. Max is exact in any order; the sum is not, so it stays
/// a plain left-to-right sum, apart from the exponentials (which then vectorise).
#[inline(always)]
fn softmax(live: &mut [f32]) {
    let m = max(live);
    for v in live.iter_mut() {
        *v = exp(*v - m);
    }
    let mut sum = 0f32;
    for v in live.iter() {
        sum += *v;
    }
    let inv = 1.0 / sum;
    for v in live.iter_mut() {
        *v *= inv;
    }
}

/// Keys are laid out for scoring this many at once against a query.
const KEYS: usize = 16;

/// out[j] = the sum over d of by[d] * rows[d][j], where a row of `rows` has
/// `width` numbers. Up to 48 sums run at once, all in registers: a processor
/// starts several multiply-adds a cycle but each takes a few to finish, so
/// fewer would leave it waiting. Each sum adds in the order of `by`, whatever
/// the width of its block, so the numbers do not depend on it.
#[inline(always)]
fn combine(by: &[f32], rows: &[f32], width: usize, out: &mut [f32]) {
    #[inline(always)]
    fn block<const N: usize>(by: &[f32], rows: &[f32], width: usize, at: &mut usize, out: &mut [f32]) {
        while *at + N <= out.len() {
            let mut acc = [0f32; N];
            for (&x, row) in by.iter().zip(rows.chunks_exact(width)) {
                let row = row[*at..].first_chunk::<N>().expect("a row as wide as `out`");
                for k in 0..N {
                    acc[k] = x.mul_add(row[k], acc[k]);
                }
            }
            out[*at..*at + N].copy_from_slice(&acc);
            *at += N;
        }
    }
    let mut at = 0;
    block::<48>(by, rows, width, &mut at, out);
    block::<32>(by, rows, width, &mut at, out);
    block::<16>(by, rows, width, &mut at, out);
    block::<1>(by, rows, width, &mut at, out);
}

/// Self-attention straight from the packed [tokens, 3 * hidden] q|k|v
/// projections (before their bias), per sequence and head over its real
/// tokens only: no padding, no head-major copies. Gives [tokens, hidden], or
/// with `cls_only` each sequence's first row only, [sequences, hidden]: in the
/// last layer nothing else is read.
struct Attention<'a> {
    s: &'a Seqs,
    bias: &'a [f32],
    /// See `Encoder::relative`.
    relative: Option<&'a [f32]>,
    scale: f32,
    cls_only: bool,
}

impl CustomOp1 for Attention<'_> {
    fn name(&self) -> &'static str {
        "attention"
    }

    fn cpu_fwd(&self, st: &CpuStorage, lay: &Layout) -> candle_core::Result<(CpuStorage, Shape)> {
        let s = self.s;
        let (nh, hd) = (s.heads, s.head_dim);
        let h = nh * hd;
        let src = slice(st, lay)?;
        if self.relative.is_some() && s.lens.iter().any(|&n| n > READS) {
            return Err(op_err("a text longer than its relative positions"));
        }
        let rows = |n: usize| if self.cls_only { n.min(1) } else { n };
        let total: usize = s.lens.iter().map(|&n| rows(n)).sum();
        let mut out = vec![0f32; total * h];
        let mut parts: Vec<(usize, &mut [f32])> = Vec::with_capacity(s.lens.len());
        let mut rest = out.as_mut_slice();
        for (bi, &n) in s.lens.iter().enumerate() {
            let (a, b) = std::mem::take(&mut rest).split_at_mut(rows(n) * h);
            parts.push((bi, a));
            rest = b;
        }
        parts.into_par_iter().for_each(|(bi, dst)| {
            let (n, start) = (s.lens[bi], s.starts[bi]);
            attend(&src[start * 3 * h..(start + n) * 3 * h], self, dst);
        });
        Ok((CpuStorage::F32(out), Shape::from((total, h))))
    }
}

fused! {
    /// `Attention` of one sequence, from its rows of projections: as many rows
    /// as `dst` has room for.
    fn attend(src: &[f32], a: &Attention, dst: &mut [f32]) {
        let (nh, hd, b) = (a.s.heads, a.s.head_dim, a.bias);
        let h = nh * hd;
        let (n, m) = (src.len() / (3 * h), dst.len() / h);
        // Keys transposed, [head_dim, w] with w a multiple of the block, so
        // that a query's scores are a block of lanes at a time.
        let w = n.div_ceil(KEYS) * KEYS;
        let (mut q, mut kt, mut v) = (vec![0f32; m * hd], vec![0f32; hd * w], vec![0f32; n * hd]);
        let mut p = vec![0f32; w];
        for hi in 0..nh {
            let (qo, ko, vo) = (hi * hd, h + hi * hd, 2 * h + hi * hd);
            for (j, row) in src.chunks_exact(3 * h).enumerate() {
                if j < m {
                    for d in 0..hd {
                        q[j * hd + d] = (row[qo + d] + b[qo + d]) * a.scale;
                    }
                }
                for d in 0..hd {
                    kt[d * w + j] = row[ko + d] + b[ko + d];
                    v[j * hd + d] = row[vo + d] + b[vo + d];
                }
            }
            for i in 0..m {
                combine(&q[i * hd..(i + 1) * hd], &kt, w, &mut p);
                let live = &mut p[..n];
                if let Some(r) = a.relative {
                    let r = &r[hi * (2 * READS - 1) + READS - 1 - i..][..n];
                    live.iter_mut().zip(r).for_each(|(p, r)| *p += r);
                }
                softmax(live);
                combine(live, &v, hd, &mut dst[i * h + qo..i * h + qo + hd]);
            }
        }
    }
}

/// x = gelu(x + bias) in place, rows of `bias.len()`; the exact (erf) GELU.
struct BiasGelu<'a>(&'a [f32]);

impl InplaceOp1 for BiasGelu<'_> {
    fn name(&self) -> &'static str {
        "bias-gelu"
    }

    fn cpu_fwd(&self, s: &mut CpuStorage, l: &Layout) -> candle_core::Result<()> {
        let n = self.0.len();
        slice_mut(s, l)?.par_chunks_mut(n * ROWS).for_each(|rows| {
            bias_gelu(rows, self.0);
        });
        Ok(())
    }
}

fused! {
    fn bias_gelu(rows: &mut [f32], bias: &[f32]) {
        for row in rows.chunks_exact_mut(bias.len()) {
            for (y, b) in row.iter_mut().zip(bias) {
                let v = *y + b;
                *y = (erf(v * std::f32::consts::FRAC_1_SQRT_2) + 1.0) * 0.5 * v;
            }
        }
    }
}

/// x = layer_norm(x + bias + residual) in place, per row.
struct AddNorm<'a> {
    bias: &'a [f32],
    norm: &'a Norm,
    eps: f32,
}

impl InplaceOp2 for AddNorm<'_> {
    fn name(&self) -> &'static str {
        "add-norm"
    }

    fn cpu_fwd(
        &self,
        s1: &mut CpuStorage,
        l1: &Layout,
        s2: &CpuStorage,
        l2: &Layout,
    ) -> candle_core::Result<()> {
        let h = self.bias.len();
        if !h.is_multiple_of(8) {
            return Err(op_err("reranker: hidden size must be a multiple of 8"));
        }
        let residual = slice(s2, l2)?;
        let rows = slice_mut(s1, l1)?;
        rows.par_chunks_mut(h * ROWS).zip(residual.par_chunks(h * ROWS)).for_each(|(rows, res)| {
            add_norm(rows, res, self);
        });
        Ok(())
    }
}

fused! {
    fn add_norm(rows: &mut [f32], res: &[f32], a: &AddNorm) {
        let h = a.bias.len();
        for (row, res) in rows.chunks_exact_mut(h).zip(res.chunks_exact(h)) {
            // Eight partial sums, so that the reductions vectorise.
            let mut acc = [0f32; 8];
            let (bias, res) = (a.bias.as_chunks::<8>().0, res.as_chunks::<8>().0);
            for ((y, b), r) in row.as_chunks_mut::<8>().0.iter_mut().zip(bias).zip(res) {
                for k in 0..8 {
                    y[k] += b[k] + r[k];
                    acc[k] += y[k];
                }
            }
            let mean = acc.iter().sum::<f32>() / h as f32;
            let mut acc = [0f32; 8];
            for y in row.as_chunks_mut::<8>().0 {
                for k in 0..8 {
                    y[k] -= mean;
                    acc[k] = y[k].mul_add(y[k], acc[k]);
                }
            }
            let inv = 1.0 / (acc.iter().sum::<f32>() / h as f32 + a.eps).sqrt();
            for ((y, g), b) in row.iter_mut().zip(&a.norm.gamma).zip(&a.norm.beta) {
                *y = *y * inv * g + b;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fast_erf_matches_libm() {
        for i in -6000..=6000 {
            let x = i as f32 / 1000.0;
            let want = candle_core::cpu::erf::erf_f32(x);
            assert!((erf(x) - want).abs() < 4e-7, "erf({x}) = {} want {want}", erf(x));
        }
    }

    #[test]
    fn fast_exp_matches_std() {
        for i in -8700..=0 {
            let x = i as f32 / 100.0;
            let want = x.exp();
            assert!((exp(x) - want).abs() <= want * 3e-7, "exp({x}) = {} want {want}", exp(x));
        }
    }

    #[test]
    fn word_rows_from_the_mapped_file() {
        use safetensors::tensor::TensorView;
        let (vocab, h) = (5, 8);
        let want: Vec<f32> = (0..vocab * h).map(|i| i as f32 / 4.0 - 3.0).collect();
        let f32s: Vec<u8> = want.iter().flat_map(|x| x.to_le_bytes()).collect();
        let f16s: Vec<u8> = want.iter().flat_map(|x| half::f16::from_f32(*x).to_le_bytes()).collect();
        let bf16s: Vec<u8> = want.iter().flat_map(|x| half::bf16::from_f32(*x).to_le_bytes()).collect();
        let path = std::env::temp_dir().join(format!("hippo-words-{}.safetensors", std::process::id()));
        let views = [("a", Dtype::F32, &f32s), ("b", Dtype::F16, &f16s), ("c", Dtype::BF16, &bf16s)]
            .map(|(n, d, b)| (n, TensorView::new(d, vec![vocab, h], b).unwrap()));
        safetensors::serialize_to_file(views, None, &path).unwrap();
        for name in ["a", "b", "c"] {
            // SAFETY: the test's own file, not modified while mapped.
            let st = unsafe { MmapedSafetensors::new(&path).unwrap() };
            let table = WordTable { st: Arc::new(st), name: name.into(), vocab, hidden: h };
            let rows = table.rows(&[3, 0, 3], &Device::Cpu).unwrap().to_vec2::<f32>().unwrap();
            for (row, id) in rows.iter().zip([3, 0, 3]) {
                assert_eq!(row.as_slice(), &want[id * h..(id + 1) * h], "{name}");
            }
            assert!(table.rows(&[vocab as u32], &Device::Cpu).is_err());
        }
        std::fs::remove_file(&path).unwrap();
    }

    #[test]
    fn blocks_of_sums_add_in_order() {
        let mut s = 7u32;
        let mut next = || {
            s = s.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            s as f32 / u32::MAX as f32 - 0.5
        };
        fused! {
            fn both_ways(by: &[f32], rows: &[f32], width: usize, out: &mut [f32]) {
                combine(by, rows, width, out)
            }
        }
        for (n, width) in [(32, 16), (32, 48), (7, 112), (64, 131), (1, 1), (0, 5)] {
            let by: Vec<f32> = (0..n).map(|_| next()).collect();
            let rows: Vec<f32> = (0..n * width).map(|_| next()).collect();
            let want: Vec<f32> =
                (0..width).map(|j| (0..n).fold(0f32, |a, d| by[d].mul_add(rows[d * width + j], a))).collect();
            let mut got = vec![9f32; width];
            combine(&by, &rows, width, &mut got);
            assert_eq!(got, want, "{n} x {width}");
            both_ways(&by, &rows, width, &mut got);
            assert_eq!(got, want, "{n} x {width}, fused");
        }
    }

    #[test]
    fn packed_offsets() {
        let s = Seqs::new(vec![3, 5, 2], 12, 384);
        assert_eq!(s.starts, vec![0, 3, 8]);
        assert_eq!((s.head_dim, s.tokens()), (32, 10));
    }

    /// softmax(q k^T / sqrt(d)) v per sequence and head, in f64.
    fn attention_reference(qkv: &[f32], bias: &[f32], rel: Option<&[f32]>, s: &Seqs) -> Vec<Vec<f64>> {
        let (nh, hd) = (s.heads, s.head_dim);
        let h = nh * hd;
        let at = |t: usize, c: usize| f64::from(qkv[t * 3 * h + c] + bias[c]);
        let mut rows = vec![vec![0f64; h]; s.tokens()];
        for (&n, &start) in s.lens.iter().zip(&s.starts) {
            for hi in 0..nh {
                for i in 0..n {
                    let logits: Vec<f64> = (0..n)
                        .map(|j| {
                            (0..hd)
                                .map(|d| at(start + i, hi * hd + d) * at(start + j, h + hi * hd + d))
                                .sum::<f64>()
                                / (hd as f64).sqrt()
                                + rel.map_or(0.0, |r| f64::from(r[hi * (2 * READS - 1) + READS - 1 + j - i]))
                        })
                        .collect();
                    let m = logits.iter().copied().fold(f64::NEG_INFINITY, f64::max);
                    let e: Vec<f64> = logits.iter().map(|l| (l - m).exp()).collect();
                    let sum: f64 = e.iter().sum();
                    for d in 0..hd {
                        rows[start + i][hi * hd + d] =
                            (0..n).map(|j| e[j] / sum * at(start + j, 2 * h + hi * hd + d)).sum();
                    }
                }
            }
        }
        rows
    }

    #[test]
    fn attention_matches_the_textbook_formula() {
        let s = Seqs::new(vec![3, 7, 1, 12], 3, 24);
        let h = 24;
        // Deterministic values in [-2, 2).
        let mut x = 12345u32;
        let mut next = move || {
            x ^= x << 13;
            x ^= x >> 17;
            x ^= x << 5;
            (x % 4000) as f32 / 1000.0 - 2.0
        };
        let qkv: Vec<f32> = (0..s.tokens() * 3 * h).map(|_| next()).collect();
        let bias: Vec<f32> = (0..3 * h).map(|_| next()).collect();
        let away: Vec<f32> = (0..3 * (2 * READS - 1)).map(|_| next()).collect();
        let t = Tensor::from_vec(qkv, (s.tokens(), 3 * h), &Device::Cpu).unwrap();
        let scale = 1.0 / (s.head_dim as f32).sqrt();
        for (cls_only, relative) in [(false, None), (true, None), (false, Some(away.as_slice()))] {
            let want = attention_reference(
                t.flatten_all().unwrap().to_vec1().unwrap().as_slice(),
                &bias,
                relative,
                &s,
            );
            let got = t
                .apply_op1_no_bwd(&Attention { s: &s, bias: &bias, relative, scale, cls_only })
                .unwrap()
                .to_vec2::<f32>()
                .unwrap();
            let rows: Vec<usize> = if cls_only { s.starts.clone() } else { (0..s.tokens()).collect() };
            assert_eq!(got.len(), rows.len());
            for (g, &r) in got.iter().zip(&rows) {
                for (a, b) in g.iter().zip(&want[r]) {
                    assert!((f64::from(*a) - b).abs() < 1e-5, "row {r}: {a} vs {b}");
                }
            }
        }
    }

    #[test]
    fn products_cut_into_row_blocks_are_the_same() {
        let (rows, k, n) = (1000, 48, 72);
        let x: Vec<f32> = (0..rows * k).map(|i| ((i * 7919) % 2003) as f32 / 1000.0 - 1.0).collect();
        let w: Vec<f32> = (0..n * k).map(|i| ((i * 104_729) % 1999) as f32 / 1000.0 - 1.0).collect();
        let x = Tensor::from_vec(x, (rows, k), &Device::Cpu).unwrap();
        let w = Tensor::from_vec(w, (n, k), &Device::Cpu).unwrap();
        let whole = x.matmul(&w.t().unwrap()).unwrap().to_vec2::<f32>().unwrap();
        let blocks = mm_floats(&x, &w).unwrap().to_vec2::<f32>().unwrap();
        assert!(whole.iter().flatten().zip(blocks.iter().flatten()).all(|(a, b)| a.to_bits() == b.to_bits()));
    }

    /// Pseudo-random bytes from -127 to 127, the same as reference.py's.
    fn bytes() -> impl FnMut() -> i8 {
        let mut x = 12345u32;
        move || {
            x ^= x << 13;
            x ^= x >> 17;
            x ^= x << 5;
            ((x % 255) as i32 - 127) as i8
        }
    }

    /// A file of tensors: bytes with a scale a row where there are two
    /// dimensions, half floats where there is one, in the order given.
    fn file_of(tag: &str, shapes: &[(String, Vec<usize>)]) -> (Arc<MmapedSafetensors>, std::path::PathBuf) {
        use safetensors::tensor::TensorView;
        let mut next = bytes();
        let mut all: Vec<(String, Dtype, Vec<usize>, Vec<u8>)> = vec![];
        for (name, shape) in shapes {
            let v: Vec<i8> = (0..shape.iter().product()).map(|_| next()).collect();
            if let [_] = shape[..] {
                let v =
                    v.iter().flat_map(|&x| half::f16::from_f32(f32::from(x) / 64.0).to_le_bytes()).collect();
                all.push((name.clone(), Dtype::F16, shape.clone(), v));
            } else {
                let scale = (0..shape[0]).flat_map(|i| ((i % 5 + 1) as f32 / 512.0).to_le_bytes()).collect();
                all.push((format!("{name}.scale"), Dtype::F32, vec![shape[0]], scale));
                all.push((name.clone(), Dtype::I8, shape.clone(), v.iter().map(|&x| x as u8).collect()));
            }
        }
        let path = std::env::temp_dir().join(format!("hippo-{tag}-{}.safetensors", std::process::id()));
        let views = all.iter().map(|(n, d, s, v)| (n, TensorView::new(*d, s.clone(), v).unwrap()));
        safetensors::serialize_to_file(views, None, &path).unwrap();
        // SAFETY: the test's own file, not modified while mapped.
        (Arc::new(unsafe { MmapedSafetensors::new(&path).unwrap() }), path)
    }

    #[test]
    fn bytes_give_the_product_of_the_floats_they_stand_for() {
        let k = 300;
        let names = ["a".to_string(), "b".to_string()];
        let (st, path) = file_of("product", &names.clone().map(|n| (n, vec![500, k])));
        let w = Bytes::load(&st, &names, 500, k).unwrap();
        let wide: Vec<f32> = names
            .iter()
            .flat_map(|n| st.get(n).unwrap().data().to_vec())
            .enumerate()
            .map(|(i, x)| f32::from(x as i8) * ((i / k % 500 % 5 + 1) as f32 / 512.0))
            .collect();
        // A question's few rows, and enough of them to be cut into blocks.
        for n in [1, 13, 700] {
            let x: Vec<f32> = (0..n * k).map(|i| ((i * 7919) % 2003) as f32 / 1000.0 - 1.0).collect();
            let t = Tensor::from_vec(x.clone(), (n, k), &Device::Cpu).unwrap();
            let got = w.mm(&t).unwrap().to_vec2::<f32>().unwrap();
            assert_eq!((got.len(), got[0].len()), (n, 1000));
            for (i, row) in got.iter().enumerate().step_by(37) {
                for (j, y) in row.iter().enumerate() {
                    let of = |t: usize| f64::from(x[i * k + t]) * f64::from(wide[j * k + t]);
                    let (want, size) = (0..k).fold((0.0, 0.0), |(s, a), t| (s + of(t), a + of(t).abs()));
                    assert!((f64::from(*y) - want).abs() <= size * 1e-5, "{n}: [{i}, {j}] {y}, not {want}");
                }
            }
        }
        assert!(Bytes::load(&st, &names, 500, k + 1).is_err());
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn relative_positions_fall_in_pytorchs_buckets() {
        // Where each bucket starts, going away from the query.
        for (side, from) in [
            (0, [0, 1, 2, 3, 4, 5, 6, 7, 8, 12, 16, 23, 32, 46, 64, 91]),
            (16, [0, 1, 2, 3, 4, 5, 6, 7, 8, 12, 16, 23, 32, 46, 64, 91]),
        ] {
            for d in 1..READS as i32 {
                let want = side + from.iter().rposition(|&f| f <= d).unwrap();
                assert_eq!(bucket(if side == 0 { -d } else { d }), want, "{d}");
            }
        }
        assert_eq!(bucket(0), 0);
        let t: Vec<f32> = (0..64).map(|x| x as f32).collect();
        let r = relative(&t, 2);
        assert_eq!((r.len(), r[READS - 1], r[2 * READS - 1 + READS], r[0]), (510, 0.0, 35.0, 30.0));
    }

    /// The whole path of an encoder in bytes, on every platform: the numbers
    /// are PyTorch's, from `eval/encoders3/reference.py tiny`.
    #[test]
    fn tiny_encoders_give_pytorchs_numbers() {
        let h = 24;
        let mpnet: [&[f32]; 2] = [
            &[
                -179.6182, 31.0877, 42.8401, -29.3931, 8.8326, -143.662, 271.1777, -276.1453, -127.0193,
                -142.4888, -81.4294, -54.3647, 121.5516, -132.5388, -238.9041, 22.1926, 177.2874, -82.7934,
                391.8543, 84.373, -107.2228, -253.9035, -223.7048, 60.9392,
            ],
            &[
                -12.7154, 2.4108, 2.9133, -1.8083, 5.117, -10.5556, 18.1795, -18.1801, -9.6361, -9.5037,
                -5.7167, -2.557, 8.5128, -9.2455, -17.2943, 1.2822, 12.3593, -6.3505, 26.1658, 7.2899,
                -7.5669, -17.9194, -17.3835, 4.6156,
            ],
        ];
        let bert: [&[f32]; 2] = [
            &[
                125.3725, 223.7274, -59.2955, -13.7694, -73.2012, 74.4378, 204.1266, -94.2315, -9.1423,
                196.4059, 121.3206, 109.1915, -267.1516, -47.1785, 227.6136, 138.1327, -340.1803, 135.2628,
                -135.558, -359.2027, -67.9339, 71.8829, 89.5243, -167.3248,
            ],
            &[
                8.082, 16.5565, -4.0464, -1.8883, -5.7916, 5.1389, 14.6503, -6.1011, 0.7357, 13.0794, 8.7632,
                10.6725, -18.6768, -3.226, 8.7202, 9.6801, -23.0829, 9.2238, -15.5793, -18.8976, -5.4525,
                5.4105, 6.5195, -12.092,
            ],
        ];
        for (is_mpnet, want) in [(true, mpnet), (false, bert)] {
            let mut shapes: Vec<(String, Vec<usize>)> = vec![
                ("embeddings.word_embeddings.weight".into(), vec![50, h]),
                ("embeddings.position_embeddings.weight".into(), vec![130, h]),
                ("embeddings.LayerNorm.weight".into(), vec![h]),
                ("embeddings.LayerNorm.bias".into(), vec![h]),
            ];
            shapes.push(match is_mpnet {
                true => ("encoder.relative_attention_bias.weight".into(), vec![32, 3]),
                false => ("embeddings.token_type_embeddings.weight".into(), vec![2, h]),
            });
            let (attention, norm) = match is_mpnet {
                true => (["attn.q", "attn.k", "attn.v", "attn.o"], "LayerNorm"),
                false => (["self.query", "self.key", "self.value", "output.dense"], "output.LayerNorm"),
            };
            for i in 0..2 {
                let l = format!("encoder.layer.{i}");
                let mut dense = |n: String, out, cols| {
                    shapes.push((format!("{n}.weight"), vec![out, cols]));
                    shapes.push((format!("{n}.bias"), vec![out]));
                };
                attention.iter().for_each(|a| dense(format!("{l}.attention.{a}"), h, h));
                dense(format!("{l}.intermediate.dense"), 4 * h, h);
                dense(format!("{l}.output.dense"), h, 4 * h);
                for n in [format!("{l}.attention.{norm}"), format!("{l}.output.LayerNorm")] {
                    shapes.push((format!("{n}.weight"), vec![h]));
                    shapes.push((format!("{n}.bias"), vec![h]));
                }
            }
            shapes.sort();
            let (st, path) = file_of(if is_mpnet { "tiny-mpnet" } else { "tiny-bert" }, &shapes);
            let size = Size { vocab: 50, hidden: h, layers: 2, heads: 3, eps: 1e-5, mpnet: is_mpnet };
            let e = Encoder::load_bytes(&st, &size).unwrap();
            let ids: Vec<u32> =
                [100, 7].iter().flat_map(|&n| (0..n).map(move |i| (i * 7 + n) % 50)).collect();
            let s = Seqs::new(vec![100, 7], 3, h);
            let got =
                e.forward(&ids, &[0; 107], &s, false, &Device::Cpu, None).unwrap().to_vec2::<f32>().unwrap();
            let stopped = e.forward(&ids, &[0; 107], &s, false, &Device::Cpu, Some(&AtomicBool::new(true)));
            assert!(stopped.is_err());
            for (rows, want) in [&got[..100], &got[100..]].iter().zip(want) {
                for (d, want) in want.iter().enumerate() {
                    let sum: f32 = rows.iter().map(|r| r[d]).sum();
                    assert!(
                        (sum - want).abs() < 0.01,
                        "mpnet {is_mpnet}, {} tokens, {d}: {sum}, not {want}",
                        rows.len()
                    );
                }
            }
            std::fs::remove_file(path).unwrap();
        }
    }

    /// Rerank latency for 20 and 60 candidates (dev aid): `HIPPO_RR_MODEL`, a
    /// model folder, and `HIPPO_RR_PAIRS`, JSON lines of `{"q": .., "docs": [..]}`.
    /// `cargo test --release rerank_latency -- --ignored --nocapture`
    #[test]
    #[ignore]
    fn rerank_latency() {
        let model = std::env::var("HIPPO_RR_MODEL").expect("HIPPO_RR_MODEL");
        let pairs = std::env::var("HIPPO_RR_PAIRS").expect("HIPPO_RR_PAIRS");
        let t = std::time::Instant::now();
        let r = Reranker::load(&model, Path::new("/nonexistent")).unwrap();
        println!("load {:.0} ms", t.elapsed().as_secs_f64() * 1e3);
        let rows: Vec<serde_json::Value> = std::fs::read_to_string(pairs)
            .unwrap()
            .lines()
            .map(|l| serde_json::from_str(l).unwrap())
            .collect();
        for n in [20, 60] {
            let mut ms = vec![];
            for _ in 0..3 {
                for row in &rows {
                    let q = row["q"].as_str().unwrap();
                    let docs: Vec<&str> =
                        row["docs"].as_array().unwrap().iter().filter_map(|d| d.as_str()).collect();
                    let p: Vec<(&str, &str)> = docs.iter().take(n).map(|d| (q, *d)).collect();
                    let t = std::time::Instant::now();
                    for c in p.chunks(BATCH) {
                        r.score_batch(c).unwrap();
                    }
                    ms.push(t.elapsed().as_secs_f64() * 1e3);
                }
            }
            ms.sort_by(f64::total_cmp);
            println!("{n} candidates: p50 {:.1} ms, p95 {:.1} ms", ms[ms.len() / 2], ms[ms.len() * 95 / 100]);
        }
    }

    #[test]
    fn scores_are_cached_up_to_a_bound() {
        let mut c = ScoreCache::default();
        c.put("q", "a", 1.5);
        c.put("q", "a", 1.5);
        c.put("other q", "a", -2.0);
        assert_eq!(
            (c.get("q", "a"), c.get("other q", "a"), c.get("q", "b"), c.len),
            (Some(1.5), Some(-2.0), None, 2)
        );
        for i in 0..CACHE_MAX {
            c.put("q", &i.to_string(), 0.0);
        }
        // Full: emptied, then the newest kept.
        assert!(c.len <= CACHE_MAX && c.get("other q", "a").is_none());
        assert_eq!(c.get("q", &(CACHE_MAX - 1).to_string()), Some(0.0));
    }
}
