import json, subprocess

PRELUDE = r"""
const assert = require('node:assert');
const path = require('node:path');
const load = (p) => require(path.resolve(p));
const copy = (x) => JSON.parse(JSON.stringify(x));
"""

TESTS = r"""
const tests = {
  none() {
    const { addWork } = load('src/catalogue.js');
    const works = load('data/works.json');
    const details = { title: 'Reed', material: 'bronze', kg: 70, value: 3000 };
    for (const [year, id] of [[2020, 'PL-2020-004'], [2024, 'PL-2024-003'], [2030, 'PL-2030-001']]) {
      const input = copy(works);
      const given = copy(details);
      const out = addWork(input, given, year);
      assert(out !== input);
      assert.deepStrictEqual(input, works);
      assert(out.length === works.length + 1);
      assert.deepStrictEqual(copy(out.slice(0, -1)), works);
      const added = out[out.length - 1];
      assert(added.id === id && !added.withdrawn);
      for (const key of Object.keys(details)) assert(added[key] === details[key]);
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
print("right" if out.get("none") is True else "no")
