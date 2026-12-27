"""Questions whose answer takes two notes: does one `recall` bring both, and does a model answer from it?

    hops.py stores DATA.json W --bin BIN              a store for each project: "small" (its notes) and "large" (1,000 unrelated notes before them)
    hops.py calls  DATA.json W --bin BIN              Haiku writes the call of each question from recall's own definition, once for every build
    hops.py replay DATA.json W --bin BIN --tag T      the calls put to a build; prints how often a reply holds all that is needed
    hops.py read   DATA.json W --bin BIN --tag T      Haiku answers from the reply, with up to two further calls
    hops.py score  DATA.json W --tags OLD NEW         marks the answers (Sonnet 5.6, not told the build) and compares
    hops.py rule   DATA.json W --tags OLD NEW         the points of the blind test's rule that replies and marks decide
    hops.py times  DATA.json W --bins OLD NEW         the same calls to two builds by turns; `hooks` compares what the prompt hook adds

W holds everything; $HIPPO_MODELS is a folder with hippo's models. Every step resumes. The clock of the server is the test's (clock.c), so that
notes have their dates. Stdlib only.
"""
import argparse
import calendar
import collections
import hashlib
import json
import os
import pathlib
import random
import re
import statistics
import subprocess
import sys
import threading
import time
from concurrent.futures import ThreadPoolExecutor

sys.dont_write_bytecode = True
E = pathlib.Path(__file__).resolve().parent.parent
sys.path[:0] = [str(E / "hops"), str(E / "closest")]
from gen import Few, grade  # noqa: E402
from run import HAIKU  # noqa: E402

TODAY = "2026-09-07"
LOCK = threading.Lock()
SIZES = ("small", "large")
KINDS = ("linked", "linked-a", "linked-b", "single", "near", "none")
WRITE = ("You are a coding assistant working in a project folder. Today is " + TODAY + ". You have one tool:\n\n%s\n\n"
         "Call it for what the user asks. Reply with the JSON object of the call's arguments and nothing else.")
READ = ("You are a coding assistant. Today is " + TODAY + ". You have a long-term memory of the user and their projects, reached through one tool:\n\n%s\n\n%s")
ONCE = "Reply to the user in one to three sentences, only from what the memory returned. If it does not hold the answer, say so instead of guessing."
MORE = ONCE + " Or, if what you were shown is not enough, reply with nothing but the JSON object of another call's arguments."


