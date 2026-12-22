"""Drop every training group or pair that shares a 5-word sequence between
questions, or a 6-word sequence between texts, with anything in eval/, LoCoMo
or LongMemEval. Held-out halves of eval/procedural and eval/staleness are not
opened: their file names are listed and skipped.
usage: contamination.py REPO LOCOMO_JSON LME_JSON DATA_OUT_DIR"""
import json, pathlib, re, sys
repo, locomo, lme, out = map(pathlib.Path, sys.argv[1:])
W = re.compile(r"[a-z0-9]+")
grams = lambda s, n: (lambda w: {hash(tuple(w[i:i + n])) for i in range(len(w) - n + 1)} if len(w) >= n else ({hash(tuple(w))} if len(w) >= 3 else set()))(W.findall(s.lower()))


def strings(x):
    if isinstance(x, str): yield x
    elif isinstance(x, dict):
        for v in x.values(): yield from strings(v)
    elif isinstance(x, list):
        for v in x: yield from strings(v)


skip = [p for p in repo.glob("eval/**/*") if p.parts[len(repo.parts) + 1] in ("procedural", "staleness", "reranker", "longmemeval") or "summary" in p.name]
files = [p for p in repo.glob("eval/**/*") if p.is_file() and p not in skip and p.suffix in (".json", ".jsonl", ".py", ".md")] + [locomo, lme]
ev5, ev6 = set(), set()
for p in files:
    if p.suffix == ".json": src = strings(json.load(open(p)))
    elif p.suffix == ".jsonl": src = (s for l in open(p) for s in strings(json.loads(l)))
    else: src = re.findall(r'"([^"\n]{8,})"', p.read_text())
    for s in src:
        ev5 |= grams(s, 5); ev6 |= grams(s, 6)
print(len(files), "evaluation files,", len(ev6), "6-grams;", "not opened:", sorted({"/".join(p.parts[len(repo.parts):len(repo.parts) + 2]) for p in skip}))
for name in ("groups.jsonl", "keep.jsonl"):
    kept, n, why = [], 0, {}
    for l in open(out / name):
        n += 1
        g = json.loads(l)
        q, docs = (g["q"], g["docs"]) if isinstance(g, dict) else (g[0], [g[1]])
        src = g["src"] if isinstance(g, dict) else "keep"
        if grams(q, 5) & ev5: why[src, "question"] = why.get((src, "question"), 0) + 1; continue
        bad = [bool(grams(d, 6) & ev6) for d in docs]
        if any(bad):
            why[src, "text"] = why.get((src, "text"), 0) + sum(bad)
            if isinstance(g, list) or any(b and y for b, y in zip(bad, g["labels"])): continue
            for f in ("docs", "labels", "fs", "no"):
                if f in g: g[f] = [v for v, b in zip(g[f], bad) if not b]
            if len(g["docs"]) < 3: continue
        kept.append(json.dumps(g, ensure_ascii=False))
    (out / name).write_text("\n".join(kept) + "\n")
    print(name, n, "->", len(kept), why)
