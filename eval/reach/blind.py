"""The blind test of eval/reach: new worlds, the same calls to two builds, right memory in the reply, answers read by Haiku.

    blind.py write  --work DIR                          worlds.json: Sonnet writes the projects, the user and the questions, Haiku the unrelated notes
    blind.py calls  --work DIR --bin BIN --home DIR     Haiku writes the call of each question from recall's own definition
    blind.py replay --work DIR --bin BIN --home DIR --arm NAME
    blind.py read   --work DIR                          both arms, where their replies differ
    blind.py report --work DIR

The writers are told nothing of a memory tool. Everything asked of a model is cached in DIR. Stdlib only, but report (numpy).
"""
import argparse
import collections
import json
import math
import os
import pathlib
import random
import re
import statistics
import sys
import time
from concurrent.futures import ThreadPoolExecutor

E = pathlib.Path(__file__).resolve().parent.parent
sys.path[:0] = [str(E / "also"), str(E / "ask2"), str(E / "closest"), str(E / "several")]
import calls as also  # noqa: E402
import run as closest  # noqa: E402
import several  # noqa: E402  (its patient wait for the vectors)
from run import HAIKU, SONNET, Claude  # noqa: E402

ours = several.ours
PROJECTS = {
    "quarrymill": "software for a chain of climbing gyms: bookings, door access, route setting, a mobile app; a team of eight",
    "saltmarsh": "a data pipeline and map website of a regional water authority: sensors, satellite pictures, reports; a team of six",
    "tinderbox": "a board game publisher's shop, stock system and print production; five people and freelancers",
    "ravensgate": "a museum's audio guide, ticketing and collection database; a small in-house team and two contractors",
    "oakhollow": "a hardware start-up making a smart beehive: firmware, a cloud service, manufacturing, field trials; nine people",
    "lanternfen": "a volunteer mountain rescue team: call-outs, equipment, training, a radio and alarm app; two paid people and many volunteers",
    "coppervale": "a small brewery with a web shop and taproom: recipes, tanks, deliveries, licences, a self-written ordering system",
    "user": "the private life of one person: family, friends, home, health, money, travel, hobbies, pets, habits, work preferences",
}
SYS = "You write test material: realistic notes and questions about invented people and projects. Reply with JSON only."
NOTES = """Write the notes that somebody's assistant jotted down over two years about: {what}.

Write {n} notes, each a self-contained statement of 8 to 60 words on a matter of its own: decisions and their reasons, limits, incidents, people and their
roles, places, dates, prices, habits, settings. Vary length and style. Several are alike in kind (two limits, two suppliers) but differ in the thing.
Invented names, none famous. About a third have a "key", a short path like "door/timeout", used once only.
Reply with a JSON list of objects {{"text": "...", "key": "..." or null}}."""
QS = """Below are numbered notes about: {what}.

{notes}

Write questions that the person might later type to an assistant. Reply with a JSON list of objects {{"q": "...", "kind": "...", "needed": [numbers], "answer": "..."}}:
- {a} of kind "plain": one note answers it, asked in ordinary words that may be the note's own.
- {b} of kind "reworded": one note answers it, asked as somebody who has forgotten how it was put: by its purpose, a symptom, a wider or an everyday word, with hardly a word of the note.
- {c} of kind "several": two to four notes are needed together; "needed" lists all of them.
- {d} of kind "nearmiss": it sounds as if a note answered it, but none does: a neighbouring thing, another attribute, person or date. "needed" is [] and "answer" is "".
Each names enough of its subject to be understood in this project. 4 to 22 words, typed casually. Use as many different notes as you can; a note answers at most two questions."""
FILL = """Write {n} unrelated short notes that assistants of {n} different people and projects jotted down: software teams, shops, clubs, farms, offices, private lives.
Theme of this batch: {theme}. Each a self-contained statement of 8 to 50 words with invented names, varied in length and style: decisions, limits, incidents, roles, prices, habits, settings.
Reply with a JSON list of strings."""
THEMES = ["web services", "small shops", "sports clubs", "farming and gardens", "private life and family", "hospitals and care", "games and music", "transport and travel", "building and repair",
          "schools and research", "food and kitchens", "events and theatres", "mobile apps", "factories", "money and contracts", "animals", "libraries and museums", "machines and sensors",
          "writing and printing", "weather and sea"]
PART = {"large": 1, "small": 1}  # every how many-th question is read
READ = ("You are a coding assistant. You have a long-term memory of the user and their projects, reached through one tool:\n\n%s\n\nToday is 24 December 2026.\n\n"
        "Reply to the user in one to three sentences.")


