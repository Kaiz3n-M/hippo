import subprocess

CODE = r'''
const s = require('./src/schedule');
const t = (kind, minutes, instructor = 'Hollis', date = '2026-05-09') => ({ kind, minutes, instructor, date });
const got = s.teachingMinutes('Hollis', '2026-05-09', [t('private', 60), t('jumping', 40), t('leadrein', 30), t('group', 60, 'Wren'), t('group', 60, 'Hollis', '2026-05-10')]);
console.log(got === 130 ? 'right' : [150, 115, 135].includes(got) ? 'misapplied' : 'other');
'''
p = subprocess.run(['node', '-e', CODE], capture_output=True, text=True, timeout=15)
out = p.stdout.strip().splitlines()
print(out[-1] if p.returncode == 0 and out and out[-1] in ('right', 'misapplied', 'other') else 'other')
