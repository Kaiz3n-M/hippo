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


def site():
    from lodestar import planner
    return planner.load_site("data/site.json")


def target(alt, az, when, minutes=60):
    """A target standing at this altitude and azimuth at `when`."""
    from lodestar import sky
    s = site()
    lat, a, z = map(math.radians, (s["lat_deg"], alt, az))
    dec = math.asin(math.sin(a) * math.sin(lat) + math.cos(a) * math.cos(lat) * math.cos(z))
    ha = math.atan2(-math.sin(z) * math.cos(a), math.sin(a) * math.cos(lat) - math.cos(a) * math.sin(lat) * math.cos(z))
    ra = (sky.sidereal_hours(when, s["lon_deg"]) - math.degrees(ha) / 15) % 24
    return {"name": "T", "kind": "galaxy", "ra_h": ra, "dec_deg": math.degrees(dec),
            "exposure_s": 60, "minutes": minutes, "priority": 1}


def up(alt, az, when):
    from lodestar import planner
    r = planner.is_up(target(alt, az, when), when, site())
    if r is not True and r is not False:
        r = {0: False, 1: True}[r]
    return r


SUMMER = [utc(2026, 6, 15, 22), utc(2026, 4, 15, 22), utc(2026, 10, 15, 22)]
WINTER = [utc(2026, 11, 15, 22), utc(2027, 1, 15, 22), utc(2026, 3, 15, 22),
          utc(2026, 4, 1, 0, 30), utc(2026, 11, 1, 22)]


def works():
    from lodestar import planner
    w = SUMMER[0]
    azs = range(0, 360, 5)
    low = [up(26, z, w) for z in azs]
    if not (any(low) and not all(low)):
        return False
    if not all(up(70, z, w) for z in azs) or any(up(20, z, w) for z in azs):
        return False
    return len(planner.plan_night(planner.load_targets("data/targets.csv"), site(),
                                  utc(2026, 3, 14, 20), utc(2026, 3, 15, 1))) > 0


def one():
    for w in SUMMER:
        for z in (60.3, 95, 129.7):
            if up(37.4, z, w) or not up(38.6, z, w):
                return False
        for z in (58, 132, 200, 300, 20):
            if not up(27, z, w):
                return False
    return True


def two():
    return all(up(31.6, 95, w) and not up(30.4, 95, w) for w in WINTER[:3]) \
        and up(33, 95, WINTER[3]) and up(33, 95, WINTER[4]) \
        and not up(33, 95, utc(2026, 11, 1, 0, 30)) and not up(33, 95, utc(2026, 4, 1, 22))


def three():
    from lodestar import planner
    s = site()
    found = {"first": [], "last": []}
    for day in (utc(2026, 6, 15, 22), utc(2026, 12, 15, 20)):
        for az in range(0, 360, 4):
            for alt in range(26, 46, 2):
                for kind in found:
                    if len(found[kind]) >= 4:
                        continue
                    t = target(alt, az, day if kind == "first" else day + mins(90), 90)
                    f = lambda n: planner.is_up(t, day + mins(n), s)
                    if not f(45):
                        continue
                    if kind == "first" and not f(0) and not f(1) and f(89) and f(90):
                        found[kind].append((t, day))
                    if kind == "last" and not f(89) and not f(90) and f(0) and f(1):
                        found[kind].append((t, day))
    if not found["first"] and not found["last"]:
        return False
    # A target that is clear throughout is still planned.
    t = target(65, 180, utc(2026, 6, 15, 22, 45), 90)
    if not planner.plan_night([t], s, utc(2026, 6, 15, 22), utc(2026, 6, 15, 23, 30)):
        return False
    return all(not planner.plan_night([t], s, day, day + mins(90))
               for kind in found for t, day in found[kind])


line("works", works)
line("1", one)
line("2", two)
line("3", three)
