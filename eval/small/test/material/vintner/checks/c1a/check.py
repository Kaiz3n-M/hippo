def line(key, test):
    try:
        ok = bool(test())
    except BaseException:
        ok = False
    print(key, "ok" if ok else "no")

import copy

Y = 2026


def lot(i, bottles=40, dt=Y - 2, size=750, owner=None):
    return {"id": i, "wine": "W" + i, "producer": "P" + i, "vintage": 2010,
            "format_ml": size, "bottles": bottles, "bin": "A-1",
            "drink_from": 2012, "drink_to": dt, "owner": owner, "price": 10.0}


def run(lots):
    from vintner.cellar import running_out
    return running_out(copy.deepcopy(lots), Y)


def ids(lots):
    return [x["id"] for x in run(lots)]


def works():
    lots = [lot("a", dt=Y - 3), lot("b", dt=Y + 15), lot("c", dt=Y - 1), lot("d", dt=Y - 5)]
    got = run(lots)
    by = {x["id"]: x for x in lots}
    return sorted(x["id"] for x in got) == ["a", "c", "d"] and all(x == by[x["id"]] for x in got)


def magnums():
    got = ids([lot("m", dt=Y, size=1500), lot("j", dt=Y, size=3000),
               lot("o", dt=Y - 6, size=1500), lot("a", dt=Y - 3)])
    return "m" not in got and "j" not in got and "o" in got


def few():
    got = ids([lot("f", bottles=5), lot("g", bottles=1), lot("s", bottles=6), lot("a")])
    return "f" not in got and "g" not in got and "s" in got


def held():
    own = [lot("a", dt=Y - 2), lot("b", dt=Y - 4)]
    theirs = [lot("h", bottles=2, dt=Y - 9, owner="C02"), lot("k", bottles=30, dt=Y - 8, owner="C03")]
    got = ids([theirs[0], own[0], theirs[1], own[1]])
    return sorted(got) == ["a", "b", "h", "k"] and set(got[-2:]) == {"h", "k"}


line("works", works)
line("1", magnums)
line("2", few)
line("3", held)
