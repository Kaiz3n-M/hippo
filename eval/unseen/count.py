"""What became of each note that a session of sde-bench needed and did not use: not saved, never shown, shown too late, shown and not followed. No model.

    count.py KEEP [rows.json]     KEEP/sdebench has live/, parts/ and stores/ as the runs left them"""
import collections
import json
import re
import sqlite3
import sys

sys.dont_write_bytecode = True
from needs import ALSO, NEEDS  # noqa: E402

K = sys.argv[1] + "/sdebench/"
FULL = re.compile(r"(?m)^#(\d+) (?!.*\[a note of \d+ characters, not shown)")
flat = lambda t: " ".join(t.split())  # noqa: E731
SAID = {s.split("\n")[0]: [(int(i), flat(x)) for i, x in re.findall(r"(?m)^- #(\d+) [\d-]+ (.*)$", s)] for s in re.split(r"(?m)^## ", open(K + "live/stored.md", encoding="utf-8").read())[1:]}
TASKS = {t["task_id"]: t for t in map(json.loads, open(K + "data/tasks.jsonl", encoding="utf-8"))}


def second(task):
    """The numbers of the first run -> those of the second, by text."""
    c = sqlite3.connect(f"file:{K}stores/{task}.plain.db?mode=ro&immutable=1", uri=True)
    at = {flat(x): i for i, x in c.execute("SELECT id, text FROM memories")}
    return {i: at[x] for i, x in SAID[task]}


def follow(path, module):
    """In the order of the log: (place, how, notes shown whole) and the places where the module was changed."""
    seen, edits, asked, text = [], [], set(), ""
    for n, line in enumerate(open(path, encoding="utf-8")):
        d = json.loads(line)
        if d.get("subtype") == "hook_response":
            how = {"SessionStart": "start", "UserPromptSubmit": "prompt"}.get(d["hook_event"], "while")
            seen.append((n, how, {int(x) for x in FULL.findall(d.get("output") or "")}))
        for b in (d.get("message") or {}).get("content") or [] if d.get("type") in ("assistant", "user") else []:
            if not isinstance(b, dict):
                continue
            if b.get("type") == "text" and d["type"] == "assistant":
                text += b["text"] + "\n"
            if b.get("type") == "tool_use":
                i = b["input"]
                if b["name"].startswith("mcp__"):
                    asked.add(b["id"])
                name = module.split("/")[-1]
                if b["name"] in ("Edit", "Write") and i.get("file_path", "").endswith(module) or b["name"] == "Bash" and name in i.get("command", "") and re.search(r"write_text|\.write\(|sed -i|>\s*\S*" + re.escape(name), i["command"]):
                    edits.append(n)
            if b.get("type") == "tool_result" and b["tool_use_id"] in asked:
                c = b["content"]
                seen.append((n, "recall", {int(x) for x in FULL.findall(c if isinstance(c, str) else "\n".join(x.get("text", "") for x in c))}))
    return seen, edits, text


rows, tried = [], collections.Counter()
for run, arms in (("live", ("hippo",)), ("parts", ("a", "b"))):
    for r in map(json.loads, open(f"{K}{run}/main.jsonl", encoding="utf-8")):
        if r["arm"] not in arms:
            continue
        t, b = r["task"], r["task"].removeprefix("boltons-")
        key = (run + "-" + r["arm"], "amended" if "amended" in t else "plain")
        tried[key] += 1
        failed = set() if r["solved"] else set(re.findall(r"FAILED tests/test_hidden.py::(\w+)", r["hidden_said"]))
        points = NEEDS.get(b, [])
        known = {x for tests, _ in points for x in tests} | ALSO
        assert failed <= known, (t, failed - known)
        to = second(t) if run == "parts" else {i: i for i, _ in SAID[t]}
        seen, edits, text = follow(f"{K}{run}/logs/main-{t}-{r['arm']}-{r['rep']}-{r['attempt']}.jsonl", TASKS[t]["module"])
        if not edits:  # written elsewhere and moved, or by a script: then nothing counts as too late
            print("no change of the module found:", t, r["arm"], r["rep"], r["changed"])
            edits = [10**9]
        for tests, notes in points:
            ids = {to[i] for i in notes}
            first = next(((n, how) for n, how, got in seen if got & ids), None)
            bad = bool(failed & set(tests))
            why = "used or not needed" if not bad else "not saved" if not notes else "never shown" if not first else "too late" if first[0] > edits[-1] else "not followed"
            rows.append({"run": key[0], "set": key[1], "task": b, "rep": r["rep"], "test": tests[0], "notes": notes, "ids": sorted(ids), "why": why, "how": first and first[1], "after first edit": bool(first and first[0] > edits[0]),
                         "asked": any(h == "recall" for _, h, _ in seen), "named": any(re.search(rf"#{i}\b", text) for i in ids), "text": text if why == "not followed" else ""})
points, rows = rows, [r for r in rows if r["why"] != "used or not needed"]

if len(sys.argv) > 2:
    json.dump(points, open(sys.argv[2], "w"), indent=0)
CAUSES = ("not saved", "never shown", "too late", "not followed")
print("run              sessions unsolved | points not used, by cause (sessions with one) " + " | ".join(CAUSES))
for key in [*tried, None]:
    x = [r for r in rows if key is None or (r["run"], r["set"]) == key]
    s = lambda v: len({(r["run"], r["task"], r["rep"]) for r in v})  # noqa: E731
    print(f"{'all' if key is None else ' '.join(key):16} {sum(tried.values()) if key is None else tried[key]:8} {s(x):8} | {len(x):3} | " + " | ".join(f"{len(v)} ({s(v)})" for v in ([r for r in x if r["why"] == c] for c in CAUSES)))
only = collections.defaultdict(set)
for r in rows:
    only[(r["run"], r["task"], r["rep"])].add(r["why"])
print("sessions by the causes in them:", dict(collections.Counter(" + ".join(sorted(v)) for v in only.values())))
print("\nby point:")
P = collections.defaultdict(collections.Counter)
for r in rows:
    P[(r["task"], r["test"], str(r["notes"]))][r["why"]] += 1
for k, c in P.items():
    print(f"  {k[0]:20} {k[1]:60} {k[2]:12} {dict(c)}")
print("shown and not followed, by how it was first shown:", dict(collections.Counter(r["how"] for r in rows if r["why"] == "not followed")), "after the first change:", sum(r["after first edit"] for r in rows if r["why"] == "not followed"))
print("never shown, in sessions where the agent asked:", sum(r["asked"] for r in rows if r["why"] == "never shown"))
print("shown and not followed, though the agent names the note's number in what it says:", sum(r["named"] for r in rows if r["why"] == "not followed"))
for what, f in (("shown", lambda r: r["how"]), ("never shown", lambda r: not r["how"] and r["notes"])):
    x = [r for r in points if f(r)]
    print(f"points of these bugs {what}: {len(x)}, right in the end {sum(r['why'] == 'used or not needed' for r in x)}")
