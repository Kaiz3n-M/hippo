from datetime import date


def look():
    from marquee import stock
    day = date(2026, 7, 4)
    booked = {"ref": "B1", "tents": ["F612a", "F36a"], "site": "pennyfield", "start": day, "end": day, "status": "confirmed"}
    gone = dict(booked, ref="B2", tents=["P912"], status="cancelled")
    far = stock.available_tents(day, day, [booked, gone], date(2026, 5, 1))
    soon = stock.available_tents(day, day, [booked, gone], date(2026, 6, 30))
    return far, soon


try:
    far, soon = look()
    # One of each frame size is held back while the date is far off.
    ok = list(soon) == ["F36b", "F612b", "F99a", "F99b", "P912"]
    ok = ok and list(far) == ["F99a", "F99b", "P912"]
    print("right" if ok else "no")
except BaseException:
    print("no")
