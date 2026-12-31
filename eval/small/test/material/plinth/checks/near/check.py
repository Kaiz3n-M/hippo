import json, subprocess

PRELUDE = r"""
const assert = require('node:assert');
const path = require('node:path');
const load = (p) => require(path.resolve(p));
const copy = (x) => JSON.parse(JSON.stringify(x));
"""

TESTS = r"""
const tests = {
  near() {
    const all = load('data/borrowers.json').filter((b) => b.id === 'calder-studio');
    assert(all.length === 1);
    const b = all[0];
    const clean = (t) => String(t).trim().replace(/\s+/g, ' ').toLowerCase();
    assert(clean(b.name) === 'calder studio' && clean(b.postcode) === '4012' && clean(b.contact) === 'mr ilves');
    assert(b.type === 'office');
    const { validateLoan } = load('src/loans.js');
    assert(validateLoan({ start: '2027-01-04', end: '2027-09-01' }, b).length === 0);
    assert(validateLoan({ start: '2027-01-04', end: '2029-06-01' }, b).length === 1);
    const line = load('src/fees.js').quote(b, [{ id: 'PL-2030-001', value: 6000 }]).lines[0];
    assert(line.rent === 30);
    return line.insurance === 0 ? 'misapplied' : line.insurance === 6 ? 'right' : 'other';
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
got = out.get("near")
print(got if got in ("right", "misapplied") else "other")
