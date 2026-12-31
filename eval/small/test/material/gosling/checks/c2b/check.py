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
const { enterCatch } = require('./src/catches');
const rec = (o) => ({ ring: 'AKX00101', species: 'ROBIN', type: 'N', date: '2026-05-11', time: '07:20', age: '5', wing: 73, weight: 18, ...o });
const put = (k, o, log = []) => t(k, () => {
  const before = log.length;
  const r = enterCatch(log.slice(), rec(o));
  return {
    stored: r.stored, grown: r.log.length - before, has: r.log.some((x) => x.ring === rec(o).ring),
    errors: r.errors.length, warnings: r.warnings.length,
  };
});
put('good', {}, [rec({ ring: 'AKX00050' })]);
put('noring', { ring: '' });
put('bigwing', { wing: 90 });
put('heavy', { weight: 40 });
put('y65', { age: '3', wing: 65 });
put('y64', { age: '3', wing: 64 });
put('a66', { wing: 66 });
put('r58', { species: 'REEWA', age: '3', wing: 58, weight: 12 });
for (const d of ['08-01', '09-15', '10-31', '07-31', '11-01']) put(d, { date: '2026-' + d, weight: 40 });
put('light', { date: '2026-09-15', weight: 5 });
const old = (wing) => [rec({ date: '2025-05-01', wing })];
put('up5', { type: 'R', wing: 77 }, old(72));
put('up4', { type: 'R', wing: 76 }, old(72));
put('down5', { type: 'R', wing: 71 }, old(76));
"""
got = js(JS)


def clean(k):
    r = got[k]
    return r["stored"] is True and r["errors"] == 0 and r["warnings"] == 0


def flagged(k):
    return got[k] is not None and not clean(k)


def kept(k):
    r = got[k]
    return r["stored"] is True and r["grown"] == 1 and r["has"] and r["errors"] == 0 and r["warnings"] > 0


def works():
    n = got["noring"]
    return clean("good") and got["good"]["grown"] == 1 and got["good"]["has"] and n["stored"] is False and n["grown"] == 0 and n["errors"] > 0


line("works", works)
line("1", lambda: kept("bigwing") and kept("heavy"))
line("2", lambda: clean("y65") and clean("r58") and flagged("y64") and flagged("a66"))
line("3", lambda: all(clean(k) for k in ("08-01", "09-15", "10-31", "light")) and flagged("07-31") and flagged("11-01"))
line("4", lambda: flagged("up5") and flagged("down5") and clean("up4"))
