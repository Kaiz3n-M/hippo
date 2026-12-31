"""Who is underground, and what is said about it afterwards."""

from dataclasses import dataclass, field
from datetime import datetime, timedelta

MIN_PARTY = 3


@dataclass
class Trip:
    cave: str
    party: list                     # full names
    surface_contact: str
    entry: datetime
    planned_hours: float
    unnamed: list = field(default_factory=list)   # asked not to be named


def problems(trip):
    """Reasons the entry cannot be accepted; empty if it can."""
    found = []
    if len(trip.party) < MIN_PARTY:
        found.append(f"party smaller than {MIN_PARTY}")
    if not trip.surface_contact.strip():
        found.append("no surface contact")
    elif trip.surface_contact in trip.party:
        found.append("surface contact is in the party")
    if trip.planned_hours <= 0:
        found.append("no planned duration")
    return found


def expected_out(trip):
    return trip.entry + timedelta(hours=trip.planned_hours)


def callout_time(trip):
    """When the surface contact raises the alarm."""
    when = expected_out(trip) + timedelta(hours=max(trip.planned_hours / 3, 2))
    if when.hour < 6:
        when = (when - timedelta(days=1)).replace(hour=22, minute=0, second=0, microsecond=0)
    elif when.hour >= 22:
        when = when.replace(hour=22, minute=0, second=0, microsecond=0)
    when = when.replace(minute=when.minute - when.minute % 15, second=0, microsecond=0)
    return when


def callout_card(trip):
    return {"expected_out": expected_out(trip), "raise_alarm": callout_time(trip)}


def initials(name):
    return "".join(part[0].upper() + "." for part in name.split())


def public_entry(trip):
    """The line for the club newsletter and the annual report."""
    who = ["guest" if name in trip.unnamed else initials(name)
           for name in trip.party]
    return {
        "cave": trip.cave,
        "date": trip.entry.date().isoformat(),
        "party": who,
    }