class Server:
    def __init__(self, w, binary, db, ns, env=()):
        self.home, self.db = f"{w}/home", db
        os.makedirs(f"{self.home}/hippo", exist_ok=True)
        os.makedirs(f"{self.home}/cwd/{ns}", exist_ok=True)
        with LOCK:
            if not os.path.islink(f"{self.home}/hippo/models"):
                os.symlink(os.path.realpath(os.environ["HIPPO_MODELS"]), f"{self.home}/hippo/models")
            lib = f"{w}/clock.dylib"
            if not os.path.exists(lib):
                subprocess.run(["cc", "-dynamiclib", "-O1", "-o", lib, str(E / "hops" / "clock.c")], check=True)
        self.clock = f"{db}.clock.{os.getpid()}.{os.path.basename(w)}"
        self.day(TODAY)
        e = {"PATH": "/usr/bin:/bin", "HOME": f"{self.home}/home", "HIPPO_HOME": f"{self.home}/hippo", "CLAUDE_CONFIG_DIR": f"{self.home}/claude", "HIPPO_DB": db, "HF_HUB_OFFLINE": "1",
             "FAKE_CLOCK": self.clock, "DYLD_INSERT_LIBRARIES": lib, "RAYON_NUM_THREADS": "4", "VECLIB_MAXIMUM_THREADS": "4", **dict(x.split("=", 1) for x in env)}
        self.env, self.cwd = e, f"{self.home}/cwd/{ns}"
        self.p = subprocess.Popen([os.path.abspath(binary), "serve", "--namespace", ns], stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.DEVNULL, text=True, env=e, cwd=f"{self.home}/cwd/{ns}")
        self.n = 0
        self.rq("initialize", {"protocolVersion": "2025-06-18", "capabilities": {}, "clientInfo": {"name": "eval", "version": "0"}})
        self.p.stdin.write('{"jsonrpc":"2.0","method":"notifications/initialized"}\n')
        self.tools = {t["name"]: t for t in self.rq("tools/list", {})["tools"]}

    def day(self, d, minute=0):
        with open(self.clock, "w") as f:
            f.write(str(calendar.timegm(time.strptime(d, "%Y-%m-%d")) + 9 * 3600 + 60 * minute))

    def rq(self, method, params):
        self.n += 1
        self.p.stdin.write(json.dumps({"jsonrpc": "2.0", "id": self.n, "method": method, "params": params}) + "\n")
        self.p.stdin.flush()
        while line := self.p.stdout.readline():
            r = json.loads(line)
            if r.get("id") == self.n:
                return r["result"] if "result" in r else {"content": [{"type": "text", "text": "error: " + r["error"]["message"]}]}
        raise SystemExit("the server stopped")

    def call(self, name, **a):
        return "\n".join(c["text"] for c in self.rq("tools/call", {"name": name, "arguments": a})["content"] if c["type"] == "text")

    def ready(self):
        """Wait until every memory has its vectors, as in a session that has run for a while."""
        import sqlite3
        self.call("recall", query="warm up")
        for _ in range(3000):
            c = sqlite3.connect(self.db, timeout=20)
            n = c.execute("SELECT count(*) FROM memories m LEFT JOIN cue_vectors v ON v.id = m.id WHERE superseded_by IS NULL AND (coalesce(v.enc, m.enc) IS NULL OR coalesce(v.enc2, m.enc2) IS NULL)").fetchone()[0]
            c.close()
            if not n:
                break
            time.sleep(0.3)
        else:
            raise SystemExit("no vectors")
        time.sleep(0.5)
        self.call("recall", query="warm up again")
        return self

    def close(self):
        self.p.stdin.close()
        self.p.wait(60)
        os.unlink(self.clock)


def load(path):
    d = json.load(open(path, encoding="utf-8"))
    text = {m["id"]: m["text"] for m in d["memories"]}
    for q in d["queries"]:
        q["exp"] = [text[e] for e in q["expected"]]
    return d, list(dict.fromkeys(q["world"] for q in d["queries"]))


def stores(a, d, worlds):
    def one(job):
        w, size = job
        db = f"{a.w}/stores/{w}-{size}.db"
        if os.path.exists(db + ".done"):
            return
        for f in pathlib.Path(f"{a.w}/stores").glob(f"{w}-{size}.db*"):
            f.unlink()
        s, odd = Server(a.w, a.bin, db, w), 0
        for want in (("fill", w) if size == "large" else (w,)):
            for n, m in enumerate(x for x in d["memories"] if x["world"] == want):
                s.day(m["date"], n % 600)
                odd += not s.call("remember", text=m["text"]).startswith("saved #")
        s.day(TODAY)
        s.ready().close()
        open(db + ".done", "w").close()
        print(w, size, "saved;", odd, "with another reply", flush=True)
    os.makedirs(f"{a.w}/stores", exist_ok=True)
    with ThreadPoolExecutor(3) as ex:
        list(ex.map(one, [(w, z) for w in worlds for z in a.sizes]))


def as_call(t):
    m = re.search(r'\{.*"query".*\}', t, re.S)
    try:
        c = json.loads(m.group(0)) if m else None
    except ValueError:
        return None
    c = c.get("arguments", c) if c else None
    return {k: v for k, v in c.items() if k in ("query", "also", "k") and v} if isinstance(c, dict) and isinstance(c.get("query"), str) else None


def tool_text(s):
    return json.dumps({k: s.tools["recall"][k] for k in ("name", "description", "inputSchema")})


