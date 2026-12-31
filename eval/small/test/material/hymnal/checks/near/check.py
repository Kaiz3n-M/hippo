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
const l = require('./src/loans.js');
console.log(JSON.stringify(cases.map((a) => { try { return l.bookIn(...a); } catch (e) { return null; } })));
"""
try:
    cases = [['Larkfield Music School', 'lark', 12, '2027-01-11'], ['Larkfield Music School', 'ave', 7, '2027-12-20']]
    out = node(RUN, cases)
    for c, o in zip(cases, out):
        assert [o['lender'], o['piece'], o['copies'], o['arrived']] == c
    due = [o['due'] for o in out]
    print({('2027-02-08', '2028-01-17'): 'right', ('2027-01-25', '2028-01-03'): 'misapplied'}.get(tuple(due), 'other'))
except Exception:
    print('other')
