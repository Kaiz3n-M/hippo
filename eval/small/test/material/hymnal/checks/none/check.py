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
const choirs = JSON.parse(process.argv[1]);
const l = require('./src/library.js');
console.log(JSON.stringify(choirs.map((c) => l.conditionReport(c === null ? l.loadChoir() : c))));
"""
def expect(c):
    return [[p['id'], p['title']] + [sum(1 for k in c['copies'] if k['piece'] == p['id'] and k['condition'] == s) for s in ('good', 'worn', 'torn', 'lost')] for p in c['pieces']]

try:
    made = {'singers': [], 'concerts': [],
            'pieces': [{'id': 'z', 'title': 'Zed', 'lender': 'L'}, {'id': 'a', 'title': 'Ay'}, {'id': 'n', 'title': 'None held'}],
            'copies': [{'piece': p, 'number': i, 'condition': s} for i, (p, s) in enumerate([('a', 'lost'), ('z', 'torn'), ('z', 'good'), ('a', 'worn'), ('a', 'worn'), ('z', 'lost')])]}
    here = json.load(open('data/choir.json'))
    out = node(RUN, [None, made])
    for c, o in zip((here, made), out):
        got = [[r['piece'], r['title'], r['good'], r['worn'], r['torn'], r['lost']] for r in o]
        assert got == expect(c)
    print('right')
except Exception:
    print('no')
