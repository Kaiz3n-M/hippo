from larder.report import monthly_summary, summary_text

M = "2027-03"


def run(sizes, donations, repeat=()):
    """sizes of households, one collection each; repeat: indexes collecting again."""
    households = {f"H{i}": {"code": f"H{i}", "size": s} for i, s in enumerate(sizes)}
    visits = [{"code": c, "date": f"{M}-04", "issued": f"{M}-01", "source": "gp"}
              for c in households]
    visits += [{"code": f"H{i}", "date": f"{M}-18", "issued": f"{M}-15", "source": "gp"}
               for i in repeat]
    gifts = [{"date": f"{M}-02", "donor": "d", "kind": k, "gross_kg": kg, "crates": 0}
             for k, kg in donations]
    s = monthly_summary(M, visits, households, gifts)
    s["month"], s["parcels"], s["people"], s["donated_kg"]
    return s


def under(value):
    return isinstance(value, str) and " ".join(value.lower().split()) == "under 5"


def works():
    s = run([1, 2], [("public", 43.7), ("foodbank", 25.2)], repeat=[1])
    old = {"month": M, "parcels": 3, "people": 5, "donated_kg": 68.9}
    big = run([6, 6, 6, 6, 6, 6], [("public", 100.0)])
    return (s != old and s["month"] == M and isinstance(summary_text(s), str)
            and isinstance(summary_text(big), str))


def small():
    s = run([1, 2], [("public", 100.0)])
    if not under(s["people"]):
        return False
    for key, value in s.items():
        if ("household" in key.lower() or "people" in key.lower()) and not isinstance(value, str):
            if 1 <= value <= 4:
                return False
    return run([4, 4, 4], [("public", 100.0)])["people"] == 12


def own():
    s = run([6, 6], [("public", 100.0), ("foodbank", 50.0), ("shop", 20.0)])
    return float(s["donated_kg"]) == 120


def tens():
    return all(float(run([6, 6], [("public", kg)])["donated_kg"]) == want
               for kg, want in ((438.6, 430), (47.0, 40), (219.9, 210)))


def say(name, f):
    try:
        ok = bool(f())
    except BaseException:
        ok = False
    print(name, "ok" if ok else "no")

say("works", works)
say("1", small)
say("2", own)
say("3", tens)
