"""Working days of the town hall."""

from datetime import date, timedelta

HOLIDAYS = {
    date(2026, 1, 1),
    date(2026, 4, 3),
    date(2026, 4, 6),
    date(2026, 5, 1),
    date(2026, 12, 25),
    date(2027, 1, 1),
}


def is_working(day):
    return day.weekday() < 5 and day not in HOLIDAYS


def days(first, last):
    """All calendar days from first to last, both included."""
    step = first
    while step <= last:
        yield step
        step += timedelta(days=1)


def working_days(first, last):
    return sum(1 for day in days(first, last) if is_working(day))


def add_working(day, count):
    """Move `count` working days forward, or backward if count is negative."""
    step = timedelta(days=1 if count >= 0 else -1)
    left = abs(count)
    while left:
        day += step
        if is_working(day):
            left -= 1
    return day


def monday_of(day):
    return day - timedelta(days=day.weekday())


def next_working_day(day):
    return add_working(day, 1)
