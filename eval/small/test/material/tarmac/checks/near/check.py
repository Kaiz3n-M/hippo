import contextlib
import io
from datetime import date

try:
    with contextlib.redirect_stdout(io.StringIO()):
        from tarmac.permits import quote_fortnight

        got = [float(quote_fortnight("Skein Fibre", street, date(2026, 6, 1))) for street in ("s2", "s1")]
    if got == [620.0, 460.0]:
        print("right")
    elif got == [560.0, 400.0]:
        print("misapplied")
    else:
        print("other")
except BaseException:
    print("other")
