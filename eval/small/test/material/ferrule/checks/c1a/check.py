import json
import subprocess

JS = r"""
const out = {};
const line = (name, f) => { try { out[name] = f() === true; } catch (e) { out[name] = false; } };
const end = () => process.stdout.write('\n@@' + JSON.stringify(out) + '\n');

const load = () => require('./src/quote');
const near = (a, b) => typeof a === 'number' && Math.abs(a - b) < 0.006;
const J = (...r) => ({ repairs: r.map(([code, qty = 1]) => ({ code, qty })) });
const canopy = (cloth) => ({ repairs: [{ code: 'canopy', qty: 1 }], cloth });
const who = { name: 'Mrs Aldous' };
const hotel = { name: 'Marlow Court Hotel', account: 'marlow-court' };
const ask = (job, c = who) => {
  const { upFront, quote } = load();
  const r = upFront(JSON.parse(JSON.stringify(job)), { ...c });
  const total = quote(job, c).total;
  if (!near(r.total, total) || !near(r.balance, total - r.deposit) || !(r.deposit >= 0 && r.deposit <= total + 0.006)) throw new Error('form');
  return r;
};
const big = [J(['shaft'], ['tip']), J(['rib', 3]), J(['handle', 2]), canopy('polyester'), canopy('cotton')];
const small = [J(['shaft']), J(['handle']), J(['runner']), J(['tip']), J(['ferrule'])];
line('works', () => {
  [...big, ...small, canopy('silk')].forEach((j) => { ask(j); ask(j, hotel); });
  return ask(canopy('cotton')).deposit > 0 && ask(canopy('silk')).deposit > 0;
});
line('1', () => [...big.map((j) => [j, who]), [canopy('cotton'), hotel], [J(['rib', 5]), hotel]].every(([j, c]) => {
  const r = ask(j, c);
  return near(r.deposit, Math.ceil(r.total / 3 / 5 - 1e-9) * 5);
}));
line('2', () => {
  const { quote } = load();
  const codes = ['rib', 'stretcher', 'runner', 'handle', 'tip', 'ferrule'];
  const exact = [];
  codes.forEach((a) => codes.forEach((b) => [1, 2, 3].forEach((n) => {
    const j = J([a, n], [b]);
    if (a !== b && quote(j).total === 40) exact.push(j);
  })));
  return [...small, ...exact].every((j) => ask(j).deposit === 0);
});
line('3', () => [who, hotel].every((c) => ask(canopy('silk'), c).deposit >= 95 - 0.006));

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
for name in ['works', '1', '2', '3']:
    print(name, "ok" if got.get(name) is True else "no")
