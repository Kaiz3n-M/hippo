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

def job(sizes, material, slab, edges=()):
    """(extra lines beyond the pieces, extra money, price per m2, wasted areas one may take)."""
    from quarry.cutting import Piece, lay_out, leftovers
    from quarry.pricing import quote, load_rates
    from quarry.stock import Slab
    rates = load_rates()
    ps = [Piece('p%d' % i, l, w, edges=edges) for i, (l, w) in enumerate(sizes)]
    s = Slab('S1', material, 3, slab[0], slab[1], 'B1', '2027-01-01')
    base = quote(ps, material, rates)
    got = quote(ps, material, rates, s)
    for q in (base, got):
        total = sum(a for _, a in q['lines'])
        assert all(num(a) for _, a in q['lines'])
        assert q['net'] == math.ceil(round(total, 2))
        assert close(q['vat'], q['net'] * rates['vat'], .011) and close(q['total'], q['net'] + q['vat'], .011)
    extra = sum(a for _, a in got['lines']) - sum(a for _, a in base['lines'])
    used = sum(p.area for p in ps)
    trimmed = (slab[0] - 4) * (slab[1] - 4) / 10000
    free = sum(l * w for l, w in leftovers(s, lay_out(s, ps)[0])) / 10000
    areas = [a for a in (s.area - used, trimmed - used, free) if a >= 0]
    return len(got['lines']) - len(base['lines']), round(extra, 2), rates['materials'][material]['per_m2'], areas, base

def works():
    from quarry.pricing import quote, load_rates
    from quarry.cutting import Piece
    for sizes, m, slab in (([(100, 93)], 'granite', (300, 200)), ([(100, 60), (80, 50)], 'slate', (260, 160)), ([(96, 96)], 'granite', (100, 100))):
        _, extra, per, areas, base = job(sizes, m, slab, ('front',))
        assert -0.01 <= extra <= per * max(areas) + 5
        assert base['lines'][0][1] > 0
    rates = load_rates()
    plain = quote([Piece('w', 100, 60)], 'slate', rates)
    assert len(plain['lines']) == 1 and plain['net'] == 99
    return True

BIG = (([(100, 93)], 'granite', (300, 200)), ([(120, 61)], 'marble', (280, 170)), ([(140, 57)], 'limestone', (310, 190)), ([(90, 70)], 'slate', (270, 180)))

def rate():
    for sizes, m, slab in BIG:
        _, extra, per, areas, _ = job(sizes, m, slab)
        assert 0.6 * per * min(areas) - 5 <= extra <= 0.6 * per * max(areas) + 0.01
    return True

def fives():
    for sizes, m, slab in BIG:
        _, extra, per, areas, _ = job(sizes, m, slab)
        assert extra > 0 and close(extra / 5, round(extra / 5), 1e-6)
        down = {5 * math.floor(k * per * a / 5 + 1e-9) for k in (0.6, 1.0) for a in areas}
        up = {5 * math.ceil(k * per * a / 5 - 1e-9) for k in (0.6, 1.0) for a in areas}
        assert any(close(extra, x, .01) for x in down) or not any(close(extra, x, .01) for x in up)
    return True

def small():
    # under 20 euros even at the full price
    for sizes, m, slab in (([(96, 96)], 'granite', (100, 100)), ([(96, 96)], 'slate', (100, 100)), ([(100, 96)], 'limestone', (105, 100))):
        lines, extra, _, _, _ = job(sizes, m, slab)
        assert lines == 0 and close(extra, 0, .001)
    # over 20 euros: the line stays
    lines, extra, _, _, _ = job([(80, 50)], 'marble', (100, 60))
    assert lines >= 1 and extra >= 20
    return True

line('works', works)
line('1', rate)
line('2', fives)
line('3', small)
