"""The build before on a store with notes, and what is left of a forgotten memory: python3 eval/last/older.py NEW BEFORE MODELS WORK"""
import json
import os
import re
import shutil
import sqlite3
import subprocess
import sys

new, old, models, d = [os.path.abspath(x) for x in sys.argv[1:5]]
if os.path.exists(d):
    shutil.rmtree(d)
for x in ("home", "hh", "shop"):
    os.makedirs(f"{d}/{x}")
os.symlink(models, d + "/hh/models")
env = {"PATH": "/usr/bin:/bin", "HOME": d + "/home", "HIPPO_HOME": d + "/hh", "CLAUDE_CONFIG_DIR": d + "/cc", "HIPPO_NAMESPACE": "shop"}


def run(b, *args, stdin=""):
    r = subprocess.run([b, *args], input=stdin, env=env, cwd=d + "/shop", capture_output=True, text=True)
    assert r.returncode == 0 and not r.stderr, (args, r.stderr)
    return r.stdout


def save(b, t, *f):
    return int(re.search(r"#(\d+)", run(b, "remember", t, *f))[1])


def hook(b, e, **kv):
    return run(b, "hook", e, stdin=json.dumps({"session_id": "s1", **kv}))


def rows(i):
    c = sqlite3.connect(d + "/hh/memory.db")
    n = [c.execute(f"SELECT count(*) FROM {t} WHERE id = ?", (i,)).fetchone()[0] for t in ("receipt_items", "receipt_changes")]
    c.close()
    return n


ids = [save(new, t) for t in ("The quoll service listens on port 9417", "The wombat queue is drained nightly at two",
                              "Release notes go out on Thursdays", "Invoices are archived in the basement")]
hook(new, "session-start", source="startup")
hook(new, "prompt", prompt="which port does the quoll service use?")
run(new, "recall", "when is the wombat queue drained")
hook(new, "prompt", prompt="tidy the readme wording please")
print("noted before", [rows(i) for i in ids])
print("forgotten by this build", run(new, "forget", str(ids[0])).strip(), rows(ids[0]))
print("forgotten by the build before", run(old, "forget", str(ids[1])).strip(), rows(ids[1]))
v2 = save(old, "Release notes go out on Mondays", "--replaces", str(ids[2]))
print("replaced by the build before", rows(ids[2]))
assert "9417" not in run(old, "recall", "which port does the quoll service use?")
assert "Mondays" in run(old, "recall", "when do release notes go out")
assert "basement" in hook(old, "session-start", source="startup") and "Mondays" in hook(old, "prompt", prompt="when do release notes go out?")
assert save(old, "Badges are printed on demand") > v2 and "ok  database" in run(old, "doctor")
c = sqlite3.connect(d + "/hh/memory.db")
print("integrity", c.execute("PRAGMA integrity_check").fetchone()[0])
text = set()
for t in ("receipts", "receipt_items", "receipt_changes"):
    for r in c.execute(f"SELECT * FROM {t}"):
        text |= {x for x in r if isinstance(x, str)}
print("every text in the tables:", sorted(text))
c.close()
quiet = json.load(open(d + "/hh/sessions/s1.json")).get("quiet")
print("silent prompts in the session's state:", quiet)
blob = b"".join(open(f"{d}/hh/{f}", "rb").read() for f in os.listdir(d + "/hh") if f.startswith("memory.db"))
print("forgotten words in the files:", [w for w in ("quoll", "9417", "wombat") if w.encode() in blob])
print(run(new, "last", "release notes on Thursdays"))
hook(new, "prompt", prompt="tidy the readme wording please")
print("silent prompts after one more by this build:", json.load(open(d + "/hh/sessions/s1.json"))["quiet"])
