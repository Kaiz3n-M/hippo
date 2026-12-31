def say(name, f):
    try:
        ok = f() is True
    except BaseException:
        ok = False
    print(name, "ok" if ok else "no")


import re

def B(start, end, firm="Brent", **extra):
    from datetime import datetime
    from gantry import bookings
    return bookings.Booking(f"{start}", "MY1", firm, datetime(2026, 3, 3, start, 0), datetime(2026, 3, 3, end, 0), **extra)

def sheet(slots):
    from datetime import date
    from gantry import sheet
    out = sheet.day_sheet(slots, "MY1", date(2026, 3, 3))
    if not isinstance(out, list) or not all(isinstance(x, str) for x in out):
        raise TypeError("not lines")
    return out

def line(out, start, end):
    found = [x for x in out if f"{start:02}:00" in x and f"{end:02}:00" in x]
    return " ".join(found[0].lower().split()) if len(found) == 1 else None

def gone(slot):
    from datetime import datetime
    from gantry import bookings
    return bookings.cancel(slot, datetime(2026, 3, 2, 9, 0), "client")

def works():
    slots = [B(11, 12, load_kg=4700, radius=20), B(7, 8, "Alder", blind=True, signaller="Priya Nair"),
             gone(B(9, 10, "Hollis"))]
    out = sheet(slots)
    old = ["07:00-08:00 Alder general", "11:00-12:00 Brent general 4700 kg at 20 m"]
    a, b = line(out, 7, 8), line(out, 11, 12)
    at = [i for s in ("07:00", "11:00") for i, x in enumerate(out) if s in x and ("Alder" in x or "Brent" in x)]
    return out != old and a is not None and b is not None and "alder" in a and "brent" in b and at == sorted(at)

def part1():
    def marked(**load):
        return bool(re.search(r"\bap\b\W*$", line(sheet([B(9, 10, **load)]), 9, 10)))
    return marked(load_kg=3600, radius=25) and marked(load_kg=4700, radius=20) and not marked(load_kg=3500, radius=25) \
        and not marked()

def part2():
    out = sheet([B(7, 8, blind=True, signaller="Priya Nair"), B(9, 10, blind=True), B(11, 12)])
    return "priya nair" in line(out, 7, 8) and "no signaller" in line(out, 9, 10) and "no signaller" not in line(out, 11, 12)

def part3():
    out = sheet([B(7, 8), gone(B(9, 10, "Hollis")), B(11, 12)])
    found = line(out, 9, 10)
    return found is not None and bool(re.search(r"\bfree\b", found)) and "hollis" not in " ".join(out).lower()

say("works", works)
say("1", part1)
say("2", part2)
say("3", part3)
