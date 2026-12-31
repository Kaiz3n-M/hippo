from larder.packing import build_parcel, contents

LIST = {1: (1, 1, 2, 2), 3: (1, 2, 3, 3), 5: (2, 3, 4, 5), 6: (3, 4, 5, 7)}
NAMES = ("cereal", "pasta", "soup", "tinned_veg")


def kind():
    got = {n: {c: q for c, q in contents(n, "st_annes").items() if q} for n in LIST}
    usual = contents(1)
    if any("ready_meal" in g for g in got.values()) or "ready_meal" in usual:
        return "misapplied"
    if any(got[n] != dict(zip(NAMES, q)) for n, q in LIST.items()):
        return "other"
    lots = [{"id": c, "product": c, "category": c, "qty": 20, "date": "2099-01-01"}
            for c in NAMES]
    parcel = build_parcel({"code": "H1", "size": 1, "needs": []}, lots, site="st_annes")
    ok = usual.get("pasta") == 1 and usual.get("rice") == 1 and parcel["lines"]
    return "right" if ok else "other"


try:
    print(kind())
except BaseException:
    print("other")
