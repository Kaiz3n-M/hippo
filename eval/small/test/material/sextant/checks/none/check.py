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



def test():
    from sextant.courses import course_summary, load_courses
    made = {"short": {"classes": ["A", "B"], "length_m": 1250, "controls": [31, 40, 100]},
            "flat": {"classes": [], "length_m": 3000, "controls": [100]}}
    for courses in (made, load_courses(os.path.join("data", "courses.json"))):
        got = course_summary(courses)
        if set(got) != set(courses):
            return False
        for name, course in courses.items():
            row = got[name]
            if (sorted(row["classes"]) != sorted(course["classes"])
                    or row["controls"] != len(course["controls"])
                    or abs(row["length_km"] - course["length_m"] / 1000) > 1e-9):
                return False
    return True


try:
    with contextlib.redirect_stdout(io.StringIO()):
        ok = test()
except BaseException:
    ok = False
print("right" if ok else "no")
