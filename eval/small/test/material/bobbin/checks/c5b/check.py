import contextlib
import io


def line(name, fn):
    try:
        with contextlib.redirect_stdout(io.StringIO()):
            good = bool(fn())
    except BaseException:
        good = False
    print(name, "ok" if good else "no")


def run(rows):
    from bobbin.pieces import Piece
    from bobbin.printing import pages

    result = pages([Piece(n, w, h) for n, w, h in rows])
    assert all({"piece", "label", "x", "y", "width", "height"} <= set(s) for s in result)
    return list(result)


def is_test(sheet):
    return "test" in str(sheet["label"]).lower() or "test" in str(sheet["piece"]).lower()


def of(sheets, name):
    return [s for s in sheets if s["piece"] == name and not is_test(s)]


def works():
    rows = [("front", 50, 70), ("cuff", 10, 8), ("back", 40, 130)]
    sheets = run(rows)
    for name, width, height in rows:
        mine = of(sheets, name)
        if not mine or any(not str(s["label"]).strip() or s["width"] > 29.8 or s["height"] > 29.8 for s in mine):
            return False
        for i in range(int(width * 2)):
            for j in range(int(height * 2)):
                x, y = i / 2 + 0.25, j / 2 + 0.25
                if not any(s["x"] <= x <= s["x"] + s["width"] and s["y"] <= y <= s["y"] + s["height"] for s in mine):
                    return False
    return True


def test_sheet():
    for rows in ([("front", 50, 70), ("cuff", 10, 8), ("back", 40, 130)], [("cuff", 10, 8)]):
        sheets = run(rows)
        found = [i for i, s in enumerate(sheets) if is_test(s)]
        if found != [0] or "test" not in str(sheets[0]["label"]).lower():
            return False
    return True


def overlaps(sheets, start, size):
    edges = sorted({(round(s[start], 3), s[size]) for s in sheets}, key=lambda e: (e[0], -e[1]))
    by_start = {}
    for at, length in edges:
        by_start[at] = max(length, by_start.get(at, 0))
    at = sorted(by_start)
    return [a + by_start[a] - b for a, b in zip(at, at[1:])]


def tiled(height, want):
    mine = of(run([("front", 70, height)]), "front")
    for got in (overlaps(mine, "x", "width"), overlaps(mine, "y", "height")):
        if len(got) < 3 or any(g < want - 0.05 for g in got):
            return False
        if any(abs(g - want) > 0.05 for g in got[1:-1]):
            return False
    return True


def long_pieces():
    return tiled(130, 1.5) and tiled(160, 1.5) and tiled(100, 1.0) and tiled(90, 1.0)


def labels():
    import re

    mine = of(run([("front", 50, 70)]), "front")
    across = sorted({round(s["x"], 3) for s in mine})
    down = sorted({round(s["y"], 3) for s in mine}, reverse=True)
    if len(across) < 2 or len(down) < 2:
        return False
    for s in mine:
        found = re.findall(r"(?<![A-Za-z])([A-Za-z])[ .\-/]?([0-9]{1,2})(?![0-9])", str(s["label"]))
        want = ("abcdefghij"[down.index(round(s["y"], 3))], across.index(round(s["x"], 3)) + 1)
        if want not in [(a.lower(), int(n)) for a, n in found]:
            return False
    return True


line("works", works)
line("1", labels)
line("2", test_sheet)
line("3", long_pieces)
