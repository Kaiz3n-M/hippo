"""The real build's mistakes, to read.   look2.py ARM PROJECTS"""
import sys

from run import path, read, stored

arm = sys.argv[1]
for p in sys.argv[2].split(","):
    d, c = read(path("material", f"{p}.json")), read(path("results", f"cover-{arm}-{p}.json"))
    for f in d["facts"]:
        if c["facts"].get(f"{f['id']}/{f['n']}") != "yes":
            print("MISSED", f["kind"], f["date"], f["text"][:170])
    for x in read(path("results", f"noise-{arm}-{p}.json")):
        if set(x["labels"]) & {"wrong", "outdated", "double"}:
            print(x["label"], x["id"], x["text"][:200], "|", x["why"][:200])
    for m in stored(arm, p, live=False):
        if m["by"]:
            print("REPLACED", m["id"], m["text"][:120], "BY", m["by"])
