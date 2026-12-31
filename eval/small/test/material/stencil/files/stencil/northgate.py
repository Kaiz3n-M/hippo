"""House number plates, ordered in batches by Northgate Homes."""

from .job import Piece

PLATE_WIDTH = 200
PLATE_HEIGHT = 150
HOLE_INSET = 25


def plate_holes():
    """Centres of the four fixing holes, measured from the bottom left."""
    right = PLATE_WIDTH - HOLE_INSET
    top = PLATE_HEIGHT - HOLE_INSET
    return [(HOLE_INSET, HOLE_INSET), (right, HOLE_INSET),
            (HOLE_INSET, top), (right, top)]


def plate(number):
    piece = Piece(f"plate {number}", "aluminium", 2, PLATE_WIDTH, PLATE_HEIGHT)
    return {"piece": piece, "holes": plate_holes()}


def batch(first, last, step=2):
    """Plates for one side of a street, odd or even numbers."""
    if last < first:
        raise ValueError("last number is below the first")
    return [plate(number) for number in range(first, last + 1, step)]
