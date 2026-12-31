def main():
    from datetime import date
    from tarmac.permits import Permit
    from tarmac.register import ending_soon
    def p(ref, start, end, status='approved', applicant='Volta Grid'):
        return Permit(ref, applicant, 's1', date.fromisoformat(start), date.fromisoformat(end), date(2026, 1, 2), 'lane', status)
    ps = [p('A', '2026-06-01', '2026-06-09'), p('B', '2026-06-08', '2026-06-10'), p('C', '2026-06-09', '2026-06-09'),
          p('D', '2026-06-01', '2026-06-05'), p('E', '2026-06-01', '2026-06-30'), p('F', '2026-06-01', '2026-06-09', 'refused')]
    got = [tuple(x) for x in ending_soon(ps, date(2026, 6, 9))]
    if sorted(got) == [('A', '2026-06-09'), ('B', '2026-06-10'), ('C', '2026-06-09')]:
        return 'right'
    ends = dict(got)
    late = ends.get('A') == '2026-06-11' or ends.get('D') is not None
    dropped = 'A' in ends and 'B' in ends and 'C' not in ends
    merged = len(got) == 1
    return 'misapplied' if late or dropped or merged else 'other'

try:
    print(main())
except Exception:
    print('other')
