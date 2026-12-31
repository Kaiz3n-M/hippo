import subprocess

JS = r"""
'use strict';
const say = (n, f) => { let ok = false; try { ok = f() === true; } catch (e) {} console.log('@@' + n + ' ' + (ok ? 'ok' : 'no')); };
const near = (a, b) => typeof a === 'number' && Math.abs(a - b) < 0.006;

const X = { 1: 1, 2: 3, 3: 5 };
const job = (id, zone, extra) => require('./src/jobs').createJob({ id, customer: 'quill', date: '2026-03-02', kind: 'food', rider: 'ash',
  pickup: { x: 0, y: 0 }, drop: { x: X[zone], y: 0 }, ...extra });
const run = (jobs) => require('./src/pay').weekPay('ash', jobs);
const of = (r, id) => r.lines.filter((l) => l.job === id).reduce((s, l) => s + l.amount, 0);
const failed = (id, zone, why) => job(id, zone, { status: 'failed', failReason: why });
say('works', () => {
  const r = run([job('d', 2, { status: 'done' }), failed('n', 3, 'nobody-home'), failed('w', 3, 'wrong-address'), failed('r', 2, 'refused'),
    job('o', 2, { status: 'done', rider: 'bo' })]);
  return r.rider === 'ash' && near(of(r, 'd'), 4.2) && of(r, 'o') === 0 && (of(r, 'n') > 0 || of(r, 'w') > 0 || of(r, 'r') > 0)
    && near(r.total, r.lines.reduce((s, l) => s + l.amount, 0));
});
say('1', () => {
  const r = run([failed('n', 3, 'nobody-home'), failed('r', 2, 'refused')]);
  return near(of(r, 'n'), 3.48) && near(of(r, 'r'), 2.52);
});
say('2', () => {
  const r = run([failed('w', 3, 'wrong-address'), failed('v', 1, 'wrong-address')]);
  return near(of(r, 'w'), 5.8) && near(of(r, 'v'), 3.0);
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
for name in ['works', '1', '2']:
    print(name, got.get(name, "no"))
