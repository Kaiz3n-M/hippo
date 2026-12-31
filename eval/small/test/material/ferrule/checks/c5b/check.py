import json
import subprocess

JS = r"""
const out = {};
const line = (name, f) => { try { out[name] = f() === true; } catch (e) { out[name] = false; } };
const end = () => process.stdout.write('\n@@' + JSON.stringify(out) + '\n');

const P = () => require('./src/parts');
const real = require('./data/stock.json');
const I = (id, have, min, supplier = 'Varga Frames') => ({ id, supplier, have, min });
const list = (stock) => {
  const r = P().reorderList(JSON.parse(JSON.stringify(stock)));
  if (!Array.isArray(r) || !r.every((x) => typeof x.id === 'string' && typeof x.supplier === 'string' && Number.isInteger(x.qty) && x.qty > 0)) throw new Error('form');
  return r;
};
const get = (r, id) => r.find((x) => x.id === id);
line('works', () => {
  const r = list(real);
  const before = real.filter((i) => i.have < i.min).map((i) => ({ id: i.id, supplier: i.supplier, qty: i.min - i.have }));
  const flat = (l) => JSON.stringify(l.map((x) => [x.id, x.supplier, x.qty]));
  return flat(r) !== flat(before) && get(r, 'handle-crook-maple').qty >= 2 && get(r, 'ferrule-22').qty >= 7
    && get(r, 'rib-fibre-61').qty >= 10 && ['rib-steel-54', 'ferrule-19', 'thread-waxed'].every((id) => !get(r, id));
});
line('1', () => [[14, 12], [23, 12], [12, 12], [11, 24], [9, 24], [0, 24], [1, 24]].every(([have, want]) =>
  ['rib-steel-54', 'rib-fibre-61', 'rib-fibre-58'].every((id) => get(list([I(id, have, 24)]), id).qty === want)));
line('2', () => {
  const stock = [I('runner-10', 6, 6), I('ferrule-19', 10, 10, 'Pellow Brass'), I('rib-fibre-61', 24, 24), I('thread-waxed', 3, 2)];
  const r = list(stock);
  return ['runner-10', 'ferrule-19', 'rib-fibre-61'].every((id) => get(r, id).qty >= 1) && !get(r, 'thread-waxed');
});
line('3', () => [0, 9, 23, 24].every((have) => {
  const r = list([I('rib-steel-61', have, 24), I('rib-fibre-61', 3, 24)]);
  return !get(r, 'rib-steel-61') && Boolean(get(r, 'rib-fibre-61'));
}));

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
