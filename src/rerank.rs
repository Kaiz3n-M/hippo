//! Cross-encoder reranking on CPU: a 22M-parameter BERT classifier reads the
//! question and each candidate memory together and scores whether the memory
//! answers it. Not a generative model; it runs on the top few candidates only.
//!
//! The encoder is written out here rather than taken from candle-transformers,
//! to cut its cost about in half with the same numbers out (logits agree to
//! about 1e-5):
//! - the pairs are packed, not padded: the dense layers, which are most of the
//!   arithmetic, see only real tokens. Pairs of a question with short memories
//!   vary a lot in length, so padding to the longest wasted about half the work;
//! - only attention pads, per sequence, and skips padded rows and keys;
//! - biases, GELU, residuals and layer norms run as fused in-place loops that
//!   the compiler vectorises, instead of one allocating tensor op each;
//! - word embeddings are read from the mapped file as tokens need them, instead
//!   of copying the whole table into memory at load.

use crate::embed::resolve;
use anyhow::{Context, Result, anyhow, ensure};
use candle_core::safetensors::MmapedSafetensors;
use candle_core::{
    CpuStorage, CustomOp1, DType, Device, IndexOp, InplaceOp1, InplaceOp2, Layout, Shape, Tensor,
};
use candle_nn::{Linear, Module, VarBuilder, linear};
use safetensors::Dtype;
use serde::Deserialize;
use std::path::Path;
use tokenizers::{Tokenizer, TruncationParams};

/// Pairs per forward pass. Packing makes the batch size matter little for
/// speed; this only bounds memory when many candidates are reranked.
const BATCH: usize = 32;
/// Text past this many bytes cannot fit in 128 tokens anyway; cut it before
/// tokenizing so a huge memory costs no more than a long one.
const MAX_BYTES: usize = 1000;

fn clip(s: &str) -> &str {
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

pub struct Reranker {
    id: String,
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
            st,
            name: "bert.embeddings.word_embeddings.weight".into(),
            vocab: config.vocab_size,
            hidden: config.hidden_size,
        };
        let bert = Encoder::load(vb.pp("bert"), &config, word)?;
        let pooler = linear(config.hidden_size, config.hidden_size, vb.pp("bert.pooler.dense"))?;
        let classifier = linear(config.hidden_size, 1, vb.pp("classifier"))?;
        Ok(Self { id: repo_or_path.to_string(), bert, pooler, classifier, tokenizer, device })
    }

    pub fn id(&self) -> &str {
        &self.id
    }

    /// Relevance logit of each document for the query; higher is better,
    /// around 0 is the model's own boundary between relevant and not.
    pub fn score(&self, query: &str, docs: &[&str]) -> Result<Vec<f32>> {
        let pairs: Vec<(&str, &str)> = docs.iter().map(|d| (query, *d)).collect();
        self.score_pairs(&pairs)
    }

    /// `score` for (query, document) pairs with different queries, in one pass.
    pub fn score_pairs(&self, pairs: &[(&str, &str)]) -> Result<Vec<f32>> {
        let mut out = Vec::with_capacity(pairs.len());
        for chunk in pairs.chunks(BATCH) {
            out.extend(self.score_batch(chunk)?);
        }
        Ok(out)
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
        let hidden = self.bert.forward(&ids, &types, &seqs, &self.device)?;
        let starts: Vec<u32> = seqs.starts.iter().map(|&s| s as u32).collect();
        let cls = hidden.index_select(&Tensor::new(starts.as_slice(), &self.device)?, 0)?;
        let pooled = self.pooler.forward(&cls)?.tanh()?;
        let logits = self.classifier.forward(&pooled)?.squeeze(1)?;
        Ok(logits.to_vec1::<f32>()?)
    }
}