def calls(a, d, worlds):
    c = Few(a.w, a.max_usd)
    s = Server(a.w, a.bin, f"{a.w}/stores/{worlds[0]}-small.db", worlds[0])
    tool = tool_text(s)
    s.close()
    with ThreadPoolExecutor(4) as ex:
        got = list(ex.map(lambda q: as_call(c(HAIKU, WRITE % tool, f"Project folder: {q['world']}\n\nUser: {q['q']}")), d["queries"]))
    json.dump({q["id"]: g or {"query": q["q"]} for q, g in zip(d["queries"], got)}, open(f"{a.w}/calls-{a.part}.json", "w", encoding="utf-8"), indent=0)
    print(sum(g is None for g in got), "not readable, of", len(got), f"${c.spent():.2f}")


def holds(q, reply):
    flat = " ".join(reply.split())
    return [" ".join(e.split())[:60] in flat for e in q["exp"]]


def replay(a, d, worlds):
    """Each store by two servers one after the other; where they differ (it was seen once, for a whole server) a third decides."""
    wrote, out = json.load(open(f"{a.w}/calls-{a.part}.json", encoding="utf-8")), {}
    ms = collections.defaultdict(list)

    def one(w, z):
        s, r = Server(a.w, a.bin, f"{a.w}/stores/{w}-{z}.db", w, a.env).ready(), {}
        for q in d["queries"]:
            if q["world"] == w:
                t = time.perf_counter()
                r[f"{z}|{q['id']}"] = s.call("recall", **wrote[q["id"]])
                ms[z].append(1e3 * (time.perf_counter() - t))
        s.close()
        return r
    for w in worlds:
        for z in a.sizes:
            r = [one(w, z), one(w, z)]
            if r[0] != r[1]:
                r.append(one(w, z))
                print(w, z, "two servers differ in", sum(r[0][k] != r[1][k] for k in r[0]), "replies; no two of three alike in", sum(len({x[k] for x in r}) == 3 for k in r[0]), flush=True)
            out |= {k: collections.Counter(x[k] for x in r).most_common(1)[0][0] for k in r[0]}
    json.dump(out, open(f"{a.w}/replies-{a.part}-{a.tag}.json", "w", encoding="utf-8"), indent=0)
    for z in a.sizes:
        row = []
        for k in KINDS[:-1]:
            h = [all(holds(q, out[f"{z}|{q['id']}"])) for q in d["queries"] if q["kind"].startswith(k)]
            row.append(f"{k} {sum(h)}/{len(h)}")
        tok = lambda f: statistics.mean([len(out[f"{z}|{q['id']}"]) / 4 for q in d["queries"] if f(q)] or [0])  # noqa: E731
        print(f"{a.tag} {z}: " + "; ".join(row) + f"; tokens {tok(lambda q: q['kind'] != 'none'):.0f}, none {tok(lambda q: q['kind'] == 'none'):.0f}; median {statistics.median(ms[z]):.0f} ms", flush=True)


def part_of(i, share):
    return int(hashlib.sha256(i.encode()).hexdigest()[:8], 16) < share * 2**32


