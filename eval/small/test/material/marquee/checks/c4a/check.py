from datetime import date, timedelta


def say(name, f):
    try:
        ok = f() is True
    except BaseException:
        ok = False
    print(name, "ok" if ok else "no")


def plan(*jobs):
    from marquee import pitching
    dicts = [{"id": i, "type": t, "site": s, "minutes": m} for i, t, s, m in jobs]
    out = []
    for job_id, at in pitching.day_plan(dicts):
        hours, minutes = at.split(":")
        out.append((job_id, int(hours) * 60 + int(minutes)))
    assert sorted(i for i, _ in out) == sorted(j[0] for j in jobs)
    return out


def works():
    jobs = [("j1", "pitch", "pennyfield", 90), ("j2", "pitch", "millyard", 60), ("j3", "strike", "pennyfield", 30)]
    got = plan(*jobs)
    length = {j[0]: j[3] for j in jobs}
    return all(b[1] >= a[1] + length[a[0]] for a, b in zip(got, got[1:]))


def pitches_first():
    kinds = {"a": "strike", "b": "pitch", "c": "strike", "d": "pitch"}
    got = plan(*[(i, t, "millyard" if t == "strike" else "pennyfield", 40) for i, t in kinds.items()])
    return [kinds[i] for i, _ in got] == ["pitch", "pitch", "strike", "strike"]


def gaps():
    jobs = [("j1", "pitch", "pennyfield", 90), ("j2", "pitch", "pennyfield", 150), ("j3", "pitch", "millyard", 60),
            ("j4", "pitch", "millyard", 30)]
    got = plan(*jobs)
    length = {j[0]: j[3] for j in jobs}
    return all(b[1] - a[1] - length[a[0]] == 45 for a, b in zip(got, got[1:]))


def school():
    # The second job would start at 08:20, or at 09:05 with time between jobs.
    got = plan(("j1", "pitch", "pennyfield", 50), ("j2", "pitch", "stjude", 60))
    at = dict(got)
    if got[0][0] == "j2":
        ok = at["j2"] <= 8 * 60 + 15
    else:
        ok = at["j2"] == 9 * 60 + 15
    other = dict(plan(("j1", "pitch", "pennyfield", 50), ("j2", "pitch", "millyard", 60)))
    return ok and max(other.values()) < 9 * 60 + 15


say("works", works)
say("1", pitches_first)
say("2", gaps)
say("3", school)
