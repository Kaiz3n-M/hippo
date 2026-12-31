import subprocess

JS = r"""
'use strict';
const say = (n, f) => { let ok = false; try { ok = f() === true; } catch (e) {} console.log('@@' + n + ' ' + (ok ? 'ok' : 'no')); };
const near = (a, b) => typeof a === 'number' && Math.abs(a - b) < 0.006;

const X = { 1: 1, 2: 3, 3: 5 };
const job = (id, month, zone, extra) => require('./src/jobs').createJob({ id, customer: 'quill', date: month + '-10', status: 'done', rider: 'ash',
  pickup: { x: 0, y: 0 }, drop: { x: X[zone], y: 0 }, ...extra });
const many = (p, month, n, zone) => Array.from({ length: n }, (_, i) => job(p + i, month, zone));
const inv = (jobs, month) => require('./src/billing').invoice('quill', jobs, month);
const of = (r, id) => r.lines.filter((l) => l.job === id).reduce((s, l) => s + l.amount, 0);
say('works', () => {
  const jobs = [...many('a', '2026-02', 4, 3), ...many('b', '2026-03', 4, 3), ...many('c', '2026-04', 4, 3),
    job('o', '2026-03', 3, { customer: 'millers' }), job('n', '2026-03', 3, { status: 'new', rider: null })];
  const r = inv(jobs, '2026-03');
  return r.customer === 'quill' && r.month === '2026-03' && /^\d{4}-\d{2}-\d{2}$/.test(r.issued) && !isNaN(Date.parse(r.issued))
    && ['b0', 'b1', 'b2', 'b3'].every((id) => near(of(r, id), 9) && r.lines.find((l) => l.job === id).date === '2026-03-10')
    && ['a0', 'c0', 'o', 'n'].every((id) => of(r, id) === 0) && near(r.total, 36);
});
say('1', () => {
  const r = inv([...many('b', '2026-03', 4, 3), job('x', '2026-03', 2, { status: 'cancelled' }),
    job('y', '2026-03', 3, { status: 'cancelled', rider: null })], '2026-03');
  return near(of(r, 'x'), 3.25) && of(r, 'y') === 0 && near(r.total, 39.25);
});
const held = (r) => !r || !r.total || !r.lines || r.lines.length === 0 || !r.issued || r.held === true || r.sent === false || r.send === false;
say('3', () => {
  const two = [...many('a', '2026-03', 3, 1), ...many('b', '2026-04', 2, 3)];
  const three = [job('p', '2026-01', 1), job('q', '2026-02', 1), ...many('s', '2026-03', 1, 3)];
  return held(inv(two, '2026-03')) && near(inv(two, '2026-04').total, 31.5)
    && held(inv(three, '2026-02')) && near(inv(three, '2026-03').total, 18);
});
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
