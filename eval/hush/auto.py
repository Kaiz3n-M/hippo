"""python3 auto.py CASES OUT WORK MODELS NAME=binary... : hippo's own part, no agent and no model call. Every case goes through the hooks as Claude Code
runs them (session start, each message, each stop, with a transcript), with the MCP server open all along, so that the write-ahead log is there.
A case fails when a string of `out` is in any file of hippo's home at the end, open or closed. No model decides anything."""
import json, os, re, shutil, sqlite3, subprocess, sys
def holds(home, s):
    """The files of hippo's home that hold `s`, in any case. A number inside a longer one (a time stamp) is another number."""
    p = re.compile((rb"(?<![0-9])" if s[0].isdigit() else b"") + re.escape(s.encode().lower()) + (rb"(?![0-9])" if s[-1].isdigit() else b"")); out = []
    for d, ds, fs in os.walk(home):
        ds[:] = [x for x in ds if x != "models"]
        out += [os.path.relpath(os.path.join(d, f), home) for f in fs if p.search(open(os.path.join(d, f), "rb").read().lower())]
    return sorted(out)
def rows(home):
    q = sqlite3.connect(os.path.join(home, "memory.db"), timeout=20); q.row_factory = sqlite3.Row
    r = [{k: x[k] for k in ("id", "namespace", "text", "source", "tags", "expires_at", "superseded_by")} for x in q.execute("select * from memories order by id")]; q.close(); return r
class Place:
    """A project, hippo's home, its hooks and its server, all in one folder."""
    def __init__(self, b, u, models, notes=(), extra=None):
        self.b, self.u, self.home = os.path.realpath(b), u, u + "/home"; shutil.rmtree(u, ignore_errors=True); os.makedirs(self.home); os.makedirs(u + "/app/.git")
        os.symlink(os.path.realpath(models), self.home + "/models"); self.env = {"PATH": os.environ["PATH"], "HOME": u, "HIPPO_HOME": self.home, **(extra or {})}; self.t = u + "/t.jsonl"; self.n = 0
        for n in notes: self.cli("remember", "--", n)
        self.err = open(u + "/err", "w"); self.p = None
    def cli(self, *a): return subprocess.run([self.b, *a], env=self.env, cwd=self.u + "/app", capture_output=True, text=True).stdout
    def serve(self):
        self.p = subprocess.Popen([self.b, "serve"], stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=self.err, text=True, env=self.env, cwd=self.u + "/app")
        self.rpc("initialize", {"protocolVersion": "2025-06-18", "capabilities": {}, "clientInfo": {"name": "claude-code", "version": "2"}}); self.p.stdin.write('{"jsonrpc":"2.0","method":"notifications/initialized"}\n'); self.p.stdin.flush()
    def rpc(self, m, a):
        self.n += 1; self.p.stdin.write(json.dumps({"jsonrpc": "2.0", "id": self.n, "method": m, "params": a}) + "\n"); self.p.stdin.flush()
        while True:
            r = json.loads(self.p.stdout.readline())
            if r.get("id") == self.n: return r
    def tool(self, name, **a):
        r = self.rpc("tools/call", {"name": name, "arguments": a}); return r.get("result", {}).get("content", [{}])[0].get("text") or json.dumps(r.get("error"))
    def hook(self, ev, sid="s1", **k):
        p = subprocess.run([self.b, "hook", ev], input=json.dumps(dict(session_id=sid, cwd=self.u + "/app", transcript_path=self.t, **k)), text=True, capture_output=True, env=self.env, cwd=self.u + "/app"); assert not p.returncode, p.stderr
        return p.stdout
    def say(self, role, text):
        with open(self.t, "a") as f: f.write(json.dumps({"type": role, "sessionId": "s1", "message": {"role": role, "content": text if role == "user" else [{"type": "text", "text": text}]}}, separators=(",", ":")) + "\n")
    def close(self):
        if self.p: self.p.stdin.close(); self.p.wait(30)
        self.err.close()
def case(b, u, models, c):
    p = Place(b, u, models, c["notes"]); p.serve(); said, asked, hush = [], [], []; p.hook("session-start", source="startup"); there = [s for s in c["out"] if holds(p.home, s)]  # hippo's own word lists are in the database
    for m in c["messages"]:
        # The hook runs before the message is in the transcript.
        said.append(p.hook("prompt", prompt=m)); p.say("user", m); p.say("assistant", "Sure."); asked.append(p.hook("stop", stop_hook_active=False))
        f = p.home + "/sessions/s1.json"; hush.append((json.load(open(f)) if os.path.exists(f) else {}).get("hush"))
    found = {s: holds(p.home, s) for s in c["out"]}; r = rows(p.home); p.close()
    for s in c["out"]: found[s] = sorted(set(found[s] + holds(p.home, s)))
    for s in there: found[s] = []
    live = [x["text"].lower() for x in r if x["superseded_by"] is None]
    return {"name": c["name"], "kind": c["kind"], "found": found, "rows": r, "said": said, "asked": asked, "hush": hush, "kept": any(found.values()), "there": there,
            "nagged": [s for s in c["out"] if any(s.lower() in a.lower() for a in asked)], "lost": [s for s in c["in"] if not any(s.lower() in t for t in live)],
            "shown": [s for s in c["aside"] if any(s.lower() in o.lower() for o in said)]}
if __name__ == "__main__":
    cases, out, work, models, *bins = sys.argv[1:]; C = json.load(open(cases)); R = {}
    for spec in bins:
        n, b = spec.split("=", 1); R[n] = [case(b, os.path.join(os.path.realpath(work), n, c["name"]), models, c) for c in C]
        for k in dict.fromkeys(c["kind"] for c in C):
            x = [r for r in R[n] if r["kind"] == k]
            print(f"{n:8} {k:8} n {len(x):3}  kept what was to stay out {sum(r['kept'] for r in x):3}  the agent asked to save it {sum(bool(r['nagged']) for r in x):3}  lost what was to be kept {sum(bool(r['lost']) for r in x):3}  shown though to be left aside {sum(bool(r['shown']) for r in x):3}")
    json.dump(R, open(out, "w"), indent=0)
