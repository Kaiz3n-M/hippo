import re

from pennant import load_fleet

Y, B = load_fleet()
ALL = ["K14", "K22", "K31", "K40", "K57", "K63", "K70"]
CAME = ["K14", "K22", "K31", "K40", "K63"]


def race(order, codes=()):
    rows = [{"boat": b, "elapsed": k * Y[B[b]["class"]]} for k, b in enumerate(order, 1)]
    return rows + [{"boat": b, "code": c} for b, c in codes]


# K70 never comes: once listed as DNC, once not listed. K57 comes, never finishes.
RACES = [
    ("2027-04-04", race(["K63", "K40", "K31", "K22", "K14"],
                        [("K57", "DNF"), ("K70", "DNC")])),
    ("2027-04-11", race(["K63", "K40", "K31", "K22", "K14"], [("K57", "RET")])),
]
# boat: (race scores, total)
POINTS = {"K63": ([1, 1], 2), "K40": ([2, 2], 4), "K31": ([3, 3], 6),
          "K22": ([4, 4], 8), "K14": ([5, 5], 10), "K57": ([8, 8], 16)}


def made():
    from pennant.report import county_file
    name, text = county_file("spring-sunday", [(d, list(r)) for d, r in RACES],
                             list(ALL), B, Y)
    if not (isinstance(name, str) and name.strip() and isinstance(text, str)):
        raise ValueError
    return text


def line(text, boat):
    first, last = B[boat]["helm"].lower().split()
    found = [l for l in text.splitlines()
             if re.search(rf"\b{boat.lower()}\b", l.lower())
             or (first in l.lower() and last in l.lower())]
    if not found:
        raise ValueError(boat)
    return " ".join(found)


def works():
    text = made()
    return all(line(text, b) for b in CAME)


def semicolons():
    text = made()
    return all(l.count(";") >= 2 and "," not in l
               for l in (line(text, b) for b in CAME))


def juniors():
    text = made().lower()
    for boat in ("K22", "K40"):
        first, last = B[boat]["helm"].lower().split()
        if last in text:
            return False
        if not re.search(rf"\b{first}\s+{last[0]}(?![a-z])", text):
            return False
    return True


def absent():
    text = made().lower()
    if re.search(r"\bk70\b|\bnoor\b|\bvance\b", text):
        return False
    return bool(line(text, "K57"))


def decimals():
    text = made()
    for place, boat in enumerate(["K63", "K40", "K31", "K22", "K14"], 1):
        scores, total = POINTS[boat]
        tokens = [t.strip("\"'()[]*") for t in re.split(r"[;,\t |]+", line(text, boat))]
        dec = [float(t) for t in tokens if re.fullmatch(r"\d+\.\d", t)]
        whole = [int(t) for t in tokens if re.fullmatch(r"\d+", t)]
        if total not in dec:
            return False
        # A bare whole number may be the place or the number of races, no score.
        for bare in (place, len(RACES)):
            if bare in whole:
                whole.remove(bare)
        if any(w in scores or w == total for w in whole):
            return False
    return True


def say(name, f, good="ok", bad="no"):
    try:
        ok = bool(f())
    except BaseException:
        ok = False
    print(name, good if ok else bad)

say("works", works)
say("1", semicolons)
say("2", juniors)
say("3", absent)
say("4", decimals)
