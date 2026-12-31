"""Results and standings for club regattas."""

import json
from pathlib import Path

DATA = Path(__file__).resolve().parent.parent / "data"


def load_fleet(path=None):
    """Return (yardsticks, boats by id)."""
    raw = json.loads(Path(path or DATA / "boats.json").read_text(encoding="utf-8"))
    boats = {boat["id"]: boat for boat in raw["boats"]}
    return raw["yardsticks"], boats


def load_series(key, path=None):
    """Return the settings of one series."""
    raw = json.loads(Path(path or DATA / "series.json").read_text(encoding="utf-8"))
    if key not in raw:
        raise KeyError(f"no series called {key}")
    return raw[key]
