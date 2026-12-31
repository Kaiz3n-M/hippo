"""Tiling a pattern piece onto A4 sheets."""

import math

# The printable part of an A4 sheet in centimetres.
SHEET_W = 19.0
SHEET_H = 27.7
OVERLAP_CM = 1.0


def _needed(length, sheet):
    if length <= sheet:
        return 1
    return 1 + math.ceil(round((length - sheet) / (sheet - OVERLAP_CM), 6))


def grid(piece):
    """(columns, rows) of sheets that cover the piece as it is drawn."""
    return _needed(piece.width, SHEET_W), _needed(piece.height, SHEET_H)


def sheet_count(pieces):
    """Sheets for one copy of every piece."""
    total = 0
    for piece in pieces:
        columns, rows = grid(piece)
        total += columns * rows
    return total


def _starts(length, sheet, overlap):
    starts = [0.0]
    while starts[-1] + sheet < length - 1e-6:
        starts.append(round(starts[-1] + sheet - overlap, 2))
    return starts


def pages(pieces):
    """One dict for each sheet, in print order."""
    sheets = []
    sheets.append({"piece": None, "label": "TEST", "x": 0, "y": 0, "width": 5, "height": 5})
    for piece in pieces:
        overlap = 1.5 if piece.height > 100 else OVERLAP_CM
        columns = _starts(piece.width, SHEET_W, overlap)
        rows = _starts(piece.height, SHEET_H, overlap)
        for r, y in enumerate(rows):
            letter = chr(ord("A") + len(rows) - 1 - r)
            for c, x in enumerate(columns):
                sheets.append({"piece": piece.name, "label": "%s %s%d" % (piece.name, letter, c + 1),
                               "x": x, "y": y, "width": round(min(SHEET_W, piece.width - x), 2),
                               "height": round(min(SHEET_H, piece.height - y), 2)})
    return sheets
