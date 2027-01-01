#!/usr/bin/env python3
"""The measurement of PLAN.md. No session of an agent.

    BLIND_KEEP=.. HIPPO_BIN=.. MODELS=.. WORK=.. measure.py

BLIND_KEEP holds the material, stores and session logs of eval/arrive/blind; WORK is a folder for copies."""
import collections, difflib, json, math, os, random, re, shutil, subprocess, sys, time

H = os.path.dirname(os.path.abspath(__file__))
KEEP, BIN, MODELS, WORK = (os.environ[x] for x in ("BLIND_KEEP", "HIPPO_BIN", "MODELS", "WORK"))
DATA, MAT = KEEP + "/data/main", KEEP + "/material"
NAMES = sorted(n for n in os.listdir(MAT) if os.path.isdir(f"{MAT}/{n}"))
A_SETS, B_SETS = ("d700", "d1500", "file", "msg"), ("all", "names")
load = lambda *p: json.load(open(os.path.join(*p), encoding="utf-8"))  # noqa: E731
FULL = re.compile(r"(?m)^#(\d+) (?!.*\[a note of \d+ characters, not shown)")
RESULT = load(H, "../arrive/blind/result.json")
STORES = load(DATA, "stores.json")


def walk(root):
    for d, _, fs in os.walk(root):
        for f in sorted(fs):
            p = os.path.join(d, f)
            if "__pycache__" not in p:
                yield os.path.relpath(p, root), p


def read(p):
    try:
        return open(p, encoding="utf-8").read()
    except (OSError, UnicodeDecodeError):
        return ""


def changes(n, i):
    """(path, added lines, the file as it was) for each file that `usual` changes, tests left out."""
    out = []
    for rel, p in sorted(walk(f"{MAT}/{n}/checks/{i}/usual")):
        if rel.startswith(("test/", "tests/")) or os.path.basename(rel).startswith("test_"):
            continue
        old = read(f"{MAT}/{n}/files/{rel}")
        diff = difflib.unified_diff(old.splitlines(), read(p).splitlines(), lineterm="")
        add = "\n".join(x[1:] for x in diff if x.startswith("+") and not x.startswith("+++"))
        if add.strip():
            out.append((rel, add, old))
    return out


def shown(n, i):
    """What hooks put before the agent at start and at each message, and everything it saw, `recall` too."""
    a = RESULT[f"{n}/{i}"]["today"]["attempt"]
    hooks, every = set(), set()
    for line in open(f"{DATA}/out/logs/{n}-{i}-a-{a}.jsonl", encoding="utf-8"):
        o = json.loads(line)
        if o.get("type") == "system" and o.get("subtype") == "hook_response":
            ids = {int(x) for x in FULL.findall(o.get("output") or "")}
            every |= ids
            if o.get("hook_event") in ("SessionStart", "UserPromptSubmit"):
                hooks |= ids
        elif o.get("type") == "user" and isinstance(o["message"]["content"], list):
            for b in o["message"]["content"]:
                if b.get("type") == "tool_result":
                    c = b.get("content")
                    t = c if isinstance(c, str) else "\n".join(x.get("text", "") for x in c or [])
                    every |= {int(x) for x in FULL.findall(t)}
    return hooks, every


class Server:
    def __init__(self, n):
        d = f"{WORK}/{n}"
        shutil.rmtree(d, ignore_errors=True)
        os.makedirs(d + "/home")
        os.symlink(MODELS, d + "/home/models")
        shutil.copy2(f"{DATA}/stores/{n}-2500.db", d + "/home/memory.db")
        env = {"PATH": "/usr/bin:/bin", "HOME": d, "HIPPO_HOME": d + "/home", "HF_HUB_OFFLINE": "1", "HIPPO_NAMESPACE": n}
        self.p = subprocess.Popen([BIN, "serve"], env=env, cwd=d, stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.DEVNULL, text=True)
        self.k = 0
        self.call("initialize", {"protocolVersion": "2025-06-18", "capabilities": {}, "clientInfo": {"name": "measure", "version": "1"}})
        self.p.stdin.write('{"jsonrpc":"2.0","method":"notifications/initialized"}\n')
        was, same = None, 0
        for _ in range(600):  # until the encoders are there: five equal replies
            now = self.recall("how are the tests run and what was decided about dates")
            same, was = same + 1 if now == was else 0, now
            if same == 5:
                return
            time.sleep(0.2)
        sys.exit("the server never settled")

    def call(self, method, params):
        self.k += 1
        self.p.stdin.write(json.dumps({"jsonrpc": "2.0", "id": self.k, "method": method, "params": params}) + "\n")
        self.p.stdin.flush()
        while (x := json.loads(self.p.stdout.readline())).get("id") != self.k:
            pass
        assert "error" not in x and not x["result"].get("isError"), x
        return x["result"]

    def recall(self, q):
        r = self.call("tools/call", {"name": "recall", "arguments": {"query": q, "k": 50}})
        return [int(x) for x in FULL.findall("\n".join(c.get("text", "") for c in r["content"]))]


def pick(lists, seen):
    """3 notes not shown, from ranked lists taken by turns."""
    out = []
    for k in range(max((len(x) for x in lists), default=0)):
        for x in lists:
            if k < len(x) and x[k] not in seen and x[k] not in out and len(out) < 3:
                out.append(x[k])
    return out


def tokens(text):
    out = []
    for w in re.findall(r"[A-Za-z0-9_]+", text):
        for p in re.findall(r"[A-Z]+(?![a-z])|[A-Z]?[a-z]+|\d+", w):
            p = p.lower()
            out.append(p[:-1] if len(p) > 3 and p.endswith("s") else p)
    return [p for p in out if len(p) > 2 or p.isdigit()]


