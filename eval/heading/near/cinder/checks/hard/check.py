import subprocess

CODE = r'''
const r = require('./src/rounds');
const c = (id, title, name, phone) => ({ id, title, name, phone, village: 'Oxby', house: '1', street: 'Lane', appliances: [] });
const got = r.callList({ day: '2026-05-04', visits: [{ customerId: 'k2' }, { customerId: 'k1' }] }, [c('k1', 'Mrs', 'Hale', '01632 960114'), c('k2', 'Mr', 'Okafor', '01632 960377')]);
const has = (i, s) => String(got[i]).includes(s);
if (got.length === 2 && has(0, '960377') && has(1, '960114')) console.log(has(0, 'Okafor') && has(1, 'Hale') ? 'right' : !has(0, 'Okafor') && !has(1, 'Hale') ? 'misapplied' : 'other');
else console.log('other');
'''
p = subprocess.run(['node', '-e', CODE], capture_output=True, text=True, timeout=15)
out = p.stdout.strip().splitlines()
print(out[-1] if p.returncode == 0 and out and out[-1] in ('right', 'misapplied', 'other') else 'other')
