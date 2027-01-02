#!/usr/bin/env python3
"""measure.py STORE[,STORE] EXE [EXE …]: saves each store with the real program, one note after the other, starts a session and counts
which notes the start shows, by sort. -v lists the general notes that are missing and the fillers, if any: FILL=n plain facts saved after them."""
import json, os, re, subprocess, sys, tempfile
args = [a for a in sys.argv[1:] if a != "-v"]; loud = "-v" in sys.argv
fill = int(os.environ.get("FILL", "0"))
norm = lambda t: re.sub(r"\W+", " ", t.lower()).strip()
for exe in args[1:]:
    total = {}
    for store in args[0].split(","):
        rows = [json.loads(l) for l in open(store)]
        with tempfile.TemporaryDirectory() as h:
            os.makedirs(h + "/w"); env = {"PATH": "/usr/bin:/bin", "HOME": h, "USERPROFILE": h, "HIPPO_HOME": h + "/hippo", "HIPPO_NO_MODEL": "1", "HIPPO_ALL_NOTES": "0", "HIPPO_NAMESPACE": "p"}
            run = lambda a, i="": subprocess.run([exe, *a], input=i, capture_output=True, text=True, env=env, cwd=h + "/w")
            texts = [r["text"] for r in rows] + [f"Batch {i} of the spring shipment weighed {300 + 7 * i % 91} kilos and left on lorry {i % 13}." for i in range(fill)]
            for t in texts:
                r = run(["remember", t])
                if r.returncode: sys.exit(r.stderr)
            out = norm(run(["hook", "session-start"], json.dumps({"cwd": h + "/w", "session_id": "s", "hook_event_name": "SessionStart", "source": "startup"})).stdout)
        shown = [r for r in rows if norm(r["text"]) in out]
        n = {k: sum(r["sort"] == k for r in shown) for k in ("general", "part", "fact")}
        most = max([0] + [sum(r["part"] == p for r in shown) for p in {r["part"] for r in rows} - {None}])
        all_ = sum(r["sort"] == "general" for r in rows)
        print(f"{os.path.basename(exe)} {os.path.basename(store)}: general {n['general']} of {all_}, part {n['part']} (one part {most}), fact {n['fact']}", flush=True)
        for k, v in {**n, "of": all_}.items(): total[k] = total.get(k, 0) + v
        if loud: [print("   missing |", r["text"]) for r in rows if r["sort"] == "general" and r not in shown]
    print(f"{os.path.basename(exe)}: general {total['general']} of {total['of']}, part {total['part']}, fact {total['fact']}")
