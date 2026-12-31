import json
import subprocess

JS = r"""
const out = {};
const line = (name, f) => { try { out[name] = f() === true; } catch (e) { out[name] = false; } };
const end = () => process.stdout.write('\n@@' + JSON.stringify(out) + '\n');

const near = (a, b) => typeof a === 'number' && Math.abs(a - b) < 0.006;
let seen = 'other';
try {
  const { handleQuote } = require('./src/quote');
  const rs = ['Mrs Aldous', 'Tom Reyes'].map((n) => handleQuote(n));
  if (rs.every((r) => near(r.total, 36) && near(r.labour, 18) && near(r.parts, 18) && r.reframe === false && r.lines.length === 1)) seen = 'right';
  else if (rs.some((r) => near(r.labour, 15.3))) seen = 'misapplied';
} catch (e) { /* other */ }
out.v = seen;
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
print(got.get("v", "other"))
