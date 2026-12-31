def lot(bin, bottles, owner=None):
    return {"id": bin, "wine": "W", "producer": "P", "vintage": 2015, "format_ml": 750, "bottles": bottles,
            "bin": bin, "drink_from": 2018, "drink_to": 2030, "owner": owner, "price": 10.0}


def right():
    from vintner.cellar import aisle_split, load_lots
    real = aisle_split(load_lots())
    want = {"A": (82, 0), "B": (35, 12), "C": (22, 0), "D": (96, 6)}
    made = aisle_split([lot("E-1", 3, "C01"), lot("E-12", 4, "C02"), lot("F-2", 7), lot("F-10", 1)])
    for got, w in ((real, want), (made, {"E": (0, 7), "F": (8, 0)})):
        if set(got) != set(w) or any((got[k]["ours"], got[k]["held"]) != v for k, v in w.items()):
            return False
    return True


try:
    print("right" if right() else "no")
except BaseException:
    print("no")
