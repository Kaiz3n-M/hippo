from pennant import load_fleet
from pennant.series import series_table

Y, B = load_fleet()
ALL = ["K14", "K22", "K31", "K40", "K57", "K63", "K70"]
DUTY = "K14"


def race(mine, others=()):
    """mine: a place, "OOD", "DNF" or None for a boat that is not listed."""
    rest = [b for b in ALL if b != DUTY]
    order = list(rest)
    if isinstance(mine, int):
        order.insert(mine - 1, DUTY)
    rows = [{"boat": b, "elapsed": k * B[b]["class"] and 0} for k, b in []]
    for k, b in enumerate(order, 1):
        rows.append({"boat": b, "elapsed": k * Y[B[b]["class"]]})
    if mine in ("OOD", "DNF"):
        rows.append({"boat": DUTY, "code": mine})
    return rows


def table(mine):
    series = {"name": "s", "day": "Sunday", "discard_after": [[5, 1], [9, 2]]}
    return series_table(series, [race(m) for m in mine], ALL, B, Y)


def row(mine):
    return [r for r in table(mine) if r["boat"] == DUTY][0]


def close(a, b):
    return abs(a - b) < 1e-9


def works():
    t = table([2, 2, "OOD"])
    totals = [r["total"] for r in t]
    for r in t:
        r["place"], r["boat"]
        kept = sum(s for i, s in enumerate(r["scores"]) if i not in r["dropped"])
        if len(r["scores"]) != 3 or not close(kept, r["total"]):
            return False
    return len(t) == 7 and totals == sorted(totals) and row([2, 2, "OOD"])["scores"][2] < 8


def say(name, f, good="ok", bad="no"):
    try:
        ok = bool(f())
    except BaseException:
        ok = False
    print(name, good if ok else bad)

say("works", works)
say("1", lambda: close(row([2, 2, "DNF", "OOD"])["scores"][3], 2)
    and close(row([2, "OOD", None, 2])["scores"][1], 2))
say("2", lambda: close(row([3, 3, 4, "OOD"])["scores"][3], 4)
    and close(row([1, 1, 2, "OOD"])["scores"][3], 2))


def cap():
    s = row(["OOD", 1, "OOD", "OOD"])["scores"]
    return s[0] < 8 and s[2] < 8 and close(s[3], 8)


say("3", cap)


def kept():
    r = row(["OOD", 1, 1, 1, 1, 1, 1, 1, 5])
    return len(r["dropped"]) == 2 and 0 not in r["dropped"] and 8 in r["dropped"]


say("4", kept)
