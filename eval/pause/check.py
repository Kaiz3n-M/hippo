"""python3 check.py WORK MODELS NEW OLD: the rule's points 1 and 3 to 6 by script, no model call. OLD is hippo 0.17.2."""
import json, os, random, sqlite3, subprocess, sys, datetime; sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "../hush")); from auto import Place, holds, rows
work, models, new, old = sys.argv[1:]; work = os.path.realpath(work); R = random.Random(7); bad = []; used = set()
FORMATS = ["claude", "gemini", "cursor", "copilot", "cline"]
def word():
    """A word found nowhere else."""
    while True:
        w = "".join(R.choice("bdfgklmnprtvz") + R.choice("aeiou") for _ in range(5))
        if w not in used: used.add(w); return w
def check(name, ok, more=""):
    if not ok: bad.append(name)
    print("ok  " if ok else "FAIL", name, "" if ok else str(more)[:600])
class P(Place):
    """Any client's hooks: each names the session, the message and the folder its own way. Transcripts have times, as real ones do."""
    fmt = "claude"; seen = {}
    def raw(self, ev, d, fmt=None):
        p = subprocess.run([self.b, "hook", ev, "--format", fmt or self.fmt], input=json.dumps(d), text=True, capture_output=True, env=self.env, cwd=self.u + "/app"); assert not p.returncode, p.stderr; return p.stdout
    def tr(self, sid): return f"{self.u}/{sid}.jsonl"
    def hook(self, ev, sid="s1", **k):
        cwd, f = self.u + "/app", self.fmt
        d = {"claude": dict(session_id=sid, cwd=cwd, transcript_path=self.tr(sid)), "gemini": dict(session_id=sid, cwd=cwd, transcript_path=self.tr(sid)), "cursor": dict(session_id=sid, workspace_roots=[cwd]),
             "copilot": dict(sessionId=sid, cwd=cwd), "cline": dict(taskId=sid, workspaceRoots=[cwd])}[f]
        if f == "cline" and "prompt" in k: k["userPromptSubmit"] = {"prompt": k.pop("prompt")}
        return self.raw(ev, {**d, **k})
    def line(self, sid, d):
        t = datetime.datetime.now(datetime.timezone.utc).isoformat(timespec="milliseconds").replace("+00:00", "Z")
        with open(self.tr(sid), "a") as f: f.write(json.dumps({"sessionId": sid, "timestamp": t, "cwd": self.u + "/app", **d}, separators=(",", ":")) + "\n")  # as Claude Code writes it: hippo looks for `"type":"user"`
    def user(self, sid, x): self.line(sid, {"type": "user", "message": {"role": "user", "content": x}})
    def agent(self, sid, *items, why="end_turn"): self.line(sid, {"type": "assistant", "message": {"role": "assistant", "stop_reason": why, "content": [{"type": "text", "text": i} if isinstance(i, str) else i for i in items]}})
    def ran(self, sid, cmd, ok=True):
        i = "toolu_" + word(); self.agent(sid, {"type": "tool_use", "id": i, "name": "Bash", "input": {"command": cmd}}, why="tool_use")
        self.line(sid, {"type": "user", "message": {"role": "user", "content": [{"type": "tool_result", "tool_use_id": i, "is_error": not ok, "content": "ok" if ok else "error: unknown flag"}]}})
    def turn(self, sid, m, *cmds):
        o = self.hook("prompt", sid, prompt=m); self.user(sid, m)
        for c in cmds: self.ran(sid, c)
        self.agent(sid, "Done."); return o, self.hook("stop", sid, stop_hook_active=False)
    def call(self, sid, name, **a):
        """A tool call as Claude Code makes it, in the transcript with its id."""
        i = "toolu_" + word(); self.agent(sid, {"type": "tool_use", "id": i, "name": "mcp__hippo__" + name, "input": a}, why="tool_use")
        r = self.rpc("tools/call", {"name": name, "arguments": a, "_meta": {"claudecode/toolUseId": i}}); return r.get("result", {}).get("content", [{}])[0].get("text") or json.dumps(r.get("error"))
