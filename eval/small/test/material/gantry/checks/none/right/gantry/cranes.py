"""Cranes, their sites and their load charts."""

import json
from pathlib import Path

DATA = Path(__file__).resolve().parent.parent / "data" / "sites.json"

# Slings, chains and shackles hang from the hook too.
RIGGING_SHARE = 0.10


def _load():
    with open(DATA, encoding="utf-8") as handle:
        return json.load(handle)


def crane(crane_id):
    for entry in _load()["cranes"]:
        if entry["id"] == crane_id:
            return entry
    raise KeyError(crane_id)


def site_of(crane_id):
    wanted = crane(crane_id)["site"]
    return next(s for s in _load()["sites"] if s["id"] == wanted)


def capacity(crane_id, radius):
    """Kilograms allowed at a radius in metres, 0 beyond the jib.

    Between two chart points the further one counts.
    """
    for point, kilos in crane(crane_id)["chart"]:
        if radius <= point:
            return kilos
    return 0


def hook_weight(load_kg):
    return load_kg * (1 + RIGGING_SHARE)


def can_carry(crane_id, load_kg, radius):
    return hook_weight(load_kg) <= capacity(crane_id, radius)


def furthest_radius(crane_id, load_kg):
    """The furthest chart radius that takes the load, or None."""
    fitting = [point for point, kilos in crane(crane_id)["chart"]
               if hook_weight(load_kg) <= kilos]
    return max(fitting) if fitting else None


def cranes_for(site_id, load_kg, radius):
    return sorted(c["id"] for c in _load()["cranes"]
                  if c["site"] == site_id and can_carry(c["id"], load_kg, radius))
