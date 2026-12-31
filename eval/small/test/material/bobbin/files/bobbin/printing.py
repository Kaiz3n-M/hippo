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
