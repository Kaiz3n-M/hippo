"""Eight weeks of use, question by question, with and without learning from it (see README.md). The searches are hippo's own; what each arm
makes of them is worked out here, so that an arm can be tried before it is built.

    sim.py prep WORLD.json --bin BIN --home DIR --work DIR     one store (the notes, their later versions, 1,000 unrelated ones); a model
                                                               writes each call; BIN is a build with dump.patch, which logs what it found
    sim.py run WORLD.json ... --work DIR [--read]              every arm through the days; --read has a model answer from each reply

Stdlib and numpy.
"""
import argparse
import collections
import json
import math
import os
import pathlib
import random
import re
import shutil
import sys
from concurrent.futures import ThreadPoolExecutor

import numpy as np

E = pathlib.Path(__file__).resolve().parent.parent
sys.path[:0] = [str(E / "also"), str(E / "ask2"), str(E / "closest")]
import calls  # noqa: E402
import run as closest  # noqa: E402
from run import HAIKU, Claude  # noqa: E402

FURTHER = 0.0218 / 0.0567 + 0.0218 / 0.0722  # sentence::FURTHER
FOLLOWED, PERSONAL, NEARLY = 3, 3, 0.02  # engine::FOLLOWED, CLOSE_PERSONAL, CLOSE_NEARLY
FIRST = [0.018, 0.012, 0.007]  # what the places of the matches are worth against the encoders' score (arms but `now`)
ABOVE, WORTH = 0.38, 0.5  # a wording counts for what it is closer than this to the question, times this
COUNT = 0.022  # `count`: for each e-fold of times a memory was used
MOST, KEEP_DAYS = 8, 14  # wordings kept a memory; days an unanswered question is kept
LATER = 0.40  # an unanswered question goes with a new note this close to it
ARMS = ["now", "mix", "count", "shuffled", "learn"]  # and `agree`, which reads no answer


def prep(a, world):
    d = json.load(open(world, encoding="utf-8"))
    ns, name = d["project"], pathlib.Path(world).stem
    wide = calls.module(E / "recall3" / "ours.py")
    wide.LACKING = wide.LACKING.replace("enc IS NULL", "(enc IS NULL OR enc2 IS NULL)")
    import ours
    wait = wide.wait

    def patient(db):
        for _ in range(20):
            try:
                return wait(db)
            except SystemExit:
                print("still no vectors", flush=True)
        sys.exit("no vectors")
    wide.wait = patient
    db, dump = os.path.abspath(f"{a.work}/{name}.db"), os.path.abspath(f"{a.work}/{name}.dump")
    for x in pathlib.Path(a.work).glob(f"{name}.db*"):
        shutil.rmtree(x) if x.is_dir() else x.unlink()
    s = ours.Server(a.bin, a.home, db, ns)
    for line in list(open(E / "also" / "fillH.jsonl", encoding="utf-8"))[:1000]:
        s.call("remember", text=json.loads(line)["text"])
    ids = {}
    for n in d["notes"]:
        for v in ("text", "later"):
            if n.get(v) and (v == "text" or "changes" in n):
                r = s.call("remember", text=n[v], scope="global" if n["about"] == "person" else "project")
                ids[int(re.search(r"#(\d+)", r)[1])] = {"note": n["n"], "text": n[v], "later": v == "later", "personal": n["about"] == "person"}
    s.call("recall", query="warm up")
    tool = s.tools["recall"]
    s.close()
    claude = Claude(a.work, a.max_usd)
    with ThreadPoolExecutor(8) as ex:
        wrote = list(ex.map(lambda q: calls.write(claude, HAIKU, tool, {"namespace": ns, "q": q["q"]}), d["asks"]))
    s = ours.Server(a.bin, a.home, db, ns, [f"HIPPO_LEARN_DUMP={dump}"])
    s.call("recall", query="warm up")
    if os.path.exists(dump):
        os.unlink(dump)
    replies = [calls.raw(s, "recall", c) or sys.exit("refused") for c, _ in wrote]
    s.close()
    shown = {}
    import sqlite3
    c = sqlite3.connect(db)
    for i, t, ns_ in c.execute("SELECT id, text, namespace FROM memories"):
        shown[i] = {"text": t, "personal": ns_ == "global"}
    c.close()
    json.dump({"ids": ids, "all": shown, "calls": [c for c, _ in wrote], "replies": replies}, open(f"{a.work}/{name}.prep", "w", encoding="utf-8"))
    print(f"{name}: {len(replies)} calls, {sum(bool(w) for _, w in wrote)} odd; ${claude.spent():.2f}", flush=True)


# ---------------------------------------------------------------- which memory an answer used

