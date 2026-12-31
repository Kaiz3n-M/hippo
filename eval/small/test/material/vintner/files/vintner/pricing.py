"""Order lines and totals. An order line is (lot, quantity)."""

CASE_SIZE = 12
CASE_DISCOUNT = 0.05


def line_total(lot, quantity):
    return round(lot["price"] * quantity, 2)


def case_total(lines):
    """Totals for a mixed order."""
    for lot, quantity in lines:
        if quantity <= 0:
            raise ValueError("quantity must be positive for " + lot["id"])
    bottles = sum(quantity for _, quantity in lines)
    gross = round(sum(line_total(lot, q) for lot, q in lines), 2)
    discount = 0.0
    if bottles >= CASE_SIZE:
        discount = round(gross * CASE_DISCOUNT, 2)
    return {
        "bottles": bottles,
        "gross": gross,
        "discount": discount,
        "total": round(gross - discount, 2),
    }


def format_euros(amount):
    return "EUR {:,.2f}".format(amount)
