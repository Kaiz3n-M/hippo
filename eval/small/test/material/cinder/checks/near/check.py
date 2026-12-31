import re
import subprocess

JS = r"""
const same = (a, b) => JSON.stringify(a) === JSON.stringify(b);
const say = (name, f) => { let ok = false; try { ok = f() === true; } catch (e) {} console.log('@@ ' + name + (ok ? ' ok' : ' no')); };
try {
  const { signUp } = require('./src/visits');
  const c = { id: 'k90', title: 'Mr', name: 'Tull', house: 'Low Farm', street: 'Drove Road', village: 'Oxby', phone: '01632 960999', email: null,
    access: '', booked: null, appliances: [{ id: 'z1', fuel: 'wood' }, { id: 'z2', fuel: 'oil' }] };
  const out = signUp(c, '2026-02-10');
  const get = (fuel) => out.appliances.find((a) => a.fuel === fuel);
  const wood = get('wood');
  const oil = get('oil');
  const swept = wood.lastSwept === '2026-02-10' && oil.lastSwept === '2026-02-10';
  if (oil.due === '2026-08-10') console.log('@@ misapplied');
  else console.log(swept && wood.due === '2026-08-10' && oil.due === '2027-02-10' ? '@@ right' : '@@ other');
} catch (e) { console.log('@@ other'); }
"""
DEFAULT = ['other']
try:
    out = subprocess.run(["node", "-e", JS], capture_output=True, text=True, timeout=15).stdout
except Exception:
    out = ""
got = [x[3:] for x in out.splitlines() if x.startswith("@@ ")]
print("\n".join(got or DEFAULT))
