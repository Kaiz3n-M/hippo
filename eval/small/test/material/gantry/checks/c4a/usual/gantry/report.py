"""How busy a crane was."""

from datetime import timedelta

from .bookings import DAY_END, DAY_START, live, minutes

DAY_MINUTES = (DAY_END.hour - DAY_START.hour) * 60
WORKING_DAYS = 5


def utilisation(bookings, crane_id, monday):
    """Share of the working week that is booked, for one crane."""
    days = {monday + timedelta(days=n) for n in range(WORKING_DAYS)}
    booked = sum(minutes(b) for b in bookings
                 if b.status == "done" and b.crane == crane_id and b.start.date() in days)
    available = DAY_MINUTES * WORKING_DAYS
    return {
        "crane": crane_id,
        "booked_minutes": booked,
        "available_minutes": available,
        "percent": round(100 * booked / available, 1),
    }
