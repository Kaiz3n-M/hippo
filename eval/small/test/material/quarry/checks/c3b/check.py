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

def plan(spec, payload):
    """spec: (id, length, kg, cutout)."""
    from quarry.cutting import Piece
    from quarry.transport import plan_loads
    weighed = [(Piece(i, l, 60, cutout=c), kg) for i, l, kg, c in spec]
    runs = [list(r) for r in plan_loads(weighed, {'name': 't', 'payload_kg': payload})]
    assert sorted(x for r in runs for x in r) == sorted(s[0] for s in spec)
    assert all(runs)
    return runs

def works():
    cases = [
        ([('p%d' % i, 250, 10, False) for i in range(8)], 3500),
        ([('a', 100, 150, False), ('b', 100, 150, False), ('c', 100, 150, False), ('d', 100, 150, False), ('e', 100, 150, False), ('f', 100, 150, False)], 1000),
        ([('a', 100, 20, True), ('b', 100, 20, False), ('c', 100, 20, True), ('d', 100, 20, False)], 3500),
        ([('a', 100, 600, False), ('b', 100, 600, False), ('c', 100, 500, False), ('d', 100, 500, False)], 1100),
    ]
    changed = False
    for spec, payload in cases:
        runs = plan(spec, payload)
        kg = {s[0]: s[2] for s in spec}
        assert all(sum(kg[x] for x in r) <= payload + 1e-6 for r in runs)
        old, cur, load = [], [], 0
        for i, _, k, _ in spec:
            if cur and load + k > payload:
                old.append(cur); cur, load = [], 0
            cur.append(i); load += k
        old.append(cur)
        changed |= runs != old
    return changed

def six():
    for count in (8, 13):
        spec = [('p%02d' % i, 250 if i % 2 else 221, 10, False) for i in range(count)]
        assert all(len(r) <= 6 for r in plan(spec, 3500))
    # at 220 and below nothing stands on the A-frame
    spec = [('q%d' % i, 220, 10, False) for i in range(8)] + [('s%d' % i, 100, 10, False) for i in range(3)]
    assert len(plan(spec, 3500)) == 1
    spec = [('p%d' % i, 240, 10, False) for i in range(6)] + [('s%d' % i, 90, 10, False) for i in range(4)]
    assert len(plan(spec, 3500)) == 1
    return True

def share():
    for spec, payload in (
        ([('a%d' % i, 100, 150, False) for i in range(6)], 1000),
        ([('a', 100, 440, False), ('b', 100, 440, False), ('c', 100, 80, False), ('d', 100, 80, False)], 1000),
        ([('a%d' % i, 100, 130, False) for i in range(17)], 2000),
    ):
        kg = {s[0]: s[2] for s in spec}
        assert all(sum(kg[x] for x in r) <= 0.85 * payload + 1e-6 for r in plan(spec, payload))
    assert len(plan([('a', 100, 425, False), ('b', 100, 425, False)], 1000)) == 1
    return True

def sinks():
    for spec, payload in (
        ([('a', 100, 10, True), ('b', 100, 30, False), ('c', 100, 20, True), ('d', 100, 40, False)], 3500),
        ([('a', 100, 100, True), ('b', 100, 300, False), ('c', 100, 310, True), ('d', 100, 90, False), ('e', 100, 200, True), ('f', 100, 210, False)], 800),
    ):
        cut = {s[0]: s[3] for s in spec}
        for r in plan(spec, payload):
            flags = [cut[x] for x in r]
            assert flags == sorted(flags)
    return True

line('works', works)
line('1', six)
line('2', share)
line('3', sinks)
