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
    deposit = booking["deposit"]
    if (booking["start"] - today).days >= 14:
        refund, held = round(deposit - 25, 2), 0
    else:
        refund, held = 0, deposit
    settlement = {"refund": refund, "kept": round(deposit - refund, 2), "still_owed": 0, "credit": held}
    return {**booking, "status": "cancelled", "cancelled_on": today, "settlement": settlement}
