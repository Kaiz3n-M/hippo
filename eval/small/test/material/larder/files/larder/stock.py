"""Lots on the shelves."""


def on_hand(lots):
    """Return {category: total quantity}."""
    totals = {}
    for lot in lots:
        totals[lot["category"]] = totals.get(lot["category"], 0) + lot["qty"]
    return totals


def take(lots, category, wanted, allowed=None):
    """Pick up to `wanted` units of a category.

    Lots are used in the order they are listed. `allowed` is an optional
    test on a lot. The lots are not changed. Returns [(lot, qty)].
    """
    picks = []
    for lot in lots:
        if wanted <= 0:
            break
        if lot["category"] != category or lot["qty"] <= 0:
            continue
        if allowed and not allowed(lot):
            continue
        qty = min(lot["qty"], wanted)
        picks.append((lot, qty))
        wanted -= qty
    return picks


def remove(lots, lot_id, qty):
    """Return a new list of lots with qty taken off one of them."""
    changed = []
    found = False
    for lot in lots:
        if lot["id"] == lot_id:
            found = True
            if qty > lot["qty"]:
                raise ValueError(f"only {lot['qty']} left in {lot_id}")
            lot = {**lot, "qty": lot["qty"] - qty}
        changed.append(lot)
    if not found:
        raise KeyError(lot_id)
    return changed