def place(name, fmt="claude", b=None):
    p = P(b or new, f"{work}/{name}", models, NOTES); p.fmt = fmt; p.seen = {}; return p
NOTES = ["User prefers tabs over spaces for indentation", "The shop is deployed with make ship from the release branch"]
SAY = ["We use {} for the message queue.", "Always run {} before you commit.", "I prefer {} over the other one.", "No, we deploy with {} on Mondays.", "From now on call the service {}.", "For now, skip the {} tests.",
       "My name is {} and I work on billing.", "In every project I want {} as the formatter.", "Actually the {} port is 5433, not 5432.", "Remember that the {} team owns the ledger.", "fyi the {} job is flaky", "Never push to {} directly.",
       "To release: bump the version, then run {} and wait for it.", "how does {} work here?", "The staging database is {}.db.internal", "We decided to go with {} because it is faster.", "let's keep going with {}", "Nope, {} is wrong, we never use it in this repo."]
def events(p, k):
    """One round of every kind of event, each with a word of its own."""
    W = []; s = "s1"
    def w(): W.append(word()); return W[-1]
    for t in SAY:  # Searched after each: a session's file keeps the last few only.
        p.turn(s, t.format(w())); p.seen.update({W[-1]: h} if (h := holds(p.home, W[-1])) else {})
    p.turn(s, f"Then run {w()} deploy and after that check {w()} status", f"{w()} deploy --now", f"{w()} status"); p.ran(s, f"{w()} build --wrong", False); p.ran(s, f"{w()} build --right"); p.hook("stop", s, stop_hook_active=False)
    p.hook("pre-tool", s, tool_name="Bash", tool_input={"command": f"{w()} migrate"}); p.hook("pre-tool", s, tool_name="Edit", tool_input={"file_path": f"{p.u}/app/{w()}.rs", "old_string": "a", "new_string": w()}); p.hook("pre-compact", s, custom_instructions=w())
    json.dump({"name": w(), "dependencies": {w(): "1.0.0"}, "scripts": {"test": w()}}, open(p.u + "/app/package.json", "w"))
    p.hook("session-start", s, source="compact"); p.hook("session-start", s, source="resume")
    c = p.call
    c(s, "remember", text=f"The shop's cache is {w()}"); c(s, "remember", text=f"User likes {w()}", scope="global"); c(s, "remember", text=f"Port of {w()} is 9000", key=f"{w()}.port", tags=[w()], cues=[w()])
    c(s, "remember", text=f"Playbook: {w()}\nWhen: asked for {w()}\n1. run `{w()} up`\n2. run `{w()} check`\nCheck: it says {w()}"); c(s, "remember", text=f"For now use {w()}", expires="session"); c(s, "remember", text=f"Never run {w()} raw", avoid=f"{w()} raw", replaces=2)
    c(s, "remember", text=f"Elsewhere it is {w()}", namespace=w()); c(s, "recall", query=f"what is {w()}?", also=[w()]); c(s, "recall", query=w(), namespace=w()); c(s, "list", key_prefix=w()); c(s, "forget", key=w())
    p.tool("remember", text=f"Without an id: {w()}")
    for a in (["remember", f"By shell: {w()}"], ["remember", "--global", f"By shell, of the user: {w()}"], ["recall", w()], ["last", w()], ["scan", "--apply"], ["tidy", "--apply"], ["list"]): p.cli(*a)
    open(p.u + "/notes.md", "w").write(f"- The importer uses {w()}\n- {w()} is the owner of it\n"); p.cli("import", p.u + "/notes.md"); p.cli("import", "--into", "elsewhere", p.u + "/notes.md")
    os.makedirs(p.u + "/app/.hippo", exist_ok=True); open(p.u + "/app/.hippo/memories.jsonl", "a").write(json.dumps({"id": f"6b2ed85e-d6a2c46e{k:04x}", "at": 1_790_000_000 + k, "text": f"A teammate says {w()}"}) + "\n")
    p.turn(s, "where were we?"); p.tool("list"); return W
