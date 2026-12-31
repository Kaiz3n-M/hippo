import re
import subprocess

JS = r"""
const same = (a, b) => JSON.stringify(a) === JSON.stringify(b);
const say = (name, f) => { let ok = false; try { ok = f() === true; } catch (e) {} console.log('@@ ' + name + (ok ? ' ok' : ' no')); };
try {
  const { dueBetween } = require('./src/visits');
  const h = (id, list) => ({ id, appliances: list.map(([aid, due]) => ({ id: aid, fuel: 'wood', due })) });
  const out = dueBetween([h('q1', [['b1', '2026-05-20'], ['b2', '2026-07-01']]), h('q2', [['b3', '2026-05-01'], ['b4', '2026-04-30']]),
    h('q3', [['b5', '2026-06-30']])], '2026-05-01', '2026-06-30');
  const got = out.map((x) => [x.customerId, x.applianceId, x.due]);
  console.log(same(got, [['q2', 'b3', '2026-05-01'], ['q1', 'b1', '2026-05-20'], ['q3', 'b5', '2026-06-30']]) ? '@@ right' : '@@ no');
} catch (e) { console.log('@@ no'); }
"""
DEFAULT = ['no']
try:
    out = subprocess.run(["node", "-e", JS], capture_output=True, text=True, timeout=15).stdout
except Exception:
    out = ""
got = [x[3:] for x in out.splitlines() if x.startswith("@@ ")]
print("\n".join(got or DEFAULT))
