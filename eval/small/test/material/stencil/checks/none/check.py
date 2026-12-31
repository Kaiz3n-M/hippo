def works():
    from stencil.cutlist import order_cost
    from stencil.job import Job, Piece
    got = order_cost(Job("Zed", [Piece("a", "composite", 3, 1500, 1000, qty=4),
                                 Piece("b", "acrylic", 3, 500, 400),
                                 Piece("c", "composite", 3, 200, 200)]))
    want = {("composite", 3): (2, 366.0), ("acrylic", 3): (1, 148.11)}
    assert set(got) == set(want)
    for key, (sheets, pounds) in want.items():
        s, p = got[key]
        assert s == sheets and abs(p - pounds) < 0.002
    return True


try:
    ok = works()
except BaseException:
    ok = False
print("right" if ok else "no")
