import contextlib
import io


def line(name, fn):
    try:
        with contextlib.redirect_stdout(io.StringIO()):
            good = bool(fn())
    except BaseException:
        good = False
    print(name, "ok" if good else "no")

import re


def run(rows):
    from bobbin.layout import cut_list
    from bobbin.pieces import Piece

    result = cut_list([Piece(n, w, h, count=c, on_fold=f) for n, w, h, c, f in rows])
    assert isinstance(result, (list, tuple)) and all(isinstance(x, str) for x in result)
    return [x.lower() for x in result]


def at(lines, name):
    for i, text in enumerate(lines):
        if re.search(r"(?<![a-z])%s" % name, text):
            return i + text.find(name) / 10000.0
    return None


def works():
    lines = run([("front", 25, 70, 2, False), ("back", 27, 72, 1, True), ("cuff", 24, 11, 4, False)])
    if any(at(lines, n) is None for n in ("front", "back", "cuff")):
        return False
    for name, count in (("front", 2), ("cuff", 4)):
        mine = [x for x in lines if name in x]
        if len(mine) < count and not any(str(count) in x for x in mine):
            return False
    return True


def fold_first():
    lines = run([("yoke", 20, 25, 1, True), ("facing", 14, 90, 1, False), ("back", 20, 40, 1, True),
                 ("sleeve", 30, 60, 1, False)])
    return max(at(lines, "yoke"), at(lines, "back")) < min(at(lines, "facing"), at(lines, "sleeve"))


def longest_first():
    lines = run([("collar", 20, 45, 1, True), ("back", 5, 80, 1, True), ("hood", 10, 60, 1, True),
                 ("belt", 25, 30, 1, False), ("sleeve", 8, 70, 1, False), ("front", 12, 50, 1, False)])
    return (at(lines, "back") < at(lines, "hood") < at(lines, "collar")
            and at(lines, "sleeve") < at(lines, "front") < at(lines, "belt"))


def small_off():
    lines = run([("front", 25, 70, 1, False), ("loop", 3, 7, 1, False), ("tab", 9, 9, 1, False),
                 ("gusset", 9, 12, 1, False)])
    if at(lines, "gusset") is None or at(lines, "front") is None:
        return False
    small = [at(lines, n) for n in ("loop", "tab") if at(lines, n) is not None]
    if not small:
        return True
    # otherwise only in a list of their own, under its own heading after the rest
    last = int(max(at(lines, "gusset"), at(lines, "front")))
    first = int(min(small))
    heading = r"offcut|off-cut|scrap|small|later|separate|left over|leftover|not on"
    return any(re.search(heading, lines[i]) for i in range(last + 1, first + 1))


line("works", works)
line("1", fold_first)
line("2", longest_first)
line("3", small_off)
