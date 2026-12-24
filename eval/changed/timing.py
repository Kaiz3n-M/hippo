"""python3 timing.py WORK MODELS ROUNDS OLD NEW : point 5. The prompt hook of both builds, interleaved, in a session that was shown 40 memories, nothing changed: with a short transcript,
with 20 MB of transcript never read before, and with 20 MB of which all but the last turn was read."""
import json, os, random, shutil, statistics, subprocess, sys, time
work, models, rounds, *bins = sys.argv[1:6]; work = os.path.realpath(work); random.seed(1); T = {}
def line(k, c): return json.dumps({"type": k, "sessionId": "s1", "message": {"role": k, "content": c}}) + "\n"
def turn(i, size): return line("user", f"request {i}") + line("assistant", [{"type": "tool_use", "id": f"t{i}", "name": "Read", "input": {"file_path": f"f{i}"}}]) + line("user", [{"type": "tool_result", "tool_use_id": f"t{i}", "content": "x = 1 # some code\n" * (size // 18)}])
short = turn(0, 2000); big = "".join(turn(i, 100_000) for i in range(200))
for kind, first, then in (("short", short, short), ("20 MB, unread", None, big), ("20 MB, one new turn", big, big + turn(999, 100_000))):
    env = []
    for n, b in enumerate(bins):
        u = f"{work}/{n}"; shutil.rmtree(u, ignore_errors=True); os.makedirs(u + "/home"); os.makedirs(u + "/app"); os.symlink(os.path.realpath(models), u + "/home/models")
        e = {"PATH": os.environ["PATH"], "HOME": u, "HIPPO_HOME": u + "/home"}; subprocess.run(["git", "init", "-q", u + "/app"]); env.append(e)
        for i in range(40): subprocess.run([b, "remember", f"Service {i} listens on port {4000 + 37 * i}"], env=e, cwd=u + "/app", capture_output=True)
        listed = subprocess.run([b, "list"], env=e, cwd=u + "/app", capture_output=True, text=True).stdout
        shown = line("assistant", [{"type": "tool_use", "id": "a", "name": "mcp__hippo__list", "input": {}}]) + line("user", [{"type": "tool_result", "tool_use_id": "a", "content": listed}])
        def hook(ev, **k):
            i = json.dumps(dict(session_id="s1", cwd=u + "/app", transcript_path=u + "/t.jsonl", **k)); t = time.perf_counter(); p = subprocess.run([os.path.realpath(b), "hook", ev], input=i, text=True, capture_output=True, env=e, cwd=u + "/app"); return (time.perf_counter() - t) * 1000, p.stdout
        hook("session-start", source="startup"); f = u + "/t.jsonl"
        if first: open(f, "w").write(shown + first); hook("prompt", prompt="please tidy up the whitespace in that file")
        open(f, "w").write(shown + then); s = u + "/home/sessions/s1.json"; keep = open(s).read(); T[n] = (hook, s, keep, [])
    for _ in range(int(rounds)):
        for n in random.sample((0, 1), 2):
            hook, s, keep, ms = T[n]; open(s, "w").write(keep); t, o = hook("prompt", prompt="please tidy up the whitespace in that file"); assert "changed elsewhere" not in o; ms.append(t)
    a, b = T[0][3], T[1][3]; print(f"{kind}: median {statistics.median(a):.1f} ms, {statistics.median(b):.1f} ms, difference {statistics.median(b) - statistics.median(a):+.1f}; median of the paired differences {statistics.median(y - x for x, y in zip(a, b)):+.1f}")
