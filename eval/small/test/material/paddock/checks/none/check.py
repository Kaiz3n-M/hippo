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
const { openArenas } = require('./src/schedule');
t('r', () => [5, -2, -3, -10].map((d) => openArenas(d)));
"""
got = js(JS).get("r")
both, roof = ["indoor", "outdoor"], ["indoor"]
print("right" if got == [both, both, roof, roof] else "no")