STOP = set("""the a an and or of to in on for is are was were be with at by it its that this from as you your i my we our not no they he she
his her their has have had do does did will would can could if so but which who what when where how there here any all only also than then
into out up about after before per via them him me us one two""".split())
NO = re.compile(r"\b(?:don't|do not|doesn't|does not|isn't|is not|nothing|no|not|none|aren't|can't)\b[^.]{0,70}"
                r"\b(?:stored|memor\w+|record\w*|note\w*|have|see|find|mention\w*|say\w*|specif\w+|know)\b", re.I)


def words(s):
    t = re.findall(r"[^\W_]+(?:[.:/_-][^\W_]+)*", s.lower())
    return {re.sub(r"(ing|ed|es|s)$", "", x) if len(x) > 4 else x for x in t if x not in STOP and (len(x) > 1 or x.isdigit())}


def used(q, shown, answer):
    """The memory whose own words, not the question's, the answer gives: at least two words that no other memory shown has, and half as
    much again as the next. None when the answer opens by saying it is not stored."""
    if not shown or NO.search(re.split(r"(?<=[.!?])\s", answer)[0]):
        return None
    of = {i: words(t) for i, t in shown}
    df = collections.Counter(w for ws in of.values() for w in ws)
    said = words(answer) - words(q)
    sc = sorted(((sum(1.0 if df[w] == 1 else 0.3 for w in ws & said), i) for i, ws in of.items()), reverse=True)
    if sc[0][0] >= 2 and (len(sc) == 1 or sc[0][0] >= 1.5 * sc[1][0]):
        return sc[0][1]


# ---------------------------------------------------------------- the days

READ = ("You are a coding assistant. You have a long-term memory of the user and their projects, reached through the `recall` tool, which "
        "returns the nearest memories, best first, whether or not they answer. Before you answer, check that a memory is about the very thing "
        "asked. If none is, say it isn't stored rather than guess.")
ABOUT = re.compile(r"\b(?:i|me|my|mine|myself|he|she|him|her|his|hers|user'?s?)\b", re.I)


def cost(t):
    return (len(t) + 20) / 4 + 1


class World:
    def __init__(self, work, name, path):
        self.d = json.load(open(path, encoding="utf-8"))
        p = json.load(open(f"{work}/{name}.prep", encoding="utf-8"))
        self.name, self.calls, self.replies = name, p["calls"], p["replies"]
        self.ids = {int(k): v for k, v in p["ids"].items()}
        self.all = {int(k): v for k, v in p["all"].items()}
        self.found = [json.loads(x) for x in open(f"{work}/{name}.dump", encoding="utf-8")]
        assert len(self.found) == len(self.d["asks"])
        for f in self.found:
            for k in ("own", "further"):
                v = np.array(f[k])
                f[k] = v / np.linalg.norm(v)
        self.notes = {n["n"]: n for n in self.d["notes"]}
        self.now = {}
        for i, m in self.ids.items():
            self.now[m["note"], m["later"]] = i

    def live(self, i, day):
        m = self.ids.get(i)
        if not m:
            return True
        n = self.notes[m["note"]]
        c = n.get("changes", 99)
        return day >= n.get("from", 0) and (day >= c if m["later"] else day < c)

    def current(self, note, day):
        return self.now[note, day >= self.notes[note].get("changes", 99)]


def close(a, b):
    return float(a["own"] @ b["own"] + FURTHER * (a["further"] @ b["further"])) / 3


def reply(w, n, arm, learnt, uses):
    """What the arm shows for question n: the ids in order, in hippo's room."""
    f, day = w.found[n], w.d["asks"][n]["day"]
    s = {i: x for i, x in f["order"] if w.live(i, day)}
    hits = [i for i, _ in f["hits"] if w.live(i, day)]
    first = hits[:FOLLOWED]
    size = lambda i: cost(w.all[i]["text"])  # noqa: E731
    room = 350 if not hits else max(250, min(470, sum(map(size, hits[:10])) + 60))
    bonus = {}
    if arm != "now":
        for i, x in zip(first, FIRST):
            bonus[i] = x
        if arm == "count":
            for i, k in uses.items():
                bonus[i] = bonus.get(i, 0) + COUNT * math.log1p(k)
        else:
            for i, ls in learnt.items():
                x = max((close(f, w.found[m]) for m in ls), default=0)
                bonus[i] = bonus.get(i, 0) + WORTH * max(0, x - ABOVE)
    least = min(s.values(), default=0) - 0.01
    at = {i: s.get(i, least) + bonus.get(i, 0) for i in {*s, *first, *bonus} if w.live(i, day)}
    order = sorted(at, key=lambda i: (-at[i], -i))
    if arm == "now":
        order = first + [i for i in order if i not in first]
    best = max((x for i, x in at.items() if not w.all[i]["personal"]), default=0)
    mine = ABOUT.search(w.calls[n]["query"])
    out, spent, personal = [], 0, 0
    for i in order:
        if w.all[i]["personal"] and i not in first:
            if personal == PERSONAL or not (mine or at[i] >= best - NEARLY):
                continue
            personal += 1
        if spent + size(i) <= room or not out:
            spent += size(i)
            out.append(i)
    return out