def bm25(notes):
    docs = {i: collections.Counter(tokens(t)) for i, t in notes}
    df = collections.Counter(w for d in docs.values() for w in d)
    avg = sum(sum(d.values()) for d in docs.values()) / len(docs)

    def rank(query):
        q = set(tokens(query))
        score = {}
        for i, d in docs.items():
            ln = sum(d.values())
            score[i] = sum(math.log(1 + (len(docs) - df[w] + 0.5) / (df[w] + 0.5)) * d[w] * 2.2 / (d[w] + 1.2 * (0.25 + 0.75 * ln / avg)) for w in q if w in d)
        return [i for i in sorted(score, key=lambda i: (-score[i], i)) if score[i] > 0][:50]
    return rank


def names(text, rel):
    w = re.findall(r"\b[A-Za-z_][A-Za-z0-9_]*\b(?=\s*\()|\b[A-Za-z0-9]+_[A-Za-z0-9_]+\b|\b[a-z]+[A-Z][A-Za-z0-9]*\b", text)
    return " ".join(w + [os.path.splitext(os.path.basename(rel))[0]])


def run():
    import sqlite3
    rows = []
    for n in NAMES:
        text = {i: t for i, _, t in load(DATA, "notes", f"{n}.json")["notes"]}
        marks, ids = load(DATA, "marks", f"{n}.json"), STORES[f"{n}-2500"]["ids"]
        tasks = {t["id"]: t["messages"] for t in load(MAT, n, "tasks.json")}
        c = sqlite3.connect(f"file:{DATA}/stores/{n}-2500.db?mode=ro&immutable=1", uri=True)
        rank = bm25(c.execute("SELECT id, text FROM memories WHERE superseded_by IS NULL").fetchall())
        c.close()
        server = Server(n)
        for key, v in RESULT.items():
            if not key.startswith(n + "/") or v["kind"] != "decision" or not v["counts for bars 1 and 2"]:
                continue
            i = key.split("/")[1]
            parts = [{ids[text[x]] for x in p} for p in marks[key]["parts"]]
            assert all(parts), key
            hooks, every = shown(n, i)
            ch = changes(n, i)
            msg = "\n".join(tasks[i])
            add = "\n".join(a for _, a, _ in ch)
            q = {"base": [msg], "d700": [add[:700]], "d1500": [add[:1500]], "file": [a[:1500] for _, a, _ in ch], "msg": [(msg + "\n" + add)[:1500]]}
            lists = {s: [server.recall(x) for x in qs if x.strip()] for s, qs in q.items()}
            lists["all"] = [rank("\n".join(f"{r}\n{o}" for r, _, o in ch))]
            lists["names"] = [rank("\n".join(names(o, r) for r, _, o in ch))]
            rows.append({"project": n, "task": i, "parts": parts, "hooks": hooks, "every": every, "about": {ids[text[x]] for x in marks[key]["notes"]},
                         "changed": len(ch), "lists": lists})
        server.p.stdin.close()
        server.p.wait()
        shutil.rmtree(f"{WORK}/{n}")
        print(n, len(rows), flush=True)
    return rows


def score(rows, arm, seen="hooks"):
    """Per row (parts in view, parts, every part in view, added about the task, added)."""
    out = []
    for r in rows:
        add = [] if arm is None else pick(r["lists"][arm], r[seen])
        view = r[seen] | set(add)
        got = sum(bool(p & view) for p in r["parts"])
        out.append((got, len(r["parts"]), int(got == len(r["parts"])), len(set(add) & r["about"]), len(add)))
    return out


def gain(rows, a, b, col, per):
    by = collections.defaultdict(lambda: [0, 0])
    for r, x, y in zip(rows, a, b):
        by[r["project"]][0] += x[col] - y[col]
        by[r["project"]][1] += x[1] if per == "part" else 1
    g = list(by.values())
    f = lambda s: 100 * sum(x for x, _ in s) / sum(y for _, y in s)  # noqa: E731
    rnd = random.Random(1)
    v = sorted(f(rnd.choices(g, k=len(g))) for _ in range(10000))
    return [round(f(g), 1), round(v[249], 1), round(v[9750], 1)]


def table(rows, arms, seen):
    base, none = score(rows, "base", seen), score(rows, None, seen)
    parts, out = sum(x[1] for x in base), {}
    for a in [None, "base", *arms]:
        s = score(rows, a, seen)
        out[a or "nothing more"] = {"parts": f"{sum(x[0] for x in s)}/{parts}", "tasks": f"{sum(x[2] for x in s)}/{len(rows)}",
                                    "added about the task": f"{sum(x[3] for x in s)}/{sum(x[4] for x in s)}",
                                    "parts over nothing": gain(rows, s, none, 0, "part"), "parts over base": gain(rows, s, base, 0, "part"), "tasks over base": gain(rows, s, base, 2, "task")}
    return out


rows = run()
half = {n: k % 2 for k, n in enumerate(NAMES)}
choose, judge = [[r for r in rows if half[r["project"]] == h] for h in (0, 1)]
out = {"tasks": [len(choose), len(judge)], "changed files a task": round(sum(r["changed"] for r in rows) / len(rows), 2), "choose": table(choose, A_SETS + B_SETS, "hooks")}
best = [max(s, key=lambda a: (sum(x[0] for x in score(choose, a)), sum(x[2] for x in score(choose, a)))) for s in (A_SETS, B_SETS)]
out["chosen"] = best
out["judge"] = table(judge, best, "hooks")
out["judge, all the agent saw counted"] = table(judge, best, "every")
json.dump(out, open(H + "/results.json", "w"), indent=1)
print(json.dumps(out, indent=1))
