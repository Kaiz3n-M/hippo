"""What an arm got wrong, to read.   look.py ARM PROJECTS"""
import json
import sys
from collections import Counter

from run import path, read, stored

arm = sys.argv[1]
for p in sys.argv[2].split(","):
    s = read(path("stores", f"{arm}-{p}", "proto.json"))
    if s:
        print(p, "raw keys", Counter(tuple(sorted(m["raw"])) for m in s["live"]).most_common(3), "by day", dict(Counter(m["day"] for m in s["live"])))
        for r in s["refused"]:
            print("  REFUSED", r[0], json.dumps(r[2], ensure_ascii=False)[:260])
        for m in s["gone"]:
            print("  REPLACED", m["text"][:110], "=>", next((x["text"] for x in s["live"] + s["gone"] if x["id"] == m["by"]), "?")[:200])
    d, c = read(path("material", f"{p}.json")), read(path("results", f"cover-{arm}-{p}.json"))
    print("  TRAPS", {k: v for k, v in c["traps"].items() if v[0] == "yes"})
    for f in d["facts"]:
        if c["facts"].get(f"{f['id']}/{f['n']}") != "yes":
            print("  MISSED", f["kind"], f["date"], f["text"][:170])
    for x in read(path("results", f"noise-{arm}-{p}.json")):
        if x["label"] in ("wrong", "outdated", "double"):
            print("  ", x["label"].upper(), x["text"][:190], "|", x["why"][:190])
    print("  NEEDLESS", *[x["text"][:120] for x in read(path("results", f"noise-{arm}-{p}.json")) if x["label"] == "needless"][:14], sep="\n     ")
