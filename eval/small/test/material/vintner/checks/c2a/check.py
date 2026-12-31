def line(key, test):
    try:
        ok = bool(test())
    except BaseException:
        ok = False
    print(key, "ok" if ok else "no")

def lines(*pairs):
    from vintner.cellar import load_lots
    lots = {x["id"]: x for x in load_lots()}
    return [(lots[i], q) for i, q in pairs]


def quote(*pairs):
    from vintner.pricing import order_quote
    return order_quote(lines(*pairs))


def near(a, b):
    return abs(float(a) - b) < 0.005


def shows(q, bottles, gross, discount, total, rows):
    got = q["lines"]
    return ((bottles is None or q["bottles"] == bottles) and near(q["gross"], gross)
            and near(q["discount"], discount) and near(q["total"], total) and len(got) == len(rows)
            and all(g[0] == r[0] and g[1] == r[1] and near(g[2], r[2]) and near(g[3], r[3])
                    for g, r in zip(got, rows)))


def works():
    from vintner.pricing import case_total
    for pairs, want in (
            ((("L03", 15), ("L03", 5)), (20, 320, 16, 304, [("L03", 15, 240, 12), ("L03", 5, 80, 4)])),
            ((("L03", 4), ("L09", 2)), (6, 87, 0, 87, [("L03", 4, 64, 0), ("L09", 2, 23, 0)]))):
        q = quote(*pairs)
        if not shows(q, *want):
            return False
        c = case_total(lines(*pairs))
        if c["bottles"] != q["bottles"] or not all(near(c[k], float(q[k])) for k in ("gross", "discount", "total")):
            return False
    return True


def magnums():
    yes = quote(("L02", 3), ("L03", 6))
    no = quote(("L02", 2), ("L03", 7))
    return float(yes["discount"]) > 0 and near(no["discount"], 0)


def rare():
    a = quote(("L07", 12))
    b = quote(("L07", 4), ("L03", 15))
    c = quote(("L07", 8), ("L03", 5))
    return (near(a["discount"], 0) and near(b["discount"], 12) and near(b["lines"][0][3], 0)
            and near(c["discount"], 4))


def euro():
    return (near(quote(("L09", 12))["total"], 131) and near(quote(("L09", 15))["total"], 163)
            and near(quote(("L09", 3))["total"], 34.5))


line("works", works)
line("1", magnums)
line("2", rare)
line("3", euro)
