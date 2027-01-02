#!/usr/bin/env python3
"""measure.py STORE[,STORE] EXE [EXE …]: saves each store with the real program, one note after the other, starts a session and counts
which notes the start shows, by sort. -v lists the general notes that are missing and the fillers, if any: FILL=n plain facts saved after them; USER_NOTES: a file of notes on the user, saved as global ones first."""
import json, os, re, subprocess, sys, tempfile
args = [a for a in sys.argv[1:] if a != "-v"]; loud = "-v" in sys.argv
fill = int(os.environ.get("FILL", "0"))
norm = lambda t: re.sub(r"\W+", " ", t.lower()).strip()
had = {}
for exe in args[1:]:
    total = {}; lost = []
    for store in args[0].split(","):
        rows = [json.loads(l) for l in open(store)]
        with tempfile.TemporaryDirectory() as h:
            os.makedirs(h + "/w"); env = {"PATH": "/usr/bin:/bin", "HOME": h, "USERPROFILE": h, "HIPPO_HOME": h + "/hippo", "HIPPO_NO_MODEL": "1", "HIPPO_ALL_NOTES": "0", "HIPPO_NAMESPACE": "p"}
            run = lambda a, i="": subprocess.run([exe, *a], input=i, capture_output=True, text=True, env=env, cwd=h + "/w")
            texts = [r["text"] for r in rows] + [f"Batch {i} of the spring shipment weighed {300 + 7 * i % 91} kilos and left on lorry {i % 13}." for i in range(fill)]
            user = [json.loads(l) for l in open(os.environ["USER_NOTES"])] if "USER_NOTES" in os.environ else []
            for t, key, more in [(r["text"], None, ["--namespace", "global"]) for r in user] + [(t, r.get("key"), []) for t, r in zip(texts, rows + [{}] * fill)]:
                r = run(["remember", t, *(["--key", key] if key else []), *more])
                if r.returncode: sys.exit(r.stderr)
            out = norm(run(["hook", "session-start"], json.dumps({"cwd": h + "/w", "session_id": "s", "hook_event_name": "SessionStart", "source": "startup"})).stdout)
        shown = [r for r in rows + user if norm(r["text"]) in out]
        now = {r["text"] for r in shown}; lost += [t for t in had.setdefault(store, now) if t not in now]
        n = {k: [sum(r["sort"] == k for r in shown), sum(r["sort"] == k for r in rows + user)] for k in dict.fromkeys(r["sort"] for r in sorted(rows, key=lambda r: r["sort"]) + user)}
        say = lambda n: ", ".join(f"{k} {a} of {b}" for k, (a, b) in n.items())
        print(f"{os.path.basename(exe)} {os.path.basename(store)}: {say(n)}", flush=True)
        for k, (a, b) in n.items(): x = total.setdefault(k, [0, 0]); x[0] += a; x[1] += b
        if loud: [print("   missing |", r["text"]) for r in rows if r["sort"] in ("general", "work", "limit", "keyed") and r not in shown]
    print(f"{os.path.basename(exe)} in all: {say(total)}; shown by the first program and not by this one: {len(lost)}")
