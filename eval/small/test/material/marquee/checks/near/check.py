import json


def look():
    from marquee import stock
    loads = [stock.cricket_load(t) for t in (["F612a"], ["F36a", "P912"])]

    def total(items, word):
        return sum(v for k, v in items.items() if word in k.lower())

    if any(total(x, "weight") > 0 for x in loads):
        return "misapplied"
    with open("data/sites.json", encoding="utf-8") as handle:
        site = {s["id"]: s for s in json.load(handle)}["cricket"]
    ok = site["surface"].lower() == "grass" and total(loads[0], "stake") >= 26 and total(loads[1], "stake") >= 55
    return "right" if ok else "other"


try:
    print(look())
except BaseException:
    print("other")
