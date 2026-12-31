import contextlib
import io


def line(name, fn):
    try:
        with contextlib.redirect_stdout(io.StringIO()):
            good = bool(fn())
    except BaseException:
        good = False
    print(name, "ok" if good else "no")

from datetime import date, timedelta


def run(start, end, closure="lane", street="s2"):
    from tarmac.notices import load_addresses, mailing
    from tarmac.permits import Permit
    from tarmac.roads import Network

    permit = Permit(ref="P-1", applicant="Fenland Gas", street=street, start=start, end=end,
                    received=date(2026, 3, 2), closure=closure, status="approved")
    return mailing(permit, Network.load(), load_addresses())


def keys(result):
    return [(row["street"], row["number"]) for row in result["recipients"]]


CLOSED = {("s2", 1), ("s2", 12), ("s2", 15)}
AROUND = {("s4", 3), ("s4", 8), ("s5", 5), ("s5", 9)}


def june(day):
    return date(2026, 6, day)


def works():
    result = run(june(22), june(22))
    post = result["post_by"]
    return (CLOSED <= set(keys(result)) and type(post) is date
            and june(22) - timedelta(days=30) <= post <= june(22) - timedelta(days=14))


def care_first():
    rows = run(june(22), june(22))["recipients"]
    care = [row["kind"] == "care_home" for row in rows]
    return any(care) and care == sorted(care, reverse=True)


def diverted():
    long = set(keys(run(june(22), june(25), "full")))
    short = set(keys(run(june(22), june(24), "full")))
    longer = set(keys(run(june(22), date(2026, 7, 3), "full")))
    return AROUND <= long and AROUND <= longer and not (AROUND & short)


def thursday():
    cases = {18: june(4), 19: june(4), 20: june(4), 21: june(4), 22: june(8)}
    return all(run(june(s), june(s))["post_by"] == want for s, want in cases.items())


line("works", works)
line("1", care_first)
line("2", diverted)
line("3", thursday)
