"""A store of an older release, opened by the new build and then by the old one again.

    python3 upgrade.py WORLDS.json --home DIR --old PATH --new PATH

For each language: the old release fills a store and answers every question (the index is written). A copy goes to the new build, whose answers must
be those it gives on a store it filled itself; the old release opens it again and must answer as before. Stdlib only.
"""
import argparse
import json
import os
import re
import shutil
import tempfile

import run


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("worlds")
    ap.add_argument("--home", required=True, type=os.path.abspath)
    ap.add_argument("--old", required=True, type=os.path.abspath)
    ap.add_argument("--new", required=True, type=os.path.abspath)
    ap.add_argument("--langs", default="en,zh,ja,ko,de,es,it,pt,fr,ru")
    a = ap.parse_args()
    W, tmp, log = json.load(open(a.worlds, encoding="utf-8")), tempfile.mkdtemp(prefix="hippo-up-"), []
    plain = lambda r: re.sub(r"\d{4}-\d\d-\d\d", "", r)  # noqa: E731
    bad = 0
    for lang in a.langs.split(","):
        facts = [x["t"] for f in W for x in W[f].get(lang, {"facts": []})["facts"]]
        asks = [x["q"] for f in W for x in W[f].get(lang, {"facts": []})["facts"]]

        def go(exe, db, fill=()):
            s = run.Server(exe, a.home, db, log)
            for t in fill:
                s.call("remember", text=t)
            s.call("recall", query="warm up")
            run.wait(db)
            s.call("recall", query="warm up again")
            r = [plain(s.call("recall", query=q)) for q in asks]
            s.close()
            return r

        old = go(a.old, f"{tmp}/o-{lang}.db", facts)
        own = go(a.new, f"{tmp}/n-{lang}.db", facts)
        up = go(a.new, f"{tmp}/o-{lang}.db")
        back = go(a.old, f"{tmp}/o-{lang}.db")
        d1, d2 = sum(x != y for x, y in zip(own, up)), sum(x != y for x, y in zip(old, back))
        bad += d1 + d2
        print(f"{lang}: {len(asks)} questions; upgraded against own store {d1} different; old release again against before {d2} different", flush=True)
    shutil.rmtree(tmp)
    print("different in all:", bad, "| non-zero exits or stderr:", sum(bool(x["exit"] or x["stderr"].strip()) for x in log))


if __name__ == "__main__":
    main()
