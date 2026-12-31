def verdict():
    from semaphore.duties import load_duties, staffing
    from semaphore.members import by_id, load_members
    duty = {d["id"]: d for d in load_duties()}["D103"]
    got = staffing(duty, by_id(load_members()))
    covered, missing = got["covered"], list(got["missing"])
    if covered is True and not missing:
        return "right"
    if covered is False and len(missing) == 1:
        return "misapplied"
    return "other"


try:
    print(verdict())
except BaseException:
    print("other")
