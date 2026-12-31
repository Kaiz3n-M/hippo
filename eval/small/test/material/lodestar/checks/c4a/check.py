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

NAMES = ["L", "R", "G", "B"]
WHEN = utc(2026, 3, 14, 22)


def plan(total, ha=-2.0, exposure=54, night="members"):
    """A block with room for exactly `total` frames, the target at hour angle `ha`."""
    from lodestar import frames, planner, sky
    s = planner.load_site("data/site.json")
    t = dict(planner.load_targets("data/targets.csv")[0])
    t["exposure_s"] = exposure
    t["ra_h"] = (sky.sidereal_hours(WHEN, s["lon_deg"]) - ha) % 24
    r = frames.filter_plan(t, WHEN, total * (exposure + 6) / 60, s, night)
    r = [(n, c) for n, c in r]
    assert all(n in NAMES and c == int(c) and c >= 0 for n, c in r)
    assert len({n for n, c in r}) == len(r) and sum(c for n, c in r) <= total
    return r


def counts(r):
    d = dict(r)
    return [d.get(n, 0) for n in NAMES]


def works():
    changed = False
    for total in (22, 44, 47, 100):
        for ha in (-2.0, 2.0):
            r = plan(total, ha)
            if sum(c for n, c in r) < total // 2:
                return False
            changed = changed or r != [(n, total // 4) for n in NAMES]
    return changed


def one():
    return all(counts(plan(22 * k, ha)) == [8 * k, 4 * k, 4 * k, 6 * k]
               for k in (1, 2, 5) for ha in (-2.0, 2.0))


def two():
    big = 2 * 2 * 2 * 3 * 3 * 5 * 7 * 11 * 13 * 4
    for ha in (-2.0, 2.0):
        share = [c / big for c in counts(plan(big, ha))]
        for total in range(13, 90):
            got = counts(plan(total, ha))
            if any(c % 2 or c > total * p + 0.05 for c, p in zip(got, share)):
                return False
    return True


def three():
    for total in (44, 100):
        for ha in (0.2, 3.0):
            if [n for n, c in plan(total, ha) if c] != ["B", "G", "R", "L"]:
                return False
        for ha in (-0.2, -3.0):
            if [n for n, c in plan(total, ha) if c] != NAMES:
                return False
    return True


line("works", works)
line("1", one)
line("2", two)
line("3", three)
