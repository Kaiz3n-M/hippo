"""Hook times, two builds in turn: python3 hooktime.py HOME(a hippo home with notes) OLD NEW. Take the build lock around it."""
import json, os, statistics, subprocess, sys, time
home, old, new = sys.argv[1:4]
env = {"HOME": home, "HIPPO_HOME": home, "HIPPO_NO_MANIFEST": "1", "PATH": os.environ["PATH"]}
a = {"Which linter should the project use?": "Biome"}
E = {"post-tool": {"tool_name": "AskUserQuestion", "tool_response": {"answers": a, "annotations": {}}}, "prompt": {"prompt": "Add a members tab to the staff dashboard"}}


def ms(b, ev):
    s = json.dumps({"session_id": "t", "cwd": home, **E[ev]})
    t = time.perf_counter()
    subprocess.run([b, "hook", ev], input=s, text=True, capture_output=True, env=env)
    return 1000 * (time.perf_counter() - t)


got = {}
for n in range(45):
    for ev, b, k in (("post-tool", new, "new"), ("prompt", old, "old"), ("prompt", new, "new")) if n % 2 else (("prompt", new, "new"), ("prompt", old, "old"), ("post-tool", new, "new")):
        if n > 4:
            got.setdefault((ev, k), []).append(ms(b, ev))
        else:
            ms(b, ev)
print({k: round(statistics.median(v), 1) for k, v in got.items()}, "ms, medians of", len(got[("post-tool", "new")]), "load", os.getloadavg()[0])
