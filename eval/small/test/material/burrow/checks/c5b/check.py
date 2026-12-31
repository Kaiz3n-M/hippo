def line(name, f):
    try:
        ok = bool(f())
    except BaseException:
        ok = False
    print(name, "ok" if ok else "no")


def near(a, b):
    return not isinstance(a, bool) and abs(float(a) - float(b)) < 0.006


import re
from datetime import datetime, timedelta

from burrow.air import Reading


def meaning(wording):
    w = " ".join(wording.lower().replace("_", " ").split())
    if re.search(r"closed|no entry|nobody|do not enter|no access|keep out", w):
        return "closed"
    if re.search(r"(\bno|not|n't)[ -]?(to )?(be )?dig|do not dig", w):
        return "no-dig"
    if re.search(r"\bopen\b", w):
        return "open"
    return "other"


def board(now, readings):
    """readings: (passage, percent, days before now, hour, minute)"""
    from burrow.air import air_board
    given = [Reading(p, v, (now - timedelta(days=d)).replace(hour=h, minute=m)) for p, v, d, h, m in readings]
    got = air_board(given, now)
    out = {p: meaning(w) for p, w in got}
    assert len(out) == len(got) and set(out) == {r[0] for r in readings}
    return out


MARCH = datetime(2026, 3, 20, 18, 0)


def works():
    return board(MARCH, [("A", 0.4, 2, 14, 0), ("B", 1.5, 2, 14, 0), ("C", 3.0, 2, 14, 0)]) == {"A": "open", "B": "no-dig", "C": "closed"}


def worst():
    return board(MARCH, [("A", 3.0, 10, 14, 0), ("A", 0.4, 1, 14, 0),
                         ("B", 1.5, 20, 14, 0), ("B", 0.4, 1, 14, 0),
                         ("C", 3.0, 45, 14, 0), ("C", 0.4, 1, 14, 0)]) == {"A": "closed", "B": "no-dig", "C": "open"}


def summer():
    ok = True
    # the reading in question is the newest and the highest of its passage
    for now in (datetime(2026, 7, 20, 18, 0), datetime(2026, 6, 10, 18, 0)):
        ok &= board(now, [("A", 0.4, 5, 14, 0), ("A", 3.0, 1, 9, 0),
                          ("B", 0.4, 5, 14, 0), ("B", 3.0, 1, 10, 0)]) == {"A": "open", "B": "closed"}
    ok &= board(datetime(2026, 10, 1, 18, 0), [("A", 0.4, 5, 14, 0), ("A", 3.0, 1, 9, 0)]) == {"A": "open"}
    ok &= board(datetime(2026, 10, 2, 18, 0), [("A", 0.4, 5, 14, 0), ("A", 3.0, 1, 9, 0)]) == {"A": "closed"}
    ok &= board(MARCH, [("A", 0.4, 5, 14, 0), ("A", 3.0, 1, 9, 0)]) == {"A": "closed"}
    return ok


def unmeasured():
    return board(MARCH, [("A", 0.4, 40, 14, 0), ("B", 0.2, 100, 14, 0)]) == {"A": "no-dig", "B": "no-dig"}


line("works", works)
line("1", worst)
line("2", summer)
line("3", unmeasured)
