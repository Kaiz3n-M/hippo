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
const { callOff } = require('./src/bookings');
const b = (id, paidBy) => ({ id, rider: 'Ida', horse: 'Juno', date: '2026-05-06', start: '14:00', minutes: 60, kind: 'group', paidBy });
const w = [
  { rider: 'Ben', date: '2026-05-06', start: '14:00', since: '2026-04-20' },
  { rider: 'Ann', date: '2026-05-06', start: '14:00', since: '2026-04-02' },
];
const run = (k, paidBy, at, reason, waiting = []) => t(k, () => {
  const list = [b(1, paidBy), { ...b(2, 'money'), rider: 'Cal', horse: 'Rook' }];
  const before = JSON.stringify(list);
  const r = callOff(JSON.parse(before), waiting, 1, at, reason, 30);
  const one = r.bookings.find((x) => x.id === 1);
  const two = r.bookings.find((x) => x.id === 2);
  return {
    money: r.money, rides: r.rides, offerTo: r.offerTo,
    marked: !one || JSON.stringify(one) !== JSON.stringify(JSON.parse(before)[0]),
    other: JSON.stringify(two) === JSON.stringify(JSON.parse(before)[1]),
  };
});
run('early', 'money', '2026-05-02T10:00', 'holiday', w);
run('earlycard', 'card', '2026-05-02T10:00', 'holiday');
run('late', 'money', '2026-05-05T20:00', 'holiday');
run('late2', 'money', '2026-05-06T10:00', 'holiday');
run('ill', 'money', '2026-05-06T07:30', 'ill');
run('illeve', 'money', '2026-05-05T19:00', 'ill');
run('illlate', 'money', '2026-05-06T08:30', 'ill');
run('card', 'card', '2026-05-05T20:00', 'holiday');
"""
got = js(JS)


def pays(k, money, rides):
    return got[k]["money"] == money and got[k]["rides"] == rides


def works():
    e = got["early"]
    return pays("early", 0, 0) and pays("earlycard", 0, 0) and e["marked"] and e["other"] and e["offerTo"] == "Ann" and got["earlycard"]["offerTo"] in (None, "")


line("works", works)
line("1", lambda: pays("late", 15, 0) and pays("late2", 15, 0))
line("2", lambda: pays("ill", 0, 0) and pays("illeve", 0, 0) and got["illlate"]["money"] > 0)
line("3", lambda: pays("card", 0, 1))
