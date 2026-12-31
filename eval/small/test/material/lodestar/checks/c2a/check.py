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

EVENING = date(2026, 6, 20)


def due(*logged):
    """`logged`: (star, nights before the evening, quality)."""
    from lodestar import log, planner
    entries = [log.parse_entry({"date": (EVENING - timedelta(days=n)).isoformat(), "target": s,
                                "quality": q, "note": ""}) for s, n, q in logged]
    entries.sort(key=lambda e: e["date"])
    names = planner.due_variables(planner.load_targets("data/targets.csv"), entries, EVENING)
    assert all(isinstance(x, str) for x in names)
    return list(names)


def works():
    r = due(("Mira", 1, "ok"), ("R Leo", 60, "ok"), ("Z UMa", 0, "ok"))
    return "Mira" not in r and "R Leo" in r and "Z UMa" not in r and "M 51" not in r


def one():
    return all(s not in due((s, 4, "ok")) and s in due((s, 5, "ok")) for s in ("Mira", "chi Cyg"))


def two():
    return all(s in due((s, 40, "ok"), (s, 1, "cloud")) and s in due((s, 1, "cloud"))
               for s in ("Mira", "chi Cyg"))


def three():
    return all(s not in due((s, 1, "uncertain")) and s in due((s, 2, "uncertain"))
               and s in due((s, 30, "ok"), (s, 2, "uncertain")) for s in ("Mira", "chi Cyg"))


def four():
    for old in (("R Leo", "Z UMa", "chi Cyg"), ("Mira", "R CrB")):
        r = due(*[(s, 40, "ok") for s in old])
        if len(r) != 5 or set(r[:len(old)]) != set(old):
            return False
    return True


line("works", works)
line("1", one)
line("2", two)
line("3", three)
line("4", four)
