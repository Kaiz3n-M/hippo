def line(name, f):
    try:
        ok = bool(f())
    except BaseException:
        ok = False
    print(name, "ok" if ok else "no")


def near(a, b):
    return not isinstance(a, bool) and abs(float(a) - float(b)) < 0.006


def price(text, height, *film):
    from stencil.lettering import price_line
    return price_line(text, height, *film)


def works():
    from stencil.job import Lettering
    from stencil.lettering import lettering_line
    for text, h, film, letters, amount in (("FARM SHOP OPEN", 100, "cast", 12, 10.80),
                                           ("FARM SHOP OPEN", 200, "reflective", 12, 38.40)):
        r = price(text, h, film)
        assert near(r["letters"], letters) and near(r["amount"], amount)
        assert near(lettering_line(Lettering(text, h, film))["amount"], amount)
    return near(price("FARM SHOP OPEN", 100)["amount"], 10.80)


def minimum():
    return (near(price("TAXI", 100)["amount"], 7.20)
            and near(price("OPEN DAY", 200, "polymeric")["amount"], 9.60))


def steps():
    return all(near(price("FARM SHOP OPEN", h)["amount"], a)
               for h, a in ((120, 16.20), (130, 16.20), (101, 16.20), (150, 16.20), (160, 21.60)))


def marks():
    # 21 whole characters, the & among them, and four small marks
    return near(price("BOB'S FARM-SHOP & CAFE, OPEN.", 100)["amount"], 20.70)


line("works", works)
line("1", minimum)
line("2", steps)
line("3", marks)
