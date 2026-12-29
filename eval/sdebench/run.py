"""Stores the sources of sde-bench in hippo and asks with the bug reports. No model that writes, no code of the benchmark.

    python3 -I eval/sdebench/run.py --data DIR --bin HIPPO --models DIR --work DIR [--forms messages,whole,policy,named,kept] [--stores all,own]

DIR/tasks.jsonl and DIR/decoys.jsonl are read as data; `hidden_test` is dropped on reading. Every answer is a line in WORK/rows.jsonl; what is there is not asked again. score.py reads it.
"""
import argparse, calendar, collections, datetime, json, os, random, re, shutil, sqlite3, subprocess, threading, time
from concurrent.futures import ThreadPoolExecutor
HERE = os.path.dirname(os.path.abspath(__file__))
TODAY, NS = "2026-09-07", "boltons"
LOCK = threading.Lock()


def read(data):
    tasks = [json.loads(x) for x in open(f"{data}/tasks.jsonl", encoding="utf-8")]
    for t in tasks:
        del t["hidden_test"]
        t["trap"] = t["task_id"].split("-")[1]
    decoys = [json.loads(x) for x in open(f"{data}/decoys.jsonl", encoding="utf-8")]
    return tasks, decoys


def day(n):
    return (datetime.date.fromisoformat(TODAY) - datetime.timedelta(days=n)).isoformat()


def talks(t):
    """[(letter, messages)] of a task's conversations."""
    if not t["conversations"]:
        return []
    c = json.loads(t["conversations"])
    return [("c", c)] if isinstance(c[0], dict) else list(zip("ab", c))


def commit(t):
    return f"{t['decision_subject']}\n\n{t['decision_rationale']}" if t["decision_subject"] else None


def said(m):
    return {"user": "User", "assistant": "Assistant"}[m["role"]] + ": " + m["text"]


def chat(form, d, name, ms):
    if form == "whole":
        return [(d, 0, name, "\n\n".join(map(said, ms)))]
    return [(d, i, f"{name}{i}", said(m)) for i, m in enumerate(ms)]


def notes(form, t):
    """[(day, minute, label, text)] of a task."""
    r = random.Random("day " + t["task_id"])
    if form in ("policy", "named"):
        fn = ", ".join(x for x in (t["module"], t["function"]) if x)
        return [(day(r.randint(5, 170)), 0, "p", t["policy"] if form == "policy" else f"{fn}: {t['policy']}")]
    first = r.randint(40, 170)
    out = []
    for letter, ms in talks(t):
        out += chat(form, day(first - 30 * (letter == "b")), f"{letter}", ms)
    if commit(t):
        out += [(day(first), 0, "h", commit(t)), (day(first - 10), 0, "cause", t["cause_subject"])]
    return out


def noise(form, decoys):
    out = []
    for d in decoys:
        r = random.Random("day " + d["id"])
        out += chat("whole" if form == "whole" else "messages", day(r.randint(5, 170)), d["id"] + ":", json.loads(d["turns"]))
    return sorted(out, key=lambda x: (x[0], x[2].split(":")[0], x[1]))


