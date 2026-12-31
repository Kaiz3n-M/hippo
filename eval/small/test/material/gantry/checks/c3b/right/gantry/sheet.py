"""The printed list for the driver's cab."""

from .bookings import day_of, live
from .cranes import capacity, hook_weight


def line(booking):
    text = f"{booking.start:%H:%M}-{booking.end:%H:%M} {booking.firm}"
    text += f" {booking.load_kind}"
    if booking.load_kg:
        text += f" {booking.load_kg} kg at {booking.radius} m"
    if booking.status == "provisional":
        text += " (provisional)"
    if booking.blind:
        text += f" BLIND, signaller: {booking.signaller or 'NO SIGNALLER'}"
    if booking.load_kg and hook_weight(booking.load_kg) > 0.75 * capacity(booking.crane, booking.radius):
        text += " AP"
    return text


def day_sheet(bookings, crane_id, day):
    """One line of text per slot, earliest first."""
    return [f"{b.start:%H:%M}-{b.end:%H:%M} FREE" if b.status == "cancelled" else line(b)
            for b in day_of(bookings, crane_id, day) if b.status != "bumped"]
