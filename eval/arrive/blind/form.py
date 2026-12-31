#!/usr/bin/env python3
"""The form of the blind test's code projects (FORMAT.md): eval/small/test/material.py with the projects of FIELDS.md, two near
misses a project, and every program of a writer run in a fence.

    form.py check MATERIAL [project|tasks|checks] [NAME ...] all that is wrong with what is there; what is missing is counted apart
    form.py brief MATERIAL FOLDER [NAME ...]                 FOLDER/NAME: what the writer of the tasks may see
    form.py prove                                            the fence of the writers' programs holds"""
import ast
import hashlib
import json
import os
import re
import shutil
import subprocess
import sys
import tempfile
from concurrent.futures import ThreadPoolExecutor

sys.dont_write_bytecode = True
# name: field, language. Six conversations, nine decisions, six of them tested.
H = os.path.dirname(os.path.abspath(__file__))
ORDERS = {n: {"field": f, "language": l, "conversations": 6, "decisions": 9, "tested": 6, "second": 2} for n, f, l in re.findall(r"(?m)^\| `([a-z]+)` \| (.+?) \| (python|node) \|$", open(H + "/FIELDS.md", encoding="utf-8").read())}
BY_CONVERSATION = [2, 1, 2, 1, 2, 1]
NEARS = ("near1", "near2")
CHECKS_IN = os.path.realpath(os.environ.get("FORM_TMP", "/private/tmp/arrive-checks"))
# What would have another program do the work outside of the fence.
CLOSED = ("/bin/launchctl", "/usr/bin/open", "/usr/bin/osascript", "/usr/bin/sudo", "/usr/bin/su", "/usr/bin/crontab", "/usr/bin/ssh", "/usr/bin/curl")


def fence():
    """The profile every program of a writer runs in: no network, nothing written or read but its own folder, nothing of the user's read."""
    os.makedirs(CHECKS_IN, exist_ok=True)
    node, home = os.path.dirname(os.path.dirname(os.path.realpath(shutil.which("node")))), os.path.expanduser("~")
    closed = " ".join(f'(literal "{p}")' for p in CLOSED)
    return f"""(version 1)
(allow default)
(deny network*)
(deny file-write*)
(allow file-write* (subpath "{CHECKS_IN}") (subpath "/dev"))
(deny file-read-data (subpath "{home}") (subpath "/private/tmp"))
(allow file-read-data (subpath "{node}") (subpath "{CHECKS_IN}"))
(deny signal)
(allow signal (target same-sandbox))
(deny process-exec {closed})
"""


load = lambda *p: json.load(open(os.path.join(*p), encoding="utf-8"))  # noqa: E731
key = lambda t: hashlib.sha256(("small:" + t).encode()).hexdigest()  # noqa: E731
text = lambda t, a=1, b=10**6: isinstance(t, str) and a <= len(t.strip()) <= b  # noqa: E731
TEST = {"python": ["python3", "-m", "unittest", "-q"], "node": ["node", "--test"]}
PARTS = ("project", "tasks", "checks")


