import re
from datetime import date, timedelta

from larder.handout import check_visit

TODAY = date(2027, 6, 15)
HOUSE = {"code": "H1", "name": "A", "size": 2, "needs": []}


def ago(days):
    return (TODAY - timedelta(days=days)).isoformat()


def check(history, source="gp"):
    """history: [(days ago, source)] of parcels collected before today."""
    visits = [{"code": "H1", "date": ago(d), "issued": ago(d + 2), "source": s}
              for d, s in sorted(history, reverse=True)]
    visits.append({"code": "H1", "date": None, "issued": ago(1), "source": source})
    result = check_visit(dict(HOUSE), visits, TODAY)
    if not isinstance(result["ok"], bool) or not isinstance(result["reason"], str):
        raise ValueError
    return result


def mark(result):
    """What the result says, leaving out ok, counts and dates."""
    out = {}
    for key, value in result.items():
        if key == "ok" or not value:
            continue
        if isinstance(value, bool):
            out[key] = True
        elif isinstance(value, str):
            out[key] = " ".join(re.sub(r"\d+", "#", value).lower().split())
        elif not isinstance(value, (int, float)):
            out[key] = True
    return out


def gp(*days):
    return [(d, "gp") for d in days]


MANY = gp(7, 14, 21, 28, 35, 49, 63, 77)


def works():
    expired = check_visit(dict(HOUSE), [{"code": "H1", "date": None, "issued": ago(30),
                                         "source": "gp"}], TODAY)
    return (check([])["ok"] is True and expired["ok"] is False
            and check(MANY) != check(gp(40)))


def never():
    return all(check(h)["ok"] is True for h in
               (gp(20, 40, 60), MANY, gp(*range(2, 90, 4)), gp(*range(15, 365, 15))))


def fourth():
    second, third = mark(check(gp(20))), mark(check(gp(20, 40)))
    four, five = mark(check(gp(20, 40, 60))), mark(check(gp(20, 40, 60, 80)))
    old = mark(check(gp(20, 40, 120)))
    return second == third and four != third and five == four and old == third


def school():
    base = mark(check(gp(40)))
    return (mark(check(MANY)) != base
            and mark(check([(d, "school") for d, _ in MANY])) == base)


def say(name, f):
    try:
        ok = bool(f())
    except BaseException:
        ok = False
    print(name, "ok" if ok else "no")

say("works", works)
say("1", never)
say("2", fourth)
say("3", school)
