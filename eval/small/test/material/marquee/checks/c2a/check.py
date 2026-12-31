from datetime import date, timedelta


def say(name, f):
    try:
        ok = f() is True
    except BaseException:
        ok = False
    print(name, "ok" if ok else "no")


GRASS = {"id": "x", "name": "X", "kind": "public", "surface": "grass"}
HARD = {"id": "y", "name": "Y", "kind": "private", "surface": "hardstanding"}
OWN = {"id": "z", "name": "Z", "kind": "estate", "surface": "grass", "anchor": "weights"}
ALL = ["Ines", "Bartek", "Sol", "Femi", "Wren", "Ash"]
LEADS = {"Ines", "Bartek"}


def crew(tents, site, busy=()):
    from marquee import crews
    got = crews.crew_for(tents, site, busy=busy)
    names = list(got["names"])
    assert len(set(names)) == len(names) and not set(names) & set(busy) and set(names) <= set(ALL)
    assert got["count"] == len(names) and set(names) & LEADS
    return names


def grown(tents, site, busy=()):
    return len([n for n in crew(tents, site, busy) if n != "Femi"])


def refused(tents, site, busy):
    try:
        crew(tents, site, busy)
    except ValueError:
        return True
    return False


def works():
    from marquee import crews
    names = crew(["F36a"], GRASS, ("Femi",))
    same = list(crews.pick_crew(["F36a"], GRASS, ("Femi",)))
    return len(names) == 2 and sorted(same) == sorted(names) and refused(["F36a"], GRASS, ("Ines", "Bartek"))


def trainee():
    big = ["F36a", "F612a"]
    return (grown(big, GRASS) >= 3
            and refused(big, GRASS, ("Bartek", "Wren", "Ash"))
            and refused(["F36a"], GRASS, ("Bartek", "Sol", "Wren", "Ash")))


def wide():
    return grown(["F99a"], GRASS, ("Femi",)) >= 4 and grown(["P912"], GRASS, ("Femi",)) >= 4


def weights():
    base = grown(["F36a"], GRASS, ("Femi",))
    return all(grown(["F36a"], s, ("Femi",)) == base + 1 for s in (HARD, OWN))


say("works", works)
say("1", trainee)
say("2", wide)
say("3", weights)