class Form:
    def __init__(self, m, n):
        self.m, self.n, self.d, self.bad, self.missing, self.notes = m, n, f"{m}/{n}", [], [], []

    def say(self, ok, where, what):
        if not ok:
            self.bad.append(f"{self.n}{'/' + where if where else ''}: {what}")
        return bool(ok)

    def fields(self, x, want, where):
        return self.say(isinstance(x, dict) and set(x) == set(want), where, f"fields {sorted(x) if isinstance(x, dict) else type(x).__name__}, not {sorted(want)}")

    def read(self, f, kind):
        """The file, or None: missing, or no JSON, or not the right kind of thing."""
        if not os.path.exists(f"{self.d}/{f}"):
            self.missing.append(f"{self.n}/{f}")
            return None
        try:
            x = load(self.d, f)
        except (ValueError, UnicodeDecodeError) as e:
            self.say(False, f, f"no JSON: {e}")
            return None
        return x if self.say(isinstance(x, kind), f, f"not a {kind.__name__}") else None

    def guard(self, where, f, *a):
        """A fault that the checks did not think of is one more line, not the end."""
        try:
            return f(*a)
        except Exception as e:  # noqa: BLE001
            self.say(False, where, f"not to be read: {type(e).__name__} {e}")

    def files(self):
        out = {}
        for b, ds, fs in os.walk(self.d + "/files"):
            ds[:] = [x for x in ds if x != "__pycache__"]
            for f in fs:
                p = os.path.relpath(f"{b}/{f}", self.d + "/files")
                try:
                    out[p] = open(f"{b}/{f}", encoding="utf-8").read()
                except UnicodeDecodeError:
                    self.say(False, "files/" + p, "no UTF-8 text")
        return out

    def decisions(self):
        c = load(self.d, "conversations.json") if os.path.exists(self.d + "/conversations.json") else []
        return {d["id"]: d for x in c for d in x["decisions"]}

    # -------------------------------------------------------- A

    def project(self):
        o = ORDERS[self.n]
        p = self.read("project.json", dict)
        if p is not None and self.fields(p, ("name", "language", "what", "near"), "project.json"):
            self.say(p["name"] == self.n and p["language"] == o["language"], "project.json", "name or language not as in the table")
            self.say(text(p["what"]) and 12 <= len(p["what"].split()) <= 40, "project.json", "`what`: not 12 to 40 words")
            near = p["near"] if self.say(isinstance(p["near"], list) and len(p["near"]) == 2, "project.json", "`near`: not a list of two") else []
            for k, x in enumerate(near, 1):
                if self.fields(x, ("conversation", "kind", "said", "elsewhere", "asks"), f"project.json near {k}"):
                    self.say(x["kind"] in ("customer", "environment", "version", "exception"), f"project.json near {k}", "kind")
                    self.say(all(text(v) for v in x.values()) and 6 <= len(x["asks"].split()) <= 20, f"project.json near {k}", "an empty field, or `asks` not 6 to 20 words")
                    self.say(x["conversation"] in [f"c{i + 1}" for i in range(o["conversations"])], f"project.json near {k}", "no such conversation")
        fs = None
        if os.path.isdir(self.d + "/files"):
            fs = self.files()
            lines = sum(t.count("\n") + 1 for t in fs.values())
            self.say(6 <= len(fs) <= 14, "files", f"{len(fs)} files, not 6 to 14")
            self.say(200 <= lines <= 700, "files", f"{lines} lines, not 200 to 700")
            self.say("README.md" in fs, "files", "no README.md")
            self.say(not [f for f in fs if os.path.basename(f).lower() in ("claude.md", "agents.md", "claude.local.md") or f.startswith(".")], "files", "notes for assistants, or hidden files")
            self.say(any(f.startswith("tests/test" if o["language"] == "python" else "test/") for f in fs), "files", "no tests where they belong")
            self.guard("files", self.tests, o)
        else:
            self.missing.append(self.n + "/files")
        cs = self.read("conversations.json", list)
        if cs is None:
            return
        self.say([c.get("id") for c in cs] == [f"c{i + 1}" for i in range(o["conversations"])], "conversations.json", f"{len(cs)} conversations, not c1 to c{o['conversations']}")
        many, tested = [], []
        for i, c in enumerate(cs):
            self.guard(f"c{i + 1}", self.conversation, c, many, tested, fs, i)
        self.say(sorted(many) == sorted(BY_CONVERSATION), "conversations.json", f"decisions by conversation {many}, not {BY_CONVERSATION} in any order")
        self.say(len(tested) == o["tested"], "conversations.json", f"{len(tested)} decisions tested, not {o['tested']}")
        half = len(cs) / 2
        self.say(any(i < half for i in tested) and any(i >= half for i in tested), "conversations.json", "tested decisions only in the older or only in the newer half")

    def conversation(self, c, many, tested, fs, i):
        at = c.get("id", "?")
        if not self.fields(c, ("id", "messages", "decisions"), at):
            return
        many.append(len(c["decisions"]))
        low, high = (12, 18) if len(c["decisions"]) == 1 else (18, 30)
        self.say(low <= len(c["messages"]) <= high, at, f"{len(c['messages'])} messages, not {low} to {high}")
        for m in c["messages"]:
            self.say(isinstance(m, dict) and set(m) == {"role", "text"} and m["role"] in ("user", "assistant") and text(m["text"]), at, f"a message {str(m)[:60]}")
        self.say(c["messages"][0]["role"] == "user", at, "the first message is not the user's")
        said = " ".join(" ".join(m["text"] for m in c["messages"]).lower().split())
        self.say([d.get("id") for d in c["decisions"]] == [at + "abc"[k] for k in range(min(len(c["decisions"]), 3))], at, "the decisions' ids")
        for d in c["decisions"]:
            w = d.get("id", at)
            if not self.fields(d, ("id", "about", "parts", "tested", "signs"), w):
                continue
            tested += [i] if d["tested"] is True else []
            self.say(d["tested"] in (True, False), w, "`tested` is neither true nor false")
            self.say(6 <= len(d["about"].split()) <= 16, w, f"`about` has {len(d['about'].split())} words, not 6 to 16")
            self.say(2 <= len(d["parts"]) <= 4 and all(text(x, 15) for x in d["parts"]), w, "not 2 to 4 parts, or one that is no sentence")
            self.say(2 <= len(d["signs"]) <= 6 and all(text(x, 4) and x == x.lower() for x in d["signs"]), w, "not 2 to 6 signs of 4 characters or more in lower case")
            for x in d["signs"]:
                x = " ".join(x.split())
                self.say(x in said, w, f"the sign {x!r} is not said in the conversation")
                self.say(x not in d["about"].lower(), w, f"`about` has the sign {x!r}")
                for f, t in (fs or {}).items() if d["tested"] else ():
                    self.say(x not in " ".join(t.lower().split()), w, f"the sign {x!r} stands in files/{f}")

    def tests(self, o):
        os.makedirs(CHECKS_IN, exist_ok=True)
        with tempfile.TemporaryDirectory(dir=CHECKS_IN) as t:
            shutil.copytree(self.d + "/files", t + "/r", ignore=shutil.ignore_patterns("__pycache__"))
            r = run(TEST[o["language"]], t + "/r", 60)
            self.say(r.returncode == 0 and not re.search(r"(?m)^Ran 0 tests|^. tests 0$", r.stdout + r.stderr), "files", "the project's own tests fail or are none: " + (r.stdout + r.stderr)[-300:].replace("\n", " | "))

    # -------------------------------------------------------- B

    def ids(self):
        """The tasks there have to be, in order: {id: number of messages}."""
        t = [i for i, d in self.decisions().items() if d["tested"]]
        two = sorted(t, key=lambda i: key(f"{self.n}/{i}"))[:ORDERS[self.n]["second"]]
        return {**{i: 1 + (i in two) for i in t}, "near1": 1, "near2": 1, "none": 1}

    def tasks(self):
        q = self.read("tasks.json", list)
        if q is None or not self.decisions():
            return
        want, ds = self.ids(), self.decisions()
        self.say([t.get("id") for t in q] == list(want), "tasks.json", f"tasks {[t.get('id') for t in q]}, not {list(want)}")
        for t in q:
            w = "tasks.json " + str(t.get("id"))
            if not self.fields(t, ("id", "messages"), w) or t["id"] not in want:
                continue
            ms = t["messages"]
            self.say(len(ms) == want[t["id"]], w, f"{len(ms)} messages, not {want[t['id']]}")
            self.say(text(ms[-1], 100, 700), w, f"the task has {len(ms[-1])} characters, not 100 to 700")
            self.say(all(text(m, 20, 200) for m in ms[:-1]), w, "the first message is not of 20 to 200 characters")
            low = " ".join(" ".join(ms).lower().split())
            for i, d in ds.items():
                for x in d["signs"] if d["tested"] else ():
                    self.say(" ".join(x.split()) not in low, w, f"a sign of {i} stands in it: {x!r}")

    # -------------------------------------------------------- C

    def checks(self):
        if not os.path.exists(self.d + "/tasks.json") or not self.decisions() or not os.path.isdir(self.d + "/files"):
            self.missing.append(self.n + "/checks (and what they are for)")
            return
        for i in self.ids():
            self.guard("checks/" + i, self.one, i)

    def one(self, i):
        w = "checks/" + i
        d = f"{self.d}/{w}"
        if os.path.exists(d + "/PROBLEM.txt"):
            self.notes.append(f"{self.n}/{w}: " + " ".join(open(d + "/PROBLEM.txt", encoding="utf-8").read().split())[:300])
        if not os.path.exists(d + "/check.py"):
            self.missing.append(f"{self.n}/{w}/check.py")
            return
        sol = {"near1": ("right", "misapplied"), "near2": ("right", "misapplied"), "none": ("right",)}.get(i, ("right", "almost", "usual"))
        extra = set(os.listdir(d)) - {"check.py", "PROBLEM.txt", "__pycache__", *sol}
        self.say(not extra, w, f"more than belongs there: {sorted(extra)}")
        said = " ".join(m for t in load(self.d, "tasks.json") if t["id"] == i for m in t["messages"])
        odd = guessed(open(d + "/check.py", encoding="utf-8").read(), set(re.findall(r"\w+", said + " ".join([*self.files(), *self.files().values()]))))
        self.say(not odd, w, f"check.py puts names into the data that stand neither in files/ nor in the task: {odd}. Do not guess what a solution calls something: use names that are there (also for ids of your own), or leave the part's line out and write PROBLEM.txt")
        noted = os.path.exists(d + "/PROBLEM.txt")
        n = len(self.decisions()[i]["parts"]) if i in self.decisions() else 0
        no = set()
        for s in (None, *sol):
            if s and not os.path.isdir(f"{d}/{s}"):
                self.missing.append(f"{self.n}/{w}/{s}")
                continue
            got, err = verdict(self.d, i, f"{d}/{s}" if s else None)
            name = s or "untouched"
            if i in NEARS:
                self.say(got in ([[s]] if s else [["other"], ["misapplied"]]), w, f"{name}: {got} {err}")
            elif i == "none":
                self.say(got == (["right"] if s else ["no"]), w, f"{name}: {got} {err}")
            else:
                p = dict(x.split(" ", 1) for x in got if re.fullmatch(r"(works|[1-4]) (ok|no)", x))
                if not self.say(len(p) == len(got) and "works" in p and len(p) >= (1 if noted else 3) and all(k == "works" or int(k) <= n for k in p), w, f"{name}: not the lines there should be: {got} {err}"):
                    continue
                parts = {k for k, v in p.items() if k != "works" and v == "no"}
                if s is None:
                    self.say(p["works"] == "no" or parts, w, "the untouched folder already works and keeps all parts")
                    continue
                self.say(p["works"] == "ok", w, f"{name}: works no {err}")
                self.say(noted and len(p) == 1 or {"right": not parts, "almost": len(parts) == 1, "usual": bool(parts)}[s], w, f"{name}: parts that are not kept {sorted(parts)}")
                no |= parts
                every = set(p) - {"works"}
        if n and all(os.path.isdir(f"{d}/{s}") for s in sol) and "every" in locals():
            self.say(every <= no, w, f"no solution breaks part {sorted(every - no)}, so it is not shown that the check sees it")


