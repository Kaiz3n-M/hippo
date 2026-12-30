"""How near each note of sde-bench's stores is to the bug report, the module and both.   near_sde.py KEEP WORK BIN    writes WORK/sde-near.json"""
import json
import os

from replay import ASK, K, W
from ways import TASKS, Server

out = {}
for t, x in TASKS.items():
    db = f"{K}sdebench/stores/{t}.plain.db"
    if not os.path.exists(db):
        continue
    s = Server("n" + t, db, "boltons", 60)
    q, m = ASK.format(x["bug_report"]), x["head_module_source"] or ""
    out[t.removeprefix("boltons-")] = {"message": s.near("Edit", {"file_path": "", "new_string": q}), "file": s.near("Edit", {"file_path": x["module"], "new_string": m}), "both": s.near("Edit", {"file_path": x["module"], "new_string": q + "\n" + m})}
    s.close()
json.dump(out, open(W + "/sde-near.json", "w"))
