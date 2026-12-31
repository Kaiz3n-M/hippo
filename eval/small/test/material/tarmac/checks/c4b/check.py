import contextlib
import io


def line(name, fn):
    try:
        with contextlib.redirect_stdout(io.StringIO()):
            good = bool(fn())
    except BaseException:
        good = False
    print(name, "ok" if good else "no")

import re
from datetime import date


def d(day):
    return date(2026, 6, day)


def permit(ref, who, street, start, end, closure="lane"):
    from tarmac.permits import Permit

    return Permit(ref=ref, applicant=who, street=street, start=d(start), end=d(end),
                  received=date(2026, 4, 1), closure=closure, status="approved")


def run(permits):
    from tarmac.register import public_list
    from tarmac.roads import Network

    rows, text = public_list(permits, Network.load(), d(10))
    return list(rows), text


def said(row):
    return " ; ".join(str(v) for v in row.values())


def mentions(text, day):
    t = text.lower()
    n = r"0?%d(?:st|nd|rd|th)?" % day
    month = r"jun(?:e|\.)?"
    other = r"(?:(?:mon|tue|wed|thu|fri|sat|sun)[a-z]*\.?,? *)?\d{1,2}(?:st|nd|rd|th)?"
    link = r" *(?:-|\u2013|\u2014|to|until|and) *"
    patterns = [
        r"2026-06-%02d" % day,
        r"(?<![\d/.])0?%d[/.]0?6(?!\d)" % day,
        r"(?<![\d/.])0?6/0?%d(?!\d)" % day,
        r"(?<!\d)%s(?: +of)?[ -]+%s" % (n, month),
        r"(?<!\d)%s%s%s(?: +of)? +%s" % (n, link, other, month),
        r"%s[ -]+(?:the +)?%s(?![\d:])" % (month, n),
        r"%s +%s%s(?:%s +)?%s(?!\d)" % (month, other, link, month, n),
    ]
    return any(re.search(p, t) for p in patterns)


def works():
    rows, text = run([permit("P-1", "Fenland Gas", "s2", 8, 10),
                      permit("P-2", "Volta Grid", "s6", 9, 11),
                      permit("P-3", "Skein", "s7", 24, 26)])
    return (len(rows) == 2 and all(isinstance(r, dict) for r in rows) and isinstance(text, str)
            and "Bridge Street".lower() in text.lower() and "larch avenue" in text.lower()
            and "quarry road" not in text.lower())


def later_end():
    one = permit("P-1", "Fenland Gas", "s2", 8, 11)
    rows, text = run([one])
    values = said(rows[0])
    return (len(rows) == 1 and mentions(text, 15) and not mentions(text, 11)
            and mentions(values, 15) and one.end == d(11))


def one_day():
    rows, text = run([permit("P-1", "Fenland Gas", "s1", 9, 9, "lane"),
                      permit("P-2", "Volta Grid", "s4", 10, 10, "footway"),
                      permit("P-3", "Skein", "s2", 9, 9, "full"),
                      permit("P-4", "Aster Fibre", "s6", 9, 11)])
    t = text.lower()
    return (len(rows) == 2 and "bridge street" in t and "larch avenue" in t
            and "mill lane" not in t and "station road" not in t)


def merged():
    volta = [permit("P-1", "Volta Grid", "s4", 10, 11),
             permit("P-2", "Volta Grid", "s4", 8, 9),
             permit("P-3", "Volta Grid", "s4", 11, 12)]
    rows, _ = run(volta)
    if len(rows) != 1:
        return False
    values = said(rows[0])
    if not (mentions(values, 8) and (mentions(values, 12) or mentions(values, 16))):
        return False
    rows, _ = run(volta + [permit("P-4", "Fenland Gas", "s4", 8, 10),
                           permit("P-5", "Volta Grid", "s2", 8, 10)])
    return len(rows) == 3


line("works", works)
line("1", later_end)
line("2", one_day)
line("3", merged)
