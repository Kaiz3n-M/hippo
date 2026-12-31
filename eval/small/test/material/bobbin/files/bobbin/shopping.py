"""The list that goes in the envelope with a pattern."""

import math

from bobbin.yardage import cloth_needed

CLOTH_PER_SPOOL_CM = 200
SPARE_BUTTONS = 1


def spools(length_cm):
    """One spool of thread for every two metres of cloth, started or whole."""
    return max(1, math.ceil(length_cm / CLOTH_PER_SPOOL_CM))


def shopping_list(pattern, pieces, fabric):
    length = cloth_needed(pieces, fabric)
    items = {"cloth_cm": length, "thread_spools": spools(length)}
    if pattern.get("buttons"):
        items["buttons"] = pattern["buttons"] + SPARE_BUTTONS
    if pattern.get("zip_cm"):
        items["zip_cm"] = pattern["zip_cm"]
    return items


def as_lines(items):
    names = {
        "cloth_cm": "Cloth (cm)",
        "thread_spools": "Thread (spools)",
        "buttons": "Buttons",
        "zip_cm": "Zip (cm)",
    }
    return ["%s: %s" % (names[key], value) for key, value in items.items()]
