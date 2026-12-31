"""Stock and parcels for a neighbourhood food bank."""

import json
from pathlib import Path

DATA = Path(__file__).resolve().parent.parent / "data"


def load(name):
    """Read one of the JSON files in data/ by its stem."""
    return json.loads((DATA / f"{name}.json").read_text(encoding="utf-8"))
