import contextlib
import io


def line(name, fn):
    try:
        with contextlib.redirect_stdout(io.StringIO()):
            good = bool(fn())
    except BaseException:
        good = False
    print(name, "ok" if good else "no")

from datetime import date


def run(mine, *others):
    from tarmac.clashes import in_the_way
    from tarmac.permits import Permit
    from tarmac.roads import Network

    def make(ref, who, street, start, end):
        return Permit(ref=ref, applicant=who, street=street, start=start, end=end,
                      received=date(2026, 4, 1), closure="footway", status="approved")

    result = in_the_way(make(*mine), [make(*o) for o in others], Network.load())
    return sorted(str(r) for r in result)


def d(day, month=6):
    return date(2026, month, day)


A = ("A", "Volta Grid", "s1", d(1), d(5))


def works():
    return (run(A, ("B", "Fenland Gas", "s1", d(3), d(9)),
                ("C", "Skein", "s1", d(7, 9), d(11, 9)),
                ("D", "Other", "s6", d(9, 11), d(13, 11))) == ["B"]
            and run(A, ("C", "Skein", "s1", d(7, 9), d(11, 9))) == [])


def gap():
    # four clear days clash, five do not, whichever of the two comes first
    mine = ("A", "Volta Grid", "s1", d(1), d(8))
    after = run(mine, ("B", "Fenland Gas", "s1", d(13), d(16)))
    far = run(("A", "Volta Grid", "s1", d(1), d(7)), ("B", "Fenland Gas", "s1", d(13), d(16)))
    before = run(("A", "Volta Grid", "s1", d(13), d(16)), ("B", "Fenland Gas", "s1", d(1), d(8)))
    far_before = run(("A", "Volta Grid", "s1", d(13), d(16)), ("B", "Fenland Gas", "s1", d(1), d(7)))
    return after == ["B"] and before == ["B"] and far == [] and far_before == []


def own():
    return run(A, ("B", "Volta Grid", "s1", d(3), d(9)), ("C", "Fenland Gas", "s1", d(2), d(4))) == ["C"]


line("works", works)
line("1", gap)
line("2", own)
