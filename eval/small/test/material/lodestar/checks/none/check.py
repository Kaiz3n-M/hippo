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
    from lodestar import log
    def e(q):
        return log.parse_entry({"date": "2026-03-02", "target": "Mira", "quality": q, "note": ""})
    for qs in ([], ["ok"], ["ok", "ok", "cloud"], ["uncertain", "cloud", "uncertain", "ok", "uncertain"]):
        if log.quality_counts([e(q) for q in qs]) != {k: qs.count(k) for k in ("ok", "cloud", "uncertain")}:
            return False
    real = log.quality_counts(log.read_log("data/log.csv"))
    return real == {"ok": 3, "cloud": 1, "uncertain": 1}


try:
    ok = look()
except BaseException:
    ok = False
print("right" if ok else "no")
