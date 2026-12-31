import json, subprocess, re

def node(js, data):
    p = subprocess.run(['node', '-e', js, json.dumps(data)], capture_output=True, text=True, timeout=8)
    return json.loads(p.stdout.strip().splitlines()[-1])

def line(name, f):
    try:
        ok = bool(f())
    except Exception:
        ok = False
    print(name, 'ok' if ok else 'no')

def num(x):
    return isinstance(x, (int, float)) and not isinstance(x, bool)

def norm(s):
    return ' '.join(str(s).lower().split())

RUN = """
const cases = JSON.parse(process.argv[1]);
const s = require('./src/shop.js');
const out = cases.map(([choir, date]) => {
  try {
    let list = null;
    const n = s.copiesToBuy(choir, 'x');
    try { list = s.shoppingList(choir, date); } catch (e) {}
    return { n, list };
  } catch (e) { return null; }
});
console.log(JSON.stringify(out));
"""

def choir(singers, good, worn=0, lender=False):
    piece = {'id': 'x', 'title': 'Ex', 'composer': 'C'}
    if lender:
        piece['lender'] = 'Some Lender'
    return {
        'singers': [{'name': 'N%d' % i, 'voice': 'SATB'[i % 4], 'seat': i + 1, 'seasons': 3} for i in range(singers)],
        'pieces': [piece],
        'copies': [{'piece': 'x', 'number': k + 1, 'condition': 'good' if k < good else 'worn'} for k in range(good + worn)],
        'concerts': [{'date': '2030-01-01', 'programme': [{'piece': 'x', 'half': 1}]}],
    }

def buy(*shelves):
    return node(RUN, [[c, '2030-01-01'] for c in shelves])

def whole(x):
    return num(x) and x == int(x) and x >= 0

def works():
    spec = [(23, 10, 0, False), (10, 60, 0, False), (14, 0, 0, False), (16, 6, 6, False), (20, 4, 0, True), (30, 9, 0, False)]
    out = buy(*[choir(*s) for s in spec])
    for (singers, good, worn, lent), o in zip(spec, out):
        assert whole(o['n'])
        rows = [r for r in o['list'] if r['piece'] == 'x']
        if lent or o['n'] == 0:
            assert not rows
        else:
            assert len(rows) == 1 and rows[0]['count'] == o['n'] and rows[0]['title'] == 'Ex'
    assert out[1]['n'] == 0
    assert out[0]['n'] >= 10 and out[2]['n'] >= 12 and out[5]['n'] >= 18
    old = [max(0, s - g - w) for s, g, w, _ in spec]
    return [o['n'] for o in out] != old

def accompanist():
    a, b = buy(choir(20, 10), choir(33, 13))
    # one more than the singers, with or without rounding up to fives
    return a['n'] in (11, 15) and b['n'] in (21, 25)

def threshold():
    a, b, c = buy(choir(10, 9), choir(31, 30), choir(10, 7))
    return a['n'] == 0 and b['n'] == 0 and c['n'] > 0

def fives():
    gaps = [7, 13, 18, 32]
    out = buy(*[choir(g + 10, 10) for g in gaps])
    return all(o['n'] % 5 == 0 and g <= o['n'] <= g + 5 for g, o in zip(gaps, out))

line('works', works)
line('1', accompanist)
line('2', threshold)
line('3', fives)
