"""python3 timing.py WORK MODELS PUBLISHED NEW [ROUNDS=1000]: the hook's time, for a quiet Mac (nothing else running, on power; about ten minutes).
PUBLISHED is 0.17.2 as released. Five arms take turns in random order, each on its own store of the same 1,000 memories: 0.17.2, 0.17.2 again (the
control), and NEW never paused, paused in the session, and paused for the project. Each runs the prompt hook and the session-start hook in every round.

The bars, set before any run, on the paired differences to 0.17.2 in at least 1,000 rounds:
- control: the whole 95% interval of the median is within 1 ms of zero, for both hooks; if not, the machine was not quiet and the answer is "can't tell";
- prompt: the upper end of the 95% interval of the median is at most 1 ms, in each of NEW's three arms;
- session start: the same, at most 2 ms."""
import json, math, os, random, shutil, statistics, subprocess, sys, time
work, models, published, new = map(os.path.realpath, sys.argv[1:5]); N = int(sys.argv[5]) if len(sys.argv) > 5 else 1000; WARM = 20; BAR = {"prompt": 1.0, "session-start": 2.0}
ARMS = {"0.17.2": published, "0.17.2 again": published, "never paused": new, "session paused": new, "project paused": new}; random.seed(1); os.makedirs(work, exist_ok=True)
def env(u): return {"PATH": os.environ["PATH"], "HOME": u, "HIPPO_HOME": u + "/home"}
def cli(b, u, *a): return subprocess.run([b, *a], env=env(u), cwd=u + "/app", capture_output=True, text=True, check=True).stdout
def hook(b, u, ev, **k):
    i = json.dumps(dict(session_id="s1", cwd=u + "/app", transcript_path=u + "/t.jsonl", **k)); t = time.perf_counter()
    p = subprocess.run([b, "hook", ev], input=i, text=True, capture_output=True, env=env(u), cwd=u + "/app"); t = (time.perf_counter() - t) * 1000; assert not p.returncode and not p.stderr, p.stderr; return t, p.stdout
ASK = dict(prompt="which port does the billing service of region 7 listen on?"); START = dict(source="startup")
WHAT = ["billing", "search", "mail", "ledger", "import", "export", "login", "report", "queue", "audit"]
P = {}
for n, b in ARMS.items():
    # Filled in its own folder: a copy in another one would be another project, which sees nothing of it.
    u = f"{work}/arm{len(P)}"; shutil.rmtree(u, ignore_errors=True); os.makedirs(u + "/home"); os.makedirs(u + "/app"); subprocess.run(["git", "init", "-q", u + "/app"], check=True); os.symlink(models, u + "/home/models")
    with open(u + "/notes.md", "w") as f: f.writelines(f"- The {WHAT[i % 10]} service of region {i // 10} listens on port {4000 + 7 * i} and is owned by team {i % 23}\n" for i in range(1000))
    cli(published, u, "import", u + "/notes.md"); held = len(cli(published, u, "list", "--limit", "2000").splitlines()); assert held >= 990, held
    open(u + "/t.jsonl", "w").write("".join(json.dumps({"type": "user", "sessionId": "s1", "timestamp": "2026-12-01T10:00:00.000Z", "message": {"role": "user", "content": f"request {i}"}}, separators=(",", ":")) + "\n" for i in range(200)))
    hook(b, u, "session-start", **START)
    if n == "session paused": assert "is paused for this session" in hook(b, u, "prompt", prompt="hippo pause")[1]
    if n == "project paused": cli(b, u, "pause")
    out = hook(b, u, "prompt", **ASK)[1]; assert "region 7 listens" in out, out  # a running session is told of a project's pause here, once
    out = hook(b, u, "prompt", **ASK)[1]; assert "region 7 listens" in out and "is paused" not in out, out
    assert ("is paused" in hook(b, u, "session-start", **START)[1]) == n.endswith(" paused") * (not n.startswith("never")); s = u + "/home/sessions/s1.json"; P[n] = (b, u, s, open(s).read())
T = {(n, e): [] for n in ARMS for e in BAR}; print(f"{held} memories, {N} rounds, load before {os.getloadavg()[0]:.1f}", flush=True)
for r in range(WARM + N):
    for ev, k in random.sample([("prompt", ASK), ("session-start", START)], 2):
        for n in random.sample(list(ARMS), len(ARMS)):
            b, u, s, keep = P[n]; open(s, "w").write(keep); t, _ = hook(b, u, ev, **k)
            if r >= WARM: T[n, ev].append(t)
def interval(x):
    """The median and its 95% interval, by ranks: no assumption on the shape."""
    x = sorted(x); m = len(x); d = 1.96 * math.sqrt(m) / 2; return statistics.median(x), x[max(0, math.floor(m / 2 - d))], x[min(m - 1, math.ceil(m / 2 + d))]
quiet, met = True, True
for ev, bar in BAR.items():
    print(f"\n{ev}: 0.17.2 takes {statistics.median(T['0.17.2', ev]):.1f} ms at the median")
    for n in list(ARMS)[1:]:
        m, lo, hi = interval([y - x for x, y in zip(T["0.17.2", ev], T[n, ev])])
        if n == "0.17.2 again": good = -1 <= lo and hi <= 1; quiet &= good; word = "quiet" if good else "NOT QUIET"
        else: good = hi <= bar; met &= good; word = f"within {bar:.0f} ms" if good else f"NOT within {bar:.0f} ms"
        print(f"  {n:15} {m:+.2f} ms [{lo:+.2f}, {hi:+.2f}]  {word}")
json.dump({f"{n} | {e}": v for (n, e), v in T.items()}, open(work + "/times.json", "w")); print(f"\nload after {os.getloadavg()[0]:.1f}")
print("only a trial: fewer than 1,000 rounds" if N < 1000 else "can't tell: the control moved" if not quiet else "MET" if met else "NOT MET")
