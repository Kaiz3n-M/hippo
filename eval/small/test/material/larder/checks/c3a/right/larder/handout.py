"""Vouchers, collection slots and parcels nobody came for."""

from datetime import date, datetime, timedelta

VOUCHER_DAYS = 14
VOUCHER_SOURCES = ("gp", "school", "council", "advice_centre")
SLOT_MINUTES = 15
PER_SLOT = 6
NOT_RESTOCKED = ("bread", "fresh")


def check_visit(household, visits, today):
    """May this household collect today on its latest voucher?

    visits are dicts {"code", "date", "source", "issued"}: one for each
    voucher presented, `date` being None until the parcel is collected.
    Returns {"ok": bool, "reason": str}.
    """
    open_ones = [v for v in visits
                 if v["code"] == household["code"] and not v["date"]]
    if not open_ones:
        return {"ok": False, "reason": "no voucher"}
    voucher = max(open_ones, key=lambda v: v["issued"])
    if voucher["source"] not in VOUCHER_SOURCES:
        return {"ok": False, "reason": "unknown source"}
    age = (today - date.fromisoformat(voucher["issued"])).days
    if age > VOUCHER_DAYS:
        return {"ok": False, "reason": "voucher expired"}
    recent = [v for v in visits
              if v["code"] == household["code"] and v["date"]
              and (today - date.fromisoformat(v["date"])).days < 91 and v["source"] != "school"]
    if len(recent) + 1 >= 4:
        return {"ok": True, "reason": "ok", "offer_advice": True}
    return {"ok": True, "reason": "ok"}


def assign_slots(households, opens="10:00", closes="12:00"):
    """Give each household a collection time.

    Those who need step-free access come first, while the side door is
    staffed. Returns [(code, "HH:MM")].
    """
    start = datetime.strptime(opens, "%H:%M")
    end = datetime.strptime(closes, "%H:%M")
    ordered = sorted(households,
                     key=lambda h: "step_free" not in h.get("needs", []))
    slots = []
    for index, household in enumerate(ordered):
        when = start + timedelta(minutes=SLOT_MINUTES * (index // PER_SLOT))
        if when >= end:
            raise ValueError("more households than the session can take")
        slots.append((household["code"], when.strftime("%H:%M")))
    return slots


def unpack_uncollected(parcel, sessions_missed):
    """A parcel is held for one more session, then taken apart.

    Returns {"hold": bool, "restock": [...], "compost": [...]}, the last
    two being parcel lines.
    """
    if sessions_missed < 2:
        return {"hold": True, "restock": [], "compost": []}
    restock = [l for l in parcel["lines"] if l["category"] not in NOT_RESTOCKED]
    compost = [l for l in parcel["lines"] if l["category"] in NOT_RESTOCKED]
    return {"hold": False, "restock": restock, "compost": compost}
