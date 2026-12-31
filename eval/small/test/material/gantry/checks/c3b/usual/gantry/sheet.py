"""The printed list for the driver's cab."""

from .bookings import day_of, live


def line(booking):
    text = f"{booking.start:%H:%M}-{booking.end:%H:%M} {booking.firm}"
    text += f" {booking.load_kind}"
    if booking.load_kg:
        text += f" {booking.load_kg} kg at {booking.radius} m"
    if booking.status == "provisional":
        text += " (provisional)"
    if booking.blind:
        text += f" BLIND - signaller: {booking.signaller or 'not named'}"
    return text


def day_sheet(bookings, crane_id, day):
    """One line of text per slot, earliest first."""
    return [line(b) for b in live(day_of(bookings, crane_id, day))]
