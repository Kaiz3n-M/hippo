"""What the replies of run.py hold: python3 -I eval/sdebench/score.py --data DIR --work DIR [--misses]. Points and messages are in gold.json, the rule in README.md."""
import argparse, collections, json, os, random, re, sqlite3, statistics, sys
sys.dont_write_bytecode = True
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import run  # noqa: E402
SEEN = {f"boltons-{x}-001" for x in ("dedupe-amended", "slalog-amended", "tagmerge", "tagmerge-amended", "under2camel", "unitparse", "unitparse-history", "cachekey-history")}
WAYS = ["hook", "recall", "recall-1", "recall-3", "recall-10", "recall+name", "look-edit", "look-fail", "bm25-hook", "bm25", "bm25-1", "bm25-3", "bm25-10"]
STOP = set("a an and are as at be but by can do does for from has have in is it its my no not of on or our so some than that the their them then there these they this to too up us was we were what when which with without you your fix failing repro tests test regression py existing behaviour breaking".split())
flat = lambda s: re.sub(r"\W+", " ", s).lower().strip()  # noqa: E731


class Bm25:
    def __init__(self, notes):
        self.c = sqlite3.connect(":memory:")
        self.c.execute("CREATE VIRTUAL TABLE n USING fts5(text, tokenize='porter unicode61')")
        self.c.executemany("INSERT INTO n(text) VALUES (?)", [(x[3],) for x in notes])

    def rank(self, q, k=1000):
        w = list(dict.fromkeys(re.findall(r"\w+", q.lower())))
        return [r[0] for r in self.c.execute("SELECT text FROM n WHERE n MATCH ? ORDER BY bm25(n), rowid LIMIT ?", (" OR ".join(f'"{x}"' for x in w), k))]


def fill(texts, room, most):
    out, used = [], 0
    for t in texts:
        if len(out) < most and (not out or used + len(t) <= room):
            out.append(t)
            used += len(t)
    return out


def interval(rows, f, n=10000):
    """95%: the bugs are drawn again, not the tasks."""
    by = collections.defaultdict(list)
    for r in rows:
        by[r["trap"]].append(f(r))
    g = [(sum(v), len(v)) for v in by.values()]
    r = random.Random(1)
    m = sorted(sum(x[0] for x in s) / sum(x[1] for x in s) for s in (r.choices(g, k=len(g)) for _ in range(n)))
    return 100 * m[int(n * 0.025)], 100 * m[int(n * 0.975)]


