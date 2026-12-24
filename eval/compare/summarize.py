#!/usr/bin/env python3
"""Print the comparison tables from a directory of runs.

    python3 summarize.py RUNS [--json out.json]

RUNS holds run.py outputs named <system>.<set>[.<shard>].jsonl, with set one
of dataset, heldout, locomo, qa50 (LongMemEval, the QA questions), and hippo's own
`hippo bench` outputs as hippo.<set>.txt (hippo.dataset_sweep.txt and
hippo.heldout_sweep.txt from `--sweep`). Stdlib only.
"""

import argparse
import glob
import json
import os
import re
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import score  # noqa: E402

EVAL = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
# ai_memory_rerank and ai_memory_fts are ai_memory runs on a server with its local
# reranker on, and with embeddings off
SYSTEMS = ["claude_mem", "agentmemory", "mcp_memory_service", "basic_memory", "server_memory",
           "ai_memory", "ai_memory_rerank", "ai_memory_fts",
           # hippo_memory_kw is hippo_memory without its embedder, _hook what its prompt hook adds,
           # _cos the same recall with the best cosine as its score
           "hippo_memory", "hippo_memory_kw", "hippo_memory_hook", "hippo_memory_cos"]


def runs(d, system, name):
    paths = sorted(glob.glob(os.path.join(d, f"{system}.{name}.jsonl")) +
                   glob.glob(os.path.join(d, f"{system}.{name}.[0-9]*.jsonl")))
    return score.load(paths) if paths else (None, None)


def hippo_ranking(path):
    """The hippo row of `hippo bench`'s ranking table: any@1, any@5, any@10, all@5, all@10, ndcg@10."""
    if not os.path.exists(path):
        return None
    for line in open(path):
        if line.startswith("| hippo: hybrid + cross-encoder rerank |"):
            v = [float(x) for x in line.strip().strip("|").split("|")[1:]]
            return {"any@1": v[0], "any@5": v[1], "any@10": v[2], "all@10": v[4], "ndcg@10": v[5]}
    return None


def hippo_rates(path, header):
    """answered / off-topic / near miss from the first block whose title contains `header`."""
    if not os.path.exists(path):
        return None
    text = open(path).read()
    i = text.find(header)
    if i < 0:
        return None
    m = re.search(r"answered (\d+)% · off-topic abstained (\d+)% · near-miss abstained (\d+)%", text[i:])
    return {"answered": int(m[1]) / 100, "offtopic_silent": int(m[2]) / 100, "nearmiss_silent": int(m[3]) / 100}


def hippo_meta(d, name):
    txt, tim = os.path.join(d, f"hippo.{name}.txt"), os.path.join(d, f"hippo.{name}.time")
    out = {}
    if os.path.exists(txt):
        m = re.search(r"ingest ([\d.]+) ms/memory · recall p50 ([\d.]+) ms", open(txt).read())
        if m:
            out.update(ingest_ms_per_memory=float(m[1]), query_ms_p50=float(m[2]))
    if os.path.exists(tim):
        t = open(tim).read()
        m = re.search(r"(\d+)\s+maximum resident set size", t)
        if m:
            out["peak_rss_mb"] = round(int(m[1]) / 2**20, 1)
        sizes = [int(n) for n, f in re.findall(r"\s(\d+) \w{3} +\d+ +[\d:]+ (\S+)\n", t) if ".db" in f
                 and not f.endswith(".json")]
        if sizes:
            out["disk_bytes"] = sum(sizes)
    return out


def pct(v):
    return "–" if v is None else f"{100 * v:.1f}%"