def text(w, ids):
    return "\n".join(f"#{i} {w.all[i]['text']}" for i in ids)


def simulate(w, arm, claude, told, seed=0):
    """`told`: (question, id) pairs of another arm, dealt out at random (the arm `shuffled`)."""
    learnt, uses, open_, rows, took = collections.defaultdict(list), collections.Counter(), [], [], []
    rnd = random.Random(seed)
    others = [i for _, i in told or []]
    rnd.shuffle(others)
    said = dict(zip([n for n, _ in told or []], others))
    for n, a in enumerate(w.d["asks"]):
        day = a["day"]
        # What changed today: the wordings go with the note to its later version; a new note takes the unanswered questions close to it.
        for i, m in w.ids.items():
            note = w.notes[m["note"]]
            if m["later"] and day >= note["changes"]:
                old = w.now[m["note"], False]
                learnt[i] += learnt.pop(old, [])
                uses[i] += uses.pop(old, 0)
            if arm == "learn" and note.get("from", 0) and not m["later"] and day >= note["from"] and i not in took:
                took.append(i)
                near = [q for q, t in open_ if 0 <= note["from"] - t <= KEEP_DAYS and dict(w.found[q]["order"]).get(i, 0) >= LATER]
                learnt[i] += near
        shown = reply(w, n, arm, learnt, uses)
        r = text(w, shown)
        ans = "" if arm == "agree" else claude(HAIKU, READ, f"{a['q']}\n\n<tool_result tool=\"recall\">\n{r}\n</tool_result>\n\nReply to the user in one to three sentences.")
        if arm == "agree":  # no answer to read: the first match, where the encoders put it first as well
            top = [next((i for i, _ in w.found[n][k] if w.live(i, day)), None) for k in ("hits", "order")]
            got = top[0] if top[0] == top[1] else None
        else:
            got = used(a["q"], [(i, w.all[i]["text"]) for i in shown], ans)
        there = a["note"] is not None and day >= w.notes[a["note"]].get("from", 0)
        rows.append({"n": n, "q": a["q"], "day": day, "want": w.current(a["note"], day) if there else None, "shown": shown, "reply": r,
                     "ans": ans, "used": got, "again": bool(there and a["nth"] > 0), "note": a["note"]})
        if got is None:
            open_.append((n, day))
        i = {"learn": got, "count": got, "agree": got, "shuffled": said.get(n)}.get(arm)
        if i is not None and w.live(i, day):
            learnt[i] = (learnt[i] + [n])[-MOST:]
            uses[i] += 1
    # After the last day, every question once more, word for word.
    for n, a in enumerate(w.d["asks"]):
        if a["note"] is not None and rows[n]["want"]:
            shown = reply(w, n, arm, learnt, uses) if a["day"] >= 28 or "changes" not in w.notes[a["note"]] else []
            rows[n]["same"] = [rows[n]["want"] in shown, shown[0] == rows[n]["want"]] if shown else None
    return rows


def share(v):
    return f"{100 * sum(v) / len(v):5.1f}" if v else "    -"


def table(rows, title):
    print(f"\n{title}")
    for arm in ARMS:
        r = [x for x in rows if x["arm"] == arm]
        out = f"  {arm:9}"
        for kind, keep in (("came back", lambda x: x["want"] and x["again"]), ("first time", lambda x: x["want"] and not x["again"])):
            v = [x for x in r if keep(x)]
            out += f" | {kind} {len(v)}: in reply {share([x['want'] in x['shown'] for x in v])} first {share([x['shown'][0] == x['want'] for x in v])}"
            if v and "lab" in v[0]:
                out += f" right {share([x['lab'] == 'R' for x in v])} wrong {share([x['lab'] == 'W' for x in v])}"
        v = [x for x in r if not x["want"]]
        if v and "lab" in v[0]:
            out += f" | nothing {len(v)}: wrong {share([x['lab'] == 'W' for x in v])}"
        out += f" | {sum(len(x['reply']) for x in r) / 4 / max(1, len(r)):.0f} tokens"
        print(out)


