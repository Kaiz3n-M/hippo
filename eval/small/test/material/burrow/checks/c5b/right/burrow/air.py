"""CO2 readings, in percent by volume."""

from dataclasses import dataclass
from datetime import datetime, timedelta

NO_DIG_FROM = 1.0
CLOSED_FROM = 2.5
CALIBRATION_DAYS = 180
MK1_OFFSET = 0.3


@dataclass
class Reading:
    passage: str
    percent: float
    taken: datetime
    meter: str = "mk1"
    unchecked: bool = False


def band(percent):
    """What air of this quality allows."""
    if percent >= CLOSED_FROM:
        return "closed"
    if percent >= NO_DIG_FROM:
        return "no-dig"
    return "open"


def mark_calibration(reading, calibrated_on):
    """Flags a reading whose meter was not calibrated recently enough."""
    age = reading.taken.date() - calibrated_on
    reading.unchecked = age > timedelta(days=CALIBRATION_DAYS)
    return reading


def import_mk1(text):
    """Readings from the download of the Mk1 meter."""
    readings = []
    for line in text.splitlines():
        if not line.strip():
            continue
        passage, stamp, value = [part.strip() for part in line.split(",")]
        percent = round(max(float(value) - MK1_OFFSET, 0.0), 2)
        taken = datetime.strptime(stamp, "%Y-%m-%d %H:%M")
        readings.append(Reading(passage, percent, taken, "mk1"))
    return readings


def passage_status(passage, readings, now):
    """'open', 'no-dig', 'closed' or 'unknown' for one passage."""
    mine = [r for r in readings if r.passage == passage and r.taken <= now]
    if not mine:
        return "unknown"
    latest = max(mine, key=lambda r: r.taken)
    return band(latest.percent)


def status_board(readings, now):
    names = sorted({r.passage for r in readings})
    return [(name, passage_status(name, readings, now)) for name in names]


def air_board(readings, now):
    """What the screen in the hut says."""
    board = []
    for name in sorted({r.passage for r in readings}):
        mine = [r for r in readings if r.passage == name and r.taken <= now]
        mine = [r for r in mine if r.taken >= now - timedelta(days=30)]
        mine = [r for r in mine if not (6 <= r.taken.month <= 9 and r.taken.hour < 10)]
        if not mine:
            board.append((name, "no-dig"))
            continue
        value = max(r.percent for r in mine)
        board.append((name, band(value)))
    return board
