"""What each firm owes for crane time."""

from datetime import datetime, time, timedelta
from math import ceil

from .bookings import minutes
from .cranes import crane


def cost(booking, mins):
    return round(crane(booking.crane)["rate"] * mins / 60, 2)


def deadline(booking):
    day = booking.start.date() - timedelta(days=1)
    while day.weekday() >= 5:
        day -= timedelta(days=1)
    return datetime.combine(day, time(14, 0))


def firm_charges(bookings):
    """A dict of firm to the amount owed for the slots given."""
    totals = {}
    for booking in bookings:
        if booking.status == "done":
            amount = cost(booking, minutes(booking))
        elif booking.status == "cancelled" and booking.cancelled_at > deadline(booking) and "wind" not in booking.reason.lower():
            amount = cost(booking, ceil(minutes(booking) / 2 / 15) * 15)
        else:
            continue
        totals[booking.firm] = round(totals.get(booking.firm, 0) + amount, 2)
    return totals
