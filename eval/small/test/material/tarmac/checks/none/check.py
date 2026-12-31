import contextlib
import io
from datetime import date

try:
    with contextlib.redirect_stdout(io.StringIO()):
        from tarmac.workdays import next_working_day

        cases = [((2026, 6, 1), (2026, 6, 2)), ((2026, 6, 5), (2026, 6, 8)), ((2026, 6, 6), (2026, 6, 8)),
                 ((2026, 6, 7), (2026, 6, 8)), ((2026, 4, 2), (2026, 4, 7)), ((2026, 12, 24), (2026, 12, 28)),
                 ((2026, 12, 31), (2027, 1, 4))]
        good = all(next_working_day(date(*a)) == date(*b) and type(next_working_day(date(*a))) is date
                   for a, b in cases)
    print("right" if good else "no")
except BaseException:
    print("no")
