"""Parcel contents and packing slips."""

from datetime import date

from larder import load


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


def build_parcel(household, lots, site=None, today=None):
    """Fill one parcel from the shelves.

    Returns {"code", "lines": [{"lot", "product", "category", "qty"}],
    "missing": {category: quantity}}.
    """
    nut_free = "nut_allergy" in household.get("needs", [])

    today = today or date.today()

    def days_left(lot):
        return (date.fromisoformat(lot["date"]) - today).days

    def allowed(lot):
        if lot["date"] and days_left(lot) <= 5:
            return False
        return not (nut_free and lot.get("may_contain_nuts"))

    ordered = sorted(lots, key=lambda lot: (lot["date"] is not None, lot["date"] or ""))
    per_product = {}
    lines = []
    missing = {}
    for category, wanted in contents(household["size"], site).items():
        picks = []
        need = wanted
        for lot in ordered:
            if need <= 0:
                break
            if lot["category"] != category or lot["qty"] <= 0 or not allowed(lot):
                continue
            qty = min(lot["qty"], need, 2 - per_product.get(lot["product"], 0))
            if qty <= 0:
                continue
            per_product[lot["product"]] = per_product.get(lot["product"], 0) + qty
            picks.append((lot, qty))
            need -= qty
        for lot, qty in picks:
            lines.append({"lot": lot["id"], "product": lot["product"],
                          "category": category, "qty": qty})
        short = wanted - sum(qty for _, qty in picks)
        if short:
            missing[category] = short
    return {"code": household["code"], "lines": lines, "missing": missing}


def packing_slip(parcel):
    """The slip tied to the bag. It carries the code, never the name."""
    out = [f"Parcel {parcel['code']}"]
    for line in parcel["lines"]:
        out.append(f"  {line['qty']} x {line['product']}")
    for category, qty in parcel["missing"].items():
        out.append(f"  short: {qty} {category.replace('_', ' ')}")
    return "\n".join(out) + "\n"
