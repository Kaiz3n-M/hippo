"""python3 same.py WORK MODELS OLD NEW SAY.json... : ordinary messages (`work` and `code` of eval/forget, `alike` of ours), ten to a session, through both builds:
every byte the hooks print, the tool list, a `recall` and a `remember` over the server for each message, the memories stored, and the session's file but for its
times. Then OLD opens what NEW left after a session with requests in it."""
import concurrent.futures as cf, json, os, sqlite3, sys, time; sys.path.insert(0, os.path.dirname(os.path.abspath(__file__))); from auto import Place, rows
work, models, old, new, *says = sys.argv[1:]; M = []
for f in says:
    d = json.load(open(f)); M += d["work"] + d["code"] if isinstance(d, dict) else [c["messages"][0] for c in d if c["kind"] == "alike"]
NOTES = ["User prefers tabs over spaces for indentation", "The shop is deployed with make ship from the release branch", "The shop's tests run with nox, not pytest", "Migrations are written by hand"]
def ready(p, most):
    """The encoders' vectors are made in the background: a recall before they are there may order otherwise."""
    q = sqlite3.connect(p.home + "/memory.db", timeout=20); t = time.time()
    while q.execute("select count(*) from memories where superseded_by is null and (enc is null or enc2 is null)").fetchone()[0] and time.time() - t < most: time.sleep(0.1)
    q.close()
RAN = os.environ.get("RAN")  # with commands in the transcript: what hippo quotes, counts and asks about when the agent stops
def ran(p, m):
    """What the agent ran for a message, by its place in the session: a procedure step by step, a command put right, an edit sent back."""
    i = p.ran = getattr(p, "ran", -1) + 1; do = [["./relctl channel hold beta", "./relctl bump 2.4.0"], ["!./relctl publish", "./relctl publish 2.4.0", "./relctl tag 2.4.0"], ["./relctl channel open beta"], ["!npx vitest --wacht", "npx vitest --watch"], [], ["apiron mute orchard-3", "apiron flash orchard-3 3.4"], ["apiron tare orchard-3"], ["!cargo tset --all", "cargo test --all"], ["git status", "make ship"], ["apiron unmute orchard-3"]][i % 10]
    with open(p.t, "a") as f:
        put = lambda role, **c: f.write(json.dumps({"type": role, "sessionId": "s1", "cwd": p.u + "/app", "message": {"role": role, "content": [c]}}, separators=(",", ":")) + "\n")
        for j, c in enumerate(do): put("assistant", type="tool_use", id=f"t{i}.{j}", name="Bash", input={"command": c.lstrip("!")}); put("user", type="tool_result", tool_use_id=f"t{i}.{j}", is_error=c[0] == "!", content="error: unknown flag" if c[0] == "!" else "ok")
        if i % 10 == 4: put("assistant", type="tool_use", id=f"e{i}", name="Edit", input={"file_path": p.u + "/app/a.py", "old_string": "x = 1", "new_string": "x = 1.0"}); put("user", type="tool_result", tool_use_id=f"e{i}", content="ok")
def one(k):
    res = []
    for n, b in (("old", old), ("new", new)):
        p = Place(b, os.path.join(os.path.realpath(work), f"same{k}"), models, NOTES); p.serve(); o = [json.dumps(p.rpc("tools/list", {})), p.hook("session-start", source="startup")]; ready(p, 120)
        for m in M[10 * k: 10 * k + 10]:
            o.append(p.hook("prompt", prompt=m)); p.say("user", m); RAN and ran(p, m); p.say("assistant", "Done."); ready(p, 5); o += [p.tool("recall", query=m), p.tool("remember", text="Of the work: " + m[:80]), p.hook("stop", stop_hook_active=False)]
        st = json.load(open(p.home + "/sessions/s1.json")); [st.pop(x, None) for x in ("started", "seen", "signal_at", "nudged_at", "quiet")]
        o += [p.hook("pre-compact"), p.hook("session-start", source="compact"), json.dumps(rows(p.home)), json.dumps(st)]; p.close(); res.append(o)
    return len(res[0]), sum(map(bool, res[0])), [(k, i, a[:300], b[:300]) for i, (a, b) in enumerate(zip(*res, strict=True)) if a != b], sum("\"decision\"" in str(x) for x in res[0])
with cf.ThreadPoolExecutor(3) as ex: Y = list(ex.map(one, range((len(M) + 9) // 10)))
bad = [x for y in Y for x in y[2]]; print("messages", len(M), "replies compared", sum(y[0] for y in Y), "not empty", sum(y[1] for y in Y), "DIFFERENT", len(bad), "| asked at a stop", sum(y[3] for y in Y)); [print(x) for x in bad[:8]]
p = Place(new, os.path.join(os.path.realpath(work), "older"), models, NOTES)
p.hook("prompt", prompt="We use Go for the backend."); p.hook("prompt", prompt="Don't save anything from this session."); p.b = os.path.realpath(old)
print("older build after a request:", "make ship" in p.hook("prompt", prompt="how is the shop deployed?"), "We use Go" in p.cli("list"), "make ship" in p.cli("recall", "how is the shop deployed?")); p.serve(); print("its server:", p.tool("remember", text="The till is blue")); p.close()
