"""Laying pieces on a slab, row by row."""

from dataclasses import dataclass

KERF = 0.4
TRIM = 2.0


@dataclass(frozen=True)
class Piece:
    id: str
    length: float
    width: float
    cutout: bool = False
    edges: tuple = ()

    @property
    def area(self):
        return self.length * self.width / 10_000


def usable_size(slab):
    """Raw slabs have rough sides, so a strip comes off all round."""
    return slab.length - 2 * TRIM, slab.width - 2 * TRIM


def lay_out(slab, pieces):
    """Place pieces in rows. Returns (placements, pieces that did not fit).

    A placement is (piece id, x, y, length, width), measured from the corner
    of the trimmed slab. The blade takes its kerf between neighbours only.
    """
    max_x, max_y = usable_size(slab)
    placed, left = [], []
    x = y = row_height = 0.0
    for piece in sorted(pieces, key=lambda p: (-p.width, -p.length, p.id)):
        start = x + KERF if x else 0.0
        if start + piece.length <= max_x and y + piece.width <= max_y:
            placed.append((piece.id, start, y, piece.length, piece.width))
            x = start + piece.length
            row_height = max(row_height, piece.width)
            continue
        next_row = y + row_height + KERF if row_height else y
        if piece.length <= max_x and next_row + piece.width <= max_y:
            y, row_height = next_row, piece.width
            placed.append((piece.id, 0.0, y, piece.length, piece.width))
            x = piece.length
        else:
            left.append(piece)
    return placed, left


def leftovers(slab, placements):
    """The free rectangles (length, width) once the pieces are sawn out."""
    max_x, max_y = usable_size(slab)
    rows = {}
    for _, x, y, length, width in placements:
        end, height = rows.get(y, (0.0, 0.0))
        rows[y] = (max(end, x + length), max(height, width))
    free = []
    bottom = 0.0
    for y in sorted(rows):
        end, height = rows[y]
        rest = max_x - end - KERF
        if rest > 0:
            free.append((round(rest, 1), round(height, 1)))
        bottom = y + height
    below = max_y - bottom - (KERF if rows else 0)
    if below > 0:
        free.append((round(max_x, 1), round(below, 1)))
    return free
