import json, subprocess

PRELUDE = r"""
const assert = require('node:assert');
const path = require('node:path');
const load = (p) => require(path.resolve(p));
const copy = (x) => JSON.parse(JSON.stringify(x));
"""

TESTS = r"""
const api = () => load('src/fees.js');
const work = (n, value) => ({ id: 'PL-2030-00' + n, title: 'T' + n, material: 'oak', kg: 50, value });
const near = (a, b) => typeof a === 'number' && Math.abs(a - b) < 0.005;
const select = (works, borrower = {}) => api().quoteSelection(copy(borrower), copy(works));
const by = (q) => Object.fromEntries(q.lines.map((l) => [l.work, l]));
const total = (q) => near(q.total, q.lines.reduce((s, l) => s + l.rent + l.insurance, 0));
const tests = {
  works() {
    const one = select([work(1, 6000)]);
    assert(one.lines.length === 1 && near(one.lines[0].rent, 30) && near(one.lines[0].insurance, 6) && near(one.total, 36));
    assert(near(select([work(1, 6000)], { ownInsurance: true }).total, 30));
    for (const borrower of [{}, { ownInsurance: true }]) {
      const works = [work(1, 4600), work(2, 12000), work(3, 4200)];
      const a = select(works, borrower);
      const b = api().quote(copy(borrower), copy(works));
      assert(a.lines.length === 3 && b.lines.length === 3 && total(a) && near(a.total, b.total));
      for (const w of works) {
        assert(near(by(a)[w.id].rent, by(b)[w.id].rent) && near(by(a)[w.id].insurance, by(b)[w.id].insurance));
      }
    }
    return true;
  },
  1() {
    const q = by(select([work(1, 4000), work(2, 12000), work(3, 8000)]));
    return near(q['PL-2030-002'].rent, 60) && near(q['PL-2030-003'].rent, 30) && near(q['PL-2030-001'].rent, 15);
  },
  2() {
    const q = by(select([work(1, 4600), work(2, 12000), work(3, 8000)]));
    return near(q['PL-2030-001'].insurance, 4.6) && near(q['PL-2030-002'].insurance, 12) && near(q['PL-2030-003'].insurance, 8);
  },
  3() {
    // whatever share the solution takes off: is the reduced rent cut down to a 5?
    const share = by(select([work(1, 40000), work(2, 20000)]))['PL-2030-002'].rent / 100;
    assert(share < 1);
    for (const value of [5000, 4200, 7400, 9800]) {
      const full = value / 200;
      const got = by(select([work(1, 40000), work(2, value)]))['PL-2030-002'].rent;
      assert(near(got, Math.floor((full * share) / 5 + 1e-9) * 5));
    }
    return true;
  },
};
"""

RUN = r"""
const results = {};
for (const [name, test] of Object.entries(tests)) {
  try { results[name] = test(); } catch (e) { results[name] = false; }
}
process.stdout.write('\nRESULT ' + JSON.stringify(results) + '\n');
"""

try:
    done = subprocess.run(["node", "-e", PRELUDE + TESTS + RUN], capture_output=True, text=True, timeout=15)
    out = json.loads([x for x in done.stdout.splitlines() if x.startswith("RESULT ")][-1][7:])
except Exception:
    out = {}
for name in ['works', '1', '2', '3']:
    print(name, "ok" if out.get(name) is True else "no")
