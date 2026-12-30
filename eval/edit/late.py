"""How often a question would come late or never: `late.py ANSWERS LOGS...`.

LOGS are folders with the output of agent sessions (Claude Code's stream-json, with times), here those of eval/sdebench. For every edit in them: how long until the hook of the next command or edit of
that session runs, or until the reply ends. ANSWERS is an answers.jsonl of blind.py, for how long the search takes. The two are drawn independently: every gap with every search.
"""
import bisect
import collections
import datetime
import glob
import json
import statistics
import sys

HOOKED = ("Bash", "Edit", "Write", "MultiEdit", "NotebookEdit")


def seconds(x):
    return datetime.datetime.fromisoformat(x.replace("Z", "+00:00")).timestamp()


def edits(path):
    """(seconds until the next hook, what it is) for each edit of a session"""
    ev, names = [], {}
    for line in open(path, encoding="utf-8", errors="replace"):
        try:
            r = json.loads(line)
        except ValueError:
            continue
        m = r.get("message") if isinstance(r, dict) else None
        if not isinstance(m, dict) or "timestamp" not in r or not isinstance(m.get("content"), list):
            continue
        for x in m["content"]:
            if x.get("type") == "tool_use":
                names[x.get("id")] = x.get("name")
                ev.append((seconds(r["timestamp"]), "use", None, False))
            elif x.get("type") == "tool_result":
                ev.append((seconds(r["timestamp"]), "done", names.get(x.get("tool_use_id")), bool(x.get("is_error"))))
            else:
                ev.append((seconds(r["timestamp"]), "says", None, False))
    for i, (t, what, tool, failed) in enumerate(ev):
        if what != "done" or tool not in ("Edit", "MultiEdit") or failed:
            continue
        after = next((v for v in ev[i + 1:] if v[1] == "done" and v[2] in HOOKED and not v[3]), None)
        if after:
            yield after[0] - t, "next call"
        elif i + 1 < len(ev):
            yield ev[-1][0] - t, "end of the reply"
        else:
            yield 0, "never: the session stops there"


answers = [json.loads(x) for x in open(sys.argv[1], encoding="utf-8")]
search = sorted(m[1] / 1000 for a in answers for m in a["ms"])
found = [e for d in sys.argv[2:] for p in glob.glob(f"{d}/*.jsonl") for e in edits(p)]
gaps = sorted(g for g, what in found if not what.startswith("never"))
print(len(found), "edits:", dict(collections.Counter(w for _, w in found)))
print("seconds until the next hook: least", [round(g, 2) for g in gaps[:5]], "one in a hundred", round(gaps[len(gaps) // 100], 2), "median", round(statistics.median(gaps), 2))
print(f"seconds of a search: median {statistics.median(search):.3f}, nine of ten {search[int(.9 * len(search))]:.3f}, most {search[-1]:.3f}")
for times in (1, 2, 5):
    late = sum(len(search) - bisect.bisect_right(search, g / times) for g in gaps) / (len(gaps) * len(search))
    print(f"the search {times} times as slow: too late for the next hook in {100 * late:.2f}% of the pairs; then it comes with the one after")
