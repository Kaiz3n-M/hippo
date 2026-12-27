"""python3 speed.py WORK MODELS OLD NEW [ROUNDS] : milliseconds of a hook process with a folder of 100 notes, OLD (imported once) and NEW (following it) in turn."""
import json, os, statistics, sys, time
sys.argv = sys.argv + (["100"] if len(sys.argv) < 6 else []); work, models, old, new, rounds = sys.argv[1:6]; sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.argv = ["x", "x", work, models, old, new]; import replay as R
D = {"project": "shop", "readme": "# shop\n", "own": "", "notes": [{"file": f"note-{i}.md", "description": f"about machine {i}", "autumn_description": f"about machine {i}", "spring": f"Machine number {i} is called bird{i}x and stands in room {i * 7}.", "autumn": f"Machine number {i} is called bird{i}x and stands in room {i * 7}."} for i in range(97)]}
B = {}
for k, exe in (("old", old), ("new", new)):
    B[k] = b = R.Box(f"{work}/{k}", D, models, exe); R.put(b.folder, D, "autumn"); b.run("follow", "on") if k == "new" else b.run("import", "--yes"); b.hook("session-start", source="startup"); b.hook("prompt", prompt="which room is machine number 12 in?")
print("files", len(os.listdir(B["new"].folder)), "load", os.getloadavg()[0].__round__(1))
def ms(k, *a, **m): t = time.perf_counter(); B[k].hook(*a, **m); return (time.perf_counter() - t) * 1000
for name, a, m in (("session start, nothing changed", ("session-start",), {"source": "startup"}), ("session start in Claude Code, nothing changed", ("session-start", True), {"source": "startup"}), ("prompt in Claude Code", ("prompt", True), {"prompt": "which room is machine number 12 in?"})):
    X = {"old": [], "new": []}
    for i in range(int(rounds)):
        for k in (("old", "new") if i % 2 else ("new", "old")): X[k].append(ms(k, *a, **m))
    d = [n - o for o, n in zip(X["old"], X["new"])]; print(f"{name}: old p50 {statistics.median(X['old']):.1f}, new p50 {statistics.median(X['new']):.1f}, median of the differences {statistics.median(d):+.1f}, p95 {sorted(X['old'])[int(.95 * len(d))]:.1f} / {sorted(X['new'])[int(.95 * len(d))]:.1f}")
b = B["new"]; Y = []
for r in range(10):
    for i in range(10): p = f"{b.folder}/note-{i}.md"; open(p, "w").write(R.note(f"note-{i}.md", "x", f"Machine number {i} is called bird{i}x and stands in room {1000 + r}.")); os.utime(p, (time.time() - 1000 + r,) * 2)
    Y.append(ms("new", "session-start", source="startup"))
print(f"session start, 10 of 100 files changed: p50 {statistics.median(Y):.1f}"); print("load", os.getloadavg()[0].__round__(1))
