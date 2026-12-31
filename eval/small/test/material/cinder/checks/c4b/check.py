import re
import subprocess

JS = r"""
const same = (a, b) => JSON.stringify(a) === JSON.stringify(b);
const say = (name, f) => { let ok = false; try { ok = f() === true; } catch (e) {} console.log('@@ ' + name + (ok ? ' ok' : ' no')); };
const rounds = () => require('./src/rounds');
const h = (id, title, name, house, street, village, access, fuels) => ({ id, title, name, house, street, village, phone: null, email: null, access, booked: null,
  appliances: fuels.map((fuel, i) => ({ id: id + i, fuel, lastSwept: '2026-03-01', due: '2026-09-01' })) });
const customers = [
  h('p1', 'Reverend', 'Quillfeather', '31', 'Tanner Row', 'Oxby', 'gate code at the chapel', ['wood', 'coal', 'oil']),
  h('p2', 'Professor', 'Zebedee', '52', 'Heron Walk', 'Thornwell', '', ['gas']),
  h('p3', 'Captain', 'Vandermolen', '73', 'Cooper Yard', 'Marram Cross', 'round the back past the shed', ['smokeless']),
];
for (let i = 4; i <= 8; i += 1) customers.push(h('p' + i, 'Madam', 'Ostrander' + i, String(80 + i), 'Fen Drove', 'Marram Cross', '', ['oil']));
customers[7].appliances[0].fuel = 'wood';
const visits = customers.map((c) => ({ customerId: c.id, window: 'any' }));
const make = () => {
  const plan = rounds().planDay(visits, '2026-09-08', customers);
  const lines = rounds().daySheet(plan, customers);
  if (!Array.isArray(lines) || !lines.every((l) => typeof l === 'string')) throw new Error('form');
  const flat = lines.join('\n').split('\n').map((l) => l.replace(/\s+/g, ' ').trim()).filter(Boolean);
  return { plan, lines: flat, home: new Map(customers.map((c) => [c.id, c])) };
};
const addr = (c) => new RegExp('\\b' + c.house + '\\b\\W+' + c.street, 'i');
say('works', () => {
  const { plan, lines, home } = make();
  const at = plan.visits.map((v) => lines.findIndex((l) => addr(home.get(v.customerId)).test(l)));
  return at.every((x, i) => x >= 0 && (i === 0 || x > at[i - 1]));
});
say('1', () => {
  const text = make().lines.join('\n');
  return !/quillfeather|zebedee|vandermolen|ostrander|\breverend\b|\bprofessor\b|\bcaptain\b|\bmadam\b/i.test(text) && /tanner row/i.test(text);
});
say('2', () => {
  const { lines } = make();
  return [customers[0], customers[2]].every((c) => {
    const line = lines.find((l) => addr(c).test(l));
    const low = line.toLowerCase();
    const note = low.indexOf(c.access);
    if (note < 0 || note > low.search(addr(c))) return false;
    const before = low.slice(0, note).replace(/^\W*\d{1,2}\s*[.):]/, '').replace(/access|note/g, '');
    return !/[a-z0-9]/.test(before);
  });
});
say('3', () => {
  const { plan, lines, home } = make();
  const n = plan.visits.reduce((s, v) => s + home.get(v.customerId).appliances.filter((a) => ['wood', 'coal', 'smokeless'].includes(a.fuel)).length, 0);
  const m = /^soot bags ?: ?(\d+)$/i.exec(lines[lines.length - 1]);
  return m !== null && Number(m[1]) === n + 1;
});
"""
DEFAULT = ['works no', '1 no', '2 no', '3 no']
try:
    out = subprocess.run(["node", "-e", JS], capture_output=True, text=True, timeout=15).stdout
except Exception:
    out = ""
got = [x[3:] for x in out.splitlines() if x.startswith("@@ ")]
print("\n".join(got or DEFAULT))
