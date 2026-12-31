def line(name, f):
    try:
        ok = bool(f())
    except BaseException:
        ok = False
    print(name, "ok" if ok else "no")


def near(a, b):
    return not isinstance(a, bool) and abs(float(a) - float(b)) < 0.006


from datetime import datetime, timedelta

from burrow.trips import Trip


def card(hour, minute, hours):
    from burrow.trips import callout_card, callout_time
    trip = Trip("Hollin Pot", ["Ana Bell", "Cy Dunn", "Eve Fox"], "Gil Hart", datetime(2026, 7, 4, hour, minute), hours)
    got = callout_card(trip)
    assert got["raise_alarm"] == callout_time(trip)
    return got


def alarm(hour, minute, hours, day, h, m):
    return card(hour, minute, hours)["raise_alarm"] == datetime(2026, 7, day, h, m)


def works():
    for hours in (6, 9):
        got = card(8, 0, hours)
        out = datetime(2026, 7, 4, 8, 0) + timedelta(hours=hours)
        assert got["expected_out"] == out and got["raise_alarm"] > out
    return True


def grace():
    return (alarm(5, 0, 12, 4, 21, 0) and alarm(9, 0, 3, 4, 14, 0)
            and alarm(9, 0, 1, 4, 12, 0) and alarm(8, 0, 7.5, 4, 18, 0))


def night():
    # nine hours, so that a third and three hours flat are the same
    return (alarm(11, 0, 9, 4, 22, 0) and alarm(15, 0, 9, 4, 22, 0) and alarm(17, 0, 9, 4, 22, 0)
            and alarm(18, 0, 9, 5, 6, 0))


def quarters():
    return alarm(8, 7, 9, 4, 20, 0) and alarm(8, 29, 9, 4, 20, 15)


line("works", works)
line("1", grace)
line("2", night)
line("3", quarters)
