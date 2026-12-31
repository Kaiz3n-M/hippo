"""Loads the data files that the rest of the package works from."""

import json
from pathlib import Path

DATA = Path(__file__).resolve().parent.parent / "data"


def _load(name):
    with open(DATA / name, encoding="utf-8") as handle:
        return json.load(handle)


def tents():
    return {tent["id"]: tent for tent in _load("catalogue.json")["tents"]}


def anchoring():
    return _load("catalogue.json")["anchoring"]


def extras():
    return _load("catalogue.json")["extras"]


def sites():
    return {site["id"]: site for site in _load("sites.json")}


def staff():
    return _load("staff.json")


def area(tent):
    return tent["width"] * tent["length"]
