#!/usr/bin/env python3
"""Do the new labels change what `remember` does with a note, or what `recall` finds? The stored notes of
eval/small/test are saved twice with `hippo-mem remember`, as they are and with the labels on the notes of the
tested decisions, each into an empty home. No model of a provider is called.

    python3 eval/wording/interact.py HIPPO_MEM MODELS_FOLDER [PROJECT ...]

The labels can be given in DECIDED and OPEN.
"""
import json, os, re, subprocess, sys, tempfile

HERE = os.path.dirname(os.path.abspath(__file__))
T = os.path.join(HERE, "..", "small", "test")
load = lambda *p: json.load(open(os.path.join(*p)))
B, MODELS, NAMES = os.path.abspath(sys.argv[1]), os.path.abspath(sys.argv[2]), sys.argv[3:]
stored, marks, sort = load(T, "stored.json"), load(T, "material", "marks.json"), load(HERE, "sort.json")
NAMES = NAMES or sorted(stored)
DECIDED = os.environ.get("DECIDED", "Decided, not built yet: ")
OPEN = os.environ.get("OPEN", "Still open: ")


def labelled(p, i, text):
    for d, m in marks.items():
        if d.startswith(p + "/") and not d.endswith("/near") and i in {x for y in m["parts"] for x in y}:
            body = re.sub(r"^(Planned|Proposed|Agreed)\b[^:]{0,60}: ", "", text)
            if body != text:
                body = body[0].upper() + body[1:]
            return (OPEN if "c" in sort.get(d, {}).values() else DECIDED) + body
    return text


def run(home, *a):
    env = {"PATH": "/usr/bin:/bin", "HOME": home, "HIPPO_HOME": home + "/h", "HF_HUB_OFFLINE": "1"}
    r = subprocess.run([B, *a], env=env, cwd=home, capture_output=True, text=True, check=True)
    return json.loads(r.stdout)


total = {}
for p in NAMES:
    seen = {}
    for kind in ("as stored", "labelled"):
        with tempfile.TemporaryDirectory() as home:
            os.makedirs(home + "/h")
            os.symlink(MODELS, home + "/h/models")
            ids, c = {}, total.setdefault(kind, {"notes": 0, "duplicate": 0, "superseded": 0, "similar named": 0, "refused": 0})
            for i, _, text in stored[p]["all"]:
                t = labelled(p, i, text) if kind == "labelled" else text
                out = run(home, "remember", "--json", "-n", p, t)
                c["notes"] += 1
                c["duplicate"] += bool(out.get("duplicate_of"))
                c["superseded"] += bool(out.get("replaced"))
                c["similar named"] += len(out.get("similar") or [])
                ids[out.get("id") or out.get("duplicate_of")] = i
            found = {}
            for task in load(T, "material", p, "tasks.json"):
                out = run(home, "recall", "--json", "-n", p, "-k", "8", task["messages"][-1])
                hits = out.get("memories") or out.get("results") or out.get("hits") or []
                found[task["id"]] = [ids.get(h["id"]) for h in hits]
            seen[kind] = found
    for task, want in seen["as stored"].items():
        d = marks.get(f"{p}/{task}")
        if d and "parts" in d:
            for kind in seen:
                c = total[kind]
                got = set(seen[kind][task])
                for y in d["parts"]:
                    if y:
                        c["parts"] = c.get("parts", 0) + 1
                        c["part in the first 8"] = c.get("part in the first 8", 0) + bool(set(y) & got)
    print(p, flush=True)
print(json.dumps(total, indent=1))
