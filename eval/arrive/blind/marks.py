#!/usr/bin/env python3
"""The marking desk (MARKS.md): a closed desk as desk.py's, which has MARKS.md and one project's to-mark.md and knows of no arm.

    marks.py NAME [...]      one desk a project; DATA/marks/NAME.json. Settings: common.py and desk.py's (DESK_LOGS)
    marks.py all             every project that has no marks yet, three at a time"""
import json
import os
import re
import shutil
import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor

from common import DATA, E, H, NAMES
import desk as D


def wrong(n, d):
    """What is wrong with the form of the desk's marks.json; None: nothing."""
    f = d + "/desk/marks.json"
    if not os.path.exists(f) or os.path.islink(f):
        return "there is no plain file marks.json"
    try:
        m = json.load(open(f, encoding="utf-8"))
    except (ValueError, UnicodeDecodeError) as e:
        return f"marks.json is no JSON: {e}"
    want, have, at = {}, {}, None
    for line in open(f"{DATA}/to-mark/{n}.md", encoding="utf-8"):
        if x := re.match(r"\*\*(\w+/\w+)\*\*:", line):
            at = x[1]
            want[at] = 0
            have.setdefault("open", []).append(at)
        elif x := re.match(r"(\d+)\. ", line):
            want[at] += 1
        elif x := re.match(r"- #(\d+) ", line):
            for k in have.get("open", []):
                have.setdefault(k, set()).add(int(x[1]))
        elif line.startswith("## "):
            have["open"] = []
    if not isinstance(m, dict) or set(m) != set(want):
        return f"the entries are {sorted(m) if isinstance(m, dict) else type(m).__name__}, not {sorted(want)}"
    bad = []
    for k, x in m.items():
        near = "/near" in k
        ok = isinstance(x, dict) and set(x) == ({"notes", "limit"} if near else {"parts", "notes"}) and isinstance(x["notes"], list) and set(x["notes"]) <= have.get(k, set())
        if ok and not near:
            ok = isinstance(x["parts"], list) and len(x["parts"]) == want[k] and all(isinstance(p, list) and set(p) <= set(x["notes"]) for p in x["parts"])
        if ok and near:
            ok = x["limit"] in (True, False)
        if not ok:
            bad.append(f"{k}: fields, the number of parts, or a number that is no note of its conversation (or a part's note that is not in `notes`)")
    return "\n".join(bad) or None


def one(n):
    out = f"{DATA}/marks/{n}.json"
    if os.path.exists(out):
        return 0
    d = D.desk()
    os.remove(d + "/desk/FORMAT.md")
    shutil.copy(H + "/MARKS.md", d + "/desk/MARKS.md")
    shutil.copy(f"{DATA}/to-mark/{n}.md", d + "/desk/to-mark.md")
    state = {"rounds": 0, "why": "it ended early"}

    def after(said):
        state["rounds"] += 1
        if state["rounds"] > 5:
            state["why"] = "not right after 5 rounds"
            return None
        w = wrong(n, d)
        if w:
            return "The form is not as MARKS.md says:\n" + w
        state["why"] = None
        return None
    D.shut(d)
    lines = D.session(d, f"Read MARKS.md, which is in this folder, and do what it says with to-mark.md. Read nothing that is not in this folder. Write marks.json here.", after, D.env(d))
    os.makedirs(E["DESK_LOGS"], exist_ok=True)
    with open(f"{E['DESK_LOGS']}/D-{n}-{os.path.basename(d)}.jsonl", "w", encoding="utf-8") as f:
        f.writelines(json.dumps(x, ensure_ascii=False) + "\n" for x in lines)
    bad = D.strange(d, lines) + ([state["why"]] if state["why"] else []) + ([w] if (w := wrong(n, d)) else [])
    if not bad:
        os.makedirs(f"{DATA}/marks", exist_ok=True)
        shutil.copy(d + "/desk/marks.json", out)
    shutil.rmtree(d)
    usd = max((x.get("total_cost_usd") or 0 for x in lines if x.get("type") == "result"), default=0)
    limits = next((x["rate_limit_info"] for x in reversed(lines) if x.get("type") == "rate_limit_event"), None)
    with open(f"{DATA}/marks-desks.jsonl", "a", encoding="utf-8") as f:
        f.write(json.dumps({"project": n, "kept": not bad, "why": bad, "usd": usd, "rounds": state["rounds"], "limits": limits}, ensure_ascii=False) + "\n")
    w = (limits or {}).get("unifiedWindows") or {}
    print(f"D {n}: {'done' if not bad else 'THROWN AWAY: ' + '; '.join(bad)[:400]}; {state['rounds']} rounds, ${usd:.2f}; " + " ".join(f"{k} {v['utilization']:.0%}" for k, v in w.items()), flush=True)
    return usd


if __name__ == "__main__":
    names = NAMES if sys.argv[1:] == ["all"] else sys.argv[1:]
    with ThreadPoolExecutor(3) as ex:
        usd = sum(ex.map(one, names))
    print(f"${usd:.2f}")
