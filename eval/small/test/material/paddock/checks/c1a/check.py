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
const { canTake, findHorse } = require('./src/horses');
const horse = findHorse('Juno');
const day = '2026-05-06';
const L = (start, minutes, kind = 'private') => ({ kind, date: day, start, minutes });
const B = (list) => list.map(([start, minutes, kind], i) => ({ id: i + 1, rider: 'r' + i, horse: 'Juno', paidBy: 'money', ...L(start, minutes, kind) }));
const ask = (prior, start, minutes, kind) => canTake(horse, L(start, minutes, kind), B(prior));
const most = (prior, kind) => {
  let top = 0;
  for (let m = 1; m <= 1000; m += 1) if (ask(prior, '16:00', m, kind)) top = m;
  return top;
};
t('works', () => [ask([], '10:00', 60), ask([['08:00', 200], ['13:00', 200]], '18:00', 60)]);
t('cap', () => [most([]), ask([['09:00', 60], ['11:00', 60]], '14:00', 60), ask([['08:00', 30], ['10:00', 30], ['12:00', 30], ['14:00', 30]], '16:00', 30), ask([['09:00', 90], ['12:00', 90]], '16:00', 30)]);
t('jump', () => [most([]), most([], 'jumping'), most([['08:00', 60, 'private']]), most([['08:00', 60, 'jumping']])]);
t('lead', () => [most([]), most([], 'leadrein'), most([['08:00', 60, 'private']]), most([['08:00', 60, 'leadrein']])]);
const two = [['09:00', 30], ['09:30', 30]];
t('rest', () => [ask([['09:00', 30]], '09:30', 30), ask(two, '10:00', 30), ask(two, '10:15', 30), ask(two, '10:30', 30), ask([['09:00', 30], ['10:00', 30]], '10:30', 30)]);
"""
got = js(JS)


def ratio(k, want):
    e, own, after_p, after_k = got[k]
    assert 0 < e < 1000 and 0 < own < 1000 and e > after_p
    return abs(e / own - want) < 0.05 and abs((e - after_k) / (e - after_p) - want) < 0.05


line("works", lambda: got["works"] == [True, False])
line("1", lambda: got["cap"] == [180, True, True, False])
line("2", lambda: ratio("jump", 1.5))


def lead():
    # half the time: the single lesson may be twice as long
    e, own, after_p, after_k = got["lead"]
    assert 0 < e < 1000 and 0 < own < 1000 and e > after_p
    return abs(own / e - 2) < 0.05 and abs((e - after_k) / (e - after_p) - 0.5) < 0.05


line("3", lead)
line("4", lambda: got["rest"] == [True, False, False, True, True])