def f3(v):
    return "–" if v is None else f"{v:.3f}"


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("runs")
    ap.add_argument("--json")
    a = ap.parse_args()
    d, res = a.runs, {}
    order = {n: [q["id"] for q in json.load(open(os.path.join(EVAL, f)))["queries"]]
             for n, f in (("dataset", "dataset.json"), ("heldout", "heldout_dataset.json"))}

    for name in ("dataset", "heldout", "locomo", "qa50"):
        print(f"\n## ranking, {name} (no abstention)\n")
        print("| system | n | any@1 | any@5 | any@10 | all@10 | NDCG@10 | returned nothing |")
        print("|---|---:|---:|---:|---:|---:|---:|---:|")
        h = hippo_ranking(os.path.join(d, f"hippo.{name}.txt"))
        if h:
            print(f"| hippo | | {f3(h['any@1'])} | {f3(h['any@5'])} | {f3(h['any@10'])} | {f3(h['all@10'])} | "
                  f"{f3(h['ndcg@10'])} | |")
            res.setdefault("hippo", {})[f"ranking_{name}"] = h
        for s in SYSTEMS:
            rows, metas = runs(d, s, name)
            if not rows:
                continue
            r = score.retrieval(rows)
            res.setdefault(s, {})[f"ranking_{name}"] = r
            res[s][f"meta_{name}"] = score.merge_meta(metas, rows)
            print(f"| {s} | {r['n']} | {f3(r['any@1'])} | {f3(r['any@5'])} | {f3(r['any@10'])} | {f3(r['all@10'])} | "
                  f"{f3(r['ndcg@10'])} | {pct(r['returned_nothing'])} |")

    for name in ("dataset", "heldout"):
        print(f"\n## abstention, {name}: test half (odd-numbered questions)\n")
        print("| system | setting | answered | off-topic silent | near-miss silent |")
        print("|---|---|---:|---:|---:|")
        hs = hippo_rates(os.path.join(d, f"hippo.{name}_sweep.txt"), "with the shipped defaults")
        hs_t = hippo_rates(os.path.join(d, f"hippo.{name}_sweep.txt"), "test (held out)")
        if hs:
            # the second "shipped defaults" block is the test half
            text = open(os.path.join(d, f"hippo.{name}_sweep.txt")).read()
            j = text.find("with the shipped defaults", text.find("with the shipped defaults") + 1)
            m = re.search(r"answered (\d+)% · off-topic abstained (\d+)% · near-miss abstained (\d+)%", text[j:])
            hs = {"answered": int(m[1]) / 100, "offtopic_silent": int(m[2]) / 100, "nearmiss_silent": int(m[3]) / 100}
            print(f"| hippo | shipped threshold | {pct(hs['answered'])} | {pct(hs['offtopic_silent'])} | "
                  f"{pct(hs['nearmiss_silent'])} |")
            print(f"| hippo | threshold tuned on dev | {pct(hs_t['answered'])} | {pct(hs_t['offtopic_silent'])} | "
                  f"{pct(hs_t['nearmiss_silent'])} |")
            res.setdefault("hippo", {})[f"abstention_{name}"] = {"shipped": hs, "tuned": hs_t}
        for s in SYSTEMS:
            rows, _ = runs(d, s, name)
            if not rows:
                continue
            t = score.rates([r for r in rows if order[name].index(r["id"]) % 2 == 1])
            sw = score.sweep(rows, order[name])
            res[s][f"abstention_{name}"] = {"default": t, "sweep": sw}
            print(f"| {s} | as shipped | {pct(t['answered'])} | {pct(t['offtopic_silent'])} | "
                  f"{pct(t['nearmiss_silent'])} |")
            if sw:
                x = sw["test"]
                print(f"| {s} | threshold {sw['tau']:.3g} tuned on dev | {pct(x['answered'])} | "
                      f"{pct(x['offtopic_silent'])} | {pct(x['nearmiss_silent'])} |")

    print("\n## LoCoMo adversarial questions (should get nothing)\n")
    for s in SYSTEMS:
        rows, _ = runs(d, s, "locomo")
        if rows:
            adv = [r for r in rows if r["kind"] == "unknown"]
            print(f"- {s}: silent on {pct(sum(not r['ranked'] for r in adv) / len(adv))} of {len(adv)}")

    print("\n## resources\n")
    print("| system | set | ingest ms/memory | query p50 ms | p95 | disk per 1k memories | peak RSS MB |")
    print("|---|---|---:|---:|---:|---:|---:|")
    for name in ("dataset", "locomo", "qa50"):
        hm = hippo_meta(d, name)
        if hm:
            disk = hm.get("disk_bytes")
            n_mem = {"dataset": 219, "locomo": 5882, "qa50": 24954}.get(name)
            per_k = f"{disk / n_mem * 1000 / 2**20:.2f} MB" if disk and n_mem else (disk or "–")
            print(f"| hippo | {name} | {hm.get('ingest_ms_per_memory')} | {hm.get('query_ms_p50')} | | "
                  f"{per_k} | {hm.get('peak_rss_mb')} |")
        for s in SYSTEMS:
            rows, metas = runs(d, s, name)
            if not rows or not metas:
                continue
            m = score.merge_meta(metas, rows)
            per_k = (m["disk_bytes"] or 0) / max(m["memories_ingested"], 1) * 1000 / 2**20
            print(f"| {s} | {name} | {m['ingest_ms_per_memory']} | {m['query_ms_p50']} | {m['query_ms_p95']} | "
                  f"{per_k:.2f} MB | {m['peak_rss_mb']} |")
    if a.json:
        json.dump(res, open(a.json, "w"), indent=1, default=str)


if __name__ == "__main__":
    main()
