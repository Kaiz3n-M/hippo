def line(name, f):
    try:
        ok = bool(f())
    except BaseException:
        ok = False
    print(name, "ok" if ok else "no")


def near(a, b):
    return not isinstance(a, bool) and abs(float(a) - float(b)) < 0.006


from stencil.job import Job, Piece


def both(pieces, hours=0):
    from stencil.quote import final_figures, quote
    job = Job("Zed", [Piece(f"p{i}", "composite", 3, w, h) for i, (w, h) in enumerate(pieces)], fitting_hours=hours)
    return final_figures(job), quote(job)


def shows(pieces, hours, **want):
    return all(near(r[k], v) for r in both(pieces, hours) for k, v in want.items())


def works():
    return shows([(2000, 1000), (500, 500)], 1, goods=95, fitting=40, net=135, vat=27, total=162)


def fives():
    return (shows([(2000, 1000)], 0, net=85, vat=17, total=102)
            and shows([(2000, 1000), (500, 600)], 1, net=140, vat=28, total=168))


def floor():
    return shows([(500, 500)], 0, goods=45, net=45, vat=9, total=54)


def fitting():
    # something lifts a small job, and an hour on site comes wholly on top of it
    a, b = both([(500, 500)], 0), both([(500, 500)], 1)
    return all(float(x["net"]) > 20 and near(y["net"] - x["net"], 40) for x, y in zip(a, b))


line("works", works)
line("1", fives)
line("2", floor)
line("3", fitting)