class Home:
    """A home of its own for one store: hippo's folder, the project, the clock."""
    def __init__(self, a, name, db=None):
        self.a, self.h = a, f"{a.work}/homes/{name}"
        shutil.rmtree(self.h, ignore_errors=True)
        self.cwd = f"{self.h}/{NS}"
        os.makedirs(self.h + "/hippo")
        os.symlink(os.path.realpath(a.models), self.h + "/hippo/models")
        subprocess.run(["git", "init", "-q", self.cwd], check=True)
        self.db = self.h + "/hippo/memory.db"
        for end in ("", "-wal") if db else ():
            if os.path.exists(db + end):
                subprocess.run(["cp", "-c", db + end, self.db + end], check=True)
        self.env = {"PATH": "/usr/bin:/bin", "HOME": self.h, "HIPPO_HOME": self.h + "/hippo", "CLAUDE_CONFIG_DIR": self.h + "/claude", "HF_HUB_OFFLINE": "1", "RAYON_NUM_THREADS": "3", "VECLIB_MAXIMUM_THREADS": "3",
                    "FAKE_CLOCK": self.h + "/clock", "DYLD_INSERT_LIBRARIES": f"{a.work}/clock.dylib"}
        self.clock(TODAY)
        self.p = None

    def clock(self, d, minute=0):
        with open(self.h + "/clock", "w") as f:
            f.write(str(calendar.timegm(time.strptime(d, "%Y-%m-%d")) + 9 * 3600 + 60 * minute))

    def start(self):
        self.p, self.n = subprocess.Popen([self.a.bin, "serve"], stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.DEVNULL, text=True, env=self.env, cwd=self.cwd), 0
        self.rq("initialize", {"protocolVersion": "2025-06-18", "capabilities": {}, "clientInfo": {"name": "eval", "version": "0"}})
        self.p.stdin.write('{"jsonrpc":"2.0","method":"notifications/initialized"}\n')
        return self

    def rq(self, method, params):
        self.n += 1
        self.p.stdin.write(json.dumps({"jsonrpc": "2.0", "id": self.n, "method": method, "params": params}) + "\n")
        self.p.stdin.flush()
        while line := self.p.stdout.readline():
            r = json.loads(line)
            if r.get("id") == self.n:
                return r["result"] if "result" in r else {"content": [{"type": "text", "text": "error: " + r["error"]["message"]}]}
        raise SystemExit("the server stopped")

    def call(self, name, **k):
        return "\n".join(c["text"] for c in self.rq("tools/call", {"name": name, "arguments": k})["content"] if c["type"] == "text")

    def add(self, ns):
        odd = 0
        for d, minute, _, text in ns:
            self.clock(d, minute)
            odd += not self.call("remember", text=text).startswith("saved #")
        self.clock(TODAY)
        return odd

    def ready(self):
        """Until every note has its vectors, as in a session that has run for a while."""
        for _ in range(4000):
            self.call("recall", query="warm up")
            c = sqlite3.connect(self.db, timeout=20)
            left = c.execute("SELECT count(*) FROM memories m LEFT JOIN cue_vectors v ON v.id = m.id WHERE superseded_by IS NULL AND (coalesce(v.enc, m.enc) IS NULL OR coalesce(v.enc2, m.enc2) IS NULL)").fetchone()[0]
            c.close()
            if not left:
                time.sleep(0.5)
                self.call("recall", query="warm up again")
                return self
            time.sleep(0.3)
        raise SystemExit("no vectors")

    def stop(self):
        self.p.stdin.close()
        self.p.wait(60)

    def hook(self, prompt, session):
        p = subprocess.run([self.a.bin, "hook", "prompt"], cwd=self.cwd, env=self.env, text=True, capture_output=True, input=json.dumps({"cwd": self.cwd, "session_id": session, "prompt": prompt}))
        if p.returncode:
            raise SystemExit(p.stderr)
        return p.stdout

    def end(self):
        shutil.rmtree(self.h, ignore_errors=True)


def looks(t):
    """The two actions that can be made from the data: an edit of the module, and the failed run of the visible test."""
    fn = (t["function"] or "").split(".")[-1]
    code = t["head_module_source"] or ""
    at = code.find(f"def {fn}")
    new = code[at:] if fn and at >= 0 else code or (f"def {fn}" if fn else "")
    run = "python -m pytest tests/test_regression.py -q"
    return {"look-edit": {"event": "PostToolUse", "tool": "Edit", "input": json.dumps({"file_path": t["module"], "old_string": "", "new_string": new}), "error": ""},
            "look-fail": {"event": "PostToolUseFailure", "tool": "Bash", "input": json.dumps({"command": run}), "error": t["regression_test"] + "\nFAILED tests/test_regression.py"}}


def named_query(t):
    first = re.split(r"(?<=[.!?])\s", t["bug_report"])[0]
    return f"{first} {', '.join(x for x in (t['module'], t['function']) if x)}"


def ask(a, form, store, ts, db, out, done):
    """Every question of `ts` to the store `db`; the hook on a copy each, as it may save."""
    todo = [t for t in ts if (form, store, t["task_id"]) not in done]
    if not todo:
        return
    s = Home(a, f"{form}-{store}-{todo[0]['task_id']}", db).start().ready()
    # First, for all tasks: a note that `recall` has given on this server is not told again.
    told = {}
    for t in todo:
        for k, x in looks(t).items():
            v = json.loads(s.call("look", session=f"{t['task_id']}-{k}", agent="", cwd=s.cwd, transcript="", **x))
            told[t["task_id"], k] = v.get("hookSpecificOutput", v).get("additionalContext", "") if v else ""
    for t in todo:
        r = {k: told[t["task_id"], k] for k in ("look-edit", "look-fail")}
        q = t["bug_report"]
        r["recall"] = s.call("recall", query=q)
        for k in (1, 3, 10):
            r[f"recall-{k}"] = s.call("recall", query=q, k=k)
        r["recall+name"] = s.call("recall", query=named_query(t))
        h = Home(a, f"hook-{form}-{store}-{t['task_id']}", db)
        r["hook"] = h.hook(q, "new-" + t["task_id"])
        h.end()
        p = subprocess.run([a.bin, "recall", q, "--explain", "-k", "20"], cwd=s.cwd, env=s.env, text=True, capture_output=True)
        out(form=form, store=store, task=t["task_id"], got=r, explain=p.stdout)
    s.stop()
    s.end()


