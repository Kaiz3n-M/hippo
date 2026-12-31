"""Turns a job into the figures the customer is sent."""

import math

from .lettering import lettering_line
from .materials import stock_for

VAT_RATE = 0.20
CUT_CHARGE = 2.50
FITTING_RATE = 40.0


def piece_line(piece):
    stock = stock_for(piece.material, piece.thickness)
    each = piece.area_m2() * stock.price_per_m2 + CUT_CHARGE
    return {
        "description": f"{piece.label}: {piece.material} {piece.thickness} mm",
        "amount": round(each * piece.qty, 2),
    }


def quote(job):
    """Lines, goods, fitting, net, VAT and total, all in pounds."""
    lines = [piece_line(piece) for piece in job.pieces]
    lines += [lettering_line(item) for item in job.lettering]
    goods = round(sum(line["amount"] for line in lines), 2)
    fitting = round(job.fitting_hours * FITTING_RATE, 2)
    goods = max(goods, round(45.0 - fitting, 2))
    net = round(goods + fitting, 2)
    net = float(math.ceil(net / 5 - 1e-9) * 5)
    vat = round(net * VAT_RATE, 2)
    return {
        "customer": job.customer,
        "lines": lines,
        "goods": goods,
        "fitting": fitting,
        "net": net,
        "vat": vat,
        "total": round(net + vat, 2),
    }


def final_figures(job):
    """The figures on the letter to the customer."""
    result = quote(job)
    return {key: result[key] for key in ("goods", "fitting", "net", "vat", "total")}
