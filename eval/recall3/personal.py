"""After eval/ask2/study.py: the questions a personal (`global`) memory answers, on their own, and who sees personal memories.

    python3 eval/recall3/personal.py SET.json WORK     # WORK: that of blind.sh, with hand.json labelled

Every store holds the project's memories and the user's personal ones, and every question is asked in a project.
"""
import json
import pathlib
import sys

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent.parent / "ask2"))
import study  # noqa: E402

d, work = json.load(open(sys.argv[1], encoding="utf-8")), pathlib.Path(sys.argv[2])
qs = json.load(open(work / "answers.json", encoding="utf-8"))
mine = {i["id"]: i["label"] for i in json.load(open(work / "hand.json", encoding="utf-8"))} if (work / "hand.json").exists() else {}
lab = {q["n"]: [p or (x if x == y else mine.get(study.digest(q["n"], t)) or y) for t, p, x, y in zip(q["order"], q["plain"], *q["labels"].values())] for q in qs}
s = study.shares(qs, lab)
text = {m["id"]: m["text"] for m in d["memories"]}
own = {m["id"]: m["namespace"] for m in d["memories"]}
personal = {m["text"] for m in d["memories"] if m["namespace"] == "global"}
is_p = lambda q: any(own[e] == "global" for e in d["queries"][q["n"]]["expected"])
parts = {"answered by a personal memory": [q for q in qs if is_p(q)], "answered by the project's": [q for q in qs if q["exp"] and not is_p(q)],
         "answered by none": [q for q in qs if not q["exp"]]}
print("| store | questions | n | arm | right | don't know | wrong | memory in reply | questions shown a personal memory | personal memories shown |\n|---|---|---:|---|---:|---:|---:|---:|---:|---:|")
for store in qs[0]["answers"]:
    for name, part in parts.items():
        for arm in qs[0]["answers"][store]:
            n = max(len(part), 1)
            v = [100 * sum(s[q["n"], store, arm][x] for q in part) / n for x in "RDW"]
            shown = [sum(t in q["replies"][store][arm] for t in personal) for q in part]
            held = sum(any(e in q["replies"][store][arm] for e in q["exp"]) for q in part)
            print(f"| {store} | {name} | {len(part)} | {arm} | " + " | ".join(f"{x:.1f}" for x in v) + f" | {held} | {sum(map(bool, shown))} | {sum(shown)} |")
