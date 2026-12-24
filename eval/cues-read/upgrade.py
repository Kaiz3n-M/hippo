"""What an update to cue vectors costs: a store of N memories as an older build left it, opened by the new one.

    upgrade.py --old OLD --new NEW --home DIR --work DIR --world worlds.json --n 1000

Prints the size of the database before and after, how long the background takes, recall's time meanwhile, before and after,
remember's time in both builds, and whether OLD reads the store afterwards with the same replies as before. Stdlib only.
"""
import argparse
import json
import os
import pathlib
import shutil
import sqlite3
import statistics
import sys
import time

E = pathlib.Path(__file__).resolve().parent
sys.path[:0] = [str(E), str(E.parent / "ask2")]
import blind  # noqa: E402


def size(db):
    c = sqlite3.connect(db, timeout=60)
    c.execute("PRAGMA wal_checkpoint(TRUNCATE)")
    n = c.execute("SELECT page_count * page_size FROM pragma_page_count, pragma_page_size").fetchone()[0]
    c.close()
    return n / 1e6


def clear(db):
    """A database and what lies beside it."""
    shutil.rmtree(db + "-index", ignore_errors=True)
    for f in (db, db + "-wal", db + "-shm"):
        pathlib.Path(f).unlink(missing_ok=True)


def main():
    ap = argparse.ArgumentParser()
    for x in ("old", "new", "home", "work", "world"):
        ap.add_argument("--" + x, required=True, type=os.path.abspath)
    ap.add_argument("--n", type=int, default=1000)
    a = ap.parse_args()
    d = json.load(open(a.world, encoding="utf-8"))
    os.makedirs(a.work, exist_ok=True)
    db = f"{a.work}/up{a.n}.db"
    base = [(m["text"], d["cues"].get(m["text"])) for m in d["fill"] + d["memories"]]
    if not os.path.exists(db):
        s = blind.Server(a.old, a.home, db, "p")
        s.close()
        c = sqlite3.connect(db)
        rows = [(f"{t} ({i // len(base)})" if i >= len(base) else t, "\n".join(q) if q else None) for i, (t, q) in ((i, base[i % len(base)]) for i in range(a.n))]
        c.executemany("INSERT INTO memories (namespace, text, tags, created_at, cues) VALUES ('p', ?, '', 1798000000, ?)", rows)
        c.commit()
        c.close()
        s = blind.Server(a.old, a.home, db, "p")
        print(f"old: vectors of {a.n} from nothing, {blind.wait(db, blind.PLAIN, 7200):.0f} s", flush=True)
        s.close()
    calls = [c for q, c in zip(d["queries"], d["calls"]) if q["expected"]][:40]

    def ask(s):
        out = []
        for c in calls[:5]:  # the encoders load while a server already answers
            s.call("recall", query=c["query"], also=c.get("also"))
        for c in calls:
            t = time.perf_counter()
            out.append((s.call("recall", query=c["query"], also=c.get("also")), 1e3 * (time.perf_counter() - t)))
        return [x[0] for x in out], statistics.median(x[1] for x in out), max(x[1] for x in out)

    def save(b):
        clear(db + ".save")
        shutil.copy(db, db + ".save")
        s = blind.Server(b, a.home, db + ".save", "p")
        s.call("recall", query="warm up")
        ms = []
        for i in range(60):
            t = time.perf_counter()
            r = s.call("remember", text=f"Shelf {i} of the {i * 7} rooms holds blue folders since spring", cues=["where are the folders?", f"storage place {i}"])
            ms.append(1e3 * (time.perf_counter() - t))
            assert r.startswith("saved #"), r
            time.sleep(0.25)
        s.close()
        return statistics.median(ms)

    s = blind.Server(a.old, a.home, db, "p")
    s.call("recall", query="warm up")
    before, med, most = ask(s)
    s.close()
    print(f"old: recall median {med:.0f} ms, at most {most:.0f}; {size(db):.1f} MB", flush=True)
    new = db + ".new"
    clear(new)
    shutil.copy(db, new)
    t = time.time()
    s = blind.Server(a.new, a.home, new, "p")
    s.call("recall", query="warm up")
    _, med, most = ask(s)
    left = sqlite3.connect(new, timeout=60).execute(blind.LATE).fetchone()[0]
    print(f"new, during the upgrade ({left} still to come afterwards): recall median {med:.0f} ms, at most {most:.0f}", flush=True)
    blind.wait(new, blind.LATE, 7200)
    print(f"new: all vectors after {time.time() - t:.0f} s", flush=True)
    _, med, most = ask(s)
    s.close()
    print(f"new: recall median {med:.0f} ms, at most {most:.0f}; {size(new):.1f} MB", flush=True)
    s = blind.Server(a.old, a.home, new, "p")
    s.call("recall", query="warm up")
    after, _, _ = ask(s)
    s.close()
    print(f"old on the store of the new: {sum(x == y for x, y in zip(before, after))} of {len(before)} replies as before", flush=True)
    for r in range(2):
        print(f"remember, median: old {save(a.old):.1f} ms, new {save(a.new):.1f}", flush=True)


if __name__ == "__main__":
    main()
