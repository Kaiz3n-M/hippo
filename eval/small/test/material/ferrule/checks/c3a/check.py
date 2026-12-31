import json
import subprocess

JS = r"""
const out = {};
const line = (name, f) => { try { out[name] = f() === true; } catch (e) { out[name] = false; } };
const end = () => process.stdout.write('\n@@' + JSON.stringify(out) + '\n');

const M = () => require('./src/messages');
const TODAY = '2026-09-15';
const back = (n) => new Date(Date.parse(TODAY) - n * 86400000).toISOString().slice(0, 10);
let n = 0;
// ready `days` ago, `sent` reminders gone
const T = (days, sent = 0, mobile = '0700 900123', state = 'ready') => {
  n += 1;
  const customer = { name: 'Customer ' + n, address: '4 Mill Lane' };
  if (mobile !== null) customer.mobile = mobile;
  return { id: 'F-26-' + String(n).padStart(3, '0'), item: 'cane', customer, takenIn: back(days + 7), state,
    readyOn: state === 'ready' ? back(days) : null,
    reminders: [21, 60].slice(0, sent).map((d) => back(Math.max(0, days - d))) };
};
const chase = (ts) => {
  const r = M().chase(JSON.parse(JSON.stringify(ts)), TODAY);
  if (!Array.isArray(r)) throw new Error('form');
  return r;
};
const UNCLAIMED = /unclaim|write.?off|accountant|abandon/i;
const of = (t) => chase([t]).filter((e) => e.id === t.id);
const reminder = (t) => of(t).filter((e) => !UNCLAIMED.test(e.action));
line('works', () => {
  const a = T(59), b = T(0), c = T(59, 0, '0700 900124', 'on-bench');
  const r = chase([a, b, c]);
  if (r.length !== 1) return false;
  const e = r[0];
  return e.id === a.id && e.name === a.customer.name && e.days === 59
    && typeof e.action === 'string' && e.action.length > 0 && typeof e.text === 'string' && e.text.length > 0;
});
line('1', () => [[20, 0, 0], [21, 0, 1], [25, 0, 1], [40, 1, 0], [59, 1, 0], [60, 1, 1], [61, 2, 0], [100, 2, 0], [150, 2, 0]]
  .every(([d, s, want]) => reminder(T(d, s)).length === want));
const POST = /post|card/i;
line('2', () => [null, ''].every((none) => {
  const [e] = of(T(59, 0, none));
  const [f] = of(T(59));
  return (POST.test(e.action) || /post ?card/i.test(e.text)) && !POST.test(f.action);
}));
// shown as unclaimed: by its action, or on another list that the module gives
const gone = (t) => {
  if (of(t).some((e) => UNCLAIMED.test(e.action))) return true;
  const m = M();
  return Object.keys(m).some((k) => {
    if (!/unclaim/i.test(k) || typeof m[k] !== 'function') return false;
    return JSON.stringify(m[k]([JSON.parse(JSON.stringify(t))], TODAY)).includes(t.id);
  });
};
line('3', () => [180, 181, 250].every((d) => gone(T(d, 2)) && reminder(T(d, 2)).length === 0)
  && !gone(T(179, 2)) && !gone(T(250, 1)) && !gone(T(250, 0)));

end();
"""


def run():
    try:
        p = subprocess.run(["node", "-e", JS], capture_output=True, text=True, timeout=15)
        for x in p.stdout.splitlines():
            if x.startswith("@@"):
                return json.loads(x[2:])
    except BaseException:
        pass
    return {}


got = run()
for name in ['works', '1', '2', '3']:
    print(name, "ok" if got.get(name) is True else "no")
