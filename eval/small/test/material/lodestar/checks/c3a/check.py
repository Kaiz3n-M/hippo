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

T = utc(2026, 3, 14, 23, 10)


def plan(before, after):
    """One target that crosses the meridian at T, window from T-before to T+after."""
    from lodestar import planner, sky
    s = planner.load_site("data/site.json")
    t = {"name": "X", "kind": "galaxy", "ra_h": sky.sidereal_hours(T, s["lon_deg"]),
         "dec_deg": 45.0, "exposure_s": 180, "minutes": before + after, "priority": 1}
    end = T + mins(after + 30)
    start = T - mins(before)
    r = planner.plan_night([t], s, start, end)
    assert isinstance(r, list)
    for b in r:
        assert b["target"] == "X" and start <= b["start"] < b["end"] <= end
    assert all(a["end"] <= b["start"] for a, b in zip(r, r[1:]))
    return r


def near(a, b):
    return abs((a - b).total_seconds()) <= 30


def works():
    r = plan(45, 55)
    crossing = [b for b in r if b["start"] < T < b["end"]]
    return bool(r) and all(str(b.get("note") or "").strip() for b in crossing)


def pieces():
    r = plan(45, 55)
    return [b for b in r if b["start"] < T], [b for b in r if b["start"] >= T]


def one():
    a, _ = pieces()
    return len(a) == 1 and near(a[0]["end"], T - mins(6))


def two():
    _, b = pieces()
    return len(b) == 1 and near(b[0]["start"], T + mins(8))


def three():
    a, b = pieces()
    return len(a) == 1 and len(b) == 1 and near(b[0]["end"], T + mins(55))


def four():
    def long_enough(r):
        return all(x["end"] - x["start"] >= mins(20) for x in r)
    head, tail, kept = plan(18, 72), plan(60, 18), plan(32, 60)
    return long_enough(head) and any(x["end"] - x["start"] >= mins(55) for x in head) \
        and long_enough(tail) and any(x["end"] - x["start"] >= mins(40) for x in tail) \
        and any(x["start"] < T and mins(20) <= x["end"] - x["start"] <= mins(32) and x["end"] <= T for x in kept)


line("works", works)
line("1", one)
line("2", two)
line("3", three)
line("4", four)
