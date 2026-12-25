"""Does English stay as it is? Two builds, the same calls, every byte compared.

    python3 same.py OUT.json --home DIR --bin base=PATH --bin new=PATH SET.json...

For every namespace asked in: the store filled through `remember` (every reply), the tool list, `recall` for every --every-th question, the prompt
hook for the same ones, the session brief and the stored index's words. For all files together: `hippo extract` of every text, and `hippo bench`
of the --bench files without its lines of time. Servers' stderr and exit status go to OUT.json. Stdlib only.
"""
import argparse
import json
import os
import re
import shutil
import tempfile

import run


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("out")
    ap.add_argument("sets", nargs="+")
    ap.add_argument("--home", required=True, type=os.path.abspath)
    ap.add_argument("--bin", action="append", required=True)
    ap.add_argument("--bench", action="append", default=[])
    ap.add_argument("--said", action="append", default=[], help="JSON lines with a `prompt`, for extract")
    ap.add_argument("--every", type=int, default=1)
    a = ap.parse_args()
    bins = dict((k, os.path.abspath(v)) for k, v in (b.split("=", 1) for b in a.bin))
    tmp, log, got = tempfile.mkdtemp(prefix="hippo-same-"), [], {b: {} for b in bins}
    cwd = f"{tmp}/cwd"
    os.makedirs(cwd)
    for d in ("home", "claude"):
        os.makedirs(f"{a.home}/{d}", exist_ok=True)

    def cli(b, args, db, text=None):
        p = run.subprocess.run([bins[b], *args], input=text, capture_output=True, text=True, env=run.env(a.home, db), cwd=cwd, timeout=900)
        if p.returncode or p.stderr.strip():
            log.append({"args": args, "exit": p.returncode, "stderr": p.stderr[-500:]})
        return p.stdout

    texts = [json.loads(x)["prompt"] for f in a.said for x in open(f, encoding="utf-8")]
    for f in a.sets:
        data = json.load(open(f, encoding="utf-8"))
        texts += [m["text"] for m in data["memories"]] + [q["q"] for q in data["queries"]]
        for ns in sorted({q["namespace"] for q in data["queries"]}):
            qs = [q["q"] for q in data["queries"] if q["namespace"] == ns][:: a.every]
            mems = [m for m in data["memories"] if m["namespace"] in (ns, "global")]
            for b in bins:
                run.NS = ns
                db = f"{tmp}/{b}.db"
                shutil.rmtree(db + "-index", ignore_errors=True)
                for x in ("", "-wal", "-shm"):
                    if os.path.exists(db + x):
                        os.remove(db + x)
                g, k = got[b], os.path.basename(f) + " " + ns
                s = run.Server(bins[b], a.home, db, log)
                g["tools"] = json.dumps(s.rq("tools/list", {}))
                for n, m in enumerate(mems):
                    g[k, "remember", n] = s.call("remember", text=m["text"], namespace=m["namespace"], **({"key": m["key"]} if m.get("key") else {}))
                s.call("recall", query="warm up")
                run.wide.wait(db)
                for q in qs:
                    g[k, "recall", q] = s.call("recall", query=q)
                s.close()
                for q in qs:
                    g[k, "hook", q] = cli(b, ["hook", "prompt", "--namespace", ns], db, json.dumps({"prompt": q, "cwd": cwd, "session_id": "s"}))
                g[k, "brief", 0] = cli(b, ["hook", "session-start", "--namespace", ns], db, json.dumps({"cwd": cwd, "session_id": "s"}))
    for b in bins:
        got[b]["extract", "", ""] = cli(b, ["extract"], f"{tmp}/none.db", "".join(json.dumps(t) + "\n" for t in texts))
        for f in a.bench:
            r = cli(b, ["bench", os.path.abspath(f)], f"{tmp}/none.db")
            got[b]["bench", f, ""] = "\n".join(x for x in r.splitlines() if not re.search(r"\bms\b|\bp50\b", x))
    one, two = list(bins)
    kinds = {}
    for k, v in got[one].items():
        x = kinds.setdefault(k if isinstance(k, str) else k[1] if k[0] not in ("extract", "bench") else k[0], [0, 0, []])
        x[0] += 1
        if got[two][k] != v:
            x[1] += 1
            x[2].append([str(k), v[:1500], got[two][k][:1500]])
    shutil.rmtree(tmp)
    json.dump({"kinds": kinds, "log": log}, open(a.out, "w"), indent=1)
    for k, (n, d, _) in kinds.items():
        print(f"{k}: {n} compared, {d} different")
    print("texts through extract:", len(texts), "| entries with a non-zero exit or stderr:", sum(bool(x["exit"] or x["stderr"].strip()) for x in log))


if __name__ == "__main__":
    main()
