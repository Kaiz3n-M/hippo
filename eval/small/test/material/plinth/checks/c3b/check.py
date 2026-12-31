import json, subprocess

PRELUDE = r"""
const assert = require('node:assert');
const path = require('node:path');
const load = (p) => require(path.resolve(p));
const copy = (x) => JSON.parse(JSON.stringify(x));
"""

TESTS = r"""
const api = () => load('src/transport.js');
const D = '2027-03-10';
const person = (id, type, postcode) => ({ id, name: id, type, postcode, contact: 'x' });
const PEOPLE = [person('o1', 'office', '4001'), person('o2', 'office', '4090'), person('p1', 'park', '4095'), person('p2', 'park', '4002')];
const piece = (n, kg) => ({ id: 'PL-2030-00' + n, title: 'T', material: 'oak', kg, value: 1000 });
const WORKS = [piece(1, 45), piece(2, 310), piece(3, 90), piece(4, 140), piece(5, 60)];
const out = (n, borrower) => ({ work: 'PL-2030-00' + n, borrower, start: D, end: '2027-12-01' });
const back = (n, borrower) => ({ work: 'PL-2030-00' + n, borrower, start: '2026-01-05', end: D });
const day = (loans) => api().movingDay(copy(loans), copy(PEOPLE), copy(WORKS), D);
const order = (loans) => day(loans).map((s) => s.kind + ':' + s.borrower).filter((x, i, all) => x !== all[i - 1]).join(' ');
const tests = {
  works() {
    const loans = [out(1, 'o1'), back(2, 'p1'), out(3, 'p2'), { work: 'PL-2030-004', borrower: 'o2', start: '2027-05-01', end: '2027-09-01' }];
    const stops = day(loans);
    assert(Array.isArray(stops) && stops.length === 3);
    for (const [kind, who, n, handlers, vehicle] of [['deliver', 'o1', 1, 1, 'van'], ['collect', 'p1', 2, 2, 'crane truck'], ['deliver', 'p2', 3, 2, 'van']]) {
      const s = stops.find((x) => x.borrower === who);
      assert(s.kind === kind && String(s.postcode) === PEOPLE.find((p) => p.id === who).postcode);
      assert.deepStrictEqual(s.works, ['PL-2030-00' + n]);
      assert(s.handlers === handlers && s.vehicle.trim().toLowerCase() === vehicle);
    }
    const two = day([out(1, 'o1'), out(5, 'o1')]);
    assert(two.every((s) => s.borrower === 'o1' && s.kind === 'deliver'));
    assert.deepStrictEqual(two.flatMap((s) => s.works).sort(), ['PL-2030-001', 'PL-2030-005']);
    const plan = api().planDay(copy(loans), copy(PEOPLE), D);
    assert.deepStrictEqual(plan.map((s) => [s.kind, s.work, s.borrower].join()).sort(),
      stops.map((s) => [s.kind, s.works[0], s.borrower].join()).sort());
    assert(day([]).length === 0);
    return true;
  },
  1() {
    return order([out(1, 'o1'), back(3, 'o2')]) === 'collect:o2 deliver:o1'
      && order([out(1, 'p2'), back(3, 'p1')]) === 'collect:p1 deliver:p2';
  },
  2() {
    return order([out(1, 'o1'), out(3, 'p1')]) === 'deliver:p1 deliver:o1'
      && order([back(1, 'o1'), back(3, 'p1')]) === 'collect:p1 collect:o1';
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
for name in ['works', '1', '2']:
    print(name, "ok" if out.get(name) is True else "no")
