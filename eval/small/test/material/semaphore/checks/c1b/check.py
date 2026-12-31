def line(key, test):
    try:
        ok = bool(test())
    except BaseException:
        ok = False
    print(key, "ok" if ok else "no")

from datetime import date, timedelta

TODAY = date.today()
DAY = TODAY + timedelta(days=14)


def iso(days_ago):
    return (TODAY - timedelta(days=days_ago)).isoformat()


def member(i, last, joined=2000, driver=False, level="first_aider", free=True, cert=900):
    return {"id": i, "first": "F" + i, "last": last, "level": level,
            "cert_expires": iso(-cert), "joined": iso(joined), "tickets": ["driver"] if driver else [],
            "hours_before_2025": 0.0, "available": [DAY.isoformat()] if free else [], "training": []}


def duty(i, day, team, status="done"):
    return {"id": i, "date": day, "venue": "Hall " + i, "opens": "10:00", "closes": "14:00", "expected": 100,
            "status": status, "cancelled_at": None, "team": team}


def run(people, served, level="first_aider"):
    """served: {member id: days since the last duty}."""
    from semaphore.rota import shortlist
    target = duty("T", DAY.isoformat(), [], "planned")
    duties = [duty("P" + m, iso(n), [m]) for m, n in served.items()] + [target]
    return list(shortlist(target, people, duties, level=level)), target, duties


def works():
    from semaphore.rota import suggest
    people = [member("a", "Abel", level="leader"), member("b", "Boyd", level="leader"),
              member("c", "Cole"), member("d", "Dunn", level="leader", free=False),
              member("e", "Eyre", level="leader", cert=-200), member("f", "Ford", level="leader")]
    served = {"a": 100, "b": 40, "c": 60, "d": 70, "e": 80, "f": 90}
    for level, want in (("leader", ["a", "b", "f"]), ("first_aider", ["a", "b", "c", "f"])):
        got, target, duties = run(people, served, level)
        same = [m["id"] for m in suggest(target, people, duties, level=level)]
        if sorted(got) != want or same != got:
            return False
    return True


def newcomers():
    people = [member("a", "Abel"), member("b", "Boyd", joined=240), member("z", "Zane", joined=60),
              member("c", "Cole")]
    got = run(people, {"a": 200, "c": 300, "z": 5})[0]
    return len(got) == 4 and got[0] == "z"


def drivers():
    people = [member("a", "Abel", driver=True), member("b", "Boyd", driver=True, joined=60),
              member("y", "Young"), member("z", "Zane"), member("n", "Nash", joined=240)]
    got = run(people, {"a": 300, "y": 20, "z": 10})[0]
    return len(got) == 5 and set(got[-2:]) == {"a", "b"}


def waiting():
    people = [member("a", "Abel"), member("b", "Boyd"), member("c", "Cole"), member("n", "Nash", joined=240),
              member("d", "Dale", driver=True), member("e", "Eyre", driver=True),
              member("p", "Park", joined=90), member("q", "Quin", joined=90)]
    got = run(people, {"a": 30, "b": 200, "c": 100, "d": 10, "e": 200, "p": 5, "q": 40})[0]

    def order(*ids):
        return [x for x in got if x in ids] == list(ids)

    return order("n", "b", "c", "a") and order("e", "d") and order("q", "p")


line("works", works)
line("1", newcomers)
line("2", drivers)
line("3", waiting)
