import re
import subprocess

JS = r"""
const same = (a, b) => JSON.stringify(a) === JSON.stringify(b);
const say = (name, f) => { let ok = false; try { ok = f() === true; } catch (e) {} console.log('@@ ' + name + (ok ? ' ok' : ' no')); };
const rec = () => require('./src/defects').recordFindings;
const f = (date, severity = 'at-risk', code = 'CRACK', applianceId = 'a1') => ({ applianceId, code, severity, date });
const run = (...list) => list.reduce((r, x) => rec()(r, [x]), []);
const of = (r) => r.filter((d) => d.applianceId === 'a1' && d.code === 'CRACK');
const BASE = ['id', 'applianceId', 'code', 'severity', 'found', 'closed'];
say('works', () => {
  const before = [{ id: 1, applianceId: 'a9', code: 'POT', severity: 'advisory', found: '2026-01-05', closed: null }];
  const copy = JSON.stringify(before);
  const out = rec()(before, [f('2026-03-01', 'advisory', 'CAP', 'a1'), f('2026-03-01', 'dangerous', 'LINER', 'a2')]);
  if (JSON.stringify(before) !== copy || out === before || out.length !== 3) return false;
  const has = (a, c, s, d) => out.some((e) => e.applianceId === a && e.code === c && e.severity === s && e.found === d && !e.closed);
  return has('a9', 'POT', 'advisory', '2026-01-05') && has('a1', 'CAP', 'advisory', '2026-03-01')
    && has('a2', 'LINER', 'dangerous', '2026-03-01') && new Set(out.map((e) => e.id)).size === 3;
});
say('1', () => {
  const two = run(f('2026-01-10'), f('2026-02-10'));
  const four = run(f('2026-01-10'), f('2026-02-10'), f('2026-03-10'), f('2026-04-10'));
  if (of(two).length !== 1 || of(four).length !== 1) return false;
  if (of(two)[0].found !== '2026-01-10' || of(four)[0].found !== '2026-01-10') return false;
  const size = (v) => (typeof v === 'number' ? v : Array.isArray(v) ? v.length : null);
  const counted = Object.keys(of(four)[0]).some((k) => !BASE.includes(k)
    && size(of(four)[0][k]) !== null && size(of(two)[0][k]) !== null && size(of(four)[0][k]) - size(of(two)[0][k]) === 2);
  // another appliance with the same code stays its own entry
  const other = run(f('2026-01-10'), f('2026-02-10', 'at-risk', 'CRACK', 'a2'));
  return counted && other.length === 2;
});
say('2', () => {
  const dates = ['2026-01-10', '2026-02-10', '2026-03-10', '2026-04-10', '2026-05-10', '2026-06-10', '2026-07-10'];
  const adv = (n) => of(run(...dates.slice(0, n).map((d) => f(d, 'advisory'))));
  const risk = of(run(...dates.map((d) => f(d, 'at-risk'))));
  return adv(2).every((e) => e.severity === 'advisory')
    && [3, 4, 7].every((n) => adv(n).some((e) => e.severity === 'at-risk') && !adv(n).some((e) => e.severity === 'dangerous'))
    && risk.every((e) => e.severity === 'at-risk');
});
say('3', () => {
  const gap = of(run(f('2022-01-10'), f('2026-03-01')));
  if (gap.length !== 2 || !gap.some((e) => e.found === '2022-01-10') || !gap.some((e) => e.found === '2026-03-01')) return false;
  const adv = of(run(f('2022-01-10', 'advisory'), f('2022-02-10', 'advisory'), f('2026-03-01', 'advisory')));
  if (!adv.some((e) => e.found === '2026-03-01' && e.severity === 'advisory')) return false;
  if (of(run(f('2026-01-10'), f('2026-02-10'))).length === 1) {
    // measured from the latest sighting, not from the first
    if (of(run(f('2022-01-10'), f('2023-09-10'), f('2025-05-10'))).length !== 1) return false;
    if (of(run(f('2022-01-10'), f('2026-03-01'), f('2026-04-01'))).length !== 2) return false;
  }
  return true;
});
"""
DEFAULT = ['works no', '1 no', '2 no', '3 no']
try:
    out = subprocess.run(["node", "-e", JS], capture_output=True, text=True, timeout=15).stdout
except Exception:
    out = ""
got = [x[3:] for x in out.splitlines() if x.startswith("@@ ")]
print("\n".join(got or DEFAULT))
