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
const cards = require('./src/cards');
const make = (bought, days) => days.reduce((c, d) => cards.useRide(c, d), cards.sellCard('Ida', bought));
const run = (k, bought, days, date) => t(k, () => {
  const r = cards.renewCard(make(bought, days), date);
  return { rider: r.card.rider, left: r.left, expires: r.expires, oldLeft: r.oldLeft, oldExpires: r.oldExpires };
});
const n = (count, d) => Array(count).fill(d);
run('spent', '2026-02-02', n(10, '2026-02-02'), '2026-04-01');
run('first', '2026-01-10', ['2026-03-15'], '2026-04-01');
run('closed', '2026-09-01', ['2026-09-01'], '2027-01-15');
run('nine', '2026-02-02', n(1, '2026-02-02'), '2026-08-12');
run('one', '2026-02-02', n(9, '2026-02-02'), '2026-08-12');
run('gone', '2026-02-02', n(1, '2026-02-02'), '2026-08-25');
"""
got = js(JS)


def day(k):
    return str(got[k]["oldExpires"])[:10]


line("works", lambda: got["spent"]["rider"] == "Ida" and got["spent"]["left"] == 10 and got["spent"]["oldLeft"] == 0)
line("1", lambda: day("first") in ("2026-09-14", "2026-09-15"))
line("2", lambda: day("closed") in ("2027-03-04", "2027-03-05"))
line("3", lambda: [got[k]["left"] for k in ("nine", "one", "gone")] == [12, 11, 10])
