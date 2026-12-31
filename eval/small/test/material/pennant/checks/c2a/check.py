import math

from pennant import load_fleet
from pennant.race import finishing_order, race_points

Y, B = load_fleet()


def fin(boat, seconds, laps):
    return {"boat": boat, "elapsed": seconds, "laps": laps}


def order(rows):
    return [(b, t) for b, t in finishing_order(rows, B, Y)]


def names(rows):
    return [b for b, _ in order(rows)]


def points(rows, entrants):
    return race_points(rows, entrants, B, Y)


def works():
    a = [fin("K14", 4000, 4), fin("K57", 3600, 3)]
    b = [fin("K57", 3600, 3), fin("K14", 4000, 4)]
    return (names(a) == ["K14", "K57"] and names(b) == ["K14", "K57"]
            and points(a, ["K14", "K57", "K31"]) == {"K14": 1, "K57": 2, "K31": 4})


def whole():
    rows = [fin("K14", 3000, 1), fin("K31", 3301, 1), fin("K57", 3999, 1),
            fin("K22", 4700, 1)]
    got = dict(order(rows))
    return all(got[r["boat"]] == math.floor(
        r["elapsed"] * 1000 / Y[B[r["boat"]]["class"]]) for r in rows)


def ties():
    for high, low in (("K63", "K31"), ("K22", "K57")):
        rows = [fin(b, 3 * Y[B[b]["class"]], 2) for b in (low, high)]
        if names(rows) != [high, low] or names(rows[::-1]) != [high, low]:
            return False
        if points(rows, [low, high]) != {high: 1, low: 2}:
            return False
    return True


def half():
    short = [fin("K14", 5000, 5), fin("K31", 5200, 5), fin("K57", 1200, 2)]
    if "K57" in names(short) or points(short, ["K14", "K31", "K57"])["K57"] != 4:
        return False
    exact = [fin("K14", 4000, 4), fin("K31", 4200, 4), fin("K57", 1800, 2)]
    return "K57" in names(exact) and points(exact, ["K14", "K31", "K57"])["K57"] < 4


def say(name, f, good="ok", bad="no"):
    try:
        ok = bool(f())
    except BaseException:
        ok = False
    print(name, good if ok else bad)

say("works", works)
say("1", whole)
say("2", ties)
say("3", half)
