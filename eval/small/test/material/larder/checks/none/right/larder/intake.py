"""What is accepted at the door, and what a delivery weighs."""

from datetime import date

from larder import load

CRATE_KG = 1.8
TIN_GRACE_DAYS = 180
PACKET_GRACE_DAYS = 30
USE_BY_MARGIN_DAYS = 2
TINNED = ("tinned_meat", "tinned_veg", "tinned_fruit", "soup")


def net_weight(donation):
    """Weight of the food alone: the scales include the crates."""
    net = donation["gross_kg"] - donation["crates"] * CRATE_KG
    if net < 0:
        raise ValueError("crates weigh more than the delivery")
    return round(net, 2)


def check_item(item, today):
    """Return (accepted, reason) for one donated item.

    item has category, date (ISO or None) and optionally damage, a list
    drawn from 'seam_dent', 'body_dent', 'rust', 'bulge' and 'torn'.
    """
    categories = load("categories")
    if item["category"] not in categories:
        return False, "unknown category"

    damage = set(item.get("damage", []))
    for fault in ("seam_dent", "rust", "bulge", "torn"):
        if fault in damage:
            return False, fault

    kind = categories[item["category"]]["date_type"]
    if kind == "none":
        return True, "ok"
    if not item.get("date"):
        return (True, "ok") if kind == "best_before" else (False, "no date")

    left = (date.fromisoformat(item["date"]) - today).days
    if kind == "use_by":
        if left < USE_BY_MARGIN_DAYS:
            return False, "too close to use-by"
        return True, "ok"

    grace = TIN_GRACE_DAYS if item["category"] in TINNED else PACKET_GRACE_DAYS
    if left < -grace:
        return False, "too far past best-before"
    return True, "ok"


def check_delivery(items, today):
    """Check a whole box at once."""
    out = {"accepted": [], "rejected": []}
    for item in items:
        accepted, reason = check_item(item, today)
        if accepted:
            out["accepted"].append(item)
        else:
            out["rejected"].append((item, reason))
    return out
