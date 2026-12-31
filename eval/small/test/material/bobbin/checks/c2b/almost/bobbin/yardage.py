"""How much cloth to buy."""

import json
import math
from pathlib import Path

from bobbin.layout import plan

FABRIC_FILE = Path(__file__).resolve().parent.parent / "data" / "fabrics.json"
STEP_CM = 10
SHRINK = 0.08
SHRINKING_FIBRES = ("cotton", "linen")


def load_fabrics(path=FABRIC_FILE):
    with open(path, encoding="utf-8") as handle:
        return {row["id"]: row for row in json.load(handle)}


def round_up(length, step):
    return int(math.ceil(round(length / step, 6)) * step)


def cloth_needed(pieces, fabric):
    """Centimetres of cloth to buy, always rounded up."""
    _, length = plan(pieces, fabric)
    if fabric["fibre"] in SHRINKING_FIBRES:
        length *= 1 + SHRINK
    repeat = fabric.get("repeat_cm", 0)
    step = STEP_CM
    if repeat >= 2:
        length += repeat * sum(piece.count for piece in pieces if piece.name in ("front", "back"))
        step = STEP_CM
    return round_up(length, step)


def price(pieces, fabric):
    """What the cloth costs, in euros."""
    return round(cloth_needed(pieces, fabric) / 100 * fabric["per_metre"], 2)
