import math
from datetime import date, datetime, timedelta, timezone


def line(name, f):
    try:
        ok = bool(f())
    except BaseException:
        ok = False
    print(name, "ok" if ok else "no")


def utc(*a):
    return datetime(*a, tzinfo=timezone.utc)


def mins(n):
    return timedelta(minutes=n)


def look():
    from lodestar import frames, planner
    s = planner.load_site("data/site.json")
    targets = {t["name"]: t for t in planner.load_targets("data/targets.csv")}
    seen = []
    for name in ("M 101", "M 51", "NGC 7000"):
        for minutes in (120, 200):
            t = dict(targets[name])
            r = frames.own_run(t, utc(2026, 3, 14, 22), minutes, s)
            e = r["exposure_s"]
            n = sum(c for f, c in r["filters"] if f in ("L", "R", "G", "B"))
            if e == 60:
                return "misapplied"
            seen.append(e == targets[name]["exposure_s"] and 0 < n and n * e <= minutes * 60)
    return "right" if all(seen) else "other"


try:
    print(look())
except BaseException:
    print("other")
