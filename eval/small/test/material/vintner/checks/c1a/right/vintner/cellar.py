"""Lots in the cellar."""

import json
from pathlib import Path

DATA = Path(__file__).resolve().parent.parent / "data"


def load_lots(path=DATA / "lots.json"):
    with open(path, encoding="utf-8") as fh:
        return json.load(fh)


def available(lots, wine):
    """Bottles of a wine that are ours to sell."""
    return sum(
        lot["bottles"]
        for lot in lots
        if lot["wine"] == wine and lot["owner"] is None
    )


def bin_key(code):
    """Sort key for bin codes such as 'B-12': aisle letter, then number."""
    aisle, number = code.split("-")
    return aisle, int(number)


def in_bin(lots, code):
    return [lot for lot in lots if lot["bin"] == code]


def move(lots, lot_id, new_bin):
    """Return a new list of lots with one lot moved to another bin."""
    bin_key(new_bin)
    if not any(lot["id"] == lot_id for lot in lots):
        raise KeyError(lot_id)
    return [
        dict(lot, bin=new_bin) if lot["id"] == lot_id else lot
        for lot in lots
    ]


def draw(lots, lot_id, quantity):
    """Return a new list of lots with bottles taken out of one lot."""
    result = []
    found = False
    for lot in lots:
        if lot["id"] == lot_id:
            found = True
            if quantity > lot["bottles"]:
                raise ValueError("not enough bottles in " + lot_id)
            lot = dict(lot, bottles=lot["bottles"] - quantity)
        result.append(lot)
    if not found:
        raise KeyError(lot_id)
    return result


def closing_window(lots, year):
    """Lots whose drinking window has ended or ends in the given year."""
    closing = [
        lot for lot in lots
        if lot["bottles"] > 0 and lot["drink_to"] <= year
    ]
    return sorted(closing, key=lambda lot: (lot["producer"], lot["vintage"]))


def stock_by_aisle(lots):
    totals = {}
    for lot in lots:
        aisle = bin_key(lot["bin"])[0]
        totals[aisle] = totals.get(aisle, 0) + lot["bottles"]
    return totals


def running_out(lots, year):
    def end(lot):
        return lot["drink_to"] + (2 if lot["format_ml"] >= 1500 else 0)

    chosen = [
        lot for lot in lots
        if lot["bottles"] > 0 and end(lot) <= year
        and (lot["owner"] is not None or lot["bottles"] >= 6)
    ]
    return sorted(chosen, key=lambda lot: (lot["owner"] is not None, end(lot), lot["producer"]))
