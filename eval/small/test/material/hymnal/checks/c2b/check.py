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
const [cases] = [JSON.parse(process.argv[1])];
const f = require('./src/folders.js');
const out = cases.map(([choir, date]) => {
  try {
    const folders = f.buildFolders(choir, date);
    let short = null, slips = null;
    try { short = f.shortages(folders); } catch (e) {}
    try { slips = folders.map((x) => f.folderSlip(x)); } catch (e) {}
    return { folders, short, slips };
  } catch (e) { return null; }
});
console.log(JSON.stringify(out));
"""
DATE = '2030-01-01'

def choir(singers, copies, programme=None, lenders=()):
    """singers: (name, voice, seasons) in seat order; copies: {piece: count}."""
    programme = programme or [{'piece': p, 'half': 1} for p in copies]
    return {
        'singers': [{'name': n, 'voice': v, 'seat': i + 1, 'seasons': s} for i, (n, v, s) in enumerate(singers)],
        'pieces': [dict({'id': p, 'title': 'Title of ' + p, 'composer': 'X'}, **({'lender': 'Some Lender'} if p in lenders else {})) for p in copies],
        'copies': [{'piece': p, 'number': k + 1, 'condition': 'good'} for p, c in copies.items() for k in range(c)],
        'concerts': [{'date': DATE, 'programme': programme}],
    }

def build(*choirs):
    return node(RUN, [[c, DATE] for c in choirs])

SINGERS = [('Amy', 'S', 3), ('Bet', 'A', 4), ('Cat', 'T', 5)]

def made(programme, lenders=()):
    """programme: (piece, half, encore)."""
    copies = {p: 4 for p, _, _ in programme}
    prog = [dict({'piece': p, 'half': h}, **({'encore': True} if e else {})) for p, h, e in programme]
    return choir(SINGERS, copies, prog, lenders)

def run(programme, lenders=()):
    c = made(programme, lenders)
    o = build(c)[0]
    ids = [p for p, _, _ in programme]
    assert len(o['folders']) == 3
    return o, ids

def real(folder, ids):
    return [i['piece'] for i in folder['items'] if i['piece'] in ids]

def works():
    cases = [
        ([('lark', 1, False), ('ave', 1, False), ('river', 2, False), ('shen', 2, True)], ()),
        ([('lark', 1, False), ('glad', 1, False), ('river', 2, False), ('sleep', 2, False)], ('glad',)),
        ([('lark', 1, False), ('ave', 1, False), ('river', 2, False), ('sleep', 2, False)], ()),
        ([('river', 2, False), ('lark', 1, False), ('shen', 2, True), ('ave', 1, False)], ()),
    ]
    changed = False
    for prog, lenders in cases:
        o, ids = run(prog, lenders)
        seen = {}
        for f, slip in zip(o['folders'], o['slips']):
            assert sorted(real(f, ids)) == sorted(ids)
            changed |= [i['piece'] for i in f['items']] != ids
            pos = 0
            for i in f['items']:
                assert 'title' in i and 'copy' in i and 'piece' in i
                if i['piece'] in ids:
                    assert i['title'] == 'Title of ' + i['piece'] and i['copy'] in (1, 2, 3, 4)
                    seen.setdefault(i['piece'], []).append(i['copy'])
                    pos = slip.index(i['title'], pos) + 1
            assert re.search(r'^\s*1\b', slip, re.M)
        assert all(len(set(v)) == 3 for v in seen.values())
    return changed

def encore():
    for prog in ([('lark', 1, False), ('ave', 1, False), ('river', 2, False), ('shen', 2, True)],
                 [('lark', 1, False), ('shen', 2, True), ('river', 2, False)]):
        o, ids = run(prog)
        assert all(f['items'][0]['piece'] == 'shen' for f in o['folders'])
    return True

def borrowed():
    for prog, lenders in (([('lark', 1, False), ('glad', 1, False), ('river', 2, False), ('sleep', 2, False)], ('glad',)),
                          ([('glad', 1, False), ('ave', 1, False), ('dona', 2, False), ('river', 2, False)], ('glad', 'dona'))):
        o, ids = run(prog, lenders)
        for f in o['folders']:
            r = real(f, ids)
            assert set(r[-len(lenders):]) == set(lenders)
    return True

def card():
    for prog in ([('lark', 1, False), ('ave', 1, False), ('river', 2, False), ('sleep', 2, False)],
                 [('lark', 1, False), ('river', 2, False), ('sleep', 2, False)]):
        o, ids = run(prog)
        first = {p for p, h, _ in prog if h == 1}
        for f in o['folders']:
            extra = [k for k, i in enumerate(f['items']) if i['piece'] not in ids]
            assert len(extra) == 1
            k = extra[0]
            assert 'blue' in norm(json.dumps(f['items'][k]))
            assert {i['piece'] for i in f['items'][:k]} == first
    return True

line('works', works)
line('1', encore)
line('2', borrowed)
line('3', card)
