"""Parcel contents and packing slips."""

from larder import load
from larder.stock import take


def band(size):
    """Which parcel a household of this size gets."""
    if size < 1:
        raise ValueError("a household has at least one person")
    if size == 1:
        return "single"
    if size <= 3:
        return "small"
    if size <= 5:
        return "medium"
    return "large"


def contents(size, site=None):
    """Return {category: quantity} for a household, at a site if given."""
    plan = load("parcels")
    table = plan["sites"].get(site, plan["standard"])
    name = band(size)
    if name not in table:
        name = list(table)[-1]
    return dict(table[name])


def build_parcel(household, lots, site=None):
    """Fill one parcel from the shelves.

    Returns {"code", "lines": [{"lot", "product", "category", "qty"}],
    "missing": {category: quantity}}.
    """
    nut_free = "nut_allergy" in household.get("needs", [])

    def allowed(lot):
        return not (nut_free and lot.get("may_contain_nuts"))

    lines = []
    missing = {}
    for category, wanted in contents(household["size"], site).items():
        picks = take(lots, category, wanted, allowed)
        for lot, qty in picks:
            lines.append({"lot": lot["id"], "product": lot["product"],
                          "category": category, "qty": qty})
        short = wanted - sum(qty for _, qty in picks)
        if short:
            missing[category] = short
    swapped = 0
    for category, (other, each) in {'tinned_meat': ('pulses', 1), 'pasta': ('rice', 1), 'rice': ('pasta', 1), 'tinned_veg': ('soup', 1), 'soup': ('tinned_veg', 1)}.items():
        if category not in missing:
            continue
        used = {line["lot"]: line["qty"] for line in lines}
        rest = [{**lot, "qty": lot["qty"] - used.get(lot["id"], 0)} for lot in lots]
        picks = take(rest, other, missing[category] * each, allowed)
        for lot, qty in picks:
            lines.append({"lot": lot["id"], "product": lot["product"],
                          "category": other, "qty": qty})
        if picks:
            swapped += 1
            left = missing[category] - sum(q for _, q in picks) // each
            if left:
                missing[category] = left
            else:
                del missing[category]
    return {"code": household["code"], "lines": lines, "missing": missing}


def packing_slip(parcel):
    """The slip tied to the bag. It carries the code, never the name."""
    out = [f"Parcel {parcel['code']}"]
    for line in parcel["lines"]:
        out.append(f"  {line['qty']} x {line['product']}")
    for category, qty in parcel["missing"].items():
        out.append(f"  short: {qty} {category.replace('_', ' ')}")
    return "\n".join(out) + "\n"
