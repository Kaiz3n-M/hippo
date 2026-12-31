import contextlib
import io


def line(name, fn):
    try:
        with contextlib.redirect_stdout(io.StringIO()):
            good = bool(fn())
    except BaseException:
        good = False
    print(name, "ok" if good else "no")

NAMES = ["front", "back", "facing", "sleeve", "collar", "cuff", "pocket", "waistband"]
FIXED = ["collar", "cuff", "pocket", "waistband"]
PATTERN = {"code": "X", "name": "X", "garment": "coat", "seam_allowance": 1.5, "pieces": [
    {"name": n, "width": 20 + i, "height": 40 + 5 * i, "count": 1 + i % 2, "on_fold": n == "back",
     "grade": [1, 0.5]} for i, n in enumerate(NAMES)]}


def run(height=None):
    from bobbin.pieces import pieces_for

    result = pieces_for(PATTERN, "38") if height is None else pieces_for(PATTERN, "38", height_cm=height)
    return {p.name: p for p in result}


def moved(height, name):
    return run(height)[name].height - run()[name].height


def near(a, b):
    return abs(a - b) < 0.06


def works():
    plain = run()
    for i, name in enumerate(NAMES):
        p = plain[name]
        if not (near(p.width, 20 + i + 2 + 3) and near(p.height, 40 + 5 * i + 1 + 3)):
            return False
    for height in (183, 153):
        got = run(height)
        if set(got) != set(NAMES):
            return False
        if any((got[n].count, got[n].on_fold) != (plain[n].count, plain[n].on_fold) for n in NAMES):
            return False
    return moved(183, "front") > 0.5 and moved(153, "front") < -0.5


def body():
    return all(near(moved(183, n), 6) and near(moved(158, n), -4) for n in ("front", "back", "facing"))


def sleeve():
    return near(moved(183, "sleeve"), 3.6) and near(moved(158, "sleeve"), -2.4)


def whole_steps():
    for name in NAMES:
        if not (near(moved(172, name), 0) and near(moved(164, name), 0)):
            return False
        if not (near(moved(177, name), moved(173, name)) and near(moved(159, name), moved(163, name))):
            return False
    return all(near(moved(h, n), 0) for h in (183, 153) for n in FIXED)


line("works", works)
line("1", body)
line("2", sleeve)
line("3", whole_steps)
