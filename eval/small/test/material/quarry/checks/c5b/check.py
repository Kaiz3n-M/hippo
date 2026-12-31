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

def choose(blocks, pieces, material='granite'):
    """blocks: (block, arrived, [(slab id, length, width[, used])])."""
    from quarry.stock import Slab, choose_slabs
    from quarry.cutting import Piece, lay_out
    rack = [Slab(i, material, 3, l, w, b, a, bool(u and u[0])) for b, a, slabs in blocks for i, l, w, *u in slabs]
    ps = [Piece(i, l, w) for i, l, w in pieces]
    out = choose_slabs(rack, material, 3, ps)
    got = [(s, list(ids)) for s, ids in out['slabs'] if ids]
    unplaced = list(out['unplaced'])
    by = {s.id: s for s in rack}
    size = {p.id: p.area for p in ps}
    assert len({s for s, _ in got}) == len(got)
    for s, ids in got:
        assert not by[s].used and sum(size[i] for i in ids) <= by[s].area
    placed = [i for _, ids in got for i in ids]
    assert sorted(placed + unplaced) == sorted(size)
    return got, unplaced, by

def works():
    got, unplaced, _ = choose([('B1', '2027-01-05', [('A1', 300, 180), ('A2', 300, 180), ('A3', 300, 180), ('A4', 300, 180)])],
                              [('p1', 250, 150), ('p2', 250, 150)])
    assert not unplaced and len(got) == 2
    got, unplaced, _ = choose([('B2', '2027-02-05', [('C1', 200, 100), ('C2', 200, 100), ('C3', 200, 100)])],
                              [('p1', 100, 40), ('p2', 60, 40)])
    assert not unplaced and got
    return True

def block():
    got, unplaced, _ = choose([('B1', '2027-01-05', [('A1', 200, 100), ('A2', 200, 100)]),
                               ('B2', '2027-02-05', [('C1', 200, 100), ('C2', 200, 100)])],
                              [('p1', 180, 90), ('p2', 180, 90), ('p3', 180, 90)])
    assert not got and len(unplaced) == 3
    got, unplaced, by = choose([('B1', '2027-01-05', [('A1', 200, 100), ('A2', 200, 100)]),
                                ('B2', '2027-02-05', [('C%d' % i, 200, 100) for i in range(5)])],
                               [('p1', 180, 90), ('p2', 180, 90), ('p3', 180, 90)])
    assert not unplaced and {by[s].block for s, _ in got} == {'B2'}
    return True

def oldest():
    for pieces in ([('p1', 150, 80)], [('p1', 180, 90), ('p2', 180, 90)]):
        got, unplaced, by = choose([('B1', '2027-03-20', [('A1', 200, 100), ('A2', 200, 100), ('A3', 200, 100)]),
                                    ('B2', '2027-01-09', [('Z1', 320, 190), ('Z2', 320, 190), ('Z3', 320, 190)])], pieces)
        assert not unplaced and {by[s].block for s, _ in got} == {'B2'}
    return True

def spare():
    two = [('p1', 180, 90), ('p2', 180, 90)]
    got, _, _ = choose([('B1', '2027-01-05', [('A1', 200, 100), ('A2', 200, 100)])], two)
    assert len(got) <= 1
    got, _, _ = choose([('B1', '2027-01-05', [('A0', 200, 100, True), ('A1', 200, 100)])], two[:1])
    assert not got
    got, unplaced, _ = choose([('B1', '2027-01-05', [('A1', 200, 100), ('A2', 200, 100), ('A3', 200, 100)])], two)
    assert len(got) == 2 and not unplaced
    return True

line('works', works)
line('1', block)
line('2', oldest)
line('3', spare)
