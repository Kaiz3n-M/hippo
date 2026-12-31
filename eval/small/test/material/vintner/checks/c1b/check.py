def line(key, test):
    try:
        ok = bool(test())
    except BaseException:
        ok = False
    print(key, "ok" if ok else "no")

def note(taster, score, wine="Pierre Blanche", faulty=False, comment=""):
    from vintner.tastings import make_note
    return make_note(taster, wine, score, faulty, comment)


def panel():
    from vintner.tastings import load_panel
    return load_panel()


def card(notes, wine="Pierre Blanche"):
    from vintner.tastings import shelf_card
    return shelf_card(notes, wine, panel())


def number(x):
    if isinstance(x, bool) or x is None:
        return None
    return float(str(x).strip())


def sheet_score(notes):
    from vintner.tastings import tasting_sheet
    text = tasting_sheet(notes, "Pierre Blanche", panel())
    rows = [r for r in text.lower().splitlines() if "house score" in r]
    return rows[0].split("house score", 1)[1].strip(" :\t")


def works():
    notes = [note("Bastien", 14), note("Priya", 16), note("Stranger", 2), note("Marc", 3, wine="Other")]
    c = card(notes)
    empty = card([])
    return (c["wine"] == "Pierre Blanche" and number(c["score"]) == 15.0
            and sorted(c["tasters"]) == ["Bastien", "Priya"]
            and float(sheet_score(notes).split()[0]) == 15.0
            and empty["score"] is None and list(empty["tasters"]) == [])


def faulty():
    notes = [note("Odile", 16), note("Bastien", 16), note("Priya", 9, faulty=True)]
    s = card(notes)["score"]
    none = s is None or str(s).strip().lower() == "retaste"
    return none and "retaste" in sheet_score(notes)


def double():
    a = card([note("Odile", 18), note("Priya", 15), note("Marc", 15)])["score"]
    b = card([note("Odile", 12), note("Bastien", 15), note("Priya", 15)])["score"]
    return number(a) == 16.5 and number(b) == 13.5


def halves():
    def of(*s):
        return number(card([note(n, x) for n, x in zip(("Bastien", "Priya", "Marc"), s)])["score"])
    return of(16, 16, 15) == 15.5 and of(15.9) == 15.5 and of(14, 14, 15) == 14.0 and of(17, 17, 18) == 17.0


line("works", works)
line("1", faulty)
line("2", double)
line("3", halves)