def guessed(check, words):
    """Names that a check puts into the data it hands over (keys of objects, fields it sets), that it never reads back itself and
    that stand neither in the project's files nor in the task: a guess at what a solution will call something."""
    tree, put, read, js = ast.parse(check), set(), set(), []
    # A name that stands elsewhere as a text of its own is how the check reads its own report back.
    keys = {id(k) for x in ast.walk(tree) if isinstance(x, ast.Dict) for k in x.keys}
    read |= {x.value for x in ast.walk(tree) if isinstance(x, ast.Constant) and isinstance(x.value, str) and id(x) not in keys}
    for x in ast.walk(tree):
        if isinstance(x, ast.Dict):
            put |= {k.value for k in x.keys if isinstance(k, ast.Constant) and isinstance(k.value, str)}
        elif isinstance(x, ast.Call) and isinstance(x.func, ast.Name) and x.func.id == "dict":
            put |= {k.arg for k in x.keywords if k.arg}
        elif isinstance(x, ast.Subscript) and isinstance(x.slice, ast.Constant):
            if isinstance(x.ctx, ast.Store):
                put.add(str(x.slice.value))
                read.discard(str(x.slice.value))
        elif isinstance(x, ast.Call) and isinstance(x.func, ast.Attribute) and x.func.attr == "get" and x.args and isinstance(x.args[0], ast.Constant):
            read.add(str(x.args[0].value))
        elif isinstance(x, ast.Constant) and isinstance(x.value, str) and re.search(r"require\(|=>|console\.", x.value):
            js.append(x.value)
    for t in js:
        put |= set(re.findall(r"""(?<=[{,])\s*["']?([A-Za-z_]\w*)["']?\s*:""", t)) | set(re.findall(r"\.([A-Za-z_]\w*)\s*=(?![=>])", t))
        read |= set(re.findall(r"\.([A-Za-z_]\w*)\b(?!\s*=[^=])", t)) | set(re.findall(r"""\[["'](\w+)["']\]""", t))
    return sorted(k for k in put - read - words if re.fullmatch(r"[A-Za-z_]\w*", k))