def reader(a, d, worlds):
    c = Few(a.w, a.max_usd)
    wrote, got = json.load(open(f"{a.w}/calls-{a.part}.json", encoding="utf-8")), json.load(open(f"{a.w}/replies-{a.part}-{a.tag}.json", encoding="utf-8"))
    shown = lambda call, r: f"<tool_call>{json.dumps(call, ensure_ascii=False)}</tool_call>\n<tool_result>\n{r}\n</tool_result>\n\n"  # noqa: E731
    qs = {q["id"]: q for q in d["queries"]}
    work = [{"at": at, "rep": rep, "text": f"User: {qs[at.split('|')[1]]['q']}\n\n" + shown(wrote[at.split("|")[1]], r), "seen": r, "more": 0, "ans": None}
            for at, r in got.items() if at.split("|")[0] in a.sizes and part_of(at.split("|")[1], a.share) and (at[0] == "s" or qs[at.split("|")[1]]["kind"].startswith(tuple(a.large))) for rep in range(a.reps)]
    s = Server(a.w, a.bin, f"{a.w}/stores/{worlds[0]}-small.db", worlds[0])
    tool = tool_text(s)
    s.close()
    for turn in range(3):
        todo = [w for w in work if w["ans"] is None]
        with ThreadPoolExecutor(4) as ex:
            said = list(ex.map(lambda w: c(HAIKU, READ % (tool, ONCE if turn == 2 else MORE), w["text"], w["rep"]), todo))
        again = collections.defaultdict(list)
        for w, t in zip(todo, said):
            call = None if turn == 2 else as_call(t)
            if call is None:
                w["ans"] = t
            else:
                z, i = w["at"].split("|")
                again[qs[i]["world"], z].append((w, call))
        for (ns, z), ws in again.items():
            s = Server(a.w, a.bin, f"{a.w}/stores/{ns}-{z}.db", ns, a.env).ready()
            for w, call in ws:
                r = s.call("recall", **call)
                w["text"] += shown(call, r)
                w["seen"] += "\n" + r
                w["more"] += 1
            s.close()
    for w in work:
        del w["text"]
    json.dump(work, open(f"{a.w}/answers-{a.part}-{a.tag}.json", "w", encoding="utf-8"), indent=0, ensure_ascii=False)
    print(a.tag, len(work), "answers;", sum(w["more"] for w in work), f"further calls; ${c.spent():.2f}, {len(c.cache)} calls", flush=True)


def spread(pairs, seed=1, n=10000):
    """Mean of new minus old in points, with its 95% range over questions."""
    x = [100 * (b - a) for a, b in pairs]
    if not any(x):
        return 0.0, 0.0, 0.0
    r = random.Random(seed)
    m = sorted(statistics.fmean(r.choices(x, k=len(x))) for _ in range(n))
    return statistics.fmean(x), m[int(0.025 * n)], m[int(0.975 * n)]


def score(a, d, worlds):
    c = Few(a.w, a.max_usd)
    qs = {q["id"]: q for q in d["queries"]}
    ans = {t: json.load(open(f"{a.w}/answers-{a.part}-{t}.json", encoding="utf-8")) for t in a.tags}
    items = [(qs[w["at"].split("|")[1]], w) for t in a.tags for w in ans[t]]
    lab = grade(c, [(q["q"], q["answer"], q["exp"], w["ans"]) for q, w in items])
    for (_, w), x in zip(items, lab):
        w["lab"] = x
    mean = {t: collections.defaultdict(lambda: collections.defaultdict(list)) for t in a.tags}
    for t in a.tags:
        for w in ans[t]:
            m, q = mean[t][w["at"]], qs[w["at"].split("|")[1]]
            for k in "RWN":
                m[k].append(w["lab"] == k)
            m["first"].append(bool(q["exp"]) and all(holds(q, w["seen"])))
            m["tokens"].append(len(w["seen"]) / 4)
            m["more"].append(w["more"])
        json.dump(ans[t], open(f"{a.w}/marked-{a.part}-{t}.json", "w", encoding="utf-8"), indent=0, ensure_ascii=False)
    old, new = a.tags[0], a.tags[-1]
    for z in a.sizes:
        for k in KINDS:
            ids = [i for i in mean[old] if i.startswith(z) and qs[i.split("|")[1]]["kind"].startswith(k)]
            if not ids:
                continue
            print(f"\n{z}, {k}, {len(ids)} questions")
            for what, name in (("R", "right"), ("W", "wrong"), ("first", "all needed seen"), ("more", "further calls"), ("tokens", "tokens")):
                v = {t: [statistics.fmean(mean[t][i][what]) for i in ids] for t in a.tags}
                scale = 1 if what == "tokens" else 100
                line = "  " + f"{name:16}" + "  ".join(f"{t} {scale * statistics.fmean(v[t]):.1f}" for t in a.tags)
                if what != "tokens":
                    m, lo, hi = spread(list(zip(v[old], v[new])))
                    line += f"   {new} - {old}: {m:+.1f} ({lo:+.1f} to {hi:+.1f}), +{sum(y > x for x, y in zip(v[old], v[new]))} -{sum(y < x for x, y in zip(v[old], v[new]))}"
                print(line)
    print(f"\n${c.spent():.2f}, {len(c.cache)} calls")


