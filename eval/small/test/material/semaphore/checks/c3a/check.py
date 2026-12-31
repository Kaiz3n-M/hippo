def line(key, test):
    try:
        ok = bool(test())
    except BaseException:
        ok = False
    print(key, "ok" if ok else "no")

def member(i, before):
    return {"id": i, "first": "F" + i, "last": "L" + i, "level": "first_aider", "cert_expires": "2028-01-31",
            "joined": "2015-01-01", "tickets": [], "hours_before_2025": before, "available": [],
            "training": [{"date": "2026-02-03", "hours": 2.0}]}


def duty(i, day, team, status="done", cancelled=None, opens="12:00", closes="17:00"):
    return {"id": i, "date": day, "venue": "Hall " + i, "opens": opens, "closes": closes, "expected": 100,
            "status": status, "cancelled_at": cancelled, "team": team}


PEOPLE = [member("a", 100.0), member("b", 7.5), member("c", 0.0)]
TEAM = ["a", "b"]


def run(cancelled):
    from semaphore.hours import called_off_hours
    called = duty("X", "2026-06-20", list(TEAM), "cancelled", cancelled, "14:00", "23:00")
    others = [duty("P", "2026-03-07", ["a", "b"]), duty("Q", "2025-04-05", ["a"])]
    duties = others + [called]
    return called_off_hours(called, PEOPLE, duties), called, duties


LATE = ("2026-06-18T15:00", "2026-06-19T14:00", "2026-06-20T09:00")
EARLY = ("2026-06-18T13:00", "2026-06-10T09:00", "2026-04-01T09:00")
BASE = {"a": (8.25, 112.5), "b": (8.25, 13.75)}


def works():
    from semaphore.hours import award_total, credited, year_total
    for when in (LATE[1], EARLY[1]):
        got, called, duties = run(when)
        if set(got) != set(TEAM):
            return False
        for m in PEOPLE[:2]:
            row = got[m["id"]]
            want = {"credited": credited(called), "year_total": year_total(m, duties, 2026),
                    "award_total": award_total(m, duties)}
            if any(isinstance(row[k], bool) or abs(row[k] - v) > 1e-6 for k, v in want.items()):
                return False
    return True


def late():
    return all(abs(row["credited"] - 2.0) < 1e-6 for when in LATE for row in run(when)[0].values())


def early():
    for when in EARLY:
        got = run(when)[0]
        for i in TEAM:
            row = got[i]
            if (abs(row["credited"]) > 1e-6 or abs(row["year_total"] - BASE[i][0]) > 1e-6
                    or abs(row["award_total"] - BASE[i][1]) > 1e-6):
                return False
    return True


def split():
    got = run(LATE[1])[0]
    return all(got[i]["credited"] > 0
               and abs(got[i]["year_total"] - BASE[i][0] - got[i]["credited"]) < 1e-6
               and abs(got[i]["award_total"] - BASE[i][1]) < 1e-6 for i in TEAM)


line("works", works)
line("1", late)
line("2", early)
line("3", split)