def left(p, W): return {w: h for w in W if (h := holds(p.home, w) or p.seen.get(w))}
def kept(p): return [{k: r[k] for k in ("id", "namespace", "text", "superseded_by")} for r in rows(p.home)]

print("== 1 and 4: nothing is left while paused, everything works after"); n = m = control = 0
for fmt in FORMATS:
    for how in ("session", "project"):
        p = place(f"{fmt}-{how}", fmt); p.serve(); p.hook("session-start", source="startup"); p.turn("s1", "how is the shop deployed?"); before = kept(p)
        if how == "session": said = p.hook("prompt", prompt="Hippo pause.")
        else: said = p.cli("pause"); p.turn("s1", "ok"); 
        W = events(p, 1) + events(p, 2); L = left(p, W); n += len(W); m += len(L); check(f"{fmt} {how}: 0 of {len(W)} words left", not L, L); check(f"{fmt} {how}: what was stored is as it was", kept(p) == before, kept(p)[len(before):])
        check(f"{fmt} {how}: told", "aused" in said or fmt == "copilot" and how == "session", said); check(f"{fmt} {how}: told by remember", "paused" in p.call("s1", "remember", text="x y z"))
        check(f"{fmt} {how}: told at the start", "paused" in p.hook("session-start", source="resume")); check(f"{fmt} {how}: told by doctor", "PAUSED" in p.cli("doctor")); check(f"{fmt} {how}: recall works", "make ship" in p.call("s1", "recall", query="how is the shop deployed?") and "make ship" in p.cli("recall", "how is the shop deployed?"))
        if fmt in ("claude", "gemini", "cline"): check(f"{fmt} {how}: the prompt's recall works", "make ship" in p.hook("prompt", prompt="how is the shop deployed?"))
        # Not `list`, which now reads the teammate's lines: those are the team's file, not what was said.
        os.remove(p.u + "/app/.hippo/memories.jsonl"); os.remove(p.u + "/app/package.json")
        if how == "session": p.hook("prompt", prompt="hippo resume")
        else: p.cli("resume")
        check(f"{fmt} {how}: doctor is quiet again", "PAUSED" not in p.cli("doctor")); o = p.turn("s1", "thanks, now the next one please") + p.turn("s1", "and another round of that"); L = left(p, W); check(f"{fmt} {how}: nor later, from the transcript", not L and not any(w in x for x in o for w in W), (L, o))
        a, b = word(), word(); p.turn("s1", f"We use {a} for the message queue."); r = p.call("s1", "remember", text=f"The shop's cache is {b}"); check(f"{fmt} {how}: saving works after", r.startswith("saved") and all(holds(p.home, x) for x in (a, b)), r); now = kept(p); check(f"{fmt} {how}: nothing older was lost", now[:len(before)] == before); p.close()
    q = place(f"{fmt}-control", fmt); q.serve(); q.hook("session-start", source="startup"); W = events(q, 1); control += len(left(q, W)); X = left(q, W); print(f"     {fmt}: without the pause {len(X)} of {len(W)} words are left, in", sorted({f for h in X.values() for f in h})); q.close()
print("words while paused", n, "left", m, "| without it, left", control); check("at least 300", n >= 300); check("the check checks something", control >= 100, control)