/// The parts of a BERT config.json the encoder needs.
#[derive(Deserialize)]
struct Config {
    vocab_size: usize,
    hidden_size: usize,
    num_hidden_layers: usize,
    num_attention_heads: usize,
    intermediate_size: usize,
    hidden_act: String,
    max_position_embeddings: usize,
    type_vocab_size: usize,
    layer_norm_eps: f64,
}

/// Where each sequence sits in a packed batch.
struct Seqs {
    lens: Vec<usize>,
    starts: Vec<usize>,
    /// Longest sequence: attention pads to it.
    max: usize,
    heads: usize,
    head_dim: usize,
}

impl Seqs {
    fn new(lens: Vec<usize>, heads: usize, hidden: usize) -> Self {
        let starts = lens
            .iter()
            .scan(0, |s, &n| {
                *s += n;
                Some(*s - n)
            })
            .collect();
        let max = lens.iter().copied().max().unwrap_or(0);
        Self { lens, starts, max, heads, head_dim: hidden / heads }
    }

    fn tokens(&self) -> usize {
        self.lens.iter().sum()
    }
}

struct Layer {
    /// Query, key and value projections stacked: one matmul for all three.
    qkv: Tensor,
    qkv_bias: Vec<f32>,
    attn_out: Tensor,
    attn_out_bias: Vec<f32>,
    attn_norm: Norm,
    inter: Tensor,
    inter_bias: Vec<f32>,
    out: Tensor,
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
struct WordTable {
    st: MmapedSafetensors,
    name: String,
    vocab: usize,
    hidden: usize,
}

impl WordTable {
    fn rows(&self, ids: &[u32], dev: &Device) -> Result<Tensor> {
        let view = self.st.get(&self.name)?;
        let h = self.hidden;
        ensure!(view.shape() == [self.vocab, h], "reranker: word embeddings of shape {:?}", view.shape());
        let width = match view.dtype() {
            Dtype::F32 => 4,
            Dtype::F16 | Dtype::BF16 => 2,
            d => anyhow::bail!("reranker: word embeddings in {d:?}"),
        };
        let data = view.data();
        let mut out = Vec::with_capacity(ids.len() * h);
        for &id in ids {
            let id = id as usize;
            ensure!(id < self.vocab, "reranker: token id {id} out of range");
            let row = &data[id * h * width..(id + 1) * h * width];
            match view.dtype() {
                Dtype::F32 => out.extend(row.as_chunks::<4>().0.iter().map(|b| f32::from_le_bytes(*b))),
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
struct Encoder {
    word: WordTable,
    position: Tensor,
    token_type: Tensor,
    embed_norm: candle_nn::LayerNorm,
    layers: Vec<Layer>,
    heads: usize,
    hidden: usize,
    eps: f32,
}

impl Encoder {
    fn load(vb: VarBuilder, c: &Config, word: WordTable) -> Result<Self> {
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
                qkv: Tensor::cat(&w, 0)?,
                qkv_bias: vec(Tensor::cat(&b, 0)?)?,
                attn_out: ao.get((h, h), "weight")?,
                attn_out_bias: vec(ao.get(h, "bias")?)?,
                attn_norm: norm(l.pp("attention.output.LayerNorm"))?,
                inter: inter.get((m, h), "weight")?,
                inter_bias: vec(inter.get(m, "bias")?)?,
                out: out.get((h, m), "weight")?,
                out_bias: vec(out.get(h, "bias")?)?,
                out_norm: norm(l.pp("output.LayerNorm"))?,
            });
        }
        let e = vb.pp("embeddings");
        Ok(Self {
            word,
            position: e.pp("position_embeddings").get((c.max_position_embeddings, h), "weight")?,
            token_type: e.pp("token_type_embeddings").get((c.type_vocab_size, h), "weight")?,
            embed_norm: candle_nn::layer_norm(h, c.layer_norm_eps, e.pp("LayerNorm"))?,
            layers,
            heads: c.num_attention_heads,
            hidden: h,
            eps: c.layer_norm_eps as f32,
        })
    }

    /// Hidden states [tokens, hidden] of packed sequences.
    fn forward(&self, ids: &[u32], types: &[u32], s: &Seqs, dev: &Device) -> Result<Tensor> {
        let pos: Vec<u32> = s.lens.iter().flat_map(|&n| 0..n as u32).collect();
        let x = (self.word.rows(ids, dev)? + self.token_type.index_select(&Tensor::new(types, dev)?, 0)?)?;
        let x = (x + self.position.index_select(&Tensor::new(pos.as_slice(), dev)?, 0)?)?;
        let mut x = self.embed_norm.forward(&x)?;
        let scale = 1.0 / (s.head_dim as f32).sqrt();
        for l in &self.layers {
            let qkv = x.matmul(&l.qkv.t()?)?.apply_op1_no_bwd(&SplitHeads { s, bias: &l.qkv_bias, scale })?;
            let (q, k, v) = (qkv.i(0)?, qkv.i(1)?, qkv.i(2)?);
            let att = q.matmul(&k.t()?)?;
            att.inplace_op1(&MaskedSoftmax(s))?;
            let ctx = att.matmul(&v)?.apply_op1_no_bwd(&MergeHeads(s))?;
            let a = ctx.matmul(&l.attn_out.t()?)?;
            a.inplace_op2(&x, &AddNorm { bias: &l.attn_out_bias, norm: &l.attn_norm, eps: self.eps })?;
            let i = a.matmul(&l.inter.t()?)?;
            i.inplace_op1(&BiasGelu(&l.inter_bias))?;
            let o = i.matmul(&l.out.t()?)?;
            o.inplace_op2(&a, &AddNorm { bias: &l.out_bias, norm: &l.out_norm, eps: self.eps })?;
            x = o;
        }
        Ok(x)
    }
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

/// x = gelu(x + bias) in place, rows of `bias.len()`; the exact (erf) GELU.
struct BiasGelu<'a>(&'a [f32]);

impl InplaceOp1 for BiasGelu<'_> {
    fn name(&self) -> &'static str {
        "bias-gelu"
    }

