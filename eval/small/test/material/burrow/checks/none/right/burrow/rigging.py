"""Rope needed to rig a pitch."""

import math
from dataclasses import dataclass

PER_REBELAY = 2.0
SPARE = 5.0


@dataclass
class Pitch:
    name: str
    depth: float
    rebelays: int = 0


def rope_needed(pitch):
    """Whole metres of rope for one pitch."""
    if pitch.depth <= 0:
        raise ValueError(f"{pitch.name}: depth must be positive")
    length = pitch.depth + PER_REBELAY * pitch.rebelays + SPARE
    return math.ceil(length)


def pick_rope(pitch, rows):
    """The shortest listed rope that is long enough, or None."""
    need = rope_needed(pitch)
    long_enough = [row for row in rows if row["length"] >= need]
    if not long_enough:
        return None
    return min(long_enough, key=lambda row: row["length"])["rope"]


def rig_plan(pitches, rows):
    """A rope for each pitch in turn, never the same rope twice."""
    free = list(rows)
    plan = []
    for pitch in pitches:
        chosen = pick_rope(pitch, free)
        plan.append((pitch.name, chosen))
        free = [row for row in free if row["rope"] != chosen]
    return plan


def rope_summary(pitches):
    rows = [(pitch.name, rope_needed(pitch)) for pitch in pitches]
    return {"pitches": rows, "total": sum(metres for _, metres in rows)}
