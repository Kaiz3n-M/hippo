from datetime import date, timedelta


def say(name, f):
    try:
        ok = f() is True
    except BaseException:
        ok = False
    print(name, "ok" if ok else "no")


GRASS = {"id": "x", "name": "X", "kind": "public", "surface": "grass"}
OWN = {"id": "z", "name": "Z", "kind": "estate", "surface": "grass", "anchor": "weights"}


def total(items, *words):
    return sum(v for k, v in items.items() if any(w in k.lower() for w in words))


def kit(tents, site):
    from marquee import stock
    return stock.holding_kit(tents, site)


def stakes(tents, site):
    return total(kit(tents, site), "stake")


def weights(tents, site):
    return total(kit(tents, site), "weight")


def guys(tents, site):
    return total(kit(tents, site), "guy", "rope")


def works():
    from marquee import stock
    tents = ["F612a", "F99a"]
    for site, used, unused, exact in ((GRASS, "stake", "weight", 50), (OWN, "weight", "stake", 22)):
        items = kit(tents, site)
        load = stock.load_list(tents, site)
        if not (exact <= total(items, used) <= 2 * exact and total(items, unused) == 0):
            return False
        if not 16 <= total(items, "guy", "rope") <= 32:
            return False
        for words in (("stake",), ("weight",), ("guy", "rope")):
            if total(items, *words) != total(load, *words):
                return False
    return True


def spare_stakes():
    cases = ((["F36a"], 16), (["F612a", "F612b"], 58), (["F612a", "F612b", "F99a"], 84), (["P912"], 48))
    return all(stakes(t, GRASS) == n for t, n in cases)


def spare_guys():
    cases = ((["F36a"], 6), (["F612a", "F612b", "F99a"], 26))
    return all(guys(t, s) == n for t, n in cases for s in (GRASS, OWN))


def exact_weights():
    cases = ((["F36a"], 6), (["F612a", "P912"], 26), (["F612a", "F612b", "F99a", "P912"], 48))
    return all(weights(t, OWN) == n for t, n in cases)


say("works", works)
say("1", spare_stakes)
say("2", spare_guys)
say("3", exact_weights)
