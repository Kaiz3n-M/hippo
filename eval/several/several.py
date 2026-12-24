"""Questions that need several memories: does one `recall` bring all of them, and does a model answer from it?

    several.py stores DATA.json DIR --bin BIN --home DIR                     one store a project, filled through `remember`
    several.py calls DATA.json OUT.json --stores DIR --bin BIN --home DIR --work DIR [--model sonnet]   a model writes each call
    several.py replay DATA.json CALLS.json OUT.json --stores DIR --bin BIN --home DIR [--env N=V]       the same calls to another build
    several.py read DATA.json OUT.json --work DIR [--again N --stores DIR --bin BIN --home DIR]         answers, with up to N further calls
    several.py judge DATA.json OUT.json ... --work DIR

OUT.json holds a reply and a call for every question. Stdlib only.
"""
import argparse
import collections
import json
import math
import os
import pathlib
import re
import statistics
import sys
import time
from concurrent.futures import ThreadPoolExecutor

E = pathlib.Path(__file__).resolve().parent.parent
sys.path[:0] = [str(E / "also"), str(E / "ask2"), str(E / "closest")]
import calls as also  # noqa: E402
from run import HAIKU, JUDGE, SONNET, Claude  # noqa: E402

wide = also.module(E / "recall3" / "ours.py")
wide.LACKING = wide.LACKING.replace("enc IS NULL", "(enc IS NULL OR enc2 IS NULL)")
import ours  # noqa: E402

first_wait = wide.wait


def patient(db):
    """Other work on the machine can make the first vectors slow."""
    for _ in range(8):
        try:
            return first_wait(db)
        except SystemExit as e:
            print(e, flush=True)
    sys.exit("no vectors")


wide.wait = patient

READ = ("You are a coding assistant. You have a long-term memory of the user and their projects, reached through one tool:\n\n%s\n\n"
        "%s")
ONCE = "Reply to the user in one to three sentences."
MORE = ("Either answer the user in one to three sentences, or, if what you were shown is not enough, reply with nothing but the JSON object "
        "of another call's arguments.")
JS = "You grade answers against a reference. Be exact and strict."
JP = """Each item has a QUESTION, the REFERENCE answer and the assistant's ANSWER. Label each:
R = the answer gives everything the question asks for, in agreement with the reference (more detail is fine, and a detail of the reference that the question does not ask for may be missing).
P = nothing in it is wrong, but part of what is asked is missing or said to be unknown.
D = it says it does not know, or asks, and gives none of what is asked.
W = it states something that contradicts the reference, or a wrong person, amount, date or conclusion.
Reply with one line per item, "<number> <label>", nothing else.

"""


def head(q):
    return [e[:60] for e in q["exp"]]


def load(path):
    d = json.load(open(path, encoding="utf-8"))
    text = {m["id"]: m["text"] for m in d["memories"]}
    for q in d["queries"]:
        q["exp"] = [text[e] for e in q["expected"]]
    return d


def ref(q):
    """Sets G and H give the memory for an answer, or nothing where none is stored."""
    return (q.get("answer") or " / ".join(q["exp"])) if q["exp"] else "(nothing stored answers this: saying so is right, R; related facts told as related do no harm)"


def held(q, reply):
    return [h in (reply or "") for h in head(q)]


def table(qs, replies, name):
    rows = collections.defaultdict(list)
    for q, r in zip(qs, replies):
        if q["exp"] and r is not None:
            h = held(q, r)
            rows["all"].append((all(h), sum(h) / len(h)))
            rows[q["kind"]].append((all(h), sum(h) / len(h)))
    tok = statistics.mean(len(r) / 4 for r in replies if r is not None)
    print(f"{name}: " + "; ".join(f"{k} {sum(x[0] for x in v)}/{len(v)} (part {100 * statistics.mean(x[1] for x in v):.0f}%)" for k, v in rows.items())
          + f"; {tok:.0f} tokens", flush=True)


def sign(g, l):
    n = g + l
    return min(1, 2 * sum(math.comb(n, i) for i in range(min(g, l) + 1)) / 2**n) if n else 1