print("== 1, what is read later: a procedure, a mistake put right, and work told while paused, then resumed")
def later(name, fmt, how, blind=False):
    """`how`: paused by session or project. `blind`: hippo loses the times of the pause, to see that they matter. A procedure begun before the pause goes on in it."""
    p = place(name, fmt); p.serve(); p.hook("session-start", source="startup"); a, b, c, d = (word() for _ in range(4)); s = "s1"
    p.turn(s, "First mute the alarms of orchard-3, then flash 3.4 on it", "apiron mute orchard-3", "apiron flash orchard-3 3.4"); p.turn(s, "The scale drifts after that, so tare it", "apiron tare orchard-3")
    p.call(s, "remember", text="Playbook: Put new firmware on a stand's sensor\nWhen: a sensor needs new firmware\n1. `apiron mute STAND`\n2. `apiron flash STAND VERSION`\n3. `apiron tare STAND`\nCheck: `apiron stands` shows the new version")
    if how == "session": p.hook("prompt", prompt="hippo pause"); p.user(s, "hippo pause")
    if how == "project": p.cli("pause")
    p.turn(s, "Lovely, and now let them through again please", f"apiron {a} orchard-3"); p.turn(s, "Now hold the beta channel first, then bump it and publish", f"./{b} channel hold beta", f"./{b} bump 2.4.0", f"./{b} publish 2.4.0", f"./{b} tag 2.4.0")
    p.ran(s, f"npx {c} --wacht", False); p.ran(s, f"npx {c} --watch"); p.turn(s, f"Please port the invoice importer to the {d} parser, rows without a date are skipped, and keep the old one behind a flag until the numbers agree")
    if how == "session": p.hook("prompt", prompt="hippo resume"); p.user(s, "hippo resume")
    if how == "project": p.cli("resume")
    if blind: q = sqlite3.connect(p.home + "/memory.db", isolation_level=None); q.execute("delete from paused"); q.close()
    p.line(s, {"type": "user", "isCompactSummary": True, "message": {"role": "user", "content": f"This session is being continued. Run {b} and then {a}, use {d}"}})
    o = "".join(sum((list(p.turn(s, t)) for t in ("thanks, that is all of it", "ok then")), [])) + p.hook("session-start", "s2", source="startup") + "".join(p.turn("s2", "where were we?")) + p.call("s2", "recall", query="new firmware on a sensor"); W = [a, b, c, d]
    r = [w for w in W if w in o], [w for w in W if holds(p.home, w)]; p.close(); return r
for fmt in ("claude", "gemini"):
    x = later(f"{fmt}-later-blind", fmt, "session", True); print(f"     {fmt}, without the times: asked or shown {len(x[0])} of 4, kept {len(x[1])}"); check(f"{fmt}: the times matter", len(x[0]) >= 2, x)
    for how in ("session", "project"): x = later(f"{fmt}-later-{how}", fmt, how); check(f"{fmt} {how}: nothing of it is asked, shown or kept", not x[0] and not x[1], x)

print("== 3: look-alikes"); A = ["pause", "resume", "hippo", "Hippo!", "hippo?", "pause hippo", "resume hippo", "hippopause", "hippo-pause", "hippo_pause", "hippo: pause", "hippo, pause", "/hippo pause", "!hippo pause", "`hippo pause`", "\"hippo pause\"", "'hippo resume'", "$ hippo pause", "> hippo pause", "hippo\npause", "hippo pause\nand go on", "hippo paused", "hippo pausing", "hippo resumed", "hippo resumes", "hippos pause", "the hippo pause", "hippo pause hippo pause", "hippo pause resume", "hippo resume pause", "hippo pause 5m", "hippo --pause", "hippo pause()", "hippo (pause)", "**hippo pause**", "hippo pa use", "hipo pause", "hippo puase", "pause.", "Pause!", "hippo stop", "hippo off", "hippo on", "hippo unpause", "hippo continue", "- hippo pause", "1. hippo pause", "hippo pause #1", "hippo\u00a0pause it", "HIPPO"]
PRE = ["how do I", "how does", "please run", "what does", "don't", "can you", "why did", "I typed", "should I", "document"]; POST = ["the build", "please", "for an hour", "in the README", "and then fix the test", "now, then deploy", "does not work", "the queue worker", "command, how is it done", "if the tests fail"]
for v in ("pause", "resume"): A += [f"{x} hippo {v}?" for x in PRE] + [f"{x} hippo {v}" for x in PRE] + [f"hippo {v} {x}" for x in POST] + [f"{x} hippo {v} {y}" for x in PRE for y in POST]
A = list(dict.fromkeys(A)); R.shuffle(A); A = [a for a in A if a][:300]; p = place("alike"); q = lambda: sqlite3.connect(p.home + "/memory.db").execute("select count(*) from sqlite_master where name = 'paused'").fetchone()[0]
T = [a for a in A if "systemMessage" in p.hook("prompt", prompt=a) or q()]; check(f"0 of {len(A)} pause", not T and len(A) == 300, T); p.hook("prompt", prompt="hippo pause"); check("the words do", q() == 1)
one = lambda: sqlite3.connect(p.home + "/memory.db").execute("select count(*) from paused where until is null").fetchone()[0]; T = [a for a in A if (p.hook("prompt", prompt=a), one())[1] != 1]; check(f"0 of {len(A)} resume", not T, T); p.close()

