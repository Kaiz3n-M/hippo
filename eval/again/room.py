"""Stage 1: what does the release already catch the first time?  python3 room.py OUT.json"""
import json, shutil, sys
from common import *
from pairs import SAME


def one(i, text):
    e, cwd = env(f"room{i}")
    e.update(HIPPO_NO_MODEL="1", HIPPO_NO_RERANK="1", HIPPO_NO_ENCODER="1")
    sid = f"s{i}"
    run(e, cwd, "hook", "prompt", stdin=json.dumps({"session_id": sid, "cwd": cwd, "prompt": text, "hook_event_name": "UserPromptSubmit"}))
    saved = json.loads(run(e, cwd, "list", "--json")).get("memories", [])
    try:
        signals = json.load(open(f"{e['HIPPO_HOME']}/sessions/{sid}.json")).get("signals", [])
    except FileNotFoundError:
        signals = []
    shutil.rmtree(e["HOME"])
    return {"text": text, "saved": bool(saved), "asked": bool(signals)}


written = [a for a, _ in SAME]
seen = sorted({t for _, convs in projects() for c in convs for t in c if SHAPED.match(t)})
res = {"written": [one(i, t) for i, t in enumerate(written)], "conversations": [one(1000 + i, t) for i, t in enumerate(seen)]}
json.dump(res, open(sys.argv[1], "w"), indent=0)
for k, v in res.items():
    n = len(v)
    s = sum(x["saved"] for x in v)
    a = sum(x["asked"] and not x["saved"] for x in v)
    print(f"{k}: {n} corrections; saved {s}; not saved but kept for the stop question {a}; neither {n - s - a}")
