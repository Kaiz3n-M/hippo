"""What goes to the saw, and how much stock to order."""

import math

from .materials import stock_for

# share of a sheet that ends up as usable pieces
YIELD = 0.8


def fits_sheet(piece):
    stock = stock_for(piece.material, piece.thickness)
    long_side, short_side = max(piece.width, piece.height), min(piece.width, piece.height)
    return (long_side <= max(stock.sheet_width, stock.sheet_height)
            and short_side <= min(stock.sheet_width, stock.sheet_height))


def cut_list(job):
    """One row for each piece of the job, as a dict."""
    rows = []
    for piece in job.pieces:
        if not fits_sheet(piece):
            raise ValueError(f"{piece.label}: larger than the stock sheet")
        rows.append({
            "label": piece.label,
            "material": piece.material,
            "thickness": piece.thickness,
            "width": piece.width,
            "height": piece.height,
            "qty": piece.qty,
            "edge": piece.edge,
        })
    return rows


def sheets_needed(job):
    """Number of whole sheets to order, keyed by (material, thickness)."""
    areas = {}
    for piece in job.pieces:
        key = (piece.material, piece.thickness)
        areas[key] = areas.get(key, 0.0) + piece.area_m2() * piece.qty
    sheets = {}
    for (material, thickness), area in areas.items():
        stock = stock_for(material, thickness)
        usable = stock.sheet_width * stock.sheet_height / 1_000_000 * YIELD
        sheets[(material, thickness)] = math.ceil(area / usable)
    return sheets


def format_cut_list(rows):
    """The cut list as plain text for the workshop printer."""
    lines = []
    for row in rows:
        lines.append(
            f"{row['label']:<20} {row['material']:<10} {row['thickness']:>2} mm  "
            f"{row['width']} x {row['height']}  x{row.get('qty', 1)}  {row['edge']}"
        )
    return "\n".join(lines)


def saw_ticket(job):
    """What the saw operator is handed."""
    rows = []
    for row in cut_list(job):
        if row["edge"] == "polished":
            row["width"] += 2
            row["height"] += 2
        rows += [dict(row, qty=1) for _ in range(row["qty"])]
    rows.sort(key=lambda r: -r["width"] * r["height"])
    rows.sort(key=lambda r: (r["thickness"], r["material"]))
    return {"rows": rows, "text": format_cut_list(rows)}
