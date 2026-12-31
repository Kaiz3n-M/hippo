import subprocess

JS = r"""
'use strict';
const say = (n, f) => { let ok = false; try { ok = f() === true; } catch (e) {} console.log('@@' + n + ' ' + (ok ? 'ok' : 'no')); };
const job = (id, px, dx, extra) => require('./src/jobs').createJob({ id, pickup: { x: px, y: 0 }, drop: { x: dx, y: 0 }, date: '2026-03-02', sender: 'Quill', ...extra });
// Every stop once, each pickup before its drop.
const plan = (jobs, now) => {
  const r = require('./src/round').planRound(jobs, { x: 0, y: 0 }, now).map((s) => s.job + ':' + s.type);
  if (r.length !== 2 * jobs.length || !jobs.every((j) => r.includes(j.id + ':pickup') && r.indexOf(j.id + ':pickup') < r.indexOf(j.id + ':drop'))) throw new Error('not a round');
  return r;
};
const order = (r) => r.join(' ');
say('works', () => {
  const jobs = [job('a', 0.2, 2.5, { kind: 'documents' }), job('f', 0.4, 3.5, { kind: 'food' }), job('h', 0.6, 0.8, { weightKg: 12 }),
    job('t', 3, 3.2, { dueBy: 545, customer: 'stannes', sender: 'Corn Hall' })];
  return order(plan(jobs, 540)) !== 'a:pickup f:pickup h:pickup h:drop a:drop t:pickup t:drop f:drop';
});
say('1', () => {
  const jobs = (dueBy) => [job('a', 0.2, 0.3), job('t', 0.6, 0.7, { dueBy })];
  return order(plan(jobs(740), 720)).startsWith('t:pickup t:drop') && order(plan(jobs(765), 720)) === 'a:pickup a:drop t:pickup t:drop';
});
say('2', () => {
  const r = plan([job('f', 0.1, 3, { kind: 'food' }), job('a', 0.5, 0.7), job('b', 1, 1.2)], 720);
  return r.indexOf('f:drop') - r.indexOf('f:pickup') <= 2;
});
say('3', () => {
  const jobs = [job('a', 0.2, 0.4), job('c', 3, 3.2, { sender: 'Corn Hall' })];
  return plan(jobs, 540)[0] === 'c:pickup' && plan(jobs, 660)[0] === 'a:pickup';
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
for name in ["works", "1", "2", "3"]:
    print(name, got.get(name, "no"))
