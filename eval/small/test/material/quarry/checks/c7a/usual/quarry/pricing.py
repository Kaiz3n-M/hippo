"""What a job costs."""

import json
import math
from pathlib import Path

from quarry.cutting import lay_out, leftovers

MIN_AREA = 0.25
RATES = Path(__file__).resolve().parent.parent / "data" / "rates.json"


def load_rates(path=RATES):
    with open(path, encoding="utf-8") as handle:
        return json.load(handle)


def stone_price(piece, material, rates):
    """A piece is charged as its enclosing rectangle, never below MIN_AREA."""
    area = max(piece.area, MIN_AREA)
    return round(area * rates["materials"][material]["per_m2"], 2)


def edge_price(piece, rates):
    """Only the edges named on the drawing, each rounded up to 10 cm."""
    total_cm = 0
    for edge in piece.edges:
        side = piece.length if edge in ("front", "back") else piece.width
        total_cm += math.ceil(round(side / 10, 6)) * 10
    return round(total_cm / 100 * rates["edge_per_m"], 2)


def cutout_price(piece, rates):
    return rates["cutout"] if piece.cutout else 0


def waste_charge(slab_area, pieces_area, per_m2):
    """What the customer pays for stone left over from the slab."""
    waste = max(slab_area - pieces_area, 0)
    return round(waste * per_m2, 2)


def quote(pieces, material, rates, slab=None):
    """Lines and totals. Net is rounded up to whole euros before VAT."""
    lines = []
    for piece in pieces:
        lines.append((f"{piece.id} stone", stone_price(piece, material, rates)))
        if piece.edges:
            lines.append((f"{piece.id} edges", edge_price(piece, rates)))
        if piece.cutout:
            lines.append((f"{piece.id} cut-out", cutout_price(piece, rates)))
    if slab is not None:
        used = sum(p.area for p in pieces)
        per_m2 = rates["materials"][material]["per_m2"]
        # offcuts big enough to use again are not the customer's to pay for
        placed, _ = lay_out(slab, pieces)
        keep = sum(l * w for l, w in leftovers(slab, placed) if min(l, w) >= 30) / 10_000
        amount = waste_charge(slab.area - keep, used, per_m2)
        if amount > 0:
            lines.append(("waste", amount))
    net = math.ceil(round(sum(amount for _, amount in lines), 2))
    vat = round(net * rates["vat"], 2)
    return {"lines": lines, "net": net, "vat": vat, "total": round(net + vat, 2)}
