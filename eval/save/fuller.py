"""The same stores with more in them.   fuller.py PROJECT PART SIZE ARM... ; then run_arms.py ask / judge with ARMS=ARMfSIZE,...
Copies the store of each arm to ARMfSIZE and adds notes of other projects (FILLER: saves.jsonl files and data sets with `memories`), under this
project's name and spread over its months, up to SIZE live notes. The same notes, in the same order, for every arm."""
import glob
import json
import os
import random
import shutil
import sqlite3
import subprocess
import sys

sys.path.insert(0, os.environ["CODE"])
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import run_arms as A  # noqa: E402
from common import path, read  # noqa: E402

proj, part, size, arms = sys.argv[1], sys.argv[2], int(sys.argv[3]), sys.argv[4:]


def filler():
    out = {}
    for f in sorted(x for g in os.environ["FILLER"].split() for x in glob.glob(g)):
        if f.endswith("l"):
            for r in read(f):
                for x in r["made"] + r.get("pass", []):
                    if x.startswith("remember("):
                        try:
                            out[json.JSONDecoder().raw_decode(x[len("remember("):])[0]["text"]] = 1
                        except (ValueError, KeyError):
                            pass
        else:
            out.update({m["text"]: 1 for m in json.load(open(f, encoding="utf-8"))["memories"]})
    out = sorted(out)
    random.Random(1).shuffle(out)
    return out


if __name__ == "__main__":
    F = filler()
    for arm in arms:
        src, dst = path("stores", f"{arm}-{proj}-{part}", "x")[:-2], path("stores", f"{arm}f{size}-{proj}-{part}", "x")[:-2]
        shutil.rmtree(dst, ignore_errors=True)
        shutil.copytree(src, dst, symlinks=True)
        db = os.path.join(dst, "home", ".hippo", "memory.db")
        c = sqlite3.connect(db)
        # Else the copy is taken for another repository of the same name.
        cols = [x[1] for x in c.execute("pragma table_info(project_dirs)")]
        c.execute("update project_dirs set " + ", ".join(f"{x} = replace({x}, ?1, ?2)" for x in ("root", "git", "base") if x in cols), (os.path.realpath(src), os.path.realpath(dst)))
        c.commit()
        live = "select count(*) from memories where superseded_by is null"
        have, lo, hi = *c.execute(live).fetchone(), *c.execute("select min(created_at), max(created_at) from memories").fetchone()
        ns = c.execute("select namespace from memories where namespace != 'global' group by 1 order by count(*) desc").fetchone()[0]
        c.close()
        r = random.Random(2)
        rows = [{"namespace": ns, "text": t, "created_at": r.randint(lo, hi)} for t in F[:max(0, size - have)]]
        h = A.Hippo(dst, proj, arm)
        h.day(max(i["date"] for i in read(path("material", f"{proj}-{part}.json"))["items"]))
        p = subprocess.run([h.bin, "import", "-"], input="\n".join(map(json.dumps, rows)), text=True, env=h.env, cwd=h.cwd, capture_output=True)
        c = sqlite3.connect(db)
        brief = h._hook("session-start", {"session_id": "brief", "cwd": h.cwd, "hook_event_name": "SessionStart", "source": "startup"})
        open(os.path.join(dst, "brief.txt"), "w").write(brief)
        print(arm, "had", have, "now", *c.execute(live).fetchone(), "of", len(F), "notes;", p.stderr.strip()[-200:], "| brief", len(brief), "characters")
        h.close()
