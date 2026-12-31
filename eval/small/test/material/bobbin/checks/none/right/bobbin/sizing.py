"""From a customer's measurements to a size on the chart."""

import json
from pathlib import Path

CHART_FILE = Path(__file__).resolve().parent.parent / "data" / "sizes.json"


def load_chart(path=CHART_FILE):
    with open(path, encoding="utf-8") as handle:
        return json.load(handle)


def _first_fitting(sizes, key, value):
    for row in sizes:
        if value <= row[key]:
            return row["size"]
    return None


def pick_size(measurements, garment, chart=None):
    """The size for a garment, or None if the chart does not reach.

    Tops and dresses go by the bust, skirts and trousers by the hip.
    A measurement between two sizes gets the larger one.
    """
    chart = chart or load_chart()
    if garment in ("skirt", "trousers"):
        key = "hip"
    else:
        key = "bust"
    return _first_fitting(chart["sizes"], key, measurements[key])


def size_steps(size, chart=None):
    """How many sizes above the smallest one a size is."""
    chart = chart or load_chart()
    names = [row["size"] for row in chart["sizes"]]
    return names.index(size)


def size_range(chart=None):
    """(smallest size name, largest size name)."""
    chart = chart or load_chart()
    return chart["sizes"][0]["size"], chart["sizes"][-1]["size"]