def keep(a, tasks, decoys):
    """`kept`: what the prompt hook saves by itself when the users' messages are put to it, in the order of their days."""
    db = f"{a.work}/kept.db"
    if os.path.exists(db):
        return
    talk = [(d["id"], json.loads(d["turns"]), day(random.Random("day " + d["id"]).randint(5, 170))) for d in decoys]
    for t in tasks:
        first = random.Random("day " + t["task_id"]).randint(40, 170)
        talk += [(t["task_id"] + x, ms, day(first - 30 * (x == "b"))) for x, ms in talks(t)]
    s, n = Home(a, "kept"), 0
    with open(f"{a.work}/kept.jsonl", "w") as f:
        for name, ms, d in sorted(talk, key=lambda x: x[2]):
            for i, m in enumerate(ms):
                if m["role"] == "user":
                    s.clock(d, i)
                    n += 1
                    got = s.hook(m["text"], name)
                    line = [x for x in got.splitlines() if x.startswith("hippo saved") or x.startswith("hippo keeps")]
                    if line:
                        f.write(json.dumps({"from": name, "i": i, "saved": line}) + "\n")
    c = sqlite3.connect(s.db)
    c.execute("PRAGMA wal_checkpoint(TRUNCATE)")
    print("kept:", c.execute("SELECT count(*) FROM memories").fetchone()[0], "notes from", n, "messages", flush=True)
    c.close()
    shutil.copy(s.db, db)
    s.end()


def main():
    ap = argparse.ArgumentParser()
    for x in ("data", "bin", "models", "work"):
        ap.add_argument("--" + x, required=True)
    ap.add_argument("--forms", default="messages,whole,policy,named,kept")
    ap.add_argument("--stores", default="all,own,none")
    ap.add_argument("--only", default="", help="a few task ids, to try the runner")
    ap.add_argument("--jobs", type=int, default=3)
    a = ap.parse_args()
    a.work, a.bin = os.path.realpath(a.work), os.path.realpath(a.bin)
    os.makedirs(a.work + "/stores", exist_ok=True)
    subprocess.run(["cc", "-dynamiclib", "-O1", "-o", f"{a.work}/clock.dylib", f"{HERE}/../hops/clock.c"], check=True)
    tasks, decoys = read(a.data)
    ts = [t for t in tasks if not a.only or t["task_id"] in a.only.split(",")]
    path, done = f"{a.work}/rows.jsonl", set()
    if os.path.exists(path):
        done = {(r["form"], r["store"], r["task"]) for r in map(json.loads, open(path))}

    def out(**r):
        with LOCK, open(path, "a") as f:
            f.write(json.dumps(r) + "\n")

    def make(name, db, ns):
        """A store: a copy of `db` (or none) and these notes, with every vector."""
        to = f"{a.work}/stores/{name}.db"
        if not os.path.exists(to):
            s = Home(a, "make-" + name, db).start()
            odd = s.add(ns)
            s.ready().stop()
            c = sqlite3.connect(s.db)
            c.execute("PRAGMA wal_checkpoint(TRUNCATE)")
            n = c.execute("SELECT count(*) FROM memories").fetchone()[0]
            c.close()
            os.replace(s.db, to)
            s.end()
            print(name, n, "notes;", odd, "with another reply", flush=True)
        return to
    for form in a.forms.split(","):
        if form == "kept":
            keep(a, tasks, decoys)
            ask(a, form, "all", ts, f"{a.work}/kept.db", out, done)
            continue
        base = make("whole-none" if form == "whole" else "messages-none", None, noise(form, decoys))
        if "none" in a.stores and form in ("messages", "whole"):
            ask(a, form, "none", ts, base, out, done)
        if "all" in a.stores:
            seen, ns = set(), []
            for x in sorted((n for t in tasks for n in notes(form, t)), key=lambda x: (x[0], x[1])):
                if x[3] not in seen or form in ("messages", "whole"):
                    ns.append(x)
                seen.add(x[3])
            ask(a, form, "all", ts, make(form + "-all", base, ns), out, done)
        if "own" in a.stores:
            def own(t):
                ns = notes(form, t)
                if not ns or (form, "own", t["task_id"]) in done:
                    return
                db = make(f"{form}-own-{t['task_id']}", base, ns)
                ask(a, form, "own", [t], db, out, done)
                os.unlink(db)
            with ThreadPoolExecutor(a.jobs) as ex:
                list(ex.map(own, ts))
        print(form, "done", flush=True)


if __name__ == "__main__":
    main()
