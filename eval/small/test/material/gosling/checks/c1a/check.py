import json, subprocess

PRE = r"""
const out = {};
function t(k, f) { try { out[k] = f(); } catch (e) { out[k] = null; } }
"""


def js(body):
    try:
        p = subprocess.run(["node", "-e", PRE + body + "\nprocess.stdout.write('\\n@@' + JSON.stringify(out));"], capture_output=True, text=True, timeout=15)
        return json.loads(p.stdout.rsplit("\n@@", 1)[1])
    except Exception:
        return {}


def line(name, f):
    try:
        ok = bool(f())
    except Exception:
        ok = False
    print(name, "ok" if ok else "no")

import re
JS = r"""
const { returnFile } = require('./src/returns');
const c = (ring, type, date, species = 'ROBIN') => ({ ring, species, type, date, time: '09:00', age: '5' });
const book = (spoiled = []) => [
  { prefix: 'AKX', size: 'A', first: 101, last: 300, received: '2025-01-02', used: [], spoiled },
];
const run = (k, log, stock = book()) => t(k, () => returnFile(log, stock, 2026));
run('works', [c('AKX00101', 'N', '2026-04-11'), c('AKX00102', 'N', '2026-05-12'), c('AKX00103', 'N', '2025-05-12')]);
run('retrap', [
  c('AKX00111', 'N', '2025-06-01'), c('AKX00111', 'R', '2026-06-01'),
  c('AKX00112', 'N', '2025-12-20'), c('AKX00112', 'R', '2026-01-10'),
  c('AKX00113', 'N', '2025-11-01'), c('AKX00113', 'R', '2025-12-15'), c('AKX00113', 'R', '2026-02-01'),
  c('AKX00114', 'N', '2025-11-01'), c('AKX00114', 'R', '2026-01-30'),
  c('AKX00115', 'N', '2025-11-01'), c('AKX00115', 'R', '2026-01-29'),
]);
run('control', [c('ZZT00007', 'C', '2026-05-01'), c('ZZT00007', 'C', '2026-05-05'), c('ZZT00009', 'C', '2026-07-01')]);
run('order', [c('AKX00130', 'N', '2026-03-01'), c('AKX00120', 'N', '2026-04-01'), c('AKX00125', 'N', '2026-05-01'), c('AKX00110', 'N', '2026-06-01')]);
run('spoiled', [c('AKX00101', 'N', '2026-04-11')], book([150, 152, 207]));
"""
got = js(JS)
RING = re.compile(r"^[A-Z]{3}\d{5}$")
DATE = re.compile(r"\d{4}-\d\d-\d\d|\d\d?[./]\d\d?[./]\d{2,4}|^20\d{6}$")


def rows(k):
    ls = [x for x in got[k].splitlines() if x.strip()]
    assert len(ls) >= 1 and not any(RING.match(f.strip(' "').upper()) for f in re.split(r"[,;\t]", ls[0]))
    return [[f.strip(' "').upper() for f in re.split(r"[,;\t]", x)] for x in ls[1:]]


def count(k, ring):
    return sum(ring in r for r in rows(k))


line("works", lambda: [count("works", "AKX0010%d" % n) for n in (1, 2, 3)] == [1, 1, 0])
line("1", lambda: [count("retrap", "AKX0011%d" % n) for n in (1, 2, 3, 4, 5)] == [1, 0, 0, 1, 0])
line("2", lambda: count("control", "ZZT00007") == 2 and count("control", "ZZT00009") == 1)


def ordered():
    want = ["AKX00110", "AKX00120", "AKX00125", "AKX00130"]
    return [f for r in rows("order") for f in r if f in want] == want


def spoiled():
    z = [r for r in rows("spoiled") if "ZZZZZ" in r]
    codes = sorted(f for r in z for f in r if RING.match(f))
    return codes == ["AKX00150", "AKX00152", "AKX00207"] and len(z) == 3 and not any(DATE.search(f) for r in z for f in r)


line("3", ordered)
line("4", spoiled)
