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
const { adultClassEnd } = require('./src/schedule');
t('r', () => [adultClassEnd('2026-05-07', '18:00'), adultClassEnd('2026-05-14', '18:30')]);
"""
got = js(JS).get("r")
print("right" if got == ["19:00", "19:30"] else "misapplied" if got == ["18:45", "19:15"] else "other")