def against(rows, rounds=4000):
    """`learn` against each other arm, in points, with 95% ranges over notes."""
    by, rnd = {(x["arm"], x["world"], x["n"]): x for x in rows}, np.random.default_rng(1)
    kinds = {"came back": lambda x: x["want"] and x["again"], "first time": lambda x: x["want"] and not x["again"], "nothing": lambda x: not x["want"]}
    what = {"in reply": lambda x: x["want"] in x["shown"], "first": lambda x: x["shown"][0] == x["want"],
            "right": lambda x: x.get("lab") == "R", "wrong": lambda x: x.get("lab") == "W"}
    for arm in ARMS[:-1]:
        for kind, keep in kinds.items():
            out = []
            for name, f in what.items():
                if kind == "nothing" and name != "wrong" or name in ("right", "wrong") and "lab" not in rows[0]:
                    continue
                g = collections.defaultdict(list)
                for x in rows:
                    if x["arm"] == "learn" and keep(x):
                        g[x["world"], x["note"] or -x["n"]].append(f(x) - f(by[arm, x["world"], x["n"]]))
                s, k = np.array([sum(v) for v in g.values()]), np.array([len(v) for v in g.values()])
                pick = rnd.integers(0, len(s), (rounds, len(s)))
                lo, hi = np.percentile(100 * s[pick].sum(1) / k[pick].sum(1), [2.5, 97.5])
                out.append(f"{name} {100 * s.sum() / k.sum():+.1f} ({lo:+.1f} to {hi:+.1f})")
            print(f"  learn against {arm:9} {kind:10} {', '.join(out)}")


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("do", choices=["prep", "run"])
    ap.add_argument("worlds", nargs="+")
    ap.add_argument("--work", required=True)
    ap.add_argument("--bin")
    ap.add_argument("--home", type=os.path.abspath)
    ap.add_argument("--judge", action="store_true")
    ap.add_argument("--max-usd", type=float, default=2)
    a = ap.parse_args()
    os.makedirs(a.work, exist_ok=True)
    if a.do == "prep":
        for x in a.worlds:
            prep(a, x)
        return
    claude, rows = Claude(a.work, a.max_usd), []

    def one(path):
        w, out = World(a.work, pathlib.Path(path).stem, path), []
        same = [set(map(int, re.findall(r"^#(\d+) ", r, re.M))) for r in w.replies]
        ours = [set(reply(w, n, "now", {}, {})) for n in range(len(same))]
        full = [n for n in range(len(same)) if w.d["asks"][n]["day"] >= 0]
        agree = sum(len(same[n] & ours[n]) / max(1, len(same[n])) for n in full) / len(full)
        with ThreadPoolExecutor(4) as ex:
            free = ("learn", "now", "mix", "count", "agree")
            r = dict(zip(free, ex.map(lambda arm: simulate(w, arm, claude, None), free)))
        r["shuffled"] = simulate(w, "shuffled", claude, [(x["n"], x["used"]) for x in r["learn"] if x["used"] is not None], seed=len(w.name))
        out = [{**x, "arm": arm, "world": w.name} for arm in r for x in r[arm]]
        return w.name, agree, out
    with ThreadPoolExecutor(4) as ex:
        for name, agree, out in ex.map(one, a.worlds):
            print(f"{name}: {100 * agree:.0f}% of the memories in hippo's own replies are in arm `now`'s (which leaves out what is not yet, or no longer, so)")
            rows += out
    text_of = {(w, i): t for x in a.worlds for w in [pathlib.Path(x).stem] for i, t in
               ((int(k), v["text"]) for k, v in json.load(open(f"{a.work}/{w}.prep", encoding="utf-8"))["ids"].items())}
    got = collections.Counter()
    for x in rows:
        if x["arm"] == "learn":
            kind = "answerable" if x["want"] in x["shown"] else "not shown" if x["want"] else "nothing"
            got[kind, "none" if x["used"] is None else "right" if x["used"] == x["want"] else "wrong"] += 1
    print("which memory was used:", dict(got))
    for arm in [*ARMS, "agree"]:
        v = [x for x in rows if x["arm"] == arm]
        sm = [x["same"] for x in v if x.get("same")]
        back = [x for x in v if x["want"] and x["again"]]
        print(f"  {arm:9} the same question once more, {len(sm)}: in reply {share([x[0] for x in sm])} first {share([x[1] for x in sm])}; "
              f"in new words {len(back)}: in reply {share([x['want'] in x['shown'] for x in back])} first {share([x['shown'][0] == x['want'] for x in back])}")
    if a.judge:
        items = [{"q": x["q"], "exp": [text_of[x["world"], x["want"]]] if x["want"] else [], "reply": x["reply"], "ans": x["ans"],
                  "silent": False, "type": "answerable" if x["want"] else "near miss"} for x in rows if x["arm"] != "agree"]
        for x, lab in zip([x for x in rows if x["arm"] != "agree"], closest.label(claude, items)):
            x["lab"] = lab
    json.dump(rows, open(f"{a.work}/rows.json", "w", encoding="utf-8"))
    table(rows, "all")
    against(rows)
    for lo, hi, t in ((0, 18, "days 1-19"), (19, 37, "days 20-38"), (38, 55, "days 39-56")):
        table([x for x in rows if lo <= x["day"] <= hi], t)
    print(f"${claude.spent():.2f}")


if __name__ == "__main__":
    main()
