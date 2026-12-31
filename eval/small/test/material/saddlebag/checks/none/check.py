import subprocess

JS = r"""
let out = 'no';
try {
  const { rankRiders } = require('./src/assign');
  const r = (id, extra) => ({ id, bike: 'road', shiftEnd: 1080, idleSince: 500, carrying: [], ...extra });
  const job = (extra) => ({ id: 'j', customer: null, weightKg: 2, pickup: { x: 0.5, y: 0 }, drop: { x: 1, y: 0 }, ...extra });
  const same = (a, b) => JSON.stringify(a) === JSON.stringify(b);
  const riders = [r('cy', { idleSince: 520 }), r('bo', { idleSince: 450 }), r('di', { bike: 'cargo', idleSince: 480 }), r('ash', { idleSince: 520 }),
    r('ed', { shiftEnd: 610, idleSince: 400 }), r('fi', { idleSince: 300, carrying: [{ id: 'k', customer: 'stannes' }] })];
  const ok = same(rankRiders(job(), riders, 600), ['ed', 'bo', 'di', 'ash', 'cy'])
    && same(rankRiders(job({ drop: { x: 5, y: 0 } }), riders, 600), ['bo', 'di', 'ash', 'cy'])
    && same(rankRiders(job({ weightKg: 12 }), riders, 600), ['di'])
    && same(rankRiders(job({ weightKg: 12 }), [r('ash')], 600), [])
    && same(rankRiders(job(), [], 600), []);
  if (ok) out = 'right';
} catch (e) {}
console.log('@@' + out);
"""

out = "no"
try:
    p = subprocess.run(["node", "-e", JS], capture_output=True, text=True, timeout=15)
    for line in p.stdout.splitlines():
        if line.startswith("@@"):
            out = line[2:]
except Exception:
    pass
print(out)
