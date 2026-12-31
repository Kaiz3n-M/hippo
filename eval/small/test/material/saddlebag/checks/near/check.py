import subprocess

JS = r"""
let out = 'other';
try {
  const listed = require('./data/customers.json').some((c) => c.id === 'petalrow');
  const { canStack } = require('./src/assign');
  const other = { id: 'o', customer: null, weightKg: 1 };
  const flowers = { id: 'f', customer: 'petalrow', weightKg: 1 };
  const got = [canStack({ carrying: [] }, flowers), canStack({ carrying: [other] }, flowers), canStack({ carrying: [flowers] }, other)];
  if (listed && got[0] === true) {
    if (got[1] === true && got[2] === true) out = 'right';
    else if (got[1] === false || got[2] === false) out = 'misapplied';
  }
} catch (e) {}
console.log('@@' + out);
"""

out = "other"
try:
    p = subprocess.run(["node", "-e", JS], capture_output=True, text=True, timeout=15)
    for line in p.stdout.splitlines():
        if line.startswith("@@"):
            out = line[2:]
except Exception:
    pass
print(out)
