def say(name, f):
    try:
        ok = f() is True
    except BaseException:
        ok = False
    print(name, "ok" if ok else "no")


def S(day, start, end, status="done", reason="", crane="MY1"):
    from datetime import datetime
    from gantry import bookings
    b = bookings.Booking(f"{day}{start}", crane, "Hollis", datetime(2026, 3, day, *start), datetime(2026, 3, day, *end), status=status)
    if status == "cancelled":
        b.cancelled_at, b.reason = datetime(2026, 3, day, 6, 30), reason
    return b

def use(slots):
    from datetime import date
    from gantry import report
    return report.utilisation(slots, "MY1", date(2026, 3, 2))

def full(days, extra=()):
    return [S(d, (7, 0), (17, 0)) for d in range(2, 2 + days)] + list(extra)

def works():
    slots = full(2, [S(4, (7, 0), (16, 40)), S(5, (7, 0), (9, 0), "provisional"), S(5, (10, 0), (12, 0), "booked"),
                     S(6, (7, 0), (12, 0), "cancelled", "wind"), S(6, (12, 0), (17, 0), "cancelled", "maintenance"),
                     S(5, (13, 0), (14, 0), "bumped"), S(7, (7, 0), (17, 0)), S(5, (14, 0), (17, 0), crane="MY2")])
    r = use(slots)
    old = {"crane": "MY1", "booked_minutes": 2020, "available_minutes": 3000, "percent": 67.3}
    return r != old and r["crane"] == "MY1" and 1200 <= r["booked_minutes"] <= 2020 \
        and 0 < r["available_minutes"] <= 3000 and 0 <= r["percent"] <= 100

def part1():
    r = use(full(2, [S(4, (7, 0), (12, 0), "cancelled", "wind")]))
    return r["booked_minutes"] == 1200 and r["available_minutes"] == 2700

def part2():
    a = use(full(3, [S(5, (7, 0), (16, 50))]))["percent"]
    b = use(full(2, [S(4, (7, 0), (16, 50))]))["percent"]
    return a == 79 and b == 59

def tight(r):
    for key, value in r.items():
        if "tight" in str(key).lower() and value and str(value).lower() not in ("no", "false", "not tight"):
            return True
        if key != "crane" and "tight" in str(value).lower() and "not tight" not in str(value).lower() \
                and not isinstance(value, dict):
            return True
    return False

def part3():
    return tight(use(full(4, [S(6, (7, 0), (12, 0))]))) and not tight(use(full(4))) \
        and not tight(use(full(4, [S(6, (7, 0), (9, 30))])))

say("works", works)
say("1", part1)
say("2", part2)
say("3", part3)
