"""How near the unseen notes of a conversation are to its shown ones, by hippo-mem's encoders.   kin.py KEEP WORK BIN    writes WORK/kin.json: {task: {shown note: {note: [what the second look goes by]}}}"""
import json
import sys

from replay import K, W
from ways import Server

if __name__ == "__main__":
    sys.argv[2:] = [W]
    import rest
    out = {}
    for d in ("together", "together2"):
        s, known = Server("kin-" + d, f"{K}{d}/small.db", "proj", 60), {}
        for c in rest.CASES:
            if c["set"] == d and c["pool"]:
                for j in c["with"]:
                    known[j] = known.get(j) or {i: f for i, _, f in s.near("Edit", {"file_path": "", "old_string": "", "new_string": c["text"][j]})}
                out[c["id"]] = {j: {i: f for i, f in known[j].items() if i in c["pool"] or i in c["with"]} for j in c["with"]}
        s.close()
    json.dump(out, open(W + "/kin.json", "w"))
    print(len(out), "tasks and requests with something to tell")
