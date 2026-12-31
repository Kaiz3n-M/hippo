"""Order lines and totals. An order line is (lot, quantity)."""

CASE_SIZE = 12
CASE_DISCOUNT = 0.05


def line_total(lot, quantity):
    return round(lot["price"] * quantity, 2)


def order_quote(lines):
    """Totals for a mixed order, line by line."""
    for lot, quantity in lines:
        if quantity <= 0:
            raise ValueError("quantity must be positive for " + lot["id"])
    bottles = sum(quantity for _, quantity in lines)
    counted = bottles
    rows = []
    for lot, quantity in lines:
        amount = line_total(lot, quantity)
        off = 0.0
        if counted >= CASE_SIZE:
            off = amount * CASE_DISCOUNT
        rows.append((lot["id"], quantity, amount, round(off, 2)))
    gross = round(sum(row[2] for row in rows), 2)
    discount = round(sum(row[3] for row in rows), 2)
    total = round(gross - discount, 2)
    return {"bottles": bottles, "gross": gross, "discount": discount,
            "total": total, "lines": rows}


def case_total(lines):
    """Totals for a mixed order."""
    quote = order_quote(lines)
    return {key: quote[key] for key in ("bottles", "gross", "discount", "total")}


def format_euros(amount):
    return "EUR {:,.2f}".format(amount)
