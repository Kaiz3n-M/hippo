#!/usr/bin/env python3
"""What a counting prompt brings along that has nothing to do with it.

    python3 eval/counting/noise.py path/to/hippo [--json out.json]

For every prompt in eval/counting/coding.json (built by build.py), against
that file's store in a throwaway HIPPO_HOME:

- hook: what the prompt hook injects (`hippo hook prompt` in a git repo
  named after the prompt's project), as Claude Code would see it;
- mcp: what `recall` without k returns (`hippo bench --dump`, "default");
- k10: what `recall(k: 10)` returns (same dump, "k10").

A memory outside the prompt's labels is irrelevant. Prints, per path, the
mean number of memories shown and of irrelevant ones per prompt, how many
prompts show at least one irrelevant memory, and how many labelled memories
are shown in all. Needs HIPPO_MODELS (a folder holding the models, as in
~/.hippo/models) so nothing is downloaded and ~/.hippo is never touched.

Stdlib only.
"""

import argparse
import json
import os
import re
import subprocess
import sys
import tempfile

HERE = os.path.dirname(os.path.abspath(__file__))


def run(cmd, env, stdin=None, cwd=None):
    r = subprocess.run(cmd, env=env, input=stdin, capture_output=True, text=True, cwd=cwd)
    if r.returncode != 0:
        sys.exit(f"{' '.join(cmd)} failed: {r.stderr}")
    return r.stdout


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("hippo")
    ap.add_argument("--data", default=os.path.join(HERE, "coding.json"))
    ap.add_argument("--json", help="write per-prompt results here")
    ap.add_argument("--quiet", action="store_true", help="totals only")
    ap.add_argument("--no-rerank", action="store_true", help="first stage only (HIPPO_NO_RERANK)")
    ap.add_argument("--no-model", action="store_true", help="keywords only (HIPPO_NO_MODEL)")
    args = ap.parse_args()
    hippo = os.path.abspath(args.hippo)
    data = json.load(open(args.data, encoding="utf-8"))
    by_text = {m["text"]: m["id"] for m in data["memories"]}
    models = os.environ.get("HIPPO_MODELS")
    if not models:
        sys.exit("set HIPPO_MODELS to a folder holding the models")
    rows = {q["id"]: {"q": q["q"], "ns": q["namespace"], "rel": q["expected"]} for q in data["queries"]}

    with tempfile.TemporaryDirectory() as tmp:
        home = os.path.join(tmp, "home")
        os.makedirs(home)
        os.symlink(os.path.abspath(models), os.path.join(home, "models"))
        env = {k: v for k, v in os.environ.items() if not k.startswith("HIPPO_")}
        env["HIPPO_HOME"] = home
        if args.no_rerank:
            env["HIPPO_NO_RERANK"] = "1"
        if args.no_model:
            env["HIPPO_NO_MODEL"] = "1"
        # The MCP path: bench ingests the same store and dumps each reply.
        dump = os.path.join(tmp, "dump.jsonl")
        run([hippo, "bench", args.data, "--dump", dump], env)
        for line in open(dump, encoding="utf-8"):
            r = json.loads(line)
            rows[r["id"]]["mcp"] = r["default"]["ids"]
            rows[r["id"]]["k10"] = r["k10"]["ids"]
        # The hook path, on a store imported into HIPPO_HOME.
        jl = os.path.join(tmp, "store.jsonl")
        with open(jl, "w", encoding="utf-8") as f:
            for m in data["memories"]:
                f.write(json.dumps({"namespace": m["namespace"], "text": m["text"], "key": m["key"]}) + "\n")
        run([hippo, "import", jl], env)
        for ns in {q["namespace"] for q in data["queries"]}:
            os.makedirs(os.path.join(tmp, ns))
            run(["git", "init", "-q"], env, cwd=os.path.join(tmp, ns))
        for q in data["queries"]:
            cwd = os.path.join(tmp, q["namespace"])
            payload = json.dumps({"cwd": cwd, "session_id": "noise", "prompt": q["q"]})
            out = run([hippo, "hook", "prompt"], env, stdin=payload, cwd=cwd)
            shown = []
            for l in out.splitlines():
                if re.match(r"(\[flagged[^\]]*\] )?#\d+ ", l):
                    hit = [i for t, i in by_text.items() if t in l]
                    shown.append(max(hit, key=lambda i: len(next(t for t, j in by_text.items() if j == i)))
                                 if hit else "?")
            rows[q["id"]]["hook"] = shown

    mode = "keywords only" if args.no_model else "no reranker" if args.no_rerank else "default models"
    print(f"{len(rows)} prompts · {args.hippo} · {mode}")
    print("| path | shown per prompt | irrelevant per prompt | prompts with any irrelevant | labelled shown |")
    print("|---|---:|---:|---:|---:|")
    for path in ("hook", "mcp", "k10"):
        n = len(rows)
        shown = sum(len(r[path]) for r in rows.values())
        bad = sum(sum(i not in r["rel"] for i in r[path]) for r in rows.values())
        anyb = sum(any(i not in r["rel"] for i in r[path]) for r in rows.values())
        good = sum(sum(i in r["rel"] for i in r[path]) for r in rows.values())
        print(f"| {path} | {shown / n:.2f} | {bad / n:.2f} | {anyb} of {n} | {good} |")
    if not args.quiet:
        print("\nper prompt (hook): shown / irrelevant, irrelevant ids")
        for qid, r in rows.items():
            bad = [i for i in r["hook"] if i not in r["rel"]]
            print(f"  {qid} {len(r['hook'])}/{len(bad)} {' '.join(bad)}  {r['q']}")
    if args.json:
        json.dump(rows, open(args.json, "w"), indent=1)


if __name__ == "__main__":
    main()