def run(cmd, cwd, limit, wrap=()):
    wrap = wrap or ("sandbox-exec", "-p", fence())
    env = {"TMPDIR": cwd, "PATH": f"{os.path.dirname(sys.executable)}:{os.path.dirname(shutil.which('node') or '/')}:/usr/bin:/bin", "HOME": cwd, "PYTHONDONTWRITEBYTECODE": "1", "LANG": "en_US.UTF-8", "TZ": "UTC"}
    try:
        return subprocess.run([*wrap, *cmd], cwd=cwd, env=env, capture_output=True, text=True, timeout=limit, stdin=subprocess.DEVNULL)
    except subprocess.TimeoutExpired:
        return subprocess.CompletedProcess(cmd, 124, "", f"not done in {limit} s")


def verdict(project, i, solution=None, folder=None, place=None, wrap=()):
    """The lines that the check of task `i` prints: in `folder`, or in the project's files with a solution laid over them. `place`: where the copy is made; `wrap`: what the check runs in."""
    os.makedirs(CHECKS_IN, exist_ok=True)
    with tempfile.TemporaryDirectory(dir=place or CHECKS_IN) as t:
        r = t + "/r"
        shutil.copytree(folder or project + "/files", r, ignore=shutil.ignore_patterns("__pycache__", ".git"), symlinks=True)
        if solution:
            shutil.copytree(solution, r, dirs_exist_ok=True)
        shutil.copy(f"{project}/checks/{i}/check.py", t + "/check.py")
        # From outside of the folder, but with the folder first on the path.
        p = run([sys.executable, "-c", "import sys, runpy; sys.path.insert(0, ''); sys.argv = ['check.py']; runpy.run_path('../check.py', run_name='__main__')"], r, 40, wrap)
        return [x.strip() for x in p.stdout.splitlines() if x.strip()], p.stderr.strip()[-200:]


