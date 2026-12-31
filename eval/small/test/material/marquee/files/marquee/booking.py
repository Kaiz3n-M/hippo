"""Taking a booking and calling one off."""

from . import quotes, stock

DEPOSIT_SHARE = 0.3


def make_booking(ref, tent_ids, site_id, start, end, bookings, today):
    for tent_id in tent_ids:
        if not stock.can_hire(tent_id, start, end, bookings, today):
            raise ValueError(f"{tent_id} is not available")
    price = quotes.quote(tent_ids, start, end)
    return {
        "ref": ref,
        "tents": list(tent_ids),
        "site": site_id,
        "start": start,
        "end": end,
        "price": price,
        "deposit": round(price * DEPOSIT_SHARE, 2),
        "status": "confirmed",
    }


def cancel(booking, today):
    if booking["status"] == "cancelled":
        raise ValueError("already cancelled")
    return {**booking, "status": "cancelled", "cancelled_on": today}
