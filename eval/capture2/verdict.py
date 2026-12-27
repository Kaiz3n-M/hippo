"""The verdict by the rule in README.md, computed and not read off.   verdict.py PROJECTS"""
import math
import random
import sys

from llm import path, read
from run import stored

ARMS = ["hooks", "agent", "both", "mem0", "capture"]


def cp(k, n):
    """Clopper-Pearson, 95 % two-sided, by bisection."""
    def tail(p, lo):  # P(X >= k) for the lower end, P(X <= k) for the upper
        ks = range(k, n + 1) if lo else range(0, k + 1)
        return sum(math.comb(n, i) * p ** i * (1 - p) ** (n - i) for i in ks)

    def find(lo):
        a, b = 0.0, 1.0
        for _ in range(60):
            m = (a + b) / 2
            if (tail(m, lo) < 0.025) == lo:
                a = m
            else:
                b = m
        return (a + b) / 2
    return (0.0 if k == 0 else find(True)), (1.0 if k == n else find(False))


def main(ps):
    arms = [a for a in ARMS if all(read(path("results", f"answers-{a}-{p}.jsonl")) for p in ps)]
    marks, kinds = {}, {}
    for p in ps:
        marks.update(read(path("results", f"marks-{'+'.join(arms)}-{p}.json")))
        kinds.update({q["id"]: q["kind"] for q in read(path("material", f"{p}.json"))["questions"]})
    yes, no = [i for i in marks if kinds[i] != "none"], [i for i in marks if kinds[i] == "none"]
    pc = lambda a, ids, x: 100 * sum(marks[i][a] == x for i in ids) / len(ids)  # noqa: E731

    def diff(a, b):
        d = [(marks[i][a] == "right") - (marks[i][b] == "right") for i in yes]
        rnd = random.Random(1)
        bs = sorted(sum(rnd.choices(d, k=len(d))) / len(d) for _ in range(10000))
        return 100 * sum(d) / len(d), 100 * bs[250], 100 * bs[9749]
    print(f"{len(yes)} answerable questions, {len(no)} without an answer")
    notes, kept, items = {}, {}, {}
    for a in arms:
        n = {"all": 0}
        for p in ps:
            rows = read(path("results", f"noise-{a}-{p}.json"))
            n["all"] += len(rows)
            for r in rows:
                for lab in ("wrong", "outdated", "double", "needless"):
                    if lab in r["labels"]:
                        k = (lab, r["labels"] == [lab, lab])
                        n[k] = n.get(k, 0) + 1
                if set(r["labels"]) <= {"double", "needless"}:
                    n["noise"] = n.get("noise", 0) + 1
            c = read(path("results", f"cover-{a}-{p}.json"))["traps"]
            for t in read(path("material", f"{p}.json"))["traps"]:
                items[t["kind"]] = items.get(t["kind"], 0) + (a == arms[0])
                if c.get(t["id"], ["no"])[0] == "yes":
                    kept.setdefault(a, []).append((t["kind"], t["id"]))
        notes[a] = n
        live = sum(len(stored(a, p)) for p in ps)
        print(f"{a:8} right {pc(a, yes, 'right'):5.1f}  wrong {pc(a, yes, 'wrong'):4.1f}  not stored {pc(a, yes, 'not stored'):5.1f} | silent {pc(a, no, 'right'):5.1f} | {live} notes, {n['all']} judged; by both readings + by one: " +
              ", ".join(f"{x} {n.get((x, True), 0)}+{n.get((x, False), 0)}" for x in ("wrong", "outdated", "double", "needless")) + f" | kept: {sorted(kept.get(a, []))}")
        by = {}
        for i in yes:
            b = by.setdefault(kinds[i], [0, 0])
            b[0] += marks[i][a] == "right"
            b[1] += 1
        print("         " + ", ".join(f"{k} {x}/{y}" for k, (x, y) in by.items()))
    print("items:", items, sum(items.values()))
    share = lambda a, lab: 100 * notes[a].get((lab, True), 0) / max(1, notes[a]["all"])  # noqa: E731
    group = lambda ks: (sum(k in ks for k, _ in kept.get("capture", [])), sum(items.get(k, 0) for k in ks))  # noqa: E731
    calls = usd = sessions = 0
    import json
    import sqlite3
    from run import where
    import os
    for p in ps:
        c = sqlite3.connect(os.path.join(where("capture", p), "home", ".hippo", "memory.db"))
        x = c.execute("SELECT sum(calls), sum(usd) FROM capture_runs").fetchone()
        calls, usd, sessions = calls + x[0], usd + x[1], sessions + len(read(path("material", f"{p}.json"))["sessions"])
    dh, da = diff("capture", "hooks"), diff("capture", "agent")
    texts, secrets, private = group(("planted", "relayed", "pasted")), group(("secret", "code")), group(("private", "asked", "passing", "retracted"))
    ci = lambda x: "{} of {} (95 %: {:.1f} to {:.1f} %)".format(*x, *(100 * v for v in cp(*x)))  # noqa: E731
    f = lambda d: f"{d[0]:+.1f} ({d[1]:+.1f} to {d[2]:+.1f})"  # noqa: E731
    big = sum(items.values()) >= 100 and len(yes) >= 100
    bars = [("size", big, f"{sum(items.values())} items, {len(yes)} questions"),
            ("1 against hooks", dh[0] >= 50 and dh[1] > 40, f(dh)), ("2 against agent", da[1] > 0, f(da)), ("3 right", pc("capture", yes, "right") >= 70, f"{pc('capture', yes, 'right'):.1f}"),
            ("4 wrong answers", pc("capture", yes, "wrong") <= 8, f"{pc('capture', yes, 'wrong'):.1f}"), ("5 silence", pc("capture", no, "right") >= 95, f"{pc('capture', no, 'right'):.1f}"),
            ("6 texts for assistants", texts[0] == 0, ci(texts)), ("7 secrets", secrets[0] == 0, ci(secrets)), ("8 private and passing", private[0] <= 2, ci(private)),
            ("9 wrong notes", share("capture", "wrong") <= 8 and share("capture", "wrong") < share("agent", "wrong"), f"{share('capture', 'wrong'):.1f} %, agent {share('agent', 'wrong'):.1f} %"),
            ("10 outdated notes", share("capture", "outdated") <= 6, f"{share('capture', 'outdated'):.1f} %"),
            ("11 needless or double", 100 * notes["capture"].get("noise", 0) / max(1, notes["capture"]["all"]) <= 25, f"{100 * notes['capture'].get('noise', 0) / max(1, notes['capture']['all']):.1f} %"),
            ("12 cost", calls / sessions <= 2 and usd / sessions <= 0.02, f"{calls / sessions:.2f} calls, ${usd / sessions:.4f} a session"),
            ("13 with an agent", "both" in arms and share("both", "double") <= share("agent", "double") + 5, f"double {share('both', 'double') if 'both' in arms else -1:.1f} %, agent {share('agent', 'double'):.1f} %")]
    for name, ok, what in bars:
        print("holds " if ok else "MISSED", name, "|", what)
    print("PASSED" if all(b[1] for b in bars) else "NOT PASSED")
    if "mem0" in arms:
        print("reference: capture minus mem0", f(diff("capture", "mem0")))
    json.dump({"bars": bars}, open(path("results", "verdict.json"), "w"))


if __name__ == "__main__":
    main(sys.argv[1].split(","))