    fn cpu_fwd(&self, s: &mut CpuStorage, l: &Layout) -> candle_core::Result<()> {
        for row in slice_mut(s, l)?.chunks_exact_mut(self.0.len()) {
            for (y, b) in row.iter_mut().zip(self.0) {
                let v = *y + b;
                *y = (erf(v * std::f32::consts::FRAC_1_SQRT_2) + 1.0) * 0.5 * v;
            }
        }
        Ok(())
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
        for (row, res) in slice_mut(s1, l1)?.chunks_exact_mut(h).zip(residual.chunks_exact(h)) {
            // Eight partial sums, so that the reductions vectorise.
            let mut acc = [0f32; 8];
            let (bias, res) = (self.bias.as_chunks::<8>().0, res.as_chunks::<8>().0);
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
            let inv = 1.0 / (acc.iter().sum::<f32>() / h as f32 + self.eps).sqrt();
            for ((y, g), b) in row.iter_mut().zip(&self.norm.gamma).zip(&self.norm.beta) {
                *y = *y * inv * g + b;
            }
        }
        Ok(())
    }
}

/// Packed [tokens, 3 * hidden] q|k|v rows -> [3, sequences, heads, max, head_dim],
/// with the bias added, q scaled, and zeros past each sequence's end.
struct SplitHeads<'a> {
    s: &'a Seqs,
    bias: &'a [f32],
    scale: f32,
}

