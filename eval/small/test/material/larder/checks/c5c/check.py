from larder.packing import build_parcel, contents, packing_slip

CATS = ["cereal", "pasta", "rice", "pulses", "tinned_meat", "tinned_veg",
        "tinned_fruit", "soup", "ready_meal", "uht_milk"]
WANT = contents(1)


def build(empty=(), short=None):
    lots = [{"id": c, "product": f"{c} x", "category": c, "qty": 50, "date": "2099-01-01"}
            for c in CATS if c not in empty]
    for lot in lots:
        lot["qty"] = (short or {}).get(lot["category"], lot["qty"])
    parcel = build_parcel({"code": "H1", "name": "A", "size": 1, "needs": []}, lots)
    got = {}
    for line in parcel["lines"]:
        got[line["lot"]] = got.get(line["lot"], 0) + line["qty"]
    if parcel["code"] != "H1" or not isinstance(parcel["missing"], dict):
        raise ValueError
    if not isinstance(packing_slip(parcel), str):
        raise ValueError
    return got, parcel


def extra(got):
    return {c for c, q in got.items() if q > WANT.get(c, 0)}


def works():
    return any(extra(build([c])[0]) for c in ("tinned_meat", "pasta", "rice", "tinned_veg", "soup"))


def pulses():
    none = build(["tinned_meat"])[0]
    one = build(short={"tinned_meat": 1})[0]
    return none.get("pulses", 0) == 4 and one.get("pulses", 0) == 2


def rice():
    covered = build(["pasta"])[0]
    other, parcel = build(["rice"])
    return (covered.get("rice", 0) > WANT["rice"] and other.get("pasta", 0) == WANT["pasta"]
            and parcel["missing"].get("rice") == WANT["rice"])


def most():
    for empty in (["tinned_meat", "pasta", "tinned_veg"], ["tinned_meat", "pasta", "soup"],
                  ["tinned_meat", "pasta", "tinned_fruit"],
                  ["tinned_meat", "pasta", "cereal", "uht_milk"],
                  ["tinned_meat", "tinned_veg", "soup", "tinned_fruit"]):
        if len(extra(build(empty)[0])) > 2:
            return False
    return True


def say(name, f):
    try:
        ok = bool(f())
    except BaseException:
        ok = False
    print(name, "ok" if ok else "no")

say("works", works)
say("1", pulses)
say("2", rice)
say("3", most)
