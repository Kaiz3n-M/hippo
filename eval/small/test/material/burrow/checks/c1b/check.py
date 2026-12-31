def line(name, f):
    try:
        ok = bool(f())
    except BaseException:
        ok = False
    print(name, "ok" if ok else "no")


def near(a, b):
    return not isinstance(a, bool) and abs(float(a) - float(b)) < 0.006


from datetime import date

from burrow.ropes import Rope

ON = date(2026, 9, 1)


def rope(ident, bought, measured=None, used=None, **more):
    return Rope(ident, bought, date(2022, 4, 1), date(2022, 6, 1), measured_length=measured, last_used=used, **more)


def lists(ropes):
    from burrow import ropes as m
    return m.offer_list(list(ropes), ON), m.store_list(list(ropes), ON)


def table(rows):
    out = {r["rope"]: float(r["length"]) for r in rows}
    assert len(out) == len(rows)
    return out


def works():
    ropes = [rope("A", 50, 48, date(2026, 1, 1)), rope("B", 30, 29, date(2026, 2, 1)),
             rope("C", 40, 39, shock_loaded=True),
             Rope("D", 40, date(2010, 1, 1), date(2010, 2, 1), measured_length=38)]
    return all(table(x) == {"A": 48, "B": 29} for x in lists(ropes))


def unmeasured():
    ropes = [rope("A", 50), rope("B", 47), rope("C", 30), rope("D", 40, 39)]
    return all(table(x) == {"A": 45, "B": 42, "C": 27, "D": 39} for x in lists(ropes))


def handlines():
    ropes = [rope("A", 10, 7), rope("B", 10, 7.9), rope("C", 10, 8), rope("D", 10, 9), rope("E", 25, 20), rope("F", 30, 5)]
    return all(set(table(x)) == {"C", "D", "E"} for x in lists(ropes))


def idle():
    ropes = [rope("A", 30, 30, date(2026, 6, 1)), rope("B", 50, 50, date(2025, 3, 1)),
             rope("C", 20, 20), rope("D", 40, 40, date(2026, 8, 20)), rope("E", 60, 60, date(2026, 1, 5))]
    return all([r["rope"] for r in x] == ["C", "B", "E", "A", "D"] for x in lists(ropes))


line("works", works)
line("1", unmeasured)
line("2", handlines)
line("3", idle)
