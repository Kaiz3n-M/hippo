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

try:
    from quarry.cutting import Piece
    from quarry.transport import pack_order

    def pack(sizes, town):
        out = pack_order([Piece('p%d' % i, l, w) for i, (l, w) in enumerate(sizes)], 3, 'granite', town)
        for c in out:
            kg = sum(sizes[int(i[1:])][0] * sizes[int(i[1:])][1] * 3 / 1e6 * 2700 for i in c['pieces'])
            assert close(c['kg'], kg, .6)
        return [list(c['pieces']) for c in out]

    def ids(*groups):
        return [['p%d' % i for i in g] for g in groups]

    five = pack([(200, 100)] * 5, 'Harrowfield')     # 162 kg each
    eight = pack([(200, 100)] * 8, 'Harrowfield')
    if five == ids(range(5)) and eight == ids(range(7), [7]):
        print('right')
    elif five == ids(range(4), [4]) and eight == ids(range(4), range(4, 8)):
        print('misapplied')
    else:
        print('other')
except BaseException:
    print('other')
