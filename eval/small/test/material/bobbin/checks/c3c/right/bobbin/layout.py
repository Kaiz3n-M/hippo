"""Laying the pieces out on the cloth."""

from dataclasses import dataclass

# The woven edge on each side is stiff and often printed on; nothing goes there.
SELVEDGE_CM = 2.0


@dataclass(frozen=True)
class Placement:
    name: str
    x: float
    y: float
    width: float
    height: float
    turned: bool = False


def _shapes(pieces):
    for piece in pieces:
        for _ in range(piece.count):
            yield piece.name, piece.cut_width, piece.height


def plan(pieces, fabric):
    """Place every piece in shelves across the cloth.

    Returns (placements, length used in cm). Cloth with a nap keeps every
    piece the same way up and unturned; other cloth lets a piece be turned
    a quarter if that is the only way it fits the width.
    """
    usable = fabric["width_cm"] - 2 * SELVEDGE_CM
    shapes = sorted(_shapes(pieces), key=lambda s: (-s[2], -s[1], s[0]))
    placements = []
    x = top = shelf = 0.0
    for name, width, height in shapes:
        turned = False
        if width > usable:
            if fabric.get("nap") or height > usable:
                raise ValueError("%s is too wide for this cloth" % name)
            width, height, turned = height, width, True
        if x + width > usable:
            top += shelf
            x = shelf = 0.0
        placements.append(
            Placement(name, round(SELVEDGE_CM + x, 1), round(top, 1), width, height, turned)
        )
        x += width
        shelf = max(shelf, height)
    return placements, round(top + shelf, 1)


def cut_list(pieces):
    """The lines the sewer ticks off."""
    big = [p for p in pieces if p.area >= 100]
    big.sort(key=lambda p: (not p.on_fold, -p.height, p.name))
    lines = ["[ ] %s x%d%s" % (p.name, p.count, " (on the fold)" if p.on_fold else "") for p in big]
    small = [p for p in pieces if p.area < 100]
    if small:
        lines.append("From the offcuts later:")
        lines += ["[ ] %s x%d%s" % (p.name, p.count, " (on the fold)" if p.on_fold else "") for p in small]
    return lines
