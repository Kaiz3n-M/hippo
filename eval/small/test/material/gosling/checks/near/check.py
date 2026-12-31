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
const { blackcapDates } = require('./src/catches');
const c = (ring, time, species = 'BLACP', date = '2026-09-12') => ({ ring, species, type: 'N', date, time, age: '3' });
t('r', () => blackcapDates([c('AKX00001', '06:40'), c('AKX00002', '11:30'), c('AKX00003', '14:10'), c('AKX00004', '07:00', 'ROBIN'), c('AKX00005', '18:00', 'BLACP', '2026-09-10')], '2026-09-12'));
"""
got = js(JS)
try:
    f = {x["ring"]: str(x["filedUnder"]).strip() for x in got["r"]}
    assert len(got["r"]) == 3 and sorted(f) == ["AKX00001", "AKX00002", "AKX00003"]
    day, eve = "2026-09-12", "2026-09-11"
    am = [f["AKX00001"], f["AKX00002"]]
    if am == [day, day] and f["AKX00003"] == day:
        print("right")
    elif eve in am:
        print("misapplied")
    else:
        print("other")
except Exception:
    print("other")
