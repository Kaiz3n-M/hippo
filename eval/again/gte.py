"""gte-small in numpy, from the weights hippo-mem ships (mean over tokens, unit length)."""
import json, struct, unicodedata
import numpy as np
from common import MODELS

D = MODELS + "/close-encoders-1/"


def _weights():
    f = open(D + "gte-small.safetensors", "rb")
    n = struct.unpack("<Q", f.read(8))[0]
    head = json.loads(f.read(n))
    body = f.read()
    t = {}
    for k, v in head.items():
        a, b = v["data_offsets"]
        t[k] = np.frombuffer(body[a:b], {"I8": np.int8, "F16": np.float16, "F32": np.float32}[v["dtype"]]).reshape(v["shape"])
    out = {}
    for k, v in t.items():
        if k.endswith(".scale"):
            continue
        w = v.astype(np.float32)
        if k + ".scale" in t:
            s = t[k + ".scale"]
            w = w * s.reshape((-1,) + (1,) * (w.ndim - 1))
        out[k] = w
    return out


W = _weights()
VOCAB = json.load(open(D + "bert-tokenizer.json"))["model"]["vocab"]


def tokens(text):
    text = "".join(c for c in unicodedata.normalize("NFD", text.lower()) if unicodedata.category(c) != "Mn")
    words, cur = [], ""
    for c in text:
        punct = (c.isascii() and not c.isalnum() and not c.isspace()) or unicodedata.category(c).startswith("P")
        if c.isspace() or punct:
            if cur:
                words.append(cur)
            cur = ""
            if punct:
                words.append(c)
        else:
            cur += c
    if cur:
        words.append(cur)
    ids = [VOCAB["[CLS]"]]
    for w in words:
        parts, i = [], 0
        while i < len(w):
            for j in range(len(w), i, -1):
                p = ("##" if i else "") + w[i:j]
                if p in VOCAB:
                    break
            else:
                parts = [VOCAB["[UNK]"]]
                break
            parts.append(VOCAB[p])
            i = j
        ids += parts
    return ids[:127] + [VOCAB["[SEP]"]]


def _lin(x, k):
    return x @ W[k + ".weight"].T + W[k + ".bias"]


def _norm(x, k):
    m = x.mean(-1, keepdims=True)
    v = ((x - m) ** 2).mean(-1, keepdims=True)
    return (x - m) / np.sqrt(v + 1e-12) * W[k + ".weight"] + W[k + ".bias"]


def encode(text):
    ids = tokens(text)
    n = len(ids)
    x = W["embeddings.word_embeddings.weight"][ids] + W["embeddings.position_embeddings.weight"][:n] + W["embeddings.token_type_embeddings.weight"][0]
    x = _norm(x, "embeddings.LayerNorm")
    for i in range(12):
        p = f"encoder.layer.{i}."
        q, k, v = (_lin(x, p + "attention.self." + s).reshape(n, 12, 32).transpose(1, 0, 2) for s in ("query", "key", "value"))
        a = q @ k.transpose(0, 2, 1) / np.sqrt(32)
        a = np.exp(a - a.max(-1, keepdims=True))
        a /= a.sum(-1, keepdims=True)
        h = (a @ v).transpose(1, 0, 2).reshape(n, 384)
        x = _norm(x + _lin(h, p + "attention.output.dense"), p + "attention.output.LayerNorm")
        m = _lin(x, p + "intermediate.dense")
        m = 0.5 * m * (1 + np.tanh(np.sqrt(2 / np.pi) * (m + 0.044715 * m ** 3)))  # gelu
        x = _norm(x + _lin(m, p + "output.dense"), p + "output.LayerNorm")
    v = x.mean(0)
    return v / np.linalg.norm(v)