impl CustomOp1 for SplitHeads<'_> {
    fn name(&self) -> &'static str {
        "split-heads"
    }

    fn cpu_fwd(&self, st: &CpuStorage, lay: &Layout) -> candle_core::Result<(CpuStorage, Shape)> {
        let s = self.s;
        let (b, l, nh, hd) = (s.lens.len(), s.max, s.heads, s.head_dim);
        let h = nh * hd;
        let src = slice(st, lay)?;
        let mut out = vec![0f32; 3 * b * nh * l * hd];
        for (bi, (&n, &start)) in s.lens.iter().zip(&s.starts).enumerate() {
            for j in 0..n {
                let row = &src[(start + j) * 3 * h..(start + j + 1) * 3 * h];
                for part in 0..3 {
                    let scale = if part == 0 { self.scale } else { 1.0 };
                    for hi in 0..nh {
                        let o = (((part * b + bi) * nh + hi) * l + j) * hd;
                        let i = part * h + hi * hd;
                        let dst = &mut out[o..o + hd];
                        for ((d, x), bias) in dst.iter_mut().zip(&row[i..i + hd]).zip(&self.bias[i..i + hd]) {
                            *d = (x + bias) * scale;
                        }
                    }
                }
            }
        }
        Ok((CpuStorage::F32(out), Shape::from((3, b, nh, l, hd))))
    }
}

/// Softmax over each sequence's real keys of [sequences, heads, max, max]
/// attention scores; rows of padding queries are left alone (dropped later).
struct MaskedSoftmax<'a>(&'a Seqs);

impl InplaceOp1 for MaskedSoftmax<'_> {
    fn name(&self) -> &'static str {
        "masked-softmax"
    }

    fn cpu_fwd(&self, st: &mut CpuStorage, lay: &Layout) -> candle_core::Result<()> {
        let s = self.0;
        let l = s.max;
        for (k, row) in slice_mut(st, lay)?.chunks_exact_mut(l).enumerate() {
            let n = s.lens[k / (l * s.heads)];
            if k % l >= n {
                continue;
            }
            let (live, pad) = row.split_at_mut(n);
            let m = live.iter().copied().fold(f32::NEG_INFINITY, f32::max);
            let mut sum = 0f32;
            for v in live.iter_mut() {
                *v = exp(*v - m);
                sum += *v;
            }
            let inv = 1.0 / sum;
            for v in live.iter_mut() {
                *v *= inv;
            }
            pad.fill(0.0);
        }
        Ok(())
    }
}

/// [sequences, heads, max, head_dim] -> packed [tokens, hidden].
struct MergeHeads<'a>(&'a Seqs);

impl CustomOp1 for MergeHeads<'_> {
    fn name(&self) -> &'static str {
        "merge-heads"
    }

    fn cpu_fwd(&self, st: &CpuStorage, lay: &Layout) -> candle_core::Result<(CpuStorage, Shape)> {
        let s = self.0;
        let (l, nh, hd) = (s.max, s.heads, s.head_dim);
        let h = nh * hd;
        let t = s.tokens();
        let src = slice(st, lay)?;
        let mut out = vec![0f32; t * h];
        for (bi, (&n, &start)) in s.lens.iter().zip(&s.starts).enumerate() {
            for j in 0..n {
                for hi in 0..nh {
                    let i = ((bi * nh + hi) * l + j) * hd;
                    let o = (start + j) * h + hi * hd;
                    out[o..o + hd].copy_from_slice(&src[i..i + hd]);
                }
            }
        }
        Ok((CpuStorage::F32(out), Shape::from((t, h))))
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
            let table = WordTable { st, name: name.into(), vocab, hidden: h };
            let rows = table.rows(&[3, 0, 3], &Device::Cpu).unwrap().to_vec2::<f32>().unwrap();
            for (row, id) in rows.iter().zip([3, 0, 3]) {
                assert_eq!(row.as_slice(), &want[id * h..(id + 1) * h], "{name}");
            }
            assert!(table.rows(&[vocab as u32], &Device::Cpu).is_err());
        }
        std::fs::remove_file(&path).unwrap();
    }

    #[test]
    fn packed_offsets() {
        let s = Seqs::new(vec![3, 5, 2], 12, 384);
        assert_eq!(s.starts, vec![0, 3, 8]);
        assert_eq!((s.max, s.head_dim, s.tokens()), (5, 32, 10));
    }
}
