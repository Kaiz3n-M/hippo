"""Wall plaques."""

HOLE_INSET = 12


def plaque_holes(width, height):
    right, top = width - HOLE_INSET, height - HOLE_INSET
    return [(HOLE_INSET, HOLE_INSET), (right, HOLE_INSET), (HOLE_INSET, top), (right, top)]
