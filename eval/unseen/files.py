"""How near each note is to a message, to the file it is about, and to both.   files.py KEEP WORK BIN    writes WORK/files.json

The files are modules.txt: one small module for each task and each request about something never decided, written from these texts alone, without a look at the conversations or notes.
BIN is a build with trace.patch. For each query the 60 notes nearest by the encoders, with what the second look goes by."""
import json
import re
import sys

from replay import HERE, K, W
from ways import Server

MODULES = {b.split(" ", 1)[0]: b.split(" ", 1)[1].split("\n", 1) for b in re.split(r"(?m)^== ", open(HERE + "/modules.txt", encoding="utf-8").read())[1:]}

if __name__ == "__main__":
    out = {}
    for d in ("together", "together2"):
        for size in ("small", "large"):
            s = Server(f"files-{d}-{size}", f"{K}{d}/{size}.db", "proj", 60)
            for q in json.load(open(f"{K}{d}/blind.json", encoding="utf-8"))["queries"]:
                # An ordinary message has no file: only the message is asked.
                path, code = MODULES.get(q["id"], ("", ""))
                ways = {"message": ("", q["q"]), "file": (path, code), "both": (path, q["q"] + "\n" + code)}
                out[f"{size}.{q['id']}"] = {w: s.near("Edit", {"file_path": p, "old_string": "", "new_string": t}) for w, (p, t) in ways.items() if w == "message" or code}
            s.close()
            print(d, size, len(out), flush=True)
    json.dump(out, open(W + "/files.json", "w"))