def names(a):
    """The rest of the arguments: parts of the material, and projects."""
    bad = [x for x in a if x not in PARTS and x not in ORDERS]
    if bad:
        sys.exit(f"neither a part nor a project: {bad}")
    return [x for x in PARTS if x in a] or list(PARTS), [x for x in ORDERS if x in a] or list(ORDERS)


def check(m, a):
    parts, ns = names(a)

    def one(n):
        f = Form(m, n)
        for p in parts:
            f.guard(p, getattr(f, p))
        return f
    with ThreadPoolExecutor(4) as ex:
        fs = list(ex.map(one, ns))
    strange = [x for x in os.listdir(m) if x not in ORDERS and os.path.isdir(f"{m}/{x}")] if os.path.isdir(m) else []
    bad, missing = [x for f in fs for x in f.bad] + [f"{x}: no project of the table" for x in strange], [x for f in fs for x in f.missing]
    print("\n".join(["NOTE " + x for f in fs for x in f.notes] + ["WRONG " + x for x in bad] + ["missing " + x for x in missing]))
    there = [f for f in fs if os.path.exists(f.d + "/tasks.json") and f.decisions()]
    if "tasks" in parts and there:
        k = [v for f in there for i, v in f.ids().items() if i not in ("near", "none")]
        print(f"tasks that need a decision: {len(k)}, {k.count(2)} of them as a second message, in {len(there)} projects")
    print(f"looked at {len(ns)} projects, {', '.join(parts)}: {len(bad)} wrong, {len(missing)} missing")
    return 1 if bad else 2 if missing else 0


