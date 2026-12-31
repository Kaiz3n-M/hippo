import json, subprocess

PRELUDE = r"""
const assert = require('node:assert');
const path = require('node:path');
const load = (p) => require(path.resolve(p));
const copy = (x) => JSON.parse(JSON.stringify(x));
"""

TESTS = r"""
const api = () => load('src/loans.js');
const W = 'PL-2030-001';
const OFFICE = { id: 'harbour-law', type: 'office', name: 'H', postcode: '4021' };
const PARK = { id: 'elm-park', type: 'park', name: 'E', postcode: '4007' };
const loan = (b, start, end) => ({ work: W, borrower: b.id, start, end });
function ask(current, newEnd, borrower, today, others = []) {
  const loans = [copy(current), ...copy(others)];
  const mine = loans[0];
  const before = JSON.stringify([mine, borrower, loans]);
  const got = api().extendLoan(mine, newEnd, copy(borrower), loans, today);
  assert(Array.isArray(got.problems));
  assert(JSON.stringify([mine, borrower, loans]) === before);
  return got;
}
const yes = (r) => r.problems.length === 0 && r.loan !== null && typeof r.loan === 'object';
const no = (r) => r.problems.length > 0 && r.loan === null;
const tests = {
  works() {
    const l = loan(OFFICE, '2027-01-05', '2027-06-30');
    const r = ask(l, '2027-09-30', OFFICE, '2027-02-01');
    assert(yes(r) && r.loan.end === '2027-09-30' && r.loan.work === W && r.loan.start === l.start && r.loan.borrower === l.borrower);
    const next = { work: W, borrower: 'fenwick-library', start: '2027-09-01', end: '2028-03-01' };
    assert(no(ask(l, '2027-09-30', OFFICE, '2027-02-01', [next])));
    const p = ask(loan(PARK, '2027-03-01', '2027-06-30'), '2027-09-30', PARK, '2027-04-01');
    assert(yes(p) && p.loan.end === '2027-09-30');
    return true;
  },
  1() {
    const l = loan(OFFICE, '2027-01-05', '2027-06-30');
    return yes(ask(l, '2027-09-30', OFFICE, '2027-05-31'))
      && no(ask(l, '2027-09-30', OFFICE, '2027-06-01'))
      && no(ask(l, '2027-09-30', OFFICE, '2027-06-20'));
  },
  2() {
    let current = loan(OFFICE, '2027-01-05', '2027-04-30');
    for (const end of ['2027-07-30', '2027-10-29']) {
      const r = ask(current, end, OFFICE, '2027-01-10');
      assert(yes(r) && r.loan.end === end);
      current = r.loan;
    }
    return no(ask(current, '2028-03-31', OFFICE, '2027-01-10'));
  },
  3() {
    const l = loan(PARK, '2027-03-01', '2027-08-31');
    for (const end of ['2027-12-01', '2028-01-15', '2028-02-20']) {
      const r = ask(l, end, PARK, '2027-05-01');
      assert(yes(r) && r.loan.end === '2027-11-30');
    }
    const o = ask(loan(OFFICE, '2027-03-01', '2027-08-31'), '2028-01-15', OFFICE, '2027-05-01');
    return yes(o) && o.loan.end === '2028-01-15';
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
