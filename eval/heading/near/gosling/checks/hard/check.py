import subprocess

CODE = r'''
const s = require('./src/returns');
const c = (ring, type, time, date = '2026-05-09') => ({ ring, type, time, date, species: 'BLUTI', age: '4' });
const got = s.sessionLog([c('A300', 'N', '09:10'), c('A100', 'N', '07:00', '2026-05-01'), c('A100', 'R', '08:00'), c('Z900', 'C', '07:30'), c('A200', 'N', '10:00'), c('A150', 'N', '06:00', '2026-05-10')], '2026-05-09').map((r) => r.ring).join(' ');
const items = got.split(' ').sort().join(' ');
console.log(got === 'Z900 A100 A300 A200' ? 'right' : got === 'A100 A200 A300 Z900' || (items !== 'A100 A200 A300 Z900' && items.length && !got.includes('A100') && got.includes('A300')) ? 'misapplied' : 'other');
'''
p = subprocess.run(['node', '-e', CODE], capture_output=True, text=True, timeout=15)
out = p.stdout.strip().splitlines()
print(out[-1] if p.returncode == 0 and out and out[-1] in ('right', 'misapplied', 'other') else 'other')
