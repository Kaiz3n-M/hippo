"""The files of the three encoders as hippo reads them, made from what their publishers ship.

    python3 eval/encoders3/convert.py MODELS OUT

MODELS holds thenlper__gte-small, MongoDB__mdbr-leaf-mt and sentence-transformers__all-mpnet-base-v2, each at the revision below
(config.json, tokenizer.json, model.safetensors, 2_Dense/model.safetensors). One byte per weight and a scale a row, half floats for
vectors. Left out: poolers, and position tables past the 128 tokens hippo reads. The two BERTs share their word list. Same input,
same bytes. Python 3.12, numpy, safetensors.
"""
import hashlib
import os
import shutil
import sys

import numpy as np
from safetensors.numpy import load_file, save_file

FROM = {
    "gte-small": ("thenlper/gte-small", "17e1f347d17fe144873b1201da91788898c639cd"),
    "mdbr-leaf-mt": ("MongoDB/mdbr-leaf-mt", "1ed41b22ce166d66c24f88ebfc340e1f03adb20f"),
    "all-mpnet-base-v2": ("sentence-transformers/all-mpnet-base-v2", "e8c3b32edf5434bc2275fc9bab85f82640a19130"),
}


def convert(d, to):
    out = {}
    for f in ("/model.safetensors", "/2_Dense/model.safetensors"):
        for k, v in (load_file(d + f).items() if os.path.exists(d + f) else ()):
            if "pooler" in k or "position_ids" in k:
                continue
            k = f"dense.{k}" if "Dense" in f else k
            v = v.astype(np.float32)
            if "position_embeddings" in k:
                v = v[:130]  # mpnet counts from 2
            if v.ndim == 2:
                u = np.maximum(np.abs(v).max(1, keepdims=True), 1e-9) / 127
                out[k], out[k + ".scale"] = np.round(v / u).astype(np.int8), u[:, 0].astype(np.float32)
            else:
                out[k] = v.astype(np.float16)
    save_file(out, to)


if __name__ == "__main__":
    models, o = sys.argv[1:]
    os.makedirs(o, exist_ok=True)
    folder = {n: f"{models}/{r.replace('/', '__')}" for n, (r, _) in FROM.items()}
    for n, d in folder.items():
        convert(d, f"{o}/{n}.safetensors")
    assert open(folder["gte-small"] + "/tokenizer.json", "rb").read() == open(folder["mdbr-leaf-mt"] + "/tokenizer.json", "rb").read()
    shutil.copyfile(folder["gte-small"] + "/tokenizer.json", o + "/bert-tokenizer.json")
    shutil.copyfile(folder["all-mpnet-base-v2"] + "/tokenizer.json", o + "/mpnet-tokenizer.json")
    for f in sorted(os.listdir(o)):
        b = open(f"{o}/{f}", "rb").read()
        print(hashlib.sha256(b).hexdigest(), f"{len(b):>11,}", f)
