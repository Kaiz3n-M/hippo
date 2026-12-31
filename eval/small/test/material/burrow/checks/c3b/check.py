def line(name, f):
    try:
        ok = bool(f())
    except BaseException:
        ok = False
    print(name, "ok" if ok else "no")


def near(a, b):
    return not isinstance(a, bool) and abs(float(a) - float(b)) < 0.006


from datetime import date

from burrow.survey import Leg


def leg(a, b, tape, clino=0, day=date(2026, 7, 4), splay=False):
    return Leg(a, b, tape, 90, clino, day, splay=splay)


def length(legs):
    from burrow.survey import report_length
    return report_length(legs, 2026)


def works():
    return near(length([leg("GH.1", "GH.2", 12.5), leg("GH.2", "GH.3", 17.5),
                        leg("GH.2", "GH.2a", 4.0, splay=True),
                        leg("SP.1", "SP.2", 100, day=date(2025, 7, 4))]), 30)


def plan():
    return near(length([leg("GH.1", "GH.2", 40, 60), leg("GH.2", "GH.3", 40, -60), leg("GH.3", "GH.4", 10)]), 50)


def oldest():
    return near(length([leg("GH.2", "GH.1", 30, day=date(2026, 3, 1)), leg("GH.1", "GH.2", 20, day=date(2026, 2, 1)),
                        leg("GH.3", "GH.4", 15, day=date(2026, 5, 1)), leg("GH.3", "GH.4", 10, day=date(2026, 4, 1))]), 30)


def down():
    return near(length([leg("GH.1", "GH.2", 18.7), leg("GH.2", "GH.3", 21.2)]), 35)


line("works", works)
line("1", plan)
line("2", oldest)
line("3", down)
