"""Vectors of the three encoders in PyTorch, with the very weights of FILES (convert.py), for the test `the_set_matches_the_reference`:

    python3 eval/encoders3/reference.py MODELS FILES OUT.json
    python3 eval/encoders3/reference.py tiny      (the numbers in the test `tiny_encoders_give_pytorchs_numbers` of src/rerank.rs)

MODELS as for convert.py, for the configs only. Python 3.12, torch 2.16.0, transformers 5.27.1.
"""
import json
import os
import sys

import torch
from safetensors.torch import load_file
from tokenizers import Tokenizer
from transformers import BertConfig, BertModel, MPNetConfig, MPNetModel

R = os.path.dirname(os.path.abspath(__file__))
ASKS = "Represent this sentence for searching relevant passages: "
OTHER = [
    "", " ", "a", "?", "...", "\n\n\t", "🚀", "🚀🔥 déploiement réussi 👩‍💻", "naïve café, Zürich, São Paulo, Łódź, İstanbul, Ærøskøbing",
    "Der Bäcker an der Weißenburger Straße öffnet um 6 Uhr früh.", "L'été dernier, nous avons loué une maison près d'Aix-en-Provence.",
    "Моя сестра живёт в Новосибирске и работает врачом.", "Η συνάντηση είναι την Τρίτη στις 10 το πρωί.", "私の妹は大阪に住んでいて、毎週末に山に登ります。",
    "会议改到星期四下午三点。", "회의는 목요일 오후 세 시입니다.", "الاجتماع يوم الخميس الساعة الثالثة", "הפגישה ביום חמישי בשלוש", "मेरी बहन दिल्ली में रहती है।",
    "ก็การประชุมเลื่อนไปวันพฤหัสบดี", "e\u0301 and é, ﬁ and fi, Ⅳ and IV, ½, ™, zero\u200bwidth, no\u00a0break", "∑ᵢ xᵢ² ≤ ε ⇒ ‖x‖ → 0", "x" * 300, "ab " * 400, "🙂" * 200,
    "漢字" * 200, "https://example.com/a/b?c=d&e=%20f#g", "fn main() { println!(\"{:?}\", std::env::args()); }", "SELECT * FROM t WHERE a = 'b' -- c",
    "[CLS] and [SEP] and <s> </s> <mask> [UNK] <pad> [PAD] in the text", "0123456789" * 30, "UPPER lower MiXeD", "tab\there\r\nand a line",
]


def texts():
    d = json.load(open(R + "/../dataset.json", encoding="utf-8"))
    mem, qs = [m["text"] for m in d["memories"]], [q["q"] for q in d["queries"]]
    long = [" ".join(mem[i:i + n]) for i, n in zip(range(0, 60), [2, 3, 5, 8, 13, 21] * 10)]
    out = list(dict.fromkeys(OTHER + long + [m for i, m in enumerate(mem) if i % max(1, len(mem) // 150) == 0] + [q for i, q in enumerate(qs) if i % max(1, len(qs) // 100) == 0]))
    return [clip(t) for t in out]


def clip(t):  # as hippo does before it splits a text into tokens
    b = t.encode()
    return t if len(b) <= 1000 else b[:1000].decode(errors="ignore")


class Enc:
    def __init__(s, models, files, name, repo, words):
        c = json.load(open(f"{models}/{repo.replace('/', '__')}/config.json"))
        w = load_file(f"{files}/{name}.safetensors")
        w = {k: (v.float() * w[k + ".scale"][:, None] if k + ".scale" in w else v.float()) for k, v in w.items() if not k.endswith(".scale")}
        s.dense = w.pop("dense.linear.weight", None)
        c["max_position_embeddings"] = 130
        mp = c["model_type"] == "mpnet"
        cls, conf = (MPNetModel, MPNetConfig) if mp else (BertModel, BertConfig)
        s.m = cls(conf(**{k: v for k, v in c.items() if k not in ("model_type", "torch_dtype", "transformers_version")}), add_pooling_layer=False).eval()
        r = s.m.load_state_dict(w, strict=False)
        assert not r.unexpected_keys and all("position_ids" in k for k in r.missing_keys), r
        s.t = Tokenizer.from_file(f"{files}/{words}")
        s.t.no_padding()
        s.t.enable_truncation(128)

    @torch.no_grad()
    def __call__(s, text):
        h = s.m(input_ids=torch.tensor([s.t.encode(text).ids])).last_hidden_state[0].mean(0)
        if s.dense is not None:
            h = s.dense @ h
        return torch.nn.functional.normalize(h, dim=0).tolist()


def tiny():
    """An MPNet and a BERT of 2 layers by 24 with bytes from xorshift32 as weights, on 100 and 7 tokens: sum over the tokens' states."""
    x = 12345

    def byte():
        nonlocal x
        x ^= x << 13 & 0xFFFFFFFF
        x ^= x >> 17
        x ^= x << 5 & 0xFFFFFFFF
        return x % 255 - 127

    base = dict(vocab_size=50, hidden_size=24, num_hidden_layers=2, num_attention_heads=3, intermediate_size=96, hidden_act="gelu", max_position_embeddings=130, layer_norm_eps=1e-5)
    for m in (MPNetModel(MPNetConfig(**base, pad_token_id=1, relative_attention_num_buckets=32), add_pooling_layer=False),
              BertModel(BertConfig(**base, type_vocab_size=2), add_pooling_layer=False)):
        m.eval()
        x = 12345
        with torch.no_grad():
            for k, p in sorted(m.named_parameters()):
                v = torch.tensor([byte() for _ in range(p.numel())]).float().reshape(p.shape)
                p.copy_(v / 64 if p.ndim == 1 else v * torch.tensor([(i % 5 + 1) / 512 for i in range(p.shape[0])])[:, None])
            for n in (100, 7):
                h = m(input_ids=torch.tensor([[(i * 7 + n) % 50 for i in range(n)]])).last_hidden_state[0].sum(0)
                print(type(m).__name__, n, [round(float(v), 4) for v in h])


if __name__ == "__main__":
    if sys.argv[1:] == ["tiny"]:
        sys.exit(tiny())
    models, files, to = sys.argv[1:]
    t = texts()
    gte = Enc(models, files, "gte-small", "thenlper/gte-small", "bert-tokenizer.json")
    leaf = Enc(models, files, "mdbr-leaf-mt", "MongoDB/mdbr-leaf-mt", "bert-tokenizer.json")
    mpnet = Enc(models, files, "all-mpnet-base-v2", "sentence-transformers/all-mpnet-base-v2", "mpnet-tokenizer.json")
    json.dump({"texts": t, "gte": [gte(x) for x in t], "leaf": [leaf(x) for x in t], "leaf_asks": [leaf(clip(ASKS + x)) for x in t], "mpnet": [mpnet(x) for x in t]}, open(to, "w"))
    n = [len(gte.t.encode(x).ids) for x in t]
    print(len(t), "texts,", sum(x == 128 for x in n), "of 128 tokens or more,", sum(not x.isascii() for x in t), "not ASCII")
