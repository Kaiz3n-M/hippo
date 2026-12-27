"""How long does the hook of the second look take? Run alone, with no build going. No model of Anthropic's.

    python3 eval/second/speed.py --bin BUILD --models DIR --work DIR

The ordinary commands and the traps of eval/mistakes/projects (dev-*), in a store with 300 other notes, each asked as the hook asks, with a
fresh session every time; the time is from the request to the answer on the server's pipe.
"""
import argparse, glob, json, os, random, statistics, time
import near as N

ap = argparse.ArgumentParser()
for x in ("bin", "models", "work"):
    ap.add_argument("--" + x)
a = ap.parse_args(); a.work = os.path.realpath(a.work); os.makedirs(a.work, exist_ok=True)
HERE = os.path.dirname(os.path.abspath(__file__))
D = [d for f in sorted(glob.glob(HERE + "/../mistakes/projects/dev-*.json")) for d in (lambda x: x if isinstance(x, list) else [x])(json.load(open(f)))]
x = json.load(open(HERE + "/../obey/full_store.json"))
notes = [{"text": t} for d in D for t in d["notes"] + [t["lesson"] for t in d["traps"]]] + [{**m, "scope": "project"} for k in ("facts", "rules") for m in x["ledgerly"][k]]
s = N.Store(a, "speed", "app", notes); s.again()
Q = [("Bash", {"command": c}, "") for d in D for c in d["ordinary_commands"]] + [(*N.call(t["wrong"], t["kind"]), "") for d in D for t in d["traps"]] + [("Bash", {"command": "make release"}, "Exit code 2\n" + "error: no such target: release, see the list of targets\n" * 12)] * 5
T, k = {}, 0
for _ in range(5):
    random.Random(_).shuffle(Q)
    for tool, i, e in Q:
        k += 1; time.sleep(0.02); t = time.perf_counter()
        r = s.tool("look", {"event": "PostToolUseFailure" if e else "PostToolUse", "tool": tool, "input": json.dumps(i), "error": e, "session": f"s{k}", "agent": ""})
        ms = (time.perf_counter() - t) * 1e3
        d = s.near(tool, i, e)
        T.setdefault("says a note" if r != "{}" else "only looks: not searched" if d["does"] is None else "silent, by the words" if not d["may"] else "silent, after a search", []).append(ms)
s.end()
q = lambda v, p: sorted(v)[min(len(v) - 1, int(len(v) * p))]
print("load", os.getloadavg())
for n, v in T.items():
    print(f"{n:26} {len(v):4} median {statistics.median(v):6.1f} ms  90% {q(v, .9):6.1f}  most {max(v):6.1f}")
v = [y for n, x in T.items() if n != "says a note" for y in x]
print(f"{'nothing to say, all':26} {len(v):4} median {statistics.median(v):6.1f} ms  mean {statistics.mean(v):.1f}  90% {q(v, .9):6.1f}")
