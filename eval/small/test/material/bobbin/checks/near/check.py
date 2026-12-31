import contextlib
import io

DRAWN = [(14, 30, True), (35, 55, True), (6, 60, False), (6, 80, False), (6, 80, False), (30, 20, False)]


def shape(w, h, fold):
    return (round(min(w, h), 1), round(max(w, h), 1), bool(fold))


try:
    with contextlib.redirect_stdout(io.StringIO()):
        from bobbin.pieces import load_patterns, pieces_for

        pattern = load_patterns()["APRN"]
        got = sorted(shape(p.width, p.height, p.on_fold) for p in pieces_for(pattern, "34") for _ in range(p.count))
    want = lambda m: sorted(shape(w + m, h + m, f) for w, h, f in DRAWN)
    if got == want(3.0) and pattern.get("garment") == "apron":
        print("right")
    elif got == want(4.0) or pattern.get("seam_allowance") == 2:
        print("misapplied")
    else:
        print("other")
except BaseException:
    print("other")
