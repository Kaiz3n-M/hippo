import copy
from datetime import date, timedelta

from larder.packing import build_parcel

TODAY = date(2027, 3, 10)


def lot(ident, category, qty, days, product=None):
    return {"id": ident, "product": product or f"{category} {ident}",
            "category": category, "qty": qty,
            "date": None if days is None else (TODAY + timedelta(days=days)).isoformat()}


def build(lots, size=1):
    before = copy.deepcopy(lots)
    parcel = build_parcel({"code": "H1", "name": "A", "size": size, "needs": []},
                          lots, today=TODAY)
    if lots != before or parcel["code"] != "H1" or not isinstance(parcel["missing"], dict):
        raise ValueError
    return parcel


def used(parcel, category):
    out = {}
    for line in parcel["lines"]:
        if line["category"] == category and line["qty"]:
            out[line["lot"]] = out.get(line["lot"], 0) + line["qty"]
    return out


def works():
    soonest = build([lot("late", "cereal", 1, 200), lot("soon", "cereal", 1, 40)])
    stale = build([lot("old", "cereal", 1, -400), lot("good", "cereal", 1, 100)])
    return used(soonest, "cereal") == {"soon": 1} or used(stale, "cereal") == {"good": 1}


def margin():
    for days in (1, 3, 5):
        if used(build([lot("short", "cereal", 1, days)]), "cereal"):
            return False
        if used(build([lot("short", "cereal", 1, days), lot("fine", "cereal", 1, 60)]),
                "cereal") != {"fine": 1}:
            return False
    return used(build([lot("six", "cereal", 1, 6)]), "cereal") == {"six": 1}


def undated():
    a = build([lot("dated", "cereal", 1, 30), lot("none", "cereal", 1, None)])
    b = build([lot("none", "cereal", 1, None), lot("dated", "cereal", 1, 30)])
    return used(a, "cereal") == {"none": 1} and used(b, "cereal") == {"none": 1}


def two():
    lots = [lot("p1", "tinned_veg", 1, 90, "peas"), lot("p2", "tinned_veg", 9, 90, "peas"),
            lot("c", "tinned_veg", 9, 90, "carrots"), lot("b", "tinned_veg", 9, 90, "beans"),
            lot("s", "tinned_veg", 9, 90, "sweetcorn")]
    parcel = build(lots, 6)
    by = {}
    for line in parcel["lines"]:
        by[line["product"]] = by.get(line["product"], 0) + line["qty"]
    lone = build([lot("p", "tinned_veg", 9, 90, "peas")], 6)
    return (all(q <= 2 for q in by.values()) and sum(by.values()) == 8
            and sum(used(lone, "tinned_veg").values()) == 2)


def say(name, f):
    try:
        ok = bool(f())
    except BaseException:
        ok = False
    print(name, "ok" if ok else "no")

say("works", works)
say("1", margin)
say("2", undated)
say("3", two)
