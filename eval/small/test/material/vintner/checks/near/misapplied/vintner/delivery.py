"""Delivery notes."""

import json

from .cellar import DATA
from .pricing import format_euros, line_total


def load_customers(path=DATA / "customers.json"):
    with open(path, encoding="utf-8") as fh:
        return {c["id"]: c for c in json.load(fh)}


def describe(lot):
    size = "" if lot["format_ml"] == 750 else " {} ml".format(lot["format_ml"])
    return "{} {} {}{}".format(lot["producer"], lot["wine"], lot["vintage"], size)


def delivery_note(customer, lines):
    """The text that goes on the van with an order."""
    priced = not customer.get("hide_prices", False)
    out = ["Delivery note", customer["name"], customer["address"], ""]
    total = 0.0
    for lot, quantity in lines:
        row = "{} x {}".format(quantity, describe(lot))
        if priced:
            amount = line_total(lot, quantity)
            total += amount
            row += "  @ {}  {}".format(
                format_euros(lot["price"]), format_euros(amount))
        out.append(row)
    out.append("")
    out.append("Bottles: {}".format(sum(q for _, q in lines)))
    if priced:
        out.append("Order value: " + format_euros(total))
    out.append("Received by: ____________________")
    return "\n".join(out)


def delivery_copies(customer, lines):
    """The note for the van and the copy the customer keeps."""
    van = delivery_note(dict(customer, hide_prices=True), lines)
    return [van, delivery_note(customer, lines)]
