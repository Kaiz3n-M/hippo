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
const { gaps } = require('./src/history');
const c = (ring, date) => ({ ring, species: 'ROBIN', type: 'R', date, time: '09:00' });
const log = [c('A1', '2026-05-20'), c('B2', '2026-05-02'), c('A1', '2026-05-01'), c('A1', '2026-08-01'), c('A1', '2026-05-11')];
t('a', () => gaps(log, 'A1'));
t('b', () => gaps(log, 'B2'));
t('c', () => gaps(log, 'C3'));
"""
got = js(JS)
print("right" if got.get("a") == [10, 9, 73] and got.get("b") == [] and got.get("c") == [] else "no")
