from datetime import date, timedelta


def say(name, f):
    try:
        ok = f() is True
    except BaseException:
        ok = False
    print(name, "ok" if ok else "no")


START = date(2026, 9, 12)


def settle(days, tents=("F99a",)):
    from marquee import booking
    made = booking.make_booking("B9", list(tents), "millyard", START, START, [], date(2026, 3, 1))
    out = booking.cancel(made, START - timedelta(days=days))
    assert out["status"] == "cancelled" and out["ref"] == "B9"
    return made["deposit"], out["settlement"]


def near(a, b):
    return abs(a - b) < 0.005


def works():
    for days in (60, 3):
        deposit, s = settle(days)
        for key in ("refund", "kept", "still_owed", "credit"):
            if isinstance(s[key], bool) or not isinstance(s[key], (int, float)) or s[key] < 0:
                return False
        if s["refund"] > deposit + 0.005 or s["credit"] > deposit + 0.005:
            return False
    return True


def early():
    for days in (14, 15, 90):
        for tents in (("F99a",), ("F36a",)):
            deposit, s = settle(days, tents)
            if not (near(s["refund"], deposit - 25) and near(s["credit"], 0)):
                return False
    return True


def late():
    for days in (13, 7, 1):
        deposit, s = settle(days)
        if not (near(s["refund"], 0) and near(s["credit"], deposit)):
            return False
    return True


say("works", works)
say("1", early)
say("2", late)
