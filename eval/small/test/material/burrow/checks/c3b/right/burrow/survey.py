"""Survey legs as they come out of the notebooks."""

import math
from dataclasses import dataclass
from datetime import date
from typing import Optional

COMPASS_TOLERANCE = 3.0
CLINO_TOLERANCE = 2.0


@dataclass
class Leg:
    start: str
    end: str
    tape: float                     # metres along the slope
    compass: float                  # degrees
    clino: float                    # degrees, up is positive
    day: date
    splay: bool = False
    back_compass: Optional[float] = None
    back_clino: Optional[float] = None


def compass_error(leg):
    if leg.back_compass is None:
        return 0.0
    return abs((leg.back_compass - leg.compass) % 360 - 180)


def clino_error(leg):
    if leg.back_clino is None:
        return 0.0
    return abs(leg.clino + leg.back_clino)


def check_backsights(legs):
    """Legs to look at again. They are flagged, never thrown out."""
    return [leg for leg in legs
            if compass_error(leg) > COMPASS_TOLERANCE
            or clino_error(leg) > CLINO_TOLERANCE]


def next_station(passage, used):
    """The next name in a passage. A number is never used twice."""
    numbers = [int(name.split(".")[1]) for name in used
               if name.split(".")[0] == passage]
    return f"{passage}.{max(numbers, default=0) + 1}"


def register_station(passage, used):
    """Names a new station and adds it to the list of names ever used."""
    name = next_station(passage, used)
    used.append(name)
    return name


def total_length(legs):
    """Metres surveyed, splays left out."""
    return round(sum(leg.tape for leg in legs if not leg.splay), 2)


def report_length(legs, year):
    """Metres surveyed in a year, as printed."""
    mine = [leg for leg in legs if leg.day.year == year and not leg.splay]
    first = {}
    for leg in sorted(mine, key=lambda leg: leg.day):
        first.setdefault(frozenset((leg.start, leg.end)), leg)
    mine = list(first.values())
    total = sum(leg.tape * math.cos(math.radians(leg.clino)) for leg in mine)
    return int((total + 1e-6) // 5) * 5