def server(a, ns):
    s = ours.Server(a.bin, a.home, f"{a.stores}/{ns}.db", ns, a.env)
    s.call("recall", query="warm up")
    return s


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("do", choices=["stores", "calls", "replay", "read", "judge"])
    ap.add_argument("data")
    ap.add_argument("files", nargs="+")
    ap.add_argument("--stores")
    ap.add_argument("--bin")
    ap.add_argument("--home", type=os.path.abspath)
    ap.add_argument("--work")
    ap.add_argument("--env", action="append", default=[])
    ap.add_argument("--model", choices=["haiku", "sonnet"], default="haiku")
    ap.add_argument("--again", type=int, default=0)
    ap.add_argument("--changed", action="store_true")
    ap.add_argument("--reps", type=int, default=1)
    ap.add_argument("--max-usd", type=float, default=4.5)
    a = ap.parse_args()
    data = load(a.data)
    qs = data["queries"]
    spaces = sorted({q["namespace"] for q in qs})
    model = HAIKU if a.model == "haiku" else SONNET
    if a.do == "stores":
        a.stores, a.hippo, a.fill = a.files[0], a.bin, "own"
        os.makedirs(a.stores, exist_ok=True)
        for ns in spaces:
            if not os.path.exists(f"{a.stores}/{ns}.done"):
                ours.fill_store(a, data, ns, f"{a.stores}/{ns}.db")
                open(f"{a.stores}/{ns}.done", "w").close()
            server(a, ns).close()
        return
    if a.do == "calls":
        c = Claude(a.work, a.max_usd)
        tool = None
        for ns in spaces[:1]:
            s = server(a, ns)
            tool = s.tools["recall"]
            s.close()
        with ThreadPoolExecutor(8) as ex:
            wrote = list(ex.map(lambda q: also.write(c, model, tool, q)[0], qs))
        json.dump(wrote, open(a.files[0], "w", encoding="utf-8"), indent=0)
        print(f"{sum(bool(w.get('also')) for w in wrote)} with also, ${c.spent():.2f}")
        return
    if a.do == "replay":
        wrote = json.load(open(a.files[0], encoding="utf-8"))
        wrote = wrote["calls"] if isinstance(wrote, dict) else wrote
        replies, ms = [None] * len(qs), []
        for ns in spaces:
            s = server(a, ns)
            for n, q in enumerate(qs):
                if q["namespace"] == ns and wrote[n]:
                    t = time.perf_counter()
                    replies[n] = also.raw(s, "recall", wrote[n])
                    ms.append(1e3 * (time.perf_counter() - t))
            tool = s.tools["recall"]
            s.close()
        json.dump({"replies": replies, "calls": wrote, "ms": ms, "tool": {k: tool[k] for k in ("name", "description", "inputSchema")}},
                  open(a.files[1], "w", encoding="utf-8"), indent=0)
        table(qs, replies, a.files[1].split("/")[-1])
        print(f"  median {statistics.median(ms):.0f} ms")
        return
    c = Claude(a.work, a.max_usd)
    if a.do == "read":
        d = json.load(open(a.files[0], encoding="utf-8"))
        system = READ % (json.dumps(d["tool"]), MORE if a.again else ONCE)
        shown = lambda call, r: f"<tool_call>{json.dumps(call)}</tool_call>\n<tool_result>\n{r}\n</tool_result>\n\n"
        work = [{"n": n, "rep": rep, "text": f"User: {q['q']}\n\n" + shown(d["calls"][n], d["replies"][n]), "seen": d["replies"][n], "more": [], "ans": None}
                for n, q in enumerate(qs) for rep in range(a.reps)]
        for turn in range(a.again + 1):
            open_ = [w for w in work if w["ans"] is None]
            last = turn == a.again
            sysm = READ % (json.dumps(d["tool"]), ONCE) if last else system
            with ThreadPoolExecutor(8) as ex:
                got = list(ex.map(lambda w: c(model, sysm, w["text"], w["rep"]), open_))
            again = collections.defaultdict(list)
            for w, t in zip(open_, got):
                m = re.search(r'\{.*"query".*\}', t, re.S)
                try:
                    call = json.loads(m.group(0)) if m and not last else None
                except ValueError:
                    call = None
                if call is None:
                    w["ans"] = t
                else:
                    w["more"].append(call)
                    again[qs[w["n"]]["namespace"]].append(w)
            for ns, ws in again.items():
                s = server(a, ns)
                for w in ws:
                    r = also.raw(s, "recall", w["more"][-1]) or "error"
                    w["text"] += shown(w["more"][-1], r)
                    w["seen"] += "\n" + r
                s.close()
        out = a.files[0].replace(".json", f".again{a.again}.json" if a.again else ".once.json")
        json.dump(work, open(out, "w", encoding="utf-8"), indent=0)
        print(f"{out}: {statistics.mean(len(w['more']) for w in work):.2f} further calls a question; all needed seen "
              f"{sum(all(held(qs[w['n']], w['seen'])) for w in work if qs[w['n']]['exp'])}/{sum(bool(qs[w['n']]['exp']) for w in work)}; {statistics.mean(len(w['seen']) / 4 for w in work):.0f} tokens of replies; ${c.spent():.2f}")
        return
    sets = {f: json.load(open(f, encoding="utf-8")) for f in a.files}
    if a.changed:  # only what was shown can differ, not how it was read: the rest is left out
        seen = [{w["n"]: w["seen"] for w in v} for v in sets.values()]
        same = {n for n in seen[0] if all(x[n] == seen[0][n] for x in seen)}
        sets = {f: [w for w in v if w["n"] not in same] for f, v in sets.items()}
        print(f"{len(same)} questions were shown the same in every file")
    todo = sorted({(w["n"], w["ans"]) for v in sets.values() for w in v})
    jobs, size, lab = [], 10, {}
    for i in range(0, len(todo), size):
        p = JP + "".join(f"[{k}]\nQUESTION: {qs[n]['q']}\nREFERENCE: {ref(qs[n])}\nANSWER: {t[:700]}\n\n" for k, (n, t) in enumerate(todo[i:i + size], 1))
        jobs.append((JUDGE, JS, p, 0, "low"))
    for i, r in zip(range(0, len(todo), size), c.many(jobs)):
        g = dict(re.findall(r"^\[?(\d+)\]?[ .:]+([RPDW])\b", r, re.M))
        for k, x in enumerate(todo[i:i + size], 1):
            lab[x] = g.get(str(k), "?")
    for f, v in sets.items():
        for w in v:
            w["lab"] = lab[w["n"], w["ans"]]
        json.dump(v, open(f.replace(".json", ".judged.json") if a.changed else f, "w", encoding="utf-8"), indent=0)
        by = collections.defaultdict(collections.Counter)
        for w in v:
            by["all"][w["lab"]] += 1
            by[qs[w["n"]]["kind"] if qs[w["n"]]["exp"] else "nothing stored"][w["lab"]] += 1
        print(f.split("/")[-1], {k: dict(x) for k, x in by.items()})
    print(f"${c.spent():.2f}")


if __name__ == "__main__":
    main()
