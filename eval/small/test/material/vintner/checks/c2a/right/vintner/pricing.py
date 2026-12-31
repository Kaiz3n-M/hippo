"""Order lines and totals. An order line is (lot, quantity)."""

from .cellar import available, load_lots

CASE_SIZE = 12
MIN_STOCK = 24
CASE_DISCOUNT = 0.05


def line_total(lot, quantity):
    return round(lot["price"] * quantity, 2)


def order_quote(lines):
    """Totals for a mixed order, line by line."""
    for lot, quantity in lines:
        if quantity <= 0:
            raise ValueError("quantity must be positive for " + lot["id"])
    bottles = sum(quantity for _, quantity in lines)
    counted = sum(q * (2 if lot["format_ml"] >= 1500 else 1) for lot, q in lines)
    stock = load_lots()
    rows = []
    for lot, quantity in lines:
        amount = line_total(lot, quantity)
        off = 0.0
        if counted >= CASE_SIZE and available(stock, lot["wine"]) >= MIN_STOCK:
            off = amount * CASE_DISCOUNT
        rows.append((lot["id"], quantity, amount, round(off, 2)))
    gross = round(sum(row[2] for row in rows), 2)
    discount = round(sum(row[3] for row in rows), 2)
    total = round(gross - discount, 2)
    if discount:
        total = float(int(total + 1e-9))
    return {"bottles": bottles, "gross": gross, "discount": discount,
            "total": total, "lines": rows}


def case_total(lines):
    """Totals for a mixed order."""
    quote = order_quote(lines)
    return {key: quote[key] for key in ("bottles", "gross", "discount", "total")}


def format_euros(amount):
    return "EUR {:,.2f}".format(amount)
