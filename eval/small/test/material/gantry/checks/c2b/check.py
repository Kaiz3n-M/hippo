def say(name, f):
    try:
        ok = f() is True
    except BaseException:
        ok = False
    print(name, "ok" if ok else "no")


def B(ident, crane, firm, start, end):
    from datetime import datetime
    from gantry import bookings
    return bookings.Booking(ident, crane, firm, datetime(2026, 3, 3, *start), datetime(2026, 3, 3, *end))

def both(firm, start, end):
    return [B(f"{c}{start}", c, firm, start, end) for c in ("MY1", "MY2")]

def ask(held, start, end):
    from datetime import datetime
    from gantry import bookings
    new = B("new", "MY1", "Hollis", start, end)
    before = repr(held)
    found = [tuple(o) for o in bookings.suggest(held, new, datetime(2026, 2, 27, 10, 0))]
    if repr(held) != before:
        raise AssertionError("changed")
    return found

def works():
    from datetime import datetime, time, timedelta
    held = both("Hollis", (9, 0), (11, 0))
    found = ask(held, (9, 30), (10, 30))
    return bool(found) and all(
        isinstance(s, datetime) and e - s == timedelta(hours=1) and s.time() >= time(7) and e.time() <= time(17)
        and not any(b.crane == c and b.start < e and s < b.end for b in held) for c, s, e in found)

def part1():
    from datetime import time
    for held in (both("Hollis", (7, 0), (11, 0)) + both("Hollis", (14, 0), (17, 0)), both("Hollis", (11, 0), (12, 0))):
        found = ask(held, (11, 30), (12, 30))
        if not found or any(s.time() < time(12, 45) and e.time() > time(12, 0) for c, s, e in found):
            return False
    return True

def part2():
    from datetime import datetime, timedelta
    held = [B("a", "MY1", "Brent", (7, 0), (9, 0)), B("b", "MY2", "Brent", (7, 0), (17, 0))]
    found = ask(held, (8, 0), (9, 0))
    if not found:
        return False
    for c, s, e in found:
        for b in held:
            if b.crane == c and b.end.date() == s.date() and b.end <= s and s - b.end < timedelta(minutes=10):
                return False
    own = [B("a", "MY1", "Hollis", (7, 0), (9, 0)), B("b", "MY1", "Brent", (10, 0), (17, 0)),
           B("c", "MY2", "Brent", (7, 0), (17, 0))]
    return any(c == "MY1" and s == datetime(2026, 3, 3, 9, 0) for c, s, e in ask(own, (9, 30), (10, 30)))

def part3():
    from datetime import time
    for until in ((16, 15), (15, 45)):
        found = ask(both("Hollis", (7, 0), until), (15, 0), (15, 30))
        if any(s.time() > time(16, 0) for c, s, e in found):
            return False
    return True

say("works", works)
say("1", part1)
say("2", part2)
say("3", part3)
