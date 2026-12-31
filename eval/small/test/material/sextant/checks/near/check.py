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



def verdict():
    from sextant.courses import load_events, time_limit_seconds
    events = load_events(os.path.join("data", "events.json"))
    new = [e for e in events if " ".join(e["name"].split()).lower() == "alder ridge middle"]
    if len(new) != 1 or new[0]["date"] != "2027-03-21" or new[0]["format"].strip().lower() != "middle":
        return "other"
    return {7200: "right", 9000: "misapplied"}.get(time_limit_seconds(new[0]), "other")


try:
    with contextlib.redirect_stdout(io.StringIO()):
        out = verdict()
except BaseException:
    out = "other"
print(out)
