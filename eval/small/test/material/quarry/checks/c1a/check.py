import json, math, re

def line(name, f):
    try:
        ok = bool(f())
    except BaseException:
        ok = False
    print(name, 'ok' if ok else 'no')

def num(x):
    return isinstance(x, (int, float)) and not isinstance(x, bool)

def close(a, b, t=0.05):
    return abs(a - b) <= t

def cut(slab_id, material, length, width, sizes):
    from quarry.stock import Slab, book_offcuts
    from quarry.cutting import Piece, lay_out
    slab = Slab(slab_id, material, 3, length, width, 'B7', '2027-02-01')
    other = Slab('Z9', 'slate', 2, 200, 100, 'B9', '2027-03-01')
    placed, left = lay_out(slab, [Piece('p%d' % i, l, w) for i, (l, w) in enumerate(sizes)])
    assert not left
    rack = list(book_offcuts([slab, other], slab_id, placed, '2027-05-03'))
    assert other in rack
    assert all(s.used for s in rack if s == slab or (s.id == slab_id and (s.length, s.width) == (length, width)))
    new = [s for s in rack if not s.used and s != slab and s != other]
    for s in new:
        assert s.material == material and s.thickness == 3
    return new

def dims(new):
    return sorted(tuple(sorted((float(s.length), float(s.width)))) for s in new)

def same(a, b):
    return len(a) == len(b) and all(close(x[0], y[0], .5) and close(x[1], y[1], .5) for x, y in zip(a, b))

# one piece in the corner of a slab leaves (rest, piece width) and (slab - 4, below)
def one(slab_id, material, length, width, rest_len, piece_w):
    below = width - 4 - 0.4 - piece_w
    return cut(slab_id, material, length, width, [(length - 4 - 0.4 - rest_len, piece_w)]), (length - 4, round(below, 1))

def works():
    new, _ = one('G14', 'granite', 304, 184, 200, 60)
    assert new
    assert all(a <= 120 and b <= 300.5 for a, b in dims(new))
    assert any(a >= 110 and b >= 290 for a, b in dims(new))
    return True

def sizes():
    # (rest length, piece width, depth below the piece) -> what goes back
    def case(length, rest, pw, below):
        width = pw + 0.4 + below + 4
        new = cut('G14', 'granite', length, width, [(length - 4 - 0.4 - rest, pw)])
        want = [(rest, pw), (length - 4, below)]
        want = sorted(tuple(sorted(map(float, p))) for p in want if min(p) >= 35 and max(p) >= 80)
        assert same(dims(new), want)
    case(304, 60, 60, 30)     # too short on the long side; too narrow
    case(304, 80, 35, 30)     # just enough
    case(304, 40, 100, 35)    # narrow but long
    case(304, 30, 100, 20)    # both too narrow
    case(79, 30, 60, 75)      # long side under 80
    case(304, 75, 75, 100)    # square under 80
    return True

def marble():
    for rest, pw, below in ((200, 100, 100), (100, 90, 60)):
        width = pw + 0.4 + below + 4
        assert not cut('M3', 'marble', 304, width, [(299.6 - rest, pw)])
    return True

def names():
    new, _ = one('G14', 'granite', 304, 184.4, 200, 80)
    assert sorted(s.id.strip().upper() for s in new) == ['G14-R1', 'G14-R2']
    new = cut('L7', 'limestone', 304, 164, [(199.6, 160)])
    assert [s.id.strip().upper() for s in new] == ['L7-R1']
    return True

def fives():
    # leftovers (103.6, 83.6) and (298, 92)
    new = cut('G14', 'granite', 302, 180, [(298 - 0.4 - 103.6, 83.6)])
    assert same_exact(dims(new), [(80.0, 100.0), (90.0, 295.0)])
    new = cut('S2', 'slate', 268, 150, [(264 - 0.4 - 89, 146)])
    assert same_exact(dims(new), [(85.0, 145.0)])
    return True

def same_exact(got, want):
    """Every side a whole 5, never more than what was left."""
    assert got
    for d in got:
        assert all(close(x % 5, 0, 1e-6) or close(x % 5, 5, 1e-6) for x in d)
    for d in got:
        assert any(close(d[0], w[0], 1e-6) and close(d[1], w[1], 1e-6) for w in want)
    return True

line('works', works)
line('1', sizes)
line('2', marble)
line('3', names)
line('4', fives)
