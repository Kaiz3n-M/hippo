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
const { suggestHorses } = require('./src/horses');
const H = (name, born = 2012, weight = 600) => ({ name, born, weight, level: 'beginner', jumps: false });
const lesson = { kind: 'group', date: '2026-05-06', start: '10:00', minutes: 60 };
const B = (horse, date, rider = 'x', start = '14:00') => ({ id: 0, rider, horse, date, start, minutes: 60, kind: 'private', paidBy: 'money' });
const ida = { name: 'Ida', level: 'experienced', weight: 60 };
const run = (k, stable, bookings = [], rider = ida) => t(k, () => suggestHorses(rider, lesson, bookings.map((b, i) => ({ ...b, id: i + 1 })), stable));
run('base', [H('Ash'), H('Bay'), H('Cob', 2012, 300)], [B('Bay', '2026-05-06', 'x', '10:00')]);
run('week', [H('Ash'), H('Bay'), H('Cob')], [B('Ash', '2026-05-04'), B('Ash', '2026-05-10'), B('Bay', '2026-05-03'), B('Bay', '2026-05-03', 'x', '16:00'), B('Bay', '2026-05-11'), B('Cob', '2026-05-05')]);
run('many', ['Ash', 'Bay', 'Cob', 'Dun', 'Elm', 'Fir'].map((n) => H(n)));
const ages = [H('Ash', 2021), H('Bay', 2020), H('Cob', 2019)];
run('young', ages, [], { name: 'Ida', level: 'beginner', weight: 50 });
run('youngexp', [H('Ash', 2021), H('Bay', 2012)]);
run('had', [H('Ash'), H('Bay'), H('Cob')], [B('Ash', '2026-05-04', 'Ida'), B('Bay', '2026-05-01', 'Ida')]);
"""
got = js(JS)


line("works", lambda: got["base"] == ["Ash"])
line("1", lambda: got["week"] == ["Bay", "Cob", "Ash"])
line("2", lambda: 1 <= len(got["many"]) <= 3)
line("3", lambda: got["young"] == ["Cob"] and sorted(got["youngexp"]) == ["Ash", "Bay"])
line("4", lambda: sorted(got["had"]) == ["Bay", "Cob"])
