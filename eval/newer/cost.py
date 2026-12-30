"""What the marks cost the prompt hook: `cost.py OLD NEW SITES MATTERS OUT [--dated] [--count] [--big FOLDER]`.

SITES: the repositories and stores of eval/pair (<form>/<project> and .db). Each question of MATTERS as a prompt, old and new build in turn: instructions of the
hook itself (they do not depend on the load), wall time (it does, but has the git call in it), and whether the output is the same.
--dated: every file has the time of its last commit, as in a repository somebody works in; without, all are new, as after a clone.
Before the prompts of the new build its look at the files has run (`look-again`), as the hook at the start of a session starts it; what that hook and the
one after a reply cost is counted too.
--count: instructions only, one run each, for a machine that is busy.
--big: a folder of documents, copied into every repository as one that has many.
"""
import json
import os
import pathlib
import re
import shutil
import sqlite3
import statistics
import subprocess
import sys
import time

old, new, sites, matters, out = map(os.path.abspath, sys.argv[1:6])
big = os.path.abspath(sys.argv[-1]) if "--big" in sys.argv else None
shutil.rmtree(out, ignore_errors=True)
os.makedirs(f"{out}/home/hippo")
os.symlink(os.path.realpath(os.environ["HIPPO_MODELS"]), f"{out}/home/hippo/models")


def one(binary, at, db, ns, q, event="prompt"):
    env = {"PATH": "/usr/bin:/bin", "HOME": f"{out}/home", "HIPPO_HOME": f"{out}/home/hippo", "HIPPO_DB": db, "HF_HUB_OFFLINE": "1", "TZ": "UTC", "RAYON_NUM_THREADS": "1"}
    t = time.perf_counter()
    r = subprocess.run(["/usr/bin/time", "-l", "nice", binary, "hook", event, "--namespace", ns], cwd=at, env=env, text=True, capture_output=True, input=json.dumps({"cwd": at, "session_id": str(time.time_ns()), "prompt": q}))
    return int(re.search(r"(\d+)\s+instructions retired", r.stderr)[1]), 1000 * (time.perf_counter() - t), r.stdout


rows, looks, others = [], [], {"session-start": [], "stop": []}
for name, p in json.load(open(matters, encoding="utf-8")).items():
    for form in ("new", "old", "silent"):
        at, db = f"{out}/{form}/{name}", f"{out}/{form}-{name}.db"
        shutil.copytree(f"{sites}/{form}/{name}", at)
        shutil.copyfile(f"{sites}/{form}/{name}.db", db)
        if big:
            shutil.copytree(big, f"{at}/more")
        e = {"PATH": "/usr/bin:/bin", "HOME": "/nonexistent", "GIT_AUTHOR_DATE": "2026-11-18T10:00:00Z", "GIT_COMMITTER_DATE": "2026-11-18T10:00:00Z"}
        for a in (["add", "-A"], ["-c", "user.name=team", "-c", "user.email=team@example.com", "commit", "-qm", "More", "--allow-empty"]):
            subprocess.run(["git", *a], cwd=at, env=e, check=True, capture_output=True)
        for f in subprocess.run(["git", "ls-files"], cwd=at, env=e, capture_output=True, text=True).stdout.splitlines() if "--dated" in sys.argv else []:
            t = int(subprocess.run(["git", "log", "-1", "--format=%ct", "--", f], cwd=at, env=e, capture_output=True, text=True).stdout)
            os.utime(f"{at}/{f}", (t, t))
        subprocess.run(["git", "update-index", "--refresh"], cwd=at, env=e, capture_output=True)
        c = sqlite3.connect(db)
        ns = c.execute("SELECT namespace FROM memories GROUP BY 1 ORDER BY count(*) DESC").fetchone()[0]
        c.close()
        one(old, at, db, ns, "warm")
        env = {"PATH": "/usr/bin:/bin", "HOME": f"{out}/home", "HIPPO_HOME": f"{out}/home/hippo", "HIPPO_DB": db}
        t = time.perf_counter()
        subprocess.run([new, "look-again", "--namespace", ns], cwd=at, env=env, check=True)
        looks.append(time.perf_counter() - t)
        for e in ("session-start", "stop"):
            one(old, at, db, ns, "", e)
            others[e].append(100 * (one(new, at, db, ns, "", e)[0] / one(old, at, db, ns, "", e)[0] - 1))
        for m in p["matters"]:
            a, b = [], []
            for _ in range(1 if "--count" in sys.argv else 3):
                a.append(one(old, at, db, ns, m["question"]))
                b.append(one(new, at, db, ns, m["question"]))
            med = lambda x, i: statistics.median(y[i] for y in x)  # noqa: E731
            rows.append({"form": form, "q": m["question"], "ins": 100 * (med(b, 0) / med(a, 0) - 1), "ms": med(b, 1) - med(a, 1), "base": med(a, 1), "same": a[0][2] == b[0][2], "mark": "; check the file" in b[0][2], "out": b[0][2]})
json.dump(rows, open(f"{out}/cost.json", "w"), indent=0)
for what, rs in (("all", rows), ("marked", [r for r in rows if r["mark"]]), ("not marked", [r for r in rows if not r["mark"]])):
    if rs:
        i, ms = sorted(r["ins"] for r in rs), sorted(r["ms"] for r in rs)
        wall = f"; wall median {statistics.median(ms):+.1f} ms, mean {statistics.mean(ms):+.1f} of {statistics.mean(r['base'] for r in rs):.0f}" if "--count" not in sys.argv else ""
        print(f"{what}: {len(rs)} prompts; instructions median {statistics.median(i):+.2f}%, mean {statistics.mean(i):+.2f}%, most {i[-1]:+.2f}%{wall}; output the same {sum(r['same'] for r in rs)}")
print(f"the look, waited for by nobody: median {1000 * statistics.median(looks):.0f} ms, longest {1000 * max(looks):.0f}")
for e, x in others.items():
    print(f"{e}, nothing new: instructions median {statistics.median(x):+.2f}%, most {max(x):+.2f}%")
