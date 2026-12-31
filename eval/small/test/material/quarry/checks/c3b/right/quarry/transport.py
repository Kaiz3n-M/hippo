"""Getting the stone to the customer."""

import json
from pathlib import Path

SETTINGS = Path(__file__).resolve().parent.parent / "data" / "transport.json"
ISLAND_TOWNS = {"Skerrow", "Little Skerrow"}
ISLAND_CRATE_KG = 800
FLAT_FEE = 90
FLAT_KM = 60
PER_KM = 1.8
FERRY_FEE = 140


def load_settings(path=SETTINGS):
    with open(path, encoding="utf-8") as handle:
        return json.load(handle)


def weight(piece, thickness, density):
    """Kilograms; thickness in cm, density in kg per cubic metre."""
    return round(piece.area * thickness / 100 * density, 1)


def fill(weighed, limit):
    """Split (piece, kg) pairs, in the order given, into groups under limit."""
    groups, current, load = [], [], 0.0
    for piece, kg in weighed:
        if kg > limit:
            raise ValueError(f"{piece.id} is too heavy")
        if current and load + kg > limit:
            groups.append(current)
            current, load = [], 0.0
        current.append(piece.id)
        load += kg
    if current:
        groups.append(current)
    return groups


def crates(weighed, town, settings):
    """Crates for one delivery. The island ferry's hoist takes less."""
    limit = ISLAND_CRATE_KG if town in ISLAND_TOWNS else settings["crate_limit_kg"]
    return fill(weighed, limit)


def plan_loads(weighed, truck):
    """Truck loads, as lists of piece ids."""
    limit = truck["payload_kg"] * 0.85
    loads, current, load, long = [], [], 0.0, 0
    for piece, kg in weighed:
        if kg > limit:
            raise ValueError(f"{piece.id} is too heavy")
        tall = piece.length > 220
        if current and (load + kg > limit + 1e-9 or (tall and long == 6)):
            loads.append(current)
            current, load, long = [], 0.0, 0
        current.append(piece)
        load += kg
        long += tall
    if current:
        loads.append(current)
    return [[p.id for p in sorted(group, key=lambda p: p.cutout)] for group in loads]


def delivery_fee(km, town):
    """Flat up to FLAT_KM one way, then by the kilometre."""
    fee = FLAT_FEE + max(km - FLAT_KM, 0) * PER_KM
    if town in ISLAND_TOWNS:
        fee += FERRY_FEE
    return round(fee, 2)
