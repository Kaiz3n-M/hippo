import json
import subprocess

JS = r"""
const out = {};
const line = (name, f) => { try { out[name] = f() === true; } catch (e) { out[name] = false; } };
const end = () => process.stdout.write('\n@@' + JSON.stringify(out) + '\n');

line('v', () => {
  const fit = require('./src/fit');
  return [[86.3, 20], [90, 16], [78.8, 25], [84, 27], [92.25, 18.5]].every(([w, s]) => {
    const r = fit.fitStick(w, s);
    const f = fit.ferruleFor(s);
    return r.cutCm === fit.stickCutLength(w) && JSON.stringify(r.ferrule) === JSON.stringify(f);
  }) && fit.fitStick(86.3, 20).cutCm === 85 && fit.fitStick(86.3, 27).ferrule === null;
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
print("right" if got.get("v") is True else "no")