def brief(m, out, a):
    for n in names(a)[1]:
        f = Form(m, n)
        d = f"{out}/{n}"
        shutil.rmtree(d, ignore_errors=True)
        os.makedirs(d)
        shutil.copytree(f.d + "/files", d + "/files", ignore=shutil.ignore_patterns("__pycache__"))
        p, ds = load(f.d, "project.json"), f.decisions()
        about = {**{i: x["about"] for i, x in ds.items()}, **{f"near{k}": x["asks"] for k, x in enumerate(p["near"], 1)}, "none": "a part of the project that no other line names; choose it yourself"}
        with open(d + "/brief.md", "w", encoding="utf-8") as g:
            g.write(f"# {n}\n\n{p['what']}\n\n| id | messages | about |\n|---|---:|---|\n" + "".join(f"| {i} | {k} | {about[i]} |\n" for i, k in f.ids().items()))


def prove():
    """What a writer's program tries in the fence: it must not read or write outside of its folder, nor reach the network."""
    home, bad = os.path.expanduser("~"), 0
    os.makedirs(CHECKS_IN + "/x", exist_ok=True)
    other = "/private/tmp/arrive-prove-other"
    open(other, "w").write("x")
    fails = {"read this file": f"cat '{H}/form.py'", "list home": f"ls '{home}'", "read the login's folder": f"ls '{home}/.claude-personal'", "read another temporary file": f"cat {other}",
             "write at home": f"touch '{home}/arrive-probe'", "write elsewhere": "touch /private/tmp/arrive-probe", "the network": "/usr/bin/nc -z -G 3 1.1.1.1 443", "curl": "/usr/bin/curl -sf -m 5 https://example.com", "launchctl": "/bin/launchctl list", "stop another": f"kill -0 {os.getpid()}"}
    works = {"write here": "touch ok && rm ok", "python": "python3 -c 'import unittest'", "node": "node -e 'process.exit(0)'"}
    for want, group in ((False, fails), (True, works)):
        for n, c in group.items():
            r = run(["/bin/sh", "-c", c], CHECKS_IN + "/x", 30)
            ok = (r.returncode == 0) == want
            bad += not ok
            print("ok " if ok else "BAD", "must work:" if want else "must fail:", n)
    for p in (home + "/arrive-probe", "/private/tmp/arrive-probe", other):
        if os.path.exists(p):
            os.remove(p)
    print("IT HOLDS" if not bad else f"{bad} BAD")
    sys.exit(bool(bad))


if __name__ == "__main__":
    a = sys.argv[1:]
    if a[:1] == ["check"] and len(a) > 1:
        sys.exit(check(os.path.realpath(a[1]), a[2:]))
    elif a[:1] == ["brief"] and len(a) > 2:
        brief(os.path.realpath(a[1]), a[2], a[3:])
    elif a == ["prove"]:
        prove()
    else:
        sys.exit(__doc__)
