"""The rope store."""

from dataclasses import dataclass
from datetime import date
from typing import Optional

LIFE_YEARS = 10


@dataclass
class Rope:
    ident: str
    bought_length: float
    made: date                      # date on the maker's tag
    bought: date
    measured_length: Optional[float] = None
    last_used: Optional[date] = None
    shock_loaded: bool = False


def age_limit(rope):
    """The day the rope reaches the end of its life."""
    year = rope.made.year + LIFE_YEARS
    try:
        return rope.made.replace(year=year)
    except ValueError:              # made on 29 February
        return date(year, 3, 1)


def is_retired(rope, on):
    return rope.shock_loaded or on >= age_limit(rope)


def retired(ropes, on):
    """Retired ropes stay on the books; this lists them."""
    return [rope.ident for rope in ropes if is_retired(rope, on)]


def record_use(rope, day, shock=False):
    if rope.last_used is None or day > rope.last_used:
        rope.last_used = day
    if shock:
        rope.shock_loaded = True
    return rope


def offer_list(ropes, on):
    """The ropes offered from the store."""
    offered = [rope for rope in ropes if not is_retired(rope, on)]
    offered.sort(key=lambda rope: rope.last_used or date.min)
    rows = []
    for rope in offered:
        length = rope.measured_length
        if length is None:
            length = int(rope.bought_length * 90 // 100)
        if length < 8:
            continue
        rows.append({"rope": rope.ident, "length": length})
    return rows


def store_list(ropes, on):
    """The ropes that may be taken out, one dict each."""
    return offer_list(ropes, on)
