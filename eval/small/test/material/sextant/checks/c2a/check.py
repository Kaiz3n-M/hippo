import contextlib, io, os, sys

sys.dont_write_bytecode = True
sys.path.insert(0, os.getcwd())


def line(name, test):
    try:
        with contextlib.redirect_stdout(io.StringIO()):
            ok = bool(test())
    except BaseException:
        ok = False
    print(name, "ok" if ok else "no")



def entry(slot, number=7):
    return {"name": "Ada Lind", "club": "Fjell", "card": number, "start_list": slot}


def card(start, number=7):
    return {"card": number, "start": start, "finish": 37000, "punches": [[100, 36900]]}


def seen(slot, punch):
    from sextant.timing import running_time, splits, start_time
    from sextant.results import rank_class
    e, c = entry(slot), card(punch)
    row = rank_class([e], {7: c}, [100])[0]
    return start_time(e, c), running_time(e, c), list(splits(e, c, [100])), row["time"]


def timed_from(slot, punch, start):
    s, r, legs, t = seen(slot, punch)
    return s == start and r == 37000 - start and t == r and legs == [36900 - start, 100]


def basics():
    return (timed_from(None, 36050, 36050) and timed_from(36000, None, 36000)
            and seen(None, None)[:2] == (None, None) and seen(36000, 36000)[1] == 1000)


def works():
    return basics()


def part1():
    return timed_from(36000, 36060, 36000) and timed_from(36000, 36179, 36000)


def part2():
    return timed_from(36000, 36180, 36180) and timed_from(36000, 36400, 36400)


def part3():
    for punch in (35980, 35700):
        _, r, _, t = seen(36000, punch)
        if not r == t == 37000 - punch + 30:
            return False
    return True


line("works", works)
line("1", part1)
line("2", part2)
line("3", part3)
