"""Looked at afterwards, no finding: what became of each note that a session of the main run needed, and what the second look told. No model.

    points.py KEEP     KEEP/sdebench has whole/ (the run's logs), live/stored.md, data/ and stores/. The points of each decision are in needs.py, marked before this run."""
import collections
import json
import os
import re
import sqlite3
import sys

sys.dont_write_bytecode = True
from needs import ALSO, NEEDS  # noqa: E402

K = sys.argv[1] + "/sdebench/"
NAME = {"a": "hippo-mem", "b": "all notes", "c": "file"}
FULL = re.compile(r"(?m)^#(\d+) (?!.*\[a note of \d+ characters, not shown)")
flat = lambda t: " ".join(t.split())  # noqa: E731
SAID = {s.split("\n")[0]: [(int(i), flat(x)) for i, x in re.findall(r"(?m)^- #(\d+) [\d-]+ (.*)$", s)] for s in re.split(r"(?m)^## ", open(K + "live/stored.md", encoding="utf-8").read())[1:]}


def words(s):
    """What a hook said: text, or the JSON in which a server's answer comes."""
    try:
        return (json.loads(s).get("hookSpecificOutput") or {}).get("additionalContext") or ""
    except (ValueError, AttributeError):
        return s or ""


def follow(path):
    """What stood before the agent, in order: (how, notes whole)."""
    seen, asked, look = [], set(), []
    for line in open(path, encoding="utf-8"):
        d = json.loads(line) if line.startswith("{") else {}
        if d.get("subtype") == "hook_response":
            e = d["hook_event"]
            got = {int(x) for x in FULL.findall(words(d.get("stdout")))}
            how = {"SessionStart": "start", "UserPromptSubmit": "prompt", "PreToolUse": "before a call"}.get(e, "second look")
            seen.append((how, got))
            if e.startswith("PostToolUse") and words(d.get("stdout")).strip():
                look.append((d["hook_name"], sorted(got), words(d["stdout"])))
        for b in (d.get("message") or {}).get("content") or [] if d.get("type") in ("assistant", "user") else []:
            if isinstance(b, dict) and b.get("type") == "tool_use" and b["name"].endswith("recall"):
                asked.add(b["id"])
            if isinstance(b, dict) and b.get("type") == "tool_result" and b["tool_use_id"] in asked:
                c = b["content"]
                seen.append(("recall", {int(x) for x in FULL.findall(c if isinstance(c, str) else "\n".join(x.get("text", "") for x in c))}))
    return seen, look


P, L, S = [], [], {}
for r in map(json.loads, open(K + "whole/main.jsonl", encoding="utf-8")):
    t, a, b = r["task"], r["arm"], r["task"].removeprefix("boltons-")
    c = sqlite3.connect(f"file:{K}stores/{t}.plain.db?mode=ro&immutable=1", uri=True)
    text = {i: flat(x) for i, x in c.execute("SELECT id, text FROM memories")}
    to = {x: i for i, x in text.items()}
    own = {to[x] for _, x in SAID[t]}
    failed = set() if r["solved"] else set(re.findall(r"FAILED tests/test_hidden.py::(\w+)", r["hidden_said"]))
    assert r["solved"] or failed, (t, a)
    unknown = failed - {x for ts, _ in NEEDS.get(b, []) for x in ts} - ALSO
    if unknown:
        print("a test without a mark:", b, a, r["rep"], unknown)
    seen, look = follow(f"{K}whole/logs/main-{t}-{a}-{r['rep']}-{r['attempt']}.jsonl")
    S[b, a, r["rep"]] = r["solved"]
    ps = []
    for tests, notes in NEEDS.get(b, []):
        ids = {dict((i, to[x]) for i, x in SAID[t])[n] for n in notes}
        how = next((h for h, got in seen if got & ids), None) if a != "c" else "file"
        bad = bool(failed & set(tests))
        ps.append({"task": b, "arm": a, "rep": r["rep"], "test": tests[0], "bad": bad, "how": how, "why": "" if not bad else "not saved" if not notes else "never shown" if not how else "shown, not followed", "ids": ids})
    P += ps
    before = set().union(*[g for h, g in seen if h in ("start", "prompt")]) if seen else set()
    for name, got, said in look:
        L.append({"task": b, "arm": a, "rep": r["rep"], "hook": name, "notes": got, "own": [i for i in got if i in own], "again": [i for i in got if i in before], "needed": [i for i in got if any(i in p["ids"] for p in ps)], "solved": r["solved"], "said": said, "text": {i: text.get(i) for i in got}})

print("| | unsolved | points not used | not saved | never shown | shown, not followed |\n|---|---:|---:|---:|---:|---:|")
for a in "abc":
    x = [p for p in P if p["arm"] == a and p["bad"]]
    n = lambda w: f"{sum(p['why'] == w for p in x)} ({len({(p['task'], p['rep']) for p in x if p['why'] == w})})"  # noqa: E731
    print(f"| {NAME[a]} | {sum(not v for k, v in S.items() if k[1] == a)} | {len(x)} | {n('not saved')} | {n('never shown')} | {n('shown, not followed')} |")
print("\nby point, failed of 3 (how it was shown, if at all):")
for k in dict.fromkeys((p["task"], p["test"]) for p in P):
    x = {a: [p for p in P if (p["task"], p["test"]) == k and p["arm"] == a] for a in "abc"}
    if any(p["bad"] for v in x.values() for p in v):
        print(f"  {k[0]:16} {k[1]:55} " + "  ".join(f"{NAME[a]} {sum(p['bad'] for p in x[a])} {sorted({str(p['how']) for p in x[a]}) if a == 'a' else ''}" for a in "abc"))
for w, f in (("shown", lambda p: p["how"]), ("never shown", lambda p: not p["how"] and p["ids"])):
    x = [p for p in P if p["arm"] == "a" and f(p)]
    print(f"hippo-mem, points {w}: {len(x)}, right in the end {sum(not p['bad'] for p in x)}")
print("\nThe second look:")
for a in "ab":
    x = [l for l in L if l["arm"] == a]
    print(f"{NAME[a]}: spoke {len(x)} times in {len({(l['task'], l['rep']) for l in x})} sessions; notes {sum(len(l['notes']) for l in x)}, of the bug's own conversation {sum(len(l['own']) for l in x)}, needed for a point {sum(len(l['needed']) for l in x)}, given before {sum(len(l['again']) for l in x)}; sessions solved {sum({(l['task'], l['rep']): bool(l['solved']) for l in x}.values())}")
    print("  ", dict(collections.Counter(l["hook"] for l in x)))
if len(sys.argv) > 2:
    json.dump([{**p, "ids": sorted(p["ids"])} for p in P], open(sys.argv[2] + ".points.json", "w")), json.dump(L, open(sys.argv[2] + ".look.json", "w"))
