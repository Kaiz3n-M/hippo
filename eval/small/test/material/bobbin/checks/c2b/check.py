import contextlib
import io


def line(name, fn):
    try:
        with contextlib.redirect_stdout(io.StringIO()):
            good = bool(fn())
    except BaseException:
        good = False
    print(name, "ok" if good else "no")


def run(rows, repeat):
    from bobbin.pieces import Piece
    from bobbin.yardage import cloth_needed

    fabric = {"id": "x", "fibre": "wool", "width_cm": 104, "per_metre": 10.0,
              "nap": False, "repeat_cm": repeat}
    # every piece is so wide that it takes a shelf of its own
    return cloth_needed([Piece(n, 60, h, count=c) for n, h, c in rows], fabric)


BODY = [("front", 60, 2), ("back", 60, 2)]


def works():
    plain, matched = run(BODY, 0), run(BODY, 12)
    return plain == 240 and matched == int(matched) and matched > plain


def per_body_piece():
    # 264 cm laid out, three fronts and backs of 12 cm each: 300 on either step
    rows = [("front", 50, 2), ("back", 60, 1), ("sleeve", 40, 2), ("pocket", 12, 2)]
    # 236 cm laid out, two of 7 cm: 250 on either step
    two = [("front", 68, 1), ("back", 68, 1), ("sleeve", 40, 2), ("collar", 10, 2)]
    return run(rows, 12) == 300 and run(two, 7) == 250


def small_repeat():
    rows = [("front", 100, 1), ("back", 100, 1), ("sleeve", 30, 2)]
    return (run(rows, 1) == 260 and run(rows, 1.5) == 260 and run(rows, 0) == 260
            and run(rows, 2) > 260)


def quarter():
    cases = [(61, 12), (101, 12), (130, 6), (43, 5)]
    for height, repeat in cases:
        got = run([("front", height, 1)], repeat)
        if got % 25 or got < height:
            return False
    return run([("front", 61, 1)], 0) == 70


line("works", works)
line("1", per_body_piece)
line("2", small_repeat)
line("3", quarter)
