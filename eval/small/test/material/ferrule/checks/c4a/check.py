import json
import subprocess

JS = r"""
const out = {};
const line = (name, f) => { try { out[name] = f() === true; } catch (e) { out[name] = false; } };
const end = () => process.stdout.write('\n@@' + JSON.stringify(out) + '\n');

const P = () => require('./src/queue');
const table = require('./data/prices.json');
const job = { repairs: [{ code: 'rib', qty: 2 }] };
// a date for `days` bench days of work
const ask = (today, days, extraHours = 0) => {
  const r = P().promiseDate(job, 5 * days - 1.5 + extraHours, today, table);
  if (typeof r !== 'string' || !/^\d{4}-\d\d-\d\d$/.test(r) || !(r > today)) throw new Error('form');
  return r;
};
const plus = (d, n) => new Date(Date.parse(d) + n * 86400000).toISOString().slice(0, 10);
const gap = (a, b) => Math.round((Date.parse(b) - Date.parse(a)) / 86400000);
line('works', () => {
  let changed = false;
  for (let i = 1; i <= 14; i += 1) {
    const today = plus('2026-03-01', i);
    let last = today;
    for (let d = 1; d <= 12; d += 1) {
      const r = ask(today, d);
      if (r < last) return false;
      last = r;
      if (r !== plus(today, d)) changed = true;
    }
  }
  return changed;
});
line('1', () => [['2026-03-07', 1, '2026-03-10'], ['2026-03-07', 3, '2026-03-12'], ['2026-03-05', 4, '2026-03-11'],
  ['2026-03-06', 2, '2026-03-10'], ['2026-03-03', 10, '2026-03-17'], ['2026-06-06', 1, '2026-06-09']]
  .every(([t, d, want]) => ask(t, d) === want));
line('2', () => {
  for (let i = 0; i < 60; i += 1) {
    for (let d = 1; d <= 12; d += 1) {
      if (new Date(ask(plus('2026-03-03', i), d)).getUTCDay() === 6) return false;
    }
  }
  return ask('2026-03-06', 1) === '2026-03-10' && ask('2026-03-04', 3) === '2026-03-10';
});
// inside the autumn window the same as 6 more days of work outside it
line('3', () => {
  const same = (autumn, plain, d) => gap(autumn, ask(autumn, d)) === gap(plain, ask(plain, d, 30));
  const not = (a, plain, d) => gap(a, ask(a, d)) === gap(plain, ask(plain, d));
  return same('2026-10-06', '2026-09-01', 1) && same('2026-11-10', '2026-03-03', 1)
    && same('2026-10-01', '2026-09-03', 3) && same('2026-12-31', '2026-09-03', 3)
    && same('2026-12-29', '2026-09-01', 1)
    && not('2026-09-29', '2026-09-01', 3) && not('2027-01-05', '2026-09-01', 3);
});

end();
"""


def run():
    try:
        p = subprocess.run(["node", "-e", JS], capture_output=True, text=True, timeout=15)
        for x in p.stdout.splitlines():
            if x.startswith("@@"):
                return json.loads(x[2:])
    except BaseException:
        pass
    return {}


got = run()
for name in ['works', '1', '2', '3']:
    print(name, "ok" if got.get(name) is True else "no")
