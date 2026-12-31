"""What each firm owes for crane time."""

from .bookings import minutes
from .cranes import crane


def cost(booking, mins):
    return round(crane(booking.crane)["rate"] * mins / 60, 2)


def firm_charges(bookings):
    """A dict of firm to the amount owed for the slots given."""
    totals = {}
    for booking in bookings:
        if booking.status != "done":
            continue
        amount = cost(booking, minutes(booking))
        totals[booking.firm] = round(totals.get(booking.firm, 0) + amount, 2)
    return totals
