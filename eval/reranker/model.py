"""Load, score with and save the cross-encoder exactly as hippo reads it."""
import json, pathlib, shutil
import numpy as np, torch
from tokenizers import Tokenizer
from transformers import BertConfig, BertForSequenceClassification
from safetensors.torch import load_file, save_file

DEV = "mps" if torch.backends.mps.is_available() else "cpu"


def load(folder):
    c = json.load(open(f"{folder}/config.json"))
    cfg = BertConfig(**{k: c[k] for k in ("vocab_size hidden_size num_hidden_layers num_attention_heads intermediate_size hidden_act "
        "max_position_embeddings type_vocab_size layer_norm_eps hidden_dropout_prob attention_probs_dropout_prob").split()}, num_labels=1)
    m = BertForSequenceClassification(cfg)
    sd = {k: v for k, v in load_file(f"{folder}/model.safetensors").items() if "position_ids" not in k}
    miss = m.load_state_dict(sd, strict=False)
    assert not miss.unexpected_keys and not miss.missing_keys, miss
    t = Tokenizer.from_file(f"{folder}/tokenizer.json")
    t.no_padding(); t.enable_truncation(128)
    return m, t


def clip(s, n=1000):
    b = s.encode()
    return s if len(b) <= n else b[:n].decode(errors="ignore")


def encode(tok, pairs):
    e = tok.encode_batch([(q, clip(d)) for q, d in pairs])
    return [(x.ids, x.type_ids) for x in e]


def batch(enc, dev=DEV):
    # Lengths rounded to 8 keep MPS from compiling a graph per length.
    n = -(-max(len(i) for i, _ in enc) // 8) * 8
    ids = torch.zeros(len(enc), n, dtype=torch.long); typ = ids.clone(); mask = ids.clone()
    for j, (i, t) in enumerate(enc):
        ids[j, :len(i)] = torch.tensor(i); typ[j, :len(i)] = torch.tensor(t); mask[j, :len(i)] = 1
    return dict(input_ids=ids.to(dev), token_type_ids=typ.to(dev), attention_mask=mask.to(dev))


@torch.no_grad()
def score(m, tok, pairs, bs=256, dev=DEV):
    m.eval()
    uniq = {p: i for i, p in enumerate(dict.fromkeys(pairs))}
    enc = encode(tok, list(uniq))
    order = np.argsort([len(i) for i, _ in enc], kind="stable")
    out = np.zeros(len(enc), dtype=np.float32)
    for s in range(0, len(order), bs):
        ix = order[s:s + bs]
        out[ix] = m(**batch([enc[i] for i in ix], dev)).logits[:, 0].float().cpu().numpy()
    return out[[uniq[p] for p in pairs]]


def save(m, src, out, a=1.0, b=0.0):
    """Write `src`'s folder with m's weights; scores become a * score + b."""
    out = pathlib.Path(out); out.mkdir(parents=True, exist_ok=True)
    for f in ("config.json", "tokenizer.json"):
        shutil.copy(f"{src}/{f}", out / f)
    ref = load_file(f"{src}/model.safetensors")
    sd = {k: v.detach().float().cpu().contiguous().clone() for k, v in m.state_dict().items()}
    sd["classifier.weight"] *= a
    sd["classifier.bias"] = sd["classifier.bias"] * a + b
    save_file({k: sd.get(k, v) for k, v in ref.items()}, out / "model.safetensors", metadata={"format": "pt"})
