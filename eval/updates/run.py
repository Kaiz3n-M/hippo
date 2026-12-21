#!/usr/bin/env python3
"""Facts that changed: does the reply put the current value first, and mark
the old one?

    HIPPO_MODELS=~/.hippo/models python3 eval/updates/run.py path/to/hippo [dev|test] [--json out.json]

For every question of eval/updates/{dev,test}.json (built by build.py),
against that file's store in a throwaway HIPPO_HOME:

- recall: what `recall` without k returns (`hippo bench --dump`, "default");
- hook: what the prompt hook injects (`hippo hook prompt` in a git repo
  named after the question's project).

Per kind ("now", "past", "other", "offtopic"):

- first: the first memory shown is an expected one (for "now", one that
  states the current value);
- some: an expected memory is shown at all;
- old above: a memory that states only the old value comes before every
  current one ("now" only);
- marked: of the old memories shown beside a current one, the share marked
  "superseded by" (recall only);
- silent: nothing shown ("offtopic").

Needs HIPPO_MODELS (a folder holding the models) so nothing is downloaded
and ~/.hippo is never touched. Stdlib only.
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


def shown_ids(out, by_text):
    """Memory ids in the order a hook's output shows them."""
    ids = []
    for line in out.splitlines():
        if re.match(r"(\[flagged[^\]]*\] )?#\d+ ", line):
            hit = [i for t, i in by_text.items() if t in line]
            ids.append(max(hit, key=lambda i: len(next(t for t, j in by_text.items() if j == i))) if hit else "?")
    return ids


def score(rows):
    kinds = {}
    for r in rows:
        k = kinds.setdefault(r["kind"], {"n": 0, "first": 0, "some": 0, "old_above": 0, "pairs": 0, "marked": 0,
                                         "silent": 0})
        k["n"] += 1
        shown = r["shown"]
        want = r["current"] if r["kind"] == "now" and r["current"] else r["expected"]
        if not shown:
            k["silent"] += 1
            continue
        k["first"] += shown[0] in want
        k["some"] += any(i in want for i in shown)
        if r["kind"] == "now":
            cur = [shown.index(i) for i in r["current"] if i in shown]
            old = [shown.index(i) for i in r["old"] if i in shown]
            if old and (not cur or min(old) < min(cur)):
                k["old_above"] += 1
            if old and cur and r.get("marked") is not None:
                for i in r["old"]:
                    if i in shown:
                        k["pairs"] += 1
                        k["marked"] += i in r["marked"]
    return kinds


def table(name, kinds):
    print(f"\n{name}")
    print("| kind | n | first | some | old above current | old marked | silent |")
    print("|---|---:|---:|---:|---:|---:|---:|")
    for kind in ("now", "past", "other", "offtopic"):
        k = kinds.get(kind)
        if not k:
            continue
        marked = f"{k['marked']} of {k['pairs']}" if kind == "now" and k["pairs"] else "–"
        old = str(k["old_above"]) if kind == "now" else "–"
        print(f"| {kind} | {k['n']} | {k['first']} | {k['some']} | {old} | {marked} | {k['silent']} |")


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("hippo")
    ap.add_argument("half", nargs="?", default="dev", choices=["dev", "test"])
    ap.add_argument("--json", help="write per-question results here")
    ap.add_argument("--failures", action="store_true", help="list the questions whose first memory is wrong")
    args = ap.parse_args()
    hippo = os.path.abspath(args.hippo)
    path = os.path.join(HERE, f"{args.half}.json")
    data = json.load(open(path, encoding="utf-8"))
    by_text = {m["text"]: m["id"] for m in data["memories"]}
    text_of = {m["id"]: m["text"] for m in data["memories"]}
    models = os.environ.get("HIPPO_MODELS")
    if not models:
        sys.exit("set HIPPO_MODELS to a folder holding the models")
    qs = {q["id"]: q for q in data["queries"]}
    recall, hook = [], []

    with tempfile.TemporaryDirectory() as tmp:
        home = os.path.join(tmp, "home")
        os.makedirs(home)
        os.symlink(os.path.abspath(models), os.path.join(home, "models"))
        env = {k: v for k, v in os.environ.items() if not k.startswith("HIPPO_")}
        env["HIPPO_HOME"] = home
        dump = os.path.join(tmp, "dump.jsonl")
        run([hippo, "bench", path, "--dump", dump], env)
        for line in open(dump, encoding="utf-8"):
            d = json.loads(line)
            q = qs[d["id"]]
            recall.append(dict(q, shown=d["default"]["ids"], marked=d.get("default_marked", {}),
                               reply=d["default"]["reply"]))
        jl = os.path.join(tmp, "store.jsonl")
        with open(jl, "w", encoding="utf-8") as f:
            for m in data["memories"]:
                f.write(json.dumps({"namespace": m["namespace"], "text": m["text"], "key": m.get("key")}) + "\n")
        run([hippo, "import", jl], env)
        for ns in {q["namespace"] for q in data["queries"]}:
            os.makedirs(os.path.join(tmp, ns))
            run(["git", "init", "-q"], env, cwd=os.path.join(tmp, ns))
        for q in data["queries"]:
            cwd = os.path.join(tmp, q["namespace"])
            payload = json.dumps({"cwd": cwd, "session_id": "updates", "prompt": q["q"]})
            out = run([hippo, "hook", "prompt"], env, stdin=payload, cwd=cwd)
            hook.append(dict(q, shown=shown_ids(out, by_text), marked=None, reply=out))

    print(f"{args.half}: {len(data['memories'])} memories, {len(data['queries'])} questions · {args.hippo}")
    table("recall (MCP, without k)", score(recall))
    table("prompt hook", score(hook))
    if args.failures:
        for name, rows in (("recall", recall), ("hook", hook)):
            print(f"\n{name}: first memory not an expected one")
            for r in rows:
                want = r["current"] if r["kind"] == "now" and r["current"] else r["expected"]
                if r["kind"] != "offtopic" and r["shown"] and r["shown"][0] not in want:
                    print(f"  [{r['kind']}] {r['q']}\n      first: {text_of.get(r['shown'][0], '?')}"
                          f"\n      want:  {text_of[want[0]] if want else '-'}")
    if args.json:
        json.dump({"recall": recall, "hook": hook}, open(args.json, "w"), indent=1)


if __name__ == "__main__":
    main()
