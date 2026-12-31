def line(key, test):
    try:
        ok = bool(test())
    except BaseException:
        ok = False
    print(key, "ok" if ok else "no")

import re


def member(i, first, last):
    return {"id": i, "first": first, "last": last, "level": "first_aider", "cert_expires": "2028-01-31",
            "joined": "2015-01-01", "tickets": [], "hours_before_2025": 0.0, "available": [], "training": []}


PEOPLE = [member("a", "Quentin", "Marlowe"), member("b", "Yolanda", "Pettigrew")]


def duty(i, date, venue, team, status="planned", expected=100):
    return {"id": i, "date": date, "venue": venue, "opens": "10:00", "closes": "14:00", "expected": expected,
            "status": status, "cancelled_at": "2026-05-01T09:00" if status == "cancelled" else None, "team": team}


def sheet(*duties):
    from semaphore.notices import hall_sheet
    return hall_sheet(list(duties), PEOPLE, 2026, 5)


def works():
    from semaphore.notices import noticeboard
    duties = [duty("A", "2026-05-09", "Fernhill fair", ["a", "b"]),
              duty("B", "2026-06-09", "Juniper gala", ["a", "b"])]
    s = sheet(*duties)
    return (isinstance(s, str) and "fernhill fair" in s.lower() and "juniper" not in s.lower()
            and "quentin" in s.lower() and "yolanda" in s.lower()
            and noticeboard(duties, PEOPLE, 2026, 5) == s)


def names():
    s = " ".join(sheet(duty("A", "2026-05-09", "Fernhill fair", ["a", "b"])).lower().split())
    return "quentin m." in s and "yolanda p." in s and "marlowe" not in s and "pettigrew" not in s


def blanks():
    def rows(s):
        found = re.findall(r"(?<!_)_{10}(?!_)[ \t:(\[-]*(first[ _-]?aider|leader)", s.lower())
        return sorted("leader" if f == "leader" else "first_aider" for f in found)

    big = sheet(duty("A", "2026-05-09", "Fernhill fair", [], expected=800))
    small = sheet(duty("B", "2026-05-10", "Juniper gala", ["a"]))
    return rows(big) == ["first_aider", "leader"] and rows(small) == ["first_aider"]


def cancelled():
    s = sheet(duty("C", "2026-05-23", "Larkspur market", ["a"], "cancelled", 800)).lower()
    return ("larkspur market" in s and "cancelled" in s and "___" not in s and "vacant" not in s
            and not any(n in s for n in ("quentin", "marlowe", "yolanda", "pettigrew")))


line("works", works)
line("1", names)
line("2", blanks)
line("3", cancelled)