def main():
    ap = argparse.ArgumentParser()
    for x in ("data", "work"):
        ap.add_argument("--" + x, required=True)
    ap.add_argument("--misses", action="store_true")
    a = ap.parse_args()
    tasks, decoys = run.read(a.data)
    gold = json.load(open(HERE + "/gold.json"))
    fam = collections.defaultdict(list)
    for t in tasks:
        fam[t["trap"]].append(t)
    text = {}  # (task, label) -> the message, flat
    for t in tasks:
        for x, ms in run.talks(t):
            text.update({(t["task_id"], f"{x}{i}"): flat(run.said(m)) for i, m in enumerate(ms)})
        if run.commit(t):
            text[t["task_id"], "h"] = flat(run.commit(t))
    noise = {f: run.noise(f, decoys) for f in ("messages", "whole", "policy", "named")}
    every = {f: sorted((n for t in tasks for n in run.notes(f, t)), key=lambda x: (x[0], x[1])) for f in noise}
    rows = [json.loads(x) for x in open(a.work + "/rows.jsonl")]
    rows = [r for r in rows if r["form"] != "kept" and r["store"] != "none" and (r["task"] != "boltons-omdset-001" or r["form"] in ("policy", "named"))]
    byid = {t["task_id"]: t for t in tasks}
    room = {k: statistics.mean(len(r["got"]["recall"]) for r in rows if (r["form"], r["store"]) == k) for k in {(r["form"], r["store"]) for r in rows}}
    whole = {f: Bm25(noise[f] + every[f]) for f in noise}
    out = []
    for r in rows:
        t, f = byid[r["task"]], r["form"]
        b = whole[f] if r["store"] == "all" else Bm25(noise[f] + run.notes(f, t))
        ranked = b.rank(t["bug_report"])
        got = dict(r["got"])
        got["bm25"] = "\n".join(fill(ranked, room[f, r["store"]], 10))
        got["bm25-hook"] = "\n".join(fill(ranked, 1000, 3))
        got |= {f"bm25-{k}": "\n".join(ranked[:k]) for k in (1, 3, 10)}
        g = gold[t["trap"]]
        pts = g["points"]
        if t["source"] == "conversation-amended" and "amended" in g:
            pts = {k: v for k, v in pts.items() if k in g["amended"]}
        kin = fam[t["trap"]] if r["store"] == "all" else [t]
        res = {}
        for way, said in got.items():
            s = flat(said)
            if f in ("policy", "named"):
                hit = any(flat(x[3]) in s for k in kin for x in run.notes(f, k))
                res[way] = {"whole": hit, "part": hit, "source": hit, "old": False, "wrong": False, "chars": len(said), "right": hit, "shown": []}
                continue
            shown = {x for k in kin for (i, x), v in text.items() if i == k["task_id"] and v in s}
            own = {x for (i, x), v in text.items() if i == t["task_id"] and v in s}
            have = {p for p, v in pts.items() if shown & set(v.split())}
            res[way] = {"whole": len(have) == len(pts), "part": bool(have), "source": bool(own), "old": bool(shown & set(g.get("old", "").split())), "wrong": bool(shown & set(g["wrong"].split())), "chars": len(said), "shown": sorted(shown), "lacks": [p for p in pts if p not in have]}
        out.append({"form": f, "store": r["store"], "task": r["task"], "trap": t["trap"], "source": t["source"], "seen": r["task"] in SEEN, "res": res, "explain": r["explain"], "ranked": ranked if a.misses else None})
    for f, st in sorted({(r["form"], r["store"]) for r in out}, key=lambda x: (["messages", "whole", "policy", "named"].index(x[0]), x[1] == "all")):
        rs = [r for r in out if (r["form"], r["store"]) == (f, st)]
        print(f"\n### {f}, store {st}, {len(rs)} tasks\n| | whole | 95% | commit / conversation / amended | part | source | old beside / alone | wrong, not whole | silent | characters |\n|---|---:|---|---|---:|---:|---|---:|---:|---:|")
        for w in WAYS:
            v = [r["res"][w] for r in rs]
            lo, hi = interval(rs, lambda r: r["res"][w]["whole"])
            k = [f"{sum(r['res'][w]['whole'] for r in rs if r['source'] == s)}/{sum(r['source'] == s for r in rs)}" for s in ("history", "conversation", "conversation-amended")]
            am = [r["res"][w] for r in rs if r["source"] == "conversation-amended"]
            print(f"| {w} | {sum(x['whole'] for x in v)} | {lo:.0f}-{hi:.0f}% | {' '.join(k)} | {sum(x['part'] for x in v)} | {sum(x['source'] for x in v)} | {sum(x['old'] and x['whole'] for x in am)} / {sum(x['old'] and not x['whole'] for x in am)} | {sum(x['wrong'] and not x['whole'] for x in v)} | {sum(not x['chars'] for x in v)} | {statistics.mean(x['chars'] for x in v):.0f} |")
        for x, y in (("recall", "bm25"), ("recall-1", "bm25-1"), ("recall-3", "bm25-3"), ("hook", "bm25-hook"), ("recall+name", "recall")):
            lo, hi = interval(rs, lambda r: r["res"][x]["whole"] - r["res"][y]["whole"])
            up, dn = (sum(r["res"][p]["whole"] and not r["res"][q]["whole"] for r in rs) for p, q in ((x, y), (y, x)))
            print(f"{x} against {y}: +{up} -{dn}, {100 * (up - dn) / len(rs):+.0f} points ({lo:+.0f} to {hi:+.0f})")
        print("the 8 seen before the rule, whole by recall / hook:", sum(r["res"]["recall"]["whole"] for r in rs if r["seen"]), "/", sum(r["res"]["hook"]["whole"] for r in rs if r["seen"]), "of", sum(r["seen"] for r in rs))
    if a.misses:
        misses(out, gold, byid, text, a)


def misses(out, gold, byid, text, a):
    for form, store, way in (("messages", "own", "recall"), ("messages", "all", "recall"), ("messages", "own", "hook"), ("messages", "all", "hook"), ("policy", "own", "recall"), ("policy", "all", "recall"), ("policy", "own", "hook"), ("policy", "all", "hook"), ("whole", "own", "recall"), ("whole", "own", "hook")):
        n = collections.Counter()
        rs = [r for r in out if (r["form"], r["store"]) == (form, store)]
        for r in rs:
            v = r["res"][way]
            if v["whole"]:
                continue
            t, g = byid[r["task"]], gold[r["trap"]]
            top = [flat(x) for x in re.split(r"\n(?=-?\d+\.\d+  cos )", r["explain"])[1:]]
            above = [float(m) for m in re.findall(r"^(-?\d+\.\d+)  cos ", r["explain"], re.M)]
            if form in ("policy", "named"):
                want, all_in_one = [flat(x[3]) for x in run.notes(form, t)], True
            else:
                labels = [x for x in {w for p in g["points"].values() for w in p.split()} if (r["task"], x) in text]
                full = [x for x in labels if all(x in p.split() for k, p in g["points"].items() if k in v["lacks"])]
                want, all_in_one = [text[r["task"], x] for x in full], bool(full)
            place = min((i for i, x in enumerate(top) for w in want if w in x), default=None)
            bm = min((i for i, x in enumerate(r["ranked"]) for w in want if w in flat(x)), default=None)
            words = {w for w in flat(t["bug_report"]).split() if w not in STOP}
            if v["old"] and t["source"] == "conversation-amended":
                why = "outdated version shown"
            elif not all_in_one:
                why = "no single message states what is missing"
            elif way == "hook" and place is not None and place < 3 and len(top[place]) > 900:
                why = "found, but the note is longer than the hook's 1,000 characters"
            elif place is not None and place < 10:
                why = "in the first ten, held back" + (" by the threshold" if above[place] < -5.6 else ", no room")
            elif any(words & set(w.split()) for w in want):
                why = "ranked too low"
            else:
                why = "no shared word"
            n[why] += 1
            print(json.dumps({"form": form, "store": store, "way": way, "task": r["task"], "why": why, "lacks": v.get("lacks"), "shown": v["shown"], "place": place, "bm25": bm}))
        print("MISSES", form, store, way, dict(n), "of", len(rs))


if __name__ == "__main__":
    main()
