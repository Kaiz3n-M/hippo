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

def pairs(c, out, piece):
    """(groups of singer names who share a copy of `piece`, items by name)."""
    names = [s['name'] for s in c['singers']]
    seat = {s['seat']: s['name'] for s in c['singers']}
    items = {}
    for fo in out['folders']:
        items[fo['singer']] = next(i for i in fo['items'] if i['piece'] == piece)
    link = {n: {n} for n in names}
    def join(a, b):
        u = link[a] | link[b]
        for n in u:
            link[n] = u
    bynum = {}
    for n in names:
        if items[n]['copy'] is not None:
            bynum.setdefault(items[n]['copy'], []).append(n)
    for g in bynum.values():
        for n in g[1:]:
            join(g[0], n)
    for n in names:
        note = norm(items[n].get('note') or '')
        for m in names:
            if m != n and any(re.search(r'\b%s\b' % re.escape(x), note) for x in norm(m).split()):
                join(n, m)
        for k in re.findall(r'seat (\d+)', note):
            if int(k) in seat and seat[int(k)] != n:
                join(n, seat[int(k)])
    groups = []
    for n in names:
        if len(link[n]) > 1 and link[n] not in groups:
            groups.append(link[n])
    return groups, items

def sane(c, out):
    have = {}
    for k in c['copies']:
        have.setdefault(k['piece'], set()).add(k['number'])
    prog = [e['piece'] for e in c['concerts'][0]['programme']]
    assert len(out['folders']) == len(c['singers'])
    assert sorted(f['singer'] for f in out['folders']) == sorted(s['name'] for s in c['singers'])
    for f in out['folders']:
        assert f['voice'] == next(s['voice'] for s in c['singers'] if s['name'] == f['singer'])
        real = [i for i in f['items'] if i['piece'] in prog]
        assert sorted(i['piece'] for i in real) == sorted(prog)
        for i in real:
            assert i['title'] and (i['copy'] is None or i['copy'] in have[i['piece']])
            assert i.get('note') is None or isinstance(i['note'], str)

def agrees(c, out):
    short, slips = out['short'], out['slips']
    assert isinstance(short, dict) and slips is not None
    for f, slip in zip(out['folders'], slips):
        lines = slip.split('\n')
        for i in f['items']:
            mine = [l for l in lines if i['title'] in l]
            assert mine
            if i['copy'] is not None:
                assert any(re.search(r'\b%d\b' % i['copy'], l.split(i['title'], 1)[1]) for l in mine)
            else:
                assert not any(re.search(r'no\.\s*\d', l) for l in mine) or i.get('note')
            listed = f['singer'] in short.get(i['piece'], [])
            if listed:
                assert i['copy'] is None or i.get('note')
            if i['copy'] is None and not i.get('note'):
                assert listed

def works():
    plenty = choir([('Amy', 'S', 3), ('Bo', 'A', 4), ('Cy', 'T', 5), ('Di', 'B', 6)], {'x': 5})
    shortc = choir([('Amy', 'S', 3), ('Bet', 'S', 4), ('Cat', 'A', 5), ('Dot', 'A', 6),
                    ('Eli', 'T', 7), ('Fox', 'T', 8), ('Gus', 'B', 9), ('Hal', 'B', 3)], {'x': 4})
    a, b = build(plenty, shortc)
    for c, o in ((plenty, a), (shortc, b)):
        sane(c, o)
        agrees(c, o)
    got = [f['items'][0]['copy'] for f in a['folders']]
    assert None not in got and len(set(got)) == 4
    # no voice section is left with nothing at all
    for v in 'SATB':
        assert any(f['items'][0]['copy'] is not None or f['items'][0].get('note') for f in b['folders'] if f['voice'] == v)
    return True

def voices():
    a = choir([('Amy', 'S', 5), ('Bet', 'A', 5), ('Cat', 'S', 5), ('Dot', 'A', 5),
               ('Eve', 'S', 5), ('Fay', 'A', 5), ('Gil', 'S', 5), ('Hope', 'A', 5)], {'x': 4})
    b = choir([('Amy', 'S', 5), ('Bet', 'S', 5), ('Cat', 'S', 5),
               ('Dot', 'A', 5), ('Eve', 'A', 5), ('Fay', 'A', 5)], {'x': 4})
    for c, o in zip((a, b), build(a, b)):
        g, _ = pairs(c, o, 'x')
        v = {s['name']: s['voice'] for s in c['singers']}
        assert g
        for group in g:
            assert len(group) == 2 and len({v[n] for n in group}) == 1
    return True

def senior():
    def one(seasons, copies):
        names = ['Amy', 'Bet', 'Cat', 'Dot', 'Eve', 'Fay', 'Gil', 'Hope'][:len(seasons)]
        c = choir([(n, 'S', s) for n, s in zip(names, seasons)], {'x': copies})
        g, _ = pairs(c, build(c)[0], 'x')
        inpair = set().union(*g) if g else set()
        s = dict(zip(names, seasons))
        rest = set(names) - inpair
        assert inpair and rest
        assert min(s[n] for n in inpair) > max(s[n] for n in rest)
    one([2, 9, 8, 3, 4], 4)
    one([2, 3, 9, 8, 7, 6, 4, 5], 6)
    return True

def newcomers():
    def one(spec, copies):
        c = choir(spec, {'x': copies})
        g, items = pairs(c, build(c)[0], 'x')
        for n, v, s in spec:
            if s == 1:
                assert items[n]['copy'] is not None
                assert not any(n in group for group in g)
    one([('Amy', 'S', 5), ('Bet', 'S', 6), ('Cat', 'S', 7), ('Dot', 'S', 1), ('Eve', 'S', 8), ('Fay', 'S', 1)], 4)
    one([('Amy', 'S', 6), ('Bet', 'S', 1), ('Cat', 'S', 7), ('Dot', 'A', 5), ('Eve', 'A', 4), ('Fay', 'A', 1), ('Gil', 'A', 1)], 6)
    one([('Amy', 'S', 4), ('Bet', 'S', 5), ('Cat', 'B', 1), ('Dot', 'B', 1), ('Eve', 'B', 9), ('Fay', 'B', 8)], 4)
    return True

def holder():
    a = choir([('Amy', 'S', 5), ('Bet', 'S', 5), ('Cat', 'S', 5), ('Dot', 'S', 5)], {'x': 2})
    b = choir([('Amy', 'S', 3), ('Bet', 'S', 9), ('Cat', 'A', 4), ('Dot', 'A', 7), ('Eve', 'A', 2), ('Fay', 'A', 8)], {'x': 4})
    for c, o in zip((a, b), build(a, b)):
        g, items = pairs(c, o, 'x')
        seat = {s['name']: s['seat'] for s in c['singers']}
        assert g
        for group in g:
            assert len(group) == 2
            low, high = sorted(group, key=seat.get)
            assert items[low]['copy'] is not None and items[high]['copy'] is None
            assert re.search(r'\b%s\b' % low.lower(), norm(items[high].get('note') or ''))
    return True

line('works', works)
line('1', voices)
line('2', senior)
line('3', newcomers)
line('4', holder)
