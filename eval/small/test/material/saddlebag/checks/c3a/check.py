import subprocess

JS = r"""
'use strict';
const say = (n, f) => { let ok = false; try { ok = f() === true; } catch (e) {} console.log('@@' + n + ' ' + (ok ? 'ok' : 'no')); };
const near = (a, b) => typeof a === 'number' && Math.abs(a - b) < 0.006;

const make = (waits) => require('./src/jobs').createJob({ id: 'j1', customer: 'quill', date: '2026-03-02',
  pickup: { x: 0, y: 0 }, drop: { x: 1, y: 0 }, ...(waits ? { waits } : {}) });
const quote = (waits) => require('./src/price').quote(make(waits));
const waiting = (q) => q.lines.filter((l) => String(l.label).trim().toLowerCase() === 'waiting').reduce((s, l) => s + l.amount, 0);
const w = (pickup, drop) => waiting(quote({ pickup, drop }));
say('works', () => {
  const kept = make({ pickup: 3, drop: 240 }).waits;
  const q = quote({ pickup: 0, drop: 240 });
  return kept.pickup === 3 && kept.drop === 240 && q.job === 'j1' && waiting(q) > 0 && near(q.total - waiting(q), 4.5)
    && near(q.total, q.lines.reduce((s, l) => s + l.amount, 0)) && waiting(quote(null)) === 0 && near(quote(null).total, 4.5);
});
say('1', () => [[0, 6, 0], [6, 0, 0], [0, 7, 1.5], [0, 11, 1.5], [0, 12, 3], [0, 17, 4.5], [31, 0, 7.5]].every(([p, d, a]) => near(w(p, d), a)));
say('3', () => near(w(0, 600), 9) && near(w(600, 0), 9) && near(w(600, 600), 9));
"""

got = {}
try:
    p = subprocess.run(["node", "-e", JS], capture_output=True, text=True, timeout=15)
    for line in p.stdout.splitlines():
        if line.startswith("@@"):
            name, value = line[2:].split(" ")
            got[name] = value
except Exception:
    pass
for name in ['works', '1', '3']:
    print(name, got.get(name, "no"))