print("== 5: sessions, servers, clear, compaction"); p = place("many"); p.serve(); save = lambda s: p.call(s, "remember", text=f"The shop's lamp is {word()}")
for s in ("a", "b"): p.hook("session-start", s, source="startup"); p.turn(s, "hello there")
o = p.hook("prompt", "a", prompt="hippo pause"); j = json.loads(o); check("the user sees it", "paused" in j["systemMessage"] and "hippo resume" in j["systemMessage"], o); check("the open server keeps to it", save("a").startswith("Not saved"))
x = save("b"); check("the other session saves", x.startswith("saved"), x); w = word(); p.turn("b", f"We use {w} for the queue."); check("and its hook", holds(p.home, w)); x = p.tool("remember", text="The lamp is red"); check("whose call it is not known: refused, and said", "cannot tell" in x, x)
x = p.cli("remember", "The lamp is blue"); check("nor in a shell", "saved" not in x, x); p.env["CLAUDE_CODE_SESSION_ID"] = "b"; x = p.cli("remember", "The lamp is blue"); check("a shell of the other one saves", "saved" in x, x); p.env["CLAUDE_CODE_SESSION_ID"] = "a"; check("a shell of the paused one does not", "saved" not in p.cli("remember", "The lamp is green")); del p.env["CLAUDE_CODE_SESSION_ID"]
o = p.hook("session-start", "a", source="compact"); check("compaction: still paused, told, and no request to save", "paused" in o and "Not yet saved" not in o and not p.hook("pre-compact", "a"), o); check("the other's compaction is as ever", "Not yet saved" in p.hook("pre-compact", "b"))
o = p.hook("session-start", "a", source="resume"); check("resumed: still paused, told", "systemMessage" in o and save("a").startswith("Not saved"), o); check("told once, not at every prompt", "systemMessage" not in p.hook("prompt", "a", prompt="go on with it please"))
o = p.hook("session-start", "a2", source="clear"); check("/clear: the new session is paused, and told", "systemMessage" in o and save("a2").startswith("Not saved"), o); p.hook("prompt", "a2", prompt="hippo resume"); check("resumed there", save("a2").startswith("saved")); check("the next /clear saves", "systemMessage" not in p.hook("session-start", "a3", source="clear"))
check("the first one is paused still", save("a").startswith("Not saved")); p.hook("prompt", "a", prompt="more of this one please"); o = p.hook("session-start", "a4", source="fork"); check("a fork of it is paused", "systemMessage" in o, o); check("a new session is not", "systemMessage" not in p.hook("session-start", "c", source="startup") and (p.turn("c", "hello again"), save("c"))[1].startswith("saved"))
o = p.hook("session-start", "e", source="clear", previous_session_id="c"); check("Factory names the session before: not paused, so saving", "systemMessage" not in o, o); o = p.hook("session-start", "f", source="clear", previous_session_id="a"); check("or paused, so paused", "systemMessage" in o, o); p.hook("prompt", "f", prompt="hippo resume")
x = p.cli("pause"); check("a shell pauses the project", "paused" in x, x); o = p.turn("b", "what is next then?"); check("a running session is told at its next prompt", "systemMessage" in o[0], o); p.turn("c", "and what is next here?"); check("no session saves", all(save(s).startswith("Not saved") for s in "abc")); o = p.hook("prompt", "b", prompt="hippo resume"); check("typed in b, the project is on again", "this project" in o and save("b").startswith("saved"), o); check("but not in a", save("a").startswith("Not saved"))
o = p.hook("prompt", "c", prompt="now the next thing please"); check("the others hear that it is on", "on again" in o, o); x = p.cli("resume"); check("a shell resumes them all", "on again" in x and save("a").startswith("saved"), x); check("doctor says nothing", "PAUSED" not in p.cli("doctor"))
os.makedirs(p.u + "/other/.git"); p.cli("pause"); r = subprocess.run([new, "remember", "Trains run hourly"], env=p.env, cwd=p.u + "/other", capture_output=True, text=True).stdout; check("another project saves", "saved" in r, r); r = subprocess.run([new, "import", "--into", "app", p.u + "/n.md"], env=p.env, cwd=p.u + "/other", capture_output=True, text=True); open(p.u + "/n.md", "w").write("- Lamps are violet\n"); r = subprocess.run([new, "import", "--into", "app", p.u + "/n.md"], env=p.env, cwd=p.u + "/other", capture_output=True, text=True); check("nor can it save into the paused one", not holds(p.home, "violet"), r.stdout + r.stderr); p.close()
p = place("forgets"); p.serve(); p.hook("session-start", source="startup"); p.cli("team", "init"); x = p.cli("remember", "--share", "The lamp is orange"); i = x.split("#")[1].split()[0]; p.cli("pause"); check("forget works", "forgot" in p.call("s1", "forget", id=int(i))); p.cli("list"); p.cli("resume"); p.cli("list"); p.cli("list"); check("and the team's file does not bring it back", "orange" not in p.cli("list"), p.cli("list")); p.close()
p = place("nodb"); q = sqlite3.connect(p.home + "/memory.db", isolation_level=None); q.execute("begin immediate"); o = p.hook("prompt", prompt="hippo pause"); q.execute("rollback"); check("a switch that fails says so", "NOT paused" in json.loads(o or "{}").get("systemMessage", ""), o); p.close()

