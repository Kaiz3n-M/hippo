"""Time and size: python3 cost.py WORLDS.json FILL.json --home DIR --bin base=PATH --bin new=PATH [--rounds 40]

For each language a store of its facts in every wording, and one of these with FILL's 1,000 unrelated English notes: the size of the index snapshot,
the time of the prompt hook, of `recall` by the server and of saving, builds by turns, medians. Stdlib only.
"""
import argparse
import json
import os
import pathlib
import shutil
import statistics
import tempfile
import time

import run


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("worlds")
    ap.add_argument("fill")
    ap.add_argument("--home", required=True, type=os.path.abspath)
    ap.add_argument("--bin", action="append", required=True)
    ap.add_argument("--rounds", type=int, default=40)
    ap.add_argument("--langs", default="en,zh,ja,ko,de,es,it,pt,fr,ru")
    a = ap.parse_args()
    bins = dict((k, os.path.abspath(v)) for k, v in (b.split("=", 1) for b in a.bin))
    W, tmp = json.load(open(a.worlds, encoding="utf-8")), tempfile.mkdtemp(prefix="hippo-cost-")
    notes = [json.loads(x) for x in open(a.fill, encoding="utf-8")]
    notes = [n["text"] if isinstance(n, dict) else n for n in notes][:1000]
    for lang in a.langs.split(","):
        facts = [x for f in W for x in W[f].get(lang, {"facts": []})["facts"]]
        texts = [x[k] for k in ("t", "again", "q", "p") for x in facts]
        asks = [x[k] for x in facts for k in ("q", "p")] + [x for f in W for x in W[f].get(lang, {"off": []})["off"]]
        for name, mems in ((lang, texts), (lang + "+1000", texts + notes)):
            size, save, hook, ask, up = {}, {}, {b: [] for b in bins}, {b: [] for b in bins}, {}
            for b in bins:
                db, log = f"{tmp}/{b}-{name}.db", []
                s = up[b] = run.Server(bins[b], a.home, db, log)
                t = time.perf_counter()
                for m in mems:
                    s.call("remember", text=m)
                save[b] = 1e3 * (time.perf_counter() - t) / len(mems)
                s.call("recall", query="warm up")
                run.wait(db)
            for n in range(a.rounds):
                for b in sorted(bins, reverse=n % 2 == 1):
                    q, db = asks[n * 7 % len(asks)], f"{tmp}/{b}-{name}.db"
                    t = time.perf_counter()
                    p = run.subprocess.run([bins[b], "hook", "prompt", "--namespace", run.NS], input=json.dumps({"prompt": q, "cwd": tmp}), capture_output=True, text=True, env=run.env(a.home, db), cwd=tmp)
                    hook[b].append(1e3 * (time.perf_counter() - t))
                    assert not p.returncode, p.stderr
                    t = time.perf_counter()
                    up[b].call("recall", query=q)
                    ask[b].append(1e3 * (time.perf_counter() - t))
            for b in bins:
                up[b].close()
                size[b] = sum(p.stat().st_size for p in pathlib.Path(f"{tmp}/{b}-{name}.db-index").glob("*.idx")) / 1e3
            m = statistics.median
            print(f"{name:8} {len(mems)} notes | " + " | ".join(f"{b}: index {size[b]:.0f} kB, save {save[b]:.1f} ms, hook {m(hook[b]):.0f} ms, recall {m(ask[b]):.0f} ms" for b in bins), flush=True)
    shutil.rmtree(tmp)


if __name__ == "__main__":
    main()