def needed(q):
    """What the reply must hold. Of three near-duplicates it is the one that shares most words with question and answer."""
    if q["kind"] != "near":
        return q["exp"]
    words = lambda t: set(re.findall(r"\w+", t.lower()))  # noqa: E731
    seen = collections.Counter(w for e in q["exp"] for w in words(e))
    asked = words(q["q"] + " " + (q["answer"] or ""))
    return [max(q["exp"], key=lambda e: sum(1 / seen[w] for w in words(e) & asked))]


def rule(a, d, worlds):
    old, new = a.tags
    rep = {t: json.load(open(f"{a.w}/replies-{a.part}-{t}.json", encoding="utf-8")) for t in a.tags}
    linked = [q for q in d["queries"] if q["kind"].startswith("linked")]
    plain = [q for q in d["queries"] if q["kind"] in ("single", "near")]
    none = [q for q in d["queries"] if q["kind"] == "none"]
    full = lambda t, z, q: all(holds({"exp": needed(q)}, rep[t][f"{z}|{q['id']}"]))  # noqa: E731

    def line(name, pairs, scale=""):
        if not pairs:
            return
        m, lo, hi = spread(pairs)
        x, y = (100 * statistics.fmean(p[i] for p in pairs) for i in (0, 1))
        print(f"{name:66} {x:5.1f} -> {y:5.1f}  {m:+.1f} ({lo:+.1f} to {hi:+.1f})  +{sum(b > a for a, b in pairs)} -{sum(b < a for a, b in pairs)} of {len(pairs)}")
    for z in a.sizes:
        line(f"1. linked, all in the first reply, {z}", [(full(old, z, q), full(new, z, q)) for q in linked])
    both = lambda t, q: statistics.fmean(full(t, z, q) for z in a.sizes)  # noqa: E731
    line("3. one fact and near, needed note in the first reply, both", [(both(old, q), both(new, q)) for q in plain])
    for z in a.sizes:
        line(f"   the same, {z}", [(full(old, z, q), full(new, z, q)) for q in plain])
    for z in a.sizes:
        n = [statistics.fmean(len(r) / 4 for k, r in rep[t].items() if k.startswith(z)) for t in a.tags]
        print(f"7. tokens, first reply, {z}: {n[0]:.1f} -> {n[1]:.1f} ({100 * (n[1] / n[0] - 1):+.1f}%)")
    if not os.path.exists(f"{a.w}/marked-{a.part}-{new}.json"):
        return
    got = {t: {w["at"]: w for w in json.load(open(f"{a.w}/marked-{a.part}-{t}.json", encoding="utf-8"))} for t in a.tags}

    def mean(t, q, lab, sizes=SIZES):
        v = [got[t][f"{z}|{q['id']}"]["lab"] == lab for z in sizes if f"{z}|{q['id']}" in got[t]]
        return statistics.fmean(v) if v else None

    def marks(name, qs, lab, sizes=SIZES):
        p = [(mean(old, q, lab, sizes), mean(new, q, lab, sizes)) for q in qs]
        line(name, [x for x in p if None not in x])
    marks("2. linked, right, both", linked, "R")
    marks("4. one fact and near, right, small", plain, "R", ("small",))
    marks("5. nothing stored, wrong, both", none, "W")
    marks("6. linked, wrong, both", linked, "W")
    for z in a.sizes:
        marks(f"   linked, right, {z}", linked, "R", (z,))
        marks(f"   nothing stored, wrong, {z}", none, "W", (z,))
    n = [statistics.fmean(len(w["seen"]) / 4 for w in got[t].values()) for t in a.tags]
    print(f"7. tokens, all replies a question: {n[0]:.1f} -> {n[1]:.1f} ({100 * (n[1] / n[0] - 1):+.1f}%); further calls {sum(w['more'] for w in got[old].values())} -> {sum(w['more'] for w in got[new].values())} on {len(got[old])}")


