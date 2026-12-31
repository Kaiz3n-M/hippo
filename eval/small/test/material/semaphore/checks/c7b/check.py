def line(key, test):
    try:
        ok = bool(test())
    except BaseException:
        ok = False
    print(key, "ok" if ok else "no")

from datetime import date, timedelta

TODAY = date(2026, 9, 7)  # a Monday
DAY = date(2026, 9, 12)


def member(i, cert="2028-01-31", joined="2015-01-01"):
    return {"id": i, "first": "F" + i, "last": "L" + i, "level": "first_aider", "cert_expires": cert,
            "joined": joined, "tickets": [], "hours_before_2025": 0.0, "available": [DAY.isoformat()],
            "training": []}


def duty(i, day, team, status="done"):
    return {"id": i, "date": day, "venue": "Hall " + i, "opens": "10:00", "closes": "14:00", "expected": 100,
            "status": status, "cancelled_at": None, "team": team}


def run(people, others, today=TODAY, team=()):
    from semaphore.notices import gap_texts
    target = duty("T", DAY.isoformat(), list(team), "planned")
    duties = others + [target]
    got = gap_texts(target, people, duties, today)
    return [(i, t) for i, t in got], target, duties


def ids(got):
    return [i for i, _ in got]


def old(*team):
    return [duty("O" + "".join(team), "2026-04-11", list(team))]


def works():
    from semaphore.notices import shortfall_recipients
    people = [member("a"), member("b"), member("c"), member("t"), member("x", cert="2026-03-31"), member("r")]
    got, target, duties = run(people, old("a", "b", "c", "t", "x"), team=["t"])
    return (sorted(ids(got)) == ["a", "b", "c"]
            and all(isinstance(t, str) and 0 < len(t) <= 160 for _, t in got)
            and list(shortfall_recipients(target, people, duties, TODAY)) == ids(got))


def eight():
    names = ["m%02d" % n for n in range(12)]
    people = [member(i) for i in reversed(names[1:])] + [member(names[0], joined="2026-03-01")]
    others = [duty("P%d" % k, (date(2026, 2, 2) + timedelta(weeks=k)).isoformat(), names[k + 1:])
              for k in range(11)]
    others.append(duty("L", "2025-11-08", names[1:4]))
    others.append(duty("M", "2025-12-06", names[1:2]))
    return ids(run(people, others)[0]) == names[:8]


def week():
    people = [member(i) for i in "abcd"]
    others = old("a", "b", "c", "d") + [
        duty("mon", "2026-09-07", ["a"], "planned"), duty("sun", "2026-09-13", ["b"], "planned"),
        duty("before", "2026-09-06", ["c"]), duty("after", "2026-09-14", ["d"], "planned")]
    return sorted(ids(run(people, others)[0])) == ["c", "d"]


def early():
    people = [member(i) for i in "ab"]
    at = lambda n: ids(run(people, old("a", "b"), today=DAY - timedelta(days=n))[0])
    return at(11) == [] and at(30) == [] and sorted(at(10)) == ["a", "b"]


line("works", works)
line("1", eight)
line("2", week)
line("3", early)
