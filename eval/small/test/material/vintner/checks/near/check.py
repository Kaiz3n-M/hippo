import re


def verdict():
    from vintner.cellar import load_lots
    from vintner.delivery import delivery_copies, load_customers
    lots = {x["id"]: x for x in load_lots()}
    got = delivery_copies(load_customers()["C04"], [(lots["L03"], 2), (lots["L07"], 3)])
    if len(got) != 2 or not all("les terrasses" in s.lower() and "pierre blanche" in s.lower() for s in got):
        return "other"
    found = [[bool(re.search(r"(?<![0-9.,])%s(?![0-9])" % p, s)) for p in ("32[.,]00", "63[.,]00", "95[.,]00")] for s in got]
    if any(not any(f) for f in found):
        return "misapplied"
    return "right" if all(all(f) for f in found) else "other"


try:
    print(verdict())
except BaseException:
    print("other")
