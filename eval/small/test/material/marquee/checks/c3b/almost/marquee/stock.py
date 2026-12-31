"""What is in the yard, and what goes on the lorry."""

import math
from datetime import timedelta

from . import catalogue

# Canvas has to hang in the shed before it can be folded away again.
DRY_DAYS = 2
WET_DRY_DAYS = 4
# The last frame tent of a size stays in the yard for breakages until this close.
HOLD_BACK_DAYS = 7


def free_from(kind, hire_end, wet=False):
    """First date on which a returned item can go out again."""
    if kind == "tent":
        return hire_end + timedelta(days=WET_DRY_DAYS if wet else DRY_DAYS)
    return hire_end + timedelta(days=1)


def clashes(booking, tent_id, start, end):
    if booking["status"] == "cancelled" or tent_id not in booking["tents"]:
        return False
    back = free_from("tent", booking["end"], booking.get("wet", False))
    return start < back and booking["start"] <= end


def is_free(tent_id, start, end, bookings):
    return not any(clashes(b, tent_id, start, end) for b in bookings)


def can_hire(tent_id, start, end, bookings, today):
    """Whether this tent may be promised for these dates."""
    if not is_free(tent_id, start, end, bookings):
        return False
    tents = catalogue.tents()
    wanted = tents[tent_id]
    if wanted["type"] != "frame" or (start - today).days <= HOLD_BACK_DAYS:
        return True
    others = [
        t for t in tents.values()
        if t["id"] != tent_id and t["type"] == "frame"
        and (t["width"], t["length"]) == (wanted["width"], wanted["length"])
    ]
    return any(is_free(t["id"], start, end, bookings) for t in others)


def anchor_for(site):
    return site.get("anchor") or catalogue.anchoring()[site["surface"]]


def holding_kit(tent_ids, site):
    """Everything that keeps these tents down at this site."""
    tents = catalogue.tents()
    chosen = [tents[tent_id] for tent_id in tent_ids]
    anchor = anchor_for(site)
    items = {"guy ropes": sum(t["guys"] for t in chosen) + 2}
    count = sum(t[anchor] for t in chosen)
    if anchor == "stakes":
        count += max(4, math.ceil(count / 10))
    if anchor == "weights":
        count += 2
    items[anchor] = count
    return items


def load_list(tent_ids, site):
    """Things to put on the lorry for these tents at this site."""
    return holding_kit(tent_ids, site)
