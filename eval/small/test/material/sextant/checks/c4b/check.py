import contextlib, io, os, sys

sys.dont_write_bytecode = True
sys.path.insert(0, os.getcwd())


def line(name, test):
    try:
        with contextlib.redirect_stdout(io.StringIO()):
            ok = bool(test())
    except BaseException:
        ok = False
    print(name, "ok" if ok else "no")



def rows(*spec):
    out = []
    place = 0
    for name, status, time in spec:
        if status == "ok":
            place += 1
        out.append({"name": name, "club": "Club " + name.split()[0], "status": status,
                    "time": time, "place": place if status == "ok" else None})
    return out


def norm(text):
    return " ".join(str(text).split()).lower()


def points(rankings):
    from sextant.results import league_points
    result = league_points(rankings)
    out = {}
    for class_name, name, club, value in result:
        key = (norm(class_name), norm(name))
        assert key not in out and not isinstance(value, bool)
        assert isinstance(value, (int, float))
        out[key] = (norm(club), value)
    want = {(norm(c), norm(r["name"])): norm(r["club"]) for c, rs in rankings.items() for r in rs}
    assert len(result) == len(want) and {k: v[0] for k, v in out.items()} == want
    return {k: v[1] for k, v in out.items()}


def big():
    return {"M21": rows(("Ann A", "ok", 1000), ("Bo B", "ok", 1300), ("Cy C", "ok", 1700),
                        ("Di D", "mp", 900), ("Ed E", "dnf", None), ("Fay F", "dns", None))}


def works():
    p = points(big())
    return (p["m21", "ann a"] > p["m21", "bo b"] > p["m21", "cy c"] >= 0
            and min(p.values()) >= 0 and points({}) == {})


def part1():
    p = points(big())
    return [p["m21", n] for n in ("ann a", "bo b", "cy c")] == [100, 76, 58]


def part2():
    p = points(big())
    return [p["m21", n] for n in ("di d", "ed e", "fay f")] == [10, 0, 0]


def part3():
    p = points({
        "W70": rows(("Gro G", "ok", 2000)),
        "W16": rows(("Hal H", "ok", 1000), ("Ida I", "ok", 1600), ("Jo J", "mp", 800), ("Kim K", "mp", 850)),
        "M21": big()["M21"],
    })
    return (p["w70", "gro g"] == 80 and p["w16", "hal h"] == 80 and p["w16", "ida i"] == 50
            and p["m21", "ann a"] == 100)


line("works", works)
line("1", part1)
line("2", part2)
line("3", part3)
