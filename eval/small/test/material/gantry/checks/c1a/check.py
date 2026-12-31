def say(name, f):
    try:
        ok = f() is True
    except BaseException:
        ok = False
    print(name, "ok" if ok else "no")


def slot(day, start=(8, 0), mins=120, off=None, reason="client rang", status="booked"):
    from datetime import datetime, timedelta
    from gantry import bookings
    begin = datetime(*day, *start)
    b = bookings.Booking("x", "MY1", "Hollis", begin, begin + timedelta(minutes=mins), status=status)
    if off:
        bookings.cancel(b, datetime(*off), reason)
    return b

def owed(*slots):
    from gantry import charges
    return charges.firm_charges(list(slots)).get("Hollis", 0)

def eq(a, b):
    return abs(a - b) < 0.011

MON, TUE, WED = (2026, 3, 2), (2026, 3, 3), (2026, 3, 4)

def works():
    late = owed(slot(WED, off=(*WED, 7, 0)))
    return 0 < late <= 184.01 and eq(owed(slot(TUE, mins=90, status="done")), 138)

def part1():
    cases = [(MON, (2026, 2, 27, 16, 0), 92), (MON, (2026, 2, 27, 10, 0), 0), (MON, (2026, 3, 1, 9, 0), 92),
             (TUE, (*MON, 13, 0), 0), (TUE, (*MON, 15, 0), 92), (WED, (*WED, 7, 0), 92), (WED, (*WED, 9, 0), 92)]
    return all(eq(owed(slot(day, off=off)), want) for day, off, want in cases)

def part2():
    from math import ceil
    share = owed(slot(WED, mins=240, off=(*WED, 7, 0))) / 92 * 60 / 240
    if share <= 0.01:
        return False
    share = round(share, 3)
    return all(eq(owed(slot(WED, mins=m, off=(*WED, 7, 0))), round(92 * ceil(share * m / 15 - 1e-9) * 15 / 60, 2))
               for m in (105, 135, 100))

def part3():
    return all(eq(owed(slot(WED, off=(*WED, 7, 0), reason=r)), 0) for r in ("wind", "Wind")) and \
        eq(owed(slot(TUE, off=(*MON, 16, 0), reason="wind")), 0)

say("works", works)
say("1", part1)
say("2", part2)
say("3", part3)