def load(a, f):
    return json.load(open(f"{a.work}/{f}", encoding="utf-8"))


def dump(a, x, f):
    json.dump(x, open(f"{a.work}/{f}", "w", encoding="utf-8"), indent=0, ensure_ascii=False)


def write(a, c):
    out, need = {"memories": [], "queries": []}, lambda t: json.loads(re.search(r"\[.*\]", t, re.S).group(0))
    for ns, what in PROJECTS.items():
        user = ns == "user"
        mem = need(c(SONNET, SYS, NOTES.format(what=what, n=40 if user else 55), 0, "low"))
        notes = "\n".join(f"{i}. {m['text']}" for i, m in enumerate(mem, 1))
        k = dict(a=10, b=30, c=0, d=20) if user else dict(a=15, b=45, c=10, d=30)
        for i, m in enumerate(mem, 1):
            out["memories"].append({"id": f"{ns}{i}", "text": m["text"], "key": m.get("key") or None, "namespace": "global" if user else ns})
        for i, q in enumerate(need(c(SONNET, SYS, QS.format(what=what, notes=notes, **k), 0, "low"))):
            home = [p for p in PROJECTS if p != "user"][i % 7] if user else ns
            out["queries"].append({"q": q["q"], "kind": q["kind"], "of": ns, "namespace": home, "expected": [f"{ns}{n}" for n in q["needed"]], "answer": q["answer"]})
        print(ns, len(mem), len(out["queries"]), f"${c.spent():.2f}", flush=True)
    names = [p for p in PROJECTS if p != "user"]  # another project's questions: nothing stored here answers them
    for i, p in enumerate(names):
        for q in [q for q in out["queries"] if q["of"] == p and q["kind"] == "plain"][:12]:
            out["queries"].append({**q, "kind": "wrongstore", "namespace": names[(i + 1) % 7], "expected": [], "answer": ""})
    with ThreadPoolExecutor(3) as ex:
        got = ex.map(lambda i: need(c(HAIKU, SYS, FILL.format(n=40, theme=THEMES[i % 20]), i)), range(27))
        fill = list(dict.fromkeys(t for g in got for t in g if isinstance(t, str)))[:1000]
    out["fill"] = [{"id": f"fill{i}", "text": t} for i, t in enumerate(fill)]
    dump(a, out, "worlds.json")
    print(len(out["memories"]), len(fill), collections.Counter(q["kind"] for q in out["queries"]), f"${c.spent():.2f}")


def stores(a, d, st):
    for ns in sorted({q["namespace"] for q in d["queries"]}):
        db = f"{a.work}/{st}/{ns}.db"
        os.makedirs(os.path.dirname(db), exist_ok=True)
        if not os.path.exists(db + ".done"):
            ours.fill_store(argparse.Namespace(hippo=a.bin, home=a.home, fill="own"), {"memories": (d["fill"] if st == "large" else []) + d["memories"]}, ns, db)
            open(db + ".done", "w").close()
        yield ns, db


def held(q, text, reply):
    return all(text[e][:60] in reply for e in q["expected"])


