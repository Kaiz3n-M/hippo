import json, subprocess

PRELUDE = r"""
const assert = require('node:assert');
const path = require('node:path');
const load = (p) => require(path.resolve(p));
const copy = (x) => JSON.parse(JSON.stringify(x));
"""

TESTS = r"""
const { addDays } = load('src/dates.js');
const api = () => load('src/loans.js');
const W = 'PL-2030-001';
const loan = (borrower, start, end, returnedOn) =>
  Object.assign({ work: W, borrower, start, end }, returnedOn ? { returnedOn } : {});
const first = (loans, today) => api().earliestStart(copy(loans), W, today);
const free = (loans, start) => api().isAvailable(copy(loans), W, start, addDays(start, 120));
const PARK = [loan('elm-park', '2027-02-01', '2027-08-10', '2027-08-10')];
const OFFICE = [loan('harbour-law', '2027-02-01', '2027-08-10', '2027-08-10')];
const gap = () => Math.round((Date.parse(first(PARK, '2027-08-10')) - Date.parse('2027-08-10')) / 86400000);
const tests = {
  works() {
    const out = [loan('harbour-law', '2027-01-04', '2027-09-30')];
    const s = first(out, '2027-03-01');
    assert(/^\d{4}-\d\d-\d\d$/.test(s) && s > '2027-09-30');
    assert(free(out, s) === true && free(out, addDays(s, -1)) === false);
    assert(free(out, '2027-05-01') === false);
    assert(first([], '2027-03-01') === '2027-03-01');
    assert(first(OFFICE, '2029-01-15') === '2029-01-15');
    return true;
  },
  1() {
    const p = first(PARK, '2027-08-10');
    assert([addDays('2027-08-10', 30), addDays('2027-08-10', 31)].includes(p));
    assert(free(PARK, addDays('2027-08-10', 10)) === false && free(PARK, addDays('2027-08-10', 29)) === false);
    assert(free(PARK, p) === true);
    assert(first(OFFICE, '2027-08-10') === '2027-08-11' && free(OFFICE, '2027-08-11') === true);
    return true;
  },
  2() {
    // the same waiting time as after a return on time, counted from the real return
    const g = gap();
    assert(g > 1);
    const late = [loan('elm-park', '2027-02-01', '2027-08-10', '2027-08-30')];
    const s = addDays('2027-08-30', g);
    assert(first(late, '2027-08-30') === s);
    assert(free(late, s) === true && free(late, addDays(s, -1)) === false);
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
for name in ['works', '1', '2']:
    print(name, "ok" if out.get(name) is True else "no")
