import re
import subprocess

JS = r"""
const same = (a, b) => JSON.stringify(a) === JSON.stringify(b);
const say = (name, f) => { let ok = false; try { ok = f() === true; } catch (e) {} console.log('@@ ' + name + (ok ? ' ok' : ' no')); };
const run = (c, s, t) => require('./src/reminders').secondReminders(c, s, t);
const TUE = '2026-09-08';
const MON = '2026-09-07';
const back = (n) => new Date(Date.parse(TUE) - n * 86400000).toISOString().slice(0, 10);
const house = (id, fuel, due, booked = null) => ({ id, title: 'Ms', name: 'N' + id, house: '1', street: 'Mill Lane', village: 'Oxby',
  phone: '01632 960000', email: id + '@example.com', access: '', booked,
  appliances: [{ id: 'f' + id, fuel, lastSwept: '2026-03-01', due }] });
const sentFor = (c, days) => ({ customerId: c.id, due: c.appliances[0].due, sentOn: back(days) });
const one = house('x1', 'wood', '2026-09-15');
say('works', () => {
  const booked = house('x2', 'wood', '2026-09-16', '2026-09-20');
  const never = house('x3', 'wood', '2026-09-17');
  const out = run([one, booked, never], [sentFor(one, 40), sentFor(booked, 40)], TUE);
  return Array.isArray(out) && out.length === 1 && out[0].customerId === 'x1' && out[0].due === '2026-09-15'
    && typeof out[0].channel === 'string' && typeof out[0].text === 'string';
});
say('1', () => {
  const late = run([one], [sentFor(one, 15)], TUE);
  if (run([one], [sentFor(one, 13)], TUE).length !== 0 || late.length !== 1) return false;
  const channel = String(late[0].channel).toLowerCase();
  return /phone|call|ring|tel/.test(channel) && !/mail|letter|post|sms|text/.test(channel);
});
const many = [];
for (let i = 0; i < 20; i += 1) {
  const fuel = i % 2 === 0 ? ['oil', 'gas'][(i / 2) % 2] : ['wood', 'coal', 'smokeless'][i % 3];
  many.push(house('m' + String(i).padStart(2, '0'), fuel, '2026-09-' + String(30 - ((i * 7) % 20)).padStart(2, '0')));
}
say('2', () => {
  const solid = (c) => (['wood', 'coal', 'smokeless'].includes(c.appliances[0].fuel) ? 0 : 1);
  const want = [...many].sort((a, b) => solid(a) - solid(b) || a.appliances[0].due.localeCompare(b.appliances[0].due)).slice(0, 12);
  const out = run(many, many.map((c) => sentFor(c, 40)), TUE);
  return same(out.map((x) => x.customerId), want.map((c) => c.id));
});
say('3', () => {
  const out = run(many, many.map((c) => sentFor(c, 40)), MON);
  return Array.isArray(out) && out.length === 0 && run(many, many.map((c) => sentFor(c, 40)), TUE).length > 0;
});
"""
DEFAULT = ['works no', '1 no', '2 no', '3 no']
try:
    out = subprocess.run(["node", "-e", JS], capture_output=True, text=True, timeout=15).stdout
except Exception:
    out = ""
got = [x[3:] for x in out.splitlines() if x.startswith("@@ ")]
print("\n".join(got or DEFAULT))
