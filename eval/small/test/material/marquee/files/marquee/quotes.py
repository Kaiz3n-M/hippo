"""What a hire costs."""

from . import catalogue

INCLUDED_DAYS = 3
EXTRA_DAY_SHARE = 0.25


def hire_days(start, end):
    days = (end - start).days + 1
    if days < 1:
        raise ValueError("the hire ends before it starts")
    return days


def quote(tent_ids, start, end, extras=()):
    """Price in pounds, to the penny."""
    tents = catalogue.tents()
    over = max(0, hire_days(start, end) - INCLUDED_DAYS)
    rent = sum(tents[t]["day_rate"] for t in tent_ids) * (1 + EXTRA_DAY_SHARE * over)
    prices = catalogue.extras()
    # Flooring is laid once and lifted once, however long it lies there.
    once = sum(prices[name] for name in extras)
    return round(rent + once, 2)