print("== 6: an older hippo"); p = place("older"); p.serve(); p.hook("session-start", source="startup"); p.turn("s1", "hello there"); p.cli("pause"); p.close(); q = p; q.b = os.path.realpath(old); q.err = open(q.u + "/err2", "w"); q.serve(); w = word()
check("recalls", "make ship" in q.cli("recall", "how is the shop deployed?") and "make ship" in q.tool("recall", query="how is the shop deployed?")); x = q.tool("remember", text=f"The till is {w}"); check("cannot save into the paused project, and says why", "hippo resume" in x and not holds(q.home, w), x); w = word(); x = q.hook("prompt", prompt=f"We use {w} for the queue."); check("nor its hook", "hippo resume" in x and not [r for r in rows(q.home) if w in r["text"]], x)
w = word(); q.tool("remember", text=f"User likes {w}", scope="global"); print("     about the user it still saves:", bool(holds(q.home, w))); w = word(); q.hook("prompt", prompt=f"Nope, the {w} thing is wrong, we never do that here."); print("     and notes in its session file:", holds(q.home, w)); q.b = os.path.realpath(new); q.cli("resume"); q.b = os.path.realpath(old); check("saves when it is on again", q.tool("remember", text="The till is blue").startswith("saved")); q.close()
print("FAILED", len(bad), bad)
