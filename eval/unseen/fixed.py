"""One line for all: idea 1 as it could be built, on the sets of together in both sizes and on the sessions of sde-bench.   fixed.py KEEP WORK

A note is told if it is in the pool of PLAN.md's rule 2, among the 60 nearest of the store, and at least LINE near: to the message, to the file, to both in one text, or to the nearer of message and `both`. Needs what files.py, replay.py (`short`, and `short large`) and near_sde.py wrote."""
import collections
import json
import random
import sqlite3
import subprocess
import sys

K, W = sys.argv[1] + "/", sys.argv[2]
WAYS = {"message": ("message",), "file": ("file",), "both": ("both",), "message or both": ("message", "both"), "message or file": ("message", "file")}
LINES = tuple(float(x) for x in next((a[6:].split(",") for a in sys.argv if a.startswith("lines=")), (0, 0.8, 0.805, 0.81, 0.815, 0.82, 0.83)))
near = lambda n, way, i: max(n.get(w, {}).get(i, -1) for w in WAYS[way])  # noqa: E731


def together():
    import rest
    for c in rest.CASES:
        c["enc"] = {w: {i: f[4] for i, f in v.items()} for w, v in c["near"].items()}
    names = sorted({c["id"].split("-")[0] for c in rest.CASES})
    for way in WAYS:
        for l in LINES:
            v = lambda c, i: near(c["enc"], way, i)  # noqa: E731,B023
            per = {p: rest.marks(lambda c: rest.tell(c, v, l), cs=[c for c in rest.CASES if c["id"].startswith(p)]) for p in names}
            r, rnd, share, gain = sum(per.values(), collections.Counter()), random.Random(1), [], []
            for _ in range(4000):
                x = sum((per[rnd.choice(names)] for _ in names), collections.Counter())
                share.append(x["same many"] / max(x["told many"], 1))
                gain.append(100 * (x["has"] - x["had"]) / x["parts"])
            share.sort(), gain.sort()
            print(f"| {way} | {l:.3f} | {r['has'] - r['had']} of {r['parts'] - r['had']} | {100 * (r['has'] - r['had']) / r['parts']:+.1f} ({gain[100]:+.1f} to {gain[3900]:+.1f}) | {r['all had']} -> {r['all has']} | {r['told']} | {r['same many']} of {r['told many']} = {r['same many'] / max(r['told many'], 1):.0%} ({share[100]:.0%} to {share[3900]:.0%}) | {r['same'] / max(r['told'], 1):.0%} | {r['speaks']} of {r['tasks']} | {r['characters'] / max(r['speaks'], 1):.0f} | {r['open told']} of {r['open']} | {r['small told']} of {r['small']} |")


def sde():
    near_, sessions = json.load(open(W + "/sde-near.json")), json.load(open(W + "/ways.json"))
    rows, text = collections.defaultdict(list), {}
    for r in json.load(open(W + "/rows.json")):
        if r["why"] == "never shown":
            rows[r["run"], r["task"], str(r["rep"])].append(r)
    for t in near_:
        text[t] = dict(sqlite3.connect(f"file:{K}sdebench/stores/boltons-{t}.plain.db?mode=ro&immutable=1", uri=True).execute("SELECT id, text FROM memories"))
    for way in WAYS:
        for l in LINES:
            cells = []
            for run in ("", "parts-b"):
                n = hit = told = spoke = chars = 0
                for s in (s for s in sessions if s["run"].startswith(run)):
                    m, shown = {int(k): v for k, v in s["map"].items()}, set(s["shown"])
                    need = [{m[i] for i in r["notes"]} for r in rows[s["run"], s["task"], str(s["rep"])]]
                    n += len(need)
                    had = [i for i in s["own"] if i in shown]
                    if len(had) < 2:
                        continue
                    enc = {w: {i: f[4] for i, _, f in v} for w, v in near_[s["task"]].items()}
                    room, t = 1000, []
                    for i in sorted((i for i in s["own"] if i not in shown and min(abs(i - j) for j in had) <= 3 and near(enc, way, i) >= l), key=lambda i: -near(enc, way, i)):
                        c = len(text[s["task"]][i]) + 14
                        if len(t) < 5 and c <= room:
                            t.append(i)
                            room -= c
                    hit, told, spoke, chars = hit + sum(bool(p & set(t)) for p in need), told + len(t), spoke + bool(t), chars + 1000 - room
                cells.append(f"{hit} of {n} | {spoke} | {chars / max(spoke, 1):.0f}")
            print(f"| {way} | {l:.3f} | {' | '.join(cells)} |")


if __name__ == "__main__":
    if "part" in sys.argv:
        together()
        sys.exit()
    for size, shown in (("small", "replay-short.json"), ("large", "replay-large.json")):
        print(f"\n## together, {size} store\n\n| near to | line | parts won | points more (95%, projects) | tasks with all parts | notes told | of the decision, several decisions (95%) | all | tells at tasks | characters | nothing decided | ordinary messages |\n|---|---|---|---|---|---:|---|---:|---|---:|---|---|", flush=True)
        subprocess.run([sys.executable, __file__, K[:-1], W, f"{W}/{shown}", f"size={size}", "part", *(a for a in sys.argv if a.startswith("lines="))], check=True)
    print("\n## sde-bench, real files\n\n| near to | line | all 261 sessions: points reached | tells in | characters | newest arm, 81: points reached | tells in | characters |\n|---|---|---|---:|---:|---|---:|---:|")
    sde()
