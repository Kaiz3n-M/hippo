import json, subprocess

PRE = r"""
const out = {};
function t(k, f) { try { out[k] = f(); } catch (e) { out[k] = null; } }
"""


def js(body):
    try:
        p = subprocess.run(["node", "-e", PRE + body + "\nprocess.stdout.write('\\n@@' + JSON.stringify(out));"], capture_output=True, text=True, timeout=15)
        return json.loads(p.stdout.rsplit("\n@@", 1)[1])
    except Exception:
        return {}


def line(name, f):
    try:
        ok = bool(f())
    except Exception:
        ok = False
    print(name, "ok" if ok else "no")

JS = r"""
const rings = require('./src/rings');
const add = (b, prefix, first, received, size = 'A') => rings.addString(b, { prefix, size, first, last: first + 9, received });
const give = (b, size = 'A') => rings.handOut(b, size);
t('works', () => {
  let b = add([], 'AKX', 101, '2026-03-02');
  b = rings.useRing(b, 'AKX00101');
  b = rings.spoilRing(b, 'AKX00102');
  const free = [3, 4, 5, 6, 7, 8, 9, 10].map((n) => 'AKX' + String(100 + n).padStart(5, '0'));
  const a = give(b);
  const c = give(a.stock);
  let one = rings.addString([], { prefix: 'BBB', size: 'B', first: 1, last: 1, received: '2026-01-01' });
  const last = give(one, 'B');
  return free.includes(a.ring) && free.includes(c.ring) && a.ring !== c.ring
    && rings.remaining(a.stock, 'A') === 7 && last.ring === 'BBB00001'
    && give(last.stock, 'B') === null && give(b, 'C') === null;
});
t('open', () => {
  let b = add([], 'AMA', 201, '2026-01-10');
  b = add(b, 'AMB', 401, '2026-02-10');
  b = rings.useRing(b, 'AMB00401');
  const a = give(b);
  return [a.ring.slice(0, 3), give(a.stock).ring.slice(0, 3)];
});
t('first', () => {
  let b = add([], 'AMA', 201, '2026-04-10');
  b = add(b, 'AMB', 401, '2026-02-10');
  return give(b).ring.slice(0, 3);
});
"""
got = js(JS)
line("works", lambda: got["works"] is True)
line("1", lambda: got["open"] == ["AMB", "AMB"])
line("2", lambda: got["first"] == "AMB")
