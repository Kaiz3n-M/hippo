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


CONTROLS = [31, 32, 33, 100]
ENTRY = {"name": "Ada Lind", "club": "Fjell", "card": 7}


def run(times, finish):
    from sextant.timing import splits
    card = {"card": 7, "start": 36000, "finish": finish,
            "punches": [[c, t] for c, t in zip(CONTROLS, times)]}
    return splits(dict(ENTRY), card, list(CONTROLS))


def clean():
    return run([36100, 36220, 36350, 36400], 36420)


def silly():
    # the unit on 32 is far behind: the leg into it is negative
    return run([36100, 32600, 36300, 36400], 36420)


def works():
    from sextant.timing import best_splits, running_time
    a, b = clean(), silly()
    best = best_splits([clean(), run([36090, 36200, 36340, 36395], 36414)])
    card = {"card": 7, "start": 36000, "finish": 36420, "punches": []}
    return (list(a) == [100, 120, 130, 50, 20] and len(b) == 5
            and all(v is None or v >= 0 for v in b) and b[0] == 100 and b[4] == 20
            and list(best) == [90, 110, 130, 50, 19]
            and running_time(dict(ENTRY), card) == 420
            and len(best_splits([a, b])) == 5)


def part1():
    b = silly()
    return len(b) == 5 and b[1] is None and b[2] is None and b[0] == 100 and b[4] == 20


def part2():
    short = run([36100, 36104, 36300, 36400], 36420)
    edge = run([36100, 36105, 36300, 36400], 36420)
    return short[1] is None and short[0] == 100 and edge[1] == 5


def part3():
    from sextant.timing import best_splits
    bad = silly()
    good = run([36090, 36200, 36340, 36395], 36414)
    after = bad[2] is None
    best = best_splits([bad, good])
    return (len(best) == 5 and best[1] is None and (not after or best[2] is None)
            and best[0] == 90 and best[4] == 19)


line("works", works)
line("1", part1)
line("2", part2)
line("3", part3)
