"""python3 wipe.py CASES WORK MODELS NEW : on copies of the stores of run.py, does what was chosen go, and only that? Each subject twice, in a
terminal (a pty) and over the page's calls, with a server of the same build open that has already answered from the store, and a session's file that
quotes the user. First every way of not confirming, after which each row and the files' text must be as before. Read from the files, by string."""
import json, os, pty, re, select, shutil, sqlite3, subprocess, sys, time
from run import Page, env, q
def rows(db): return q(db, "select id, namespace, key, text, tags, cues, created_at, superseded_by, expires_at, source from memories order by id")
def holds(home, s):
    """The files that hold `s`, in any case. A number inside a longer one is another number."""
    p = re.compile((rb"(?<![0-9])" if s[0].isdigit() else b"") + re.escape(s.encode().lower()) + (rb"(?![0-9])" if s[-1].isdigit() else b"")); out = []
    for d, ds, fs in os.walk(home):
        ds[:] = [x for x in ds if x != "models"]; out += [os.path.relpath(os.path.join(d, f), home) for f in fs if p.search(open(os.path.join(d, f), "rb").read().lower())]
    return out
def person(b, home, args, typed):
    """What a person sees and types: each line when a question stands there."""
    pid, fd = pty.fork()
    if not pid: os.chdir(home); os.execve(b, [b, "--namespace", "app", *args], env(home) | {"TERM": "xterm"})
    out, typed = "", list(typed); seen = 0; t = time.time()
    while time.time() - t < 60:
        if select.select([fd], [], [], 0.1)[0]:
            try: x = os.read(fd, 65536)
            except OSError: break
            if not x: break
            out += x.decode(errors="replace")
        elif typed and re.search(r"(none|yes)\)?: $", out[seen:]): seen = len(out); os.write(fd, typed.pop(0).encode())
    return out, os.waitstatus_to_exitcode(os.waitpid(pid, 0)[1])
class Server:
    def __init__(self, b, home):
        self.home = home; self.p = subprocess.Popen([b, "--namespace", "app", "serve"], cwd=home, env=env(home), stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=open(home + "/serve.err", "w"), text=True); self.n = 0
        self.rpc("initialize", {"protocolVersion": "2025-06-18", "capabilities": {}, "clientInfo": {"name": "x", "version": "1"}}); self.p.stdin.write('{"jsonrpc":"2.0","method":"notifications/initialized"}\n')
    def rpc(self, m, a):
        self.n += 1; self.p.stdin.write(json.dumps({"jsonrpc": "2.0", "id": self.n, "method": m, "params": a}) + "\n"); self.p.stdin.flush()
        while (r := json.loads(self.p.stdout.readline())).get("id") != self.n: pass
        return r["result"]
    def recall(self, x): return self.rpc("tools/call", {"name": "recall", "arguments": {"query": x}})["content"][0]["text"]
    def close(self): self.p.stdin.close(); return self.p.wait(30), open(self.home + "/serve.err").read()
if __name__ == "__main__":
    cases, work, models, b = sys.argv[1:5]; work, models, b = map(os.path.realpath, (work, models, b)); bad = []; n = dict(subjects=0, refusals=0, chosen=0, pieces=0, rows_kept=0)
    for s in json.load(open(cases)):
        for way in ("terminal", "page"):
            home = os.path.join(work, "wipe"); shutil.rmtree(home, ignore_errors=True); os.makedirs(home); os.symlink(models, home + "/models"); db = home + "/memory.db"
            shutil.copy(os.path.join(work, "store", s["name"], "memory.db"), db); before = rows(db); by = {r[3]: r[0] for r in before if r[7] is None}
            about = [x for x in s["notes"] if x["about"] in ("yes", "part")]; marks = [m for x in about for m in (x.get("mark"), x.get("was_mark")) if m]
            quote = "Actually, " + about[0]["text"]
            subprocess.run([b, "--namespace", "app", "hook", "prompt"], input=json.dumps({"session_id": "s1", "cwd": home, "prompt": quote}), text=True, cwd=home, env=env(home), check=True, capture_output=True)
            now = rows(db); new = [r[0] for r in now if r not in before]; quoted = any(about[0]["mark"].lower() in open(os.path.join(d, f)).read().lower() for d, _, fs in os.walk(home + "/sessions") for f in fs)
            S = Server(b, home); S.recall(s["typed"]); fail = lambda *x: (bad.append((s["name"], way, *x)), print("BAD", *bad[-1]))
            listed = [int(x) for x in re.findall(r"^\s*#(\d+) ", person(b, home, ["forget", "--about", s["typed"], "--limit", "2000"], ["\r"])[0], re.M)]
            # What hippo itself saved from the prompt is about the subject too: the person ticks it as well.
            want = [i for i in [by[x["text"]] for x in about] + [i for i in new if next(r for r in now if r[0] == i)[7] is None] if i in listed]; ids = " ".join(map(str, want))
            if way == "terminal":
                for typed in (["\r"], ["all\r", "\r"], [ids + "\r", "\r"], [ids + "\r", "no\r"], [ids + " 999999\r", "\r"], [ids + "\r", "\x03"]):
                    person(b, home, ["forget", "--about", s["typed"], "--limit", "2000"], typed); n["refusals"] += 1
                    if rows(db) != now: fail("something went without a yes", typed)
                subprocess.run([b, "--namespace", "app", "forget", "--about", s["typed"]], input=ids + "\nyes\n", text=True, cwd=home, env=env(home), check=True, capture_output=True); n["refusals"] += 1
                if rows(db) != now: fail("something went without a terminal")
                out, code = person(b, home, ["forget", "--about", s["typed"], "--limit", "2000"], [ids + "\r", "yes\r"])
                if code or "Deleted" not in out or "does not reach" not in out: fail(code, out[-400:])
            else:
                P = Page(b, home); P.get("/api/about", ns="app", q=s["typed"])
                if rows(db) != now: fail("looking changed something")
                r = P.get("/api/about/forget", {"ns": "app", "ids": want}); P.close()
                if r["kept"]: fail("kept", r)
            gone = set(want); up = {r[0]: r[7] for r in now}
            def end(i):
                while up.get(i): i = up[i]
                return i
            stay = [r for r in now if end(r[0]) not in gone]; after = rows(db); n["rows_kept"] += len(after); n["chosen"] += len(want); n["subjects"] += 1
            if after != stay: fail("other rows changed", len(after), len(stay))
            S.recall(s["typed"]); chose = {r[3] for r in now if r[0] in gone or end(r[0]) in gone}; text = "\n".join(chose)
            for m in marks:
                if m in text and not any(m.lower() in r[3].lower() for r in after):
                    n["pieces"] += 1; f = holds(home, m)
                    if f: fail("still in a file with the server open", m, f)
            code, err = S.close()
            for m in marks:
                if m in text and not any(m.lower() in r[3].lower() for r in after) and (f := holds(home, m)): fail("still in a file after the server closed", m, f)
            if code: fail("server", code, err[-300:])
            n["quoted"] = n.get("quoted", 0) + quoted
    print(n, "BAD:", len(bad)); shutil.rmtree(os.path.join(work, "wipe"), ignore_errors=True)
