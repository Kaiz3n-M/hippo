"""Slots on a crane, and requests for them."""

from dataclasses import dataclass
from datetime import date, datetime, time, timedelta

from . import cranes

DAY_START = time(7, 0)
DAY_END = time(17, 0)
LATE_REQUEST = time(15, 0)
POUR_NOTICE = timedelta(hours=2)


@dataclass
class Booking:
    id: str
    crane: str
    firm: str
    start: datetime
    end: datetime
    load_kind: str = "general"
    load_kg: int = 0
    radius: float = 0
    blind: bool = False
    signaller: str = ""
    status: str = "booked"
    cancelled_at: datetime = None
    reason: str = ""


def minutes(booking):
    return int((booking.end - booking.start).total_seconds() // 60)


def live(bookings):
    return [b for b in bookings if b.status not in ("cancelled", "bumped")]


def clashes(bookings, crane_id, start, end):
    return [b for b in live(bookings)
            if b.crane == crane_id and b.start < end and start < b.end]


def _check(new):
    if new.end <= new.start:
        raise ValueError("a slot has to end after it starts")
    if new.start.time() < DAY_START or new.end.time() > DAY_END:
        raise ValueError("outside the working day")
    if new.load_kg and not cranes.can_carry(new.crane, new.load_kg, new.radius):
        reach = cranes.furthest_radius(new.crane, new.load_kg)
        hint = f"set down within {reach} m" if reach else "not on this crane"
        raise ValueError(f"too heavy at {new.radius} m: {hint}")


def _may_bump(new, old, asked_at):
    """A concrete pour cannot wait, but others need time to replan."""
    if new.load_kind != "concrete":
        return False
    if old.load_kind in ("concrete", "steel"):
        return False
    return old.start - asked_at >= POUR_NOTICE


def status_for(new, asked_at):
    if new.load_kind == "concrete":
        return "booked"
    day = new.start.date()
    if day == asked_at.date():
        return "provisional"
    tomorrow = asked_at.date() + timedelta(days=1)
    if day == tomorrow and asked_at.time() > LATE_REQUEST:
        return "provisional"
    return "booked"


def request(bookings, new, asked_at):
    """Add the slot and return the bookings it bumped."""
    _check(new)
    in_way = clashes(bookings, new.crane, new.start, new.end)
    if any(not _may_bump(new, old, asked_at) for old in in_way):
        raise ValueError("the crane is taken")
    for old in in_way:
        old.status = "bumped"
    new.status = status_for(new, asked_at)
    bookings.append(new)
    return in_way


def cancel(booking, at, reason=""):
    booking.status = "cancelled"
    booking.cancelled_at = at
    booking.reason = reason
    return booking


def day_of(bookings, crane_id, day: date):
    found = [b for b in bookings if b.crane == crane_id and b.start.date() == day]
    return sorted(found, key=lambda b: (b.start, b.id))


def suggest(bookings, new, asked_at):
    """Free times for a slot that clashed, the nearest to the wish first."""
    length = new.end - new.start
    day = new.start.date()
    site = cranes.site_of(new.crane)["id"]
    offers = []
    for crane_id in ("MY1", "MY2", "RS1", "OC1"):
        if cranes.site_of(crane_id)["id"] != site:
            continue
        if new.load_kg and not cranes.can_carry(crane_id, new.load_kg, new.radius):
            continue
        start = datetime.combine(day, DAY_START)
        while start + length <= datetime.combine(day, DAY_END):
            end = start + length
            free = not clashes(bookings, crane_id, start, end)
            if start < datetime.combine(day, time(12, 45)) and end > datetime.combine(day, time(12, 0)):
                free = False
            for old in live(bookings):
                if (old.crane == crane_id and old.firm != new.firm
                        and old.end <= start < old.end + timedelta(minutes=10)):
                    free = False
            if start.time() > time(16, 0):
                free = False
            if free:
                offers.append((crane_id, start, end))
            start += timedelta(minutes=5)
    offers.sort(key=lambda o: (abs(o[1] - new.start), o[0] != new.crane))
    return offers
