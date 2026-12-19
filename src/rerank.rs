//! Cross-encoder reranking on CPU: a 22M-parameter BERT classifier reads the
//! question and each candidate memory together and scores whether the memory
//! answers it. Not a generative model; it runs on the top few candidates only.

use crate::embed::resolve;
use anyhow::{Context, Result, anyhow};
use candle_core::{DType, Device, IndexOp, Tensor};
use candle_nn::{Linear, Module, VarBuilder, linear};
use candle_transformers::models::bert::{BertModel, Config};
use std::path::Path;
use tokenizers::{PaddingParams, Tokenizer, TruncationParams};

/// One batch of 20 measured faster than length-bucketed batches of 5 or 10:
/// per-call overhead outweighs the padding saved.
const BATCH: usize = 20;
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
    bert: BertModel,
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
        let mut tokenizer = Tokenizer::from_file(dir.join("tokenizer.json")).map_err(|e| anyhow!("{e}"))?;
        tokenizer.with_padding(Some(PaddingParams::default()));
        tokenizer
            .with_truncation(Some(TruncationParams { max_length: 128, ..Default::default() }))
            .map_err(|e| anyhow!("{e}"))?;
        // SAFETY: the file is only read, and is not modified while mapped.
        let vb = unsafe {
            VarBuilder::from_mmaped_safetensors(&[dir.join("model.safetensors")], DType::F32, &device)?
        };
        let bert = BertModel::load(vb.clone(), &config)?;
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
        // Sorted by length so that, past BATCH, batches pad as little as possible.
        let mut order: Vec<usize> = (0..docs.len()).collect();
        order.sort_by_key(|&i| docs[i].len());
        let mut out = vec![0.0f32; docs.len()];
        for chunk in order.chunks(BATCH) {
            let batch: Vec<&str> = chunk.iter().map(|&i| clip(docs[i])).collect();
            for (&i, l) in chunk.iter().zip(self.score_batch(query, &batch)?) {
                out[i] = l;
            }
        }
        Ok(out)
    }

    fn score_batch(&self, query: &str, docs: &[&str]) -> Result<Vec<f32>> {
        if docs.is_empty() {
            return Ok(vec![]);
        }
        let pairs: Vec<(String, String)> = docs.iter().map(|d| (query.to_string(), d.to_string())).collect();
        let enc = self.tokenizer.encode_batch(pairs, true).map_err(|e| anyhow!("{e}"))?;
        let rows = |f: &dyn Fn(&tokenizers::Encoding) -> Vec<u32>| -> Result<Tensor> {
            let v: Vec<Tensor> = enc
                .iter()
                .map(|e| Tensor::new(f(e).as_slice(), &self.device))
                .collect::<candle_core::Result<_>>()?;
            Ok(Tensor::stack(&v, 0)?)
        };
        let ids = rows(&|e| e.get_ids().to_vec())?;
        let types = rows(&|e| e.get_type_ids().to_vec())?;
        let mask = rows(&|e| e.get_attention_mask().to_vec())?;
        let hidden = self.bert.forward(&ids, &types, Some(&mask))?;
        let cls = hidden.i((.., 0))?.contiguous()?;
        let pooled = self.pooler.forward(&cls)?.tanh()?;
        let logits = self.classifier.forward(&pooled)?.squeeze(1)?;
        Ok(logits.to_vec1::<f32>()?)
    }
}