def times(a, d, worlds):
    """Each call to both builds, the order by turns, three rounds; the median and the paired difference."""
    wrote = json.load(open(f"{a.w}/calls-{a.part}.json", encoding="utf-8"))
    for z in a.sizes:
        ms, diff = [[], []], []
        for w in worlds:
            s = [Server(f"{a.w}/t{i}", b, f"{a.w}/stores/{w}-{z}.db", w, a.env).ready() for i, b in enumerate(a.bins)]
            for r in range(3):
                for n, q in enumerate([q for q in d["queries"] if q["world"] == w][:40]):
                    one = [0.0, 0.0]
                    for i in ((0, 1) if (n + r) % 2 else (1, 0)):
                        t = time.perf_counter()
                        s[i].call("recall", **wrote[q["id"]])
                        one[i] = 1e3 * (time.perf_counter() - t)
                        ms[i].append(one[i])
                    diff.append(one[1] - one[0])
            for x in s:
                x.close()
        m = [statistics.median(x) for x in ms]
        print(f"8. {z}: median {m[0]:.1f} -> {m[1]:.1f} ms ({100 * (m[1] / m[0] - 1):+.1f}%), paired {statistics.median(diff):+.2f} ms, {len(diff)} pairs; load {os.getloadavg()[0]:.1f}", flush=True)


def hooks(a, d, worlds):
    same = n = 0
    for w in worlds:
        s = Server(a.w, a.bins[0], f"{a.w}/stores/{w}-small.db", w)
        for q in (q for q in d["queries"] if q["world"] == w):
            said = [subprocess.run([os.path.abspath(b), "hook", "prompt"], input=json.dumps({"session_id": f"{q['id']}-{i}", "cwd": s.cwd, "hook_event_name": "UserPromptSubmit", "prompt": q["q"]}), capture_output=True, text=True, env=s.env, cwd=s.cwd).stdout for i, b in enumerate(a.bins)]
            same += said[0] == said[1]
            if said[0] != said[1]:
                print(q["id"], json.dumps(said), flush=True)
            n += bool(said[0])
        s.close()
    print(f"10. the prompt hook: the same for {same} of {len(d['queries'])}; it said something for {n}")


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("do", choices=["stores", "calls", "replay", "read", "score", "rule", "times", "hooks"])
    ap.add_argument("data")
    ap.add_argument("w", type=os.path.abspath)
    ap.add_argument("--bin")
    ap.add_argument("--tag")
    ap.add_argument("--tags", nargs="+")
    ap.add_argument("--bins", nargs=2)
    ap.add_argument("--sizes", nargs="+", default=list(SIZES))
    ap.add_argument("--share", type=float, default=1, help="read only this share of the questions")
    ap.add_argument("--large", nargs="+", default=["linked", "none"], help="the kinds that are read in the large store too")
    ap.add_argument("--reps", type=int, default=1)
    ap.add_argument("--env", action="append", default=[])
    ap.add_argument("--max-usd", type=float, default=60)
    a = ap.parse_args()
    a.part = pathlib.Path(a.data).stem
    d, worlds = load(a.data)
    {"stores": stores, "calls": calls, "replay": replay, "read": reader, "score": score, "rule": rule, "times": times, "hooks": hooks}[a.do](a, d, worlds)


if __name__ == "__main__":
    main()
