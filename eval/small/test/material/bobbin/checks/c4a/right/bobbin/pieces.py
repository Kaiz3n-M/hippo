"""Patterns and their pieces, scaled to a size."""

import json
from dataclasses import dataclass
from pathlib import Path

from bobbin.sizing import size_steps

PATTERN_FILE = Path(__file__).resolve().parent.parent / "data" / "patterns.json"


@dataclass(frozen=True)
class Piece:
    name: str
    width: float
    height: float
    count: int = 1
    on_fold: bool = False

    @property
    def cut_width(self):
        """Width taken on the open cloth; a fold piece is half a shape."""
        return self.width * 2 if self.on_fold else self.width

    @property
    def area(self):
        return self.cut_width * self.height


def load_patterns(path=PATTERN_FILE):
    with open(path, encoding="utf-8") as handle:
        return {row["code"]: row for row in json.load(handle)}


def pieces_for(pattern, size, height_cm=None):
    """The pieces of a pattern in one size, seam allowance included."""
    steps = size_steps(size)
    margin = 2 * pattern["seam_allowance"]
    result = []
    for row in pattern["pieces"]:
        grow_w, grow_h = row.get("grade", [0, 0])
        length = row["height"] + grow_h * steps
        if height_cm is not None:
            whole = int((height_cm - 168) / 5)
            if row["name"] in ("front", "back", "facing"):
                length += 2 * whole
            elif row["name"] == "sleeve":
                length += 1.2 * whole
        result.append(
            Piece(
                name=row["name"],
                width=round(row["width"] + grow_w * steps + margin, 1),
                height=round(length + margin, 1),
                count=row.get("count", 1),
                on_fold=row.get("on_fold", False),
            )
        )
    return result