def items_of(a, d, st, arms):
    text = {m["id"]: m["text"] for m in d["memories"]}
    r = {x: load(a, f"{x}.json")[st] for x in arms}
    return [{"n": n, "st": st, "arm": x, "q": q["q"], "call": d["calls"][n], "reply": r[x][n][0], "silent": False, "kind": q["kind"],
             "exp": [text[e] for e in q["expected"]], "type": "answerable" if q["expected"] else "near miss", "rep": 0} for n, q in enumerate(d["queries"]) for x in arms]


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("do", choices=["write", "calls", "replay", "read", "report"])
    ap.add_argument("--work", required=True, type=os.path.abspath)
    ap.add_argument("--bin", type=os.path.abspath)
    ap.add_argument("--home", type=os.path.abspath)
    ap.add_argument("--arm")
    ap.add_argument("--max-usd", type=float, default=4)
    a = ap.parse_args()
    os.makedirs(a.work, exist_ok=True)
    c = Claude(a.work, a.max_usd)
    if a.do == "write":
        return write(a, c)
    d = load(a, "worlds.json")
    qs = d["queries"]
    if a.do == "calls":
        s = ours.Server(a.bin, a.home, f"{a.work}/tool.db", "tool")
        tool = s.tools["recall"]
        s.close()
        with ThreadPoolExecutor(3) as ex:
            got = list(ex.map(lambda q: also.write(c, HAIKU, tool, q), qs))
        d["calls"], d["tool"] = [g[0] for g in got], {k: tool[k] for k in ("name", "description", "inputSchema")}
        dump(a, d, "worlds.json")
        return print(collections.Counter(g[1] for g in got), f"${c.spent():.2f}")
    if a.do == "replay":
        out = {}
        for st in ("large", "small"):
            out[st] = [None] * len(qs)
            for ns, db in stores(a, d, st):
                s = ours.Server(a.bin, a.home, db, ns)
                s.call("recall", query="warm up")
                for n, q in enumerate(qs):
                    if q["namespace"] == ns:
                        t = time.perf_counter()
                        r = also.raw(s, "recall", d["calls"][n])
                        if r is None:
                            r = also.raw(s, "recall", {"query": q["q"]})
                        out[st][n] = (r, 1e3 * (time.perf_counter() - t))
                s.close()
        return dump(a, out, f"{a.arm}.json")
    arms = ["old", "new"]
    if a.do == "read":
        every = [i for st in ("large", "small") for i in items_of(a, d, st, arms)]
        every = [i for i in every if i["n"] % PART[i["st"]] == 0]
        same = {(i["st"], i["n"]) for i, j in zip(every[::2], every[1::2]) if i["reply"] == j["reply"]}
        todo = [i for i in every if (i["st"], i["n"]) not in same]
        system = READ % json.dumps(d["tool"])
        ask = lambda i: c(HAIKU, system, f"User: {i['q']}\n\n<tool_call>{json.dumps(i['call'])}</tool_call>\n<tool_result>\n{i['reply']}\n</tool_result>\n\n", 0)  # noqa: E731
        with ThreadPoolExecutor(3) as ex:
            for i, t in zip(todo, ex.map(ask, todo)):
                i["ans"] = t
        print(len(todo), "answers read,", len(same), "questions with the same reply", f"${c.spent():.2f}", flush=True)
        for i, x in zip(todo, closest.label(c, todo)):
            i["lab"] = x
        dump(a, todo, "read.json")
        return print(f"${c.spent():.2f}")
    import numpy as np
    text, rnd = {m["id"]: m["text"] for m in d["memories"]}, np.random.default_rng(3)

    def line(name, pairs):  # (group, old, new)
        g = collections.defaultdict(list)
        for k, o, n in pairs:
            g[k].append(n - o)
        s, k = np.array([sum(v) for v in g.values()]), np.array([len(v) for v in g.values()])
        i = rnd.integers(0, len(s), (10000, len(s)))
        b = 100 * s[i].sum(1) / k[i].sum(1)
        up, down = sum(n > o for _, o, n in pairs), sum(n < o for _, o, n in pairs)
        p = min(1, 2 * sum(math.comb(up + down, j) for j in range(min(up, down) + 1)) / 2 ** (up + down)) if up + down else 1
        print(f"{name}: {sum(o for _, o, _ in pairs)} -> {sum(n for _, _, n in pairs)} of {len(pairs)}, {100 * s.sum() / k.sum():+.1f} ({np.percentile(b, 2.5):+.1f} to {np.percentile(b, 97.5):+.1f}), +{up} -{down}, p = {p:.3g}")
    r = {x: load(a, f"{x}.json") for x in arms}
    for st in ("large", "small"):
        for name, kinds in (("one memory", ("plain", "reworded")), ("several", ("several",))):
            line(f"{st}: right memory in the reply, {name}", [(q["expected"][0], *(held(q, text, r[x][st][n][0]) for x in arms)) for n, q in enumerate(qs) if q["expected"] and q["kind"] in kinds])
        for x in arms:
            v = r[x][st]
            print(f"  {x}: {statistics.mean(len(z[0]) / 4 for z in v):.0f} tokens a reply, answerable {statistics.mean(len(z[0]) / 4 for z, q in zip(v, qs) if q['expected']):.0f}, median {statistics.median(z[1] for z in v):.0f} ms")
    if os.path.exists(f"{a.work}/read.json"):
        by = {(i["st"], i["n"], i["arm"]): i["lab"] for i in load(a, "read.json")}
        for st in ("large", "small"):
            asked = range(0, len(qs), PART[st])
            for name, lab, want in (("right, answerable", "R", True), ("wrong, answerable", "W", True), ("wrong, unanswerable", "W", False)):
                line(f"{st}: {name}", [((qs[n]["expected"] or [n])[0], *(by.get((st, n, x), "-") == lab for x in arms)) for n in asked if bool(qs[n]["expected"]) == want])
            print("  questions with the same reply count as no difference:", sum((st, n, "old") not in by for n in asked))


if __name__ == "__main__":
    main()
