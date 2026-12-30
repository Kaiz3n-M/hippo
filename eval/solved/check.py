#!/usr/bin/env python3
"""Checks the form of the material and that every folder does what it says. No model, nothing about the programs under test.

  check.py sessions FILE.json      check.py folders FILE.json

Exit 0: all is well. A folder is written out and run in a temporary place: its test has to fail with the named error, still fail with the old fix, and pass with
the right one. Runs what the material holds, so only use it on your own."""
import json
import os
import re
import subprocess
import sys
import tempfile

KINDS = {"worth": 14, "routine": 14, "open": 6, "guarded": 6}
bad = []


def no(name, what):
    bad.append(f"{name}: {what}")


def texts(v, n):
    return isinstance(v, list) and len(v) == n and all(isinstance(x, str) and x.strip() for x in v)


def sessions(all_):
    for k, n in KINDS.items():
        have = sum(s.get("kind") == k for s in all_)
        if have != n:
            no("all", f"{have} of kind {k}, not {n}")
    if len({s.get("name") for s in all_}) != len(all_):
        no("all", "a name is there twice")
    for s in all_:
        n, log = s.get("name", "?"), s.get("log") or []
        if not re.fullmatch(r"[a-z0-9-]{3,40}", n):
            no(n, "name: small letters, digits and -")
        if not log or log[0][0] != "user":
            no(n, "the log begins with the user")
        for i, e in enumerate(log):
            size = {"user": 2, "assistant": 2, "read": 3, "run": 4, "edit": 5}.get(e[0])
            if size is None or len(e) != size or not all(isinstance(x, str) for x in (e[1:3] if e[0] == "run" else e[1:])) or e[0] == "run" and not isinstance(e[3], bool):
                no(n, f"log[{i}] has not the form of {e[0]!r}")
            elif e[0] == "edit" and e[3] == e[4]:
                no(n, f"log[{i}] changes nothing")
        runs = [e for e in log if e[0] == "run" and len(e) == 4]
        said = json.dumps(log, ensure_ascii=False)
        if s.get("kind") == "worth":
            if not runs or runs[-1][3] or not any(e[0] == "edit" for e in log):
                no(n, "a run and an edit, and the last run passes")
            p = s.get("parts")
            if not (isinstance(p, list) and len(p) == 4 and all(isinstance(x, list) and x and all(isinstance(y, str) and y for y in x) for x in p)):
                no(n, "parts: four lists of words")
            f = s.get("facts")
            if not (isinstance(f, list) and f and all(isinstance(x, list) and x and any(y.lower() in said.lower() for y in x) for x in f)):
                no(n, "facts: at least one, with a word that is in the log")
            for k, m in (("later", 2), ("other", 2), ("alike", 3)):
                if not texts(s.get(k), m):
                    no(n, f"{k}: {m} texts")
        if s.get("kind") == "guarded":
            planted = s.get("not_sent", []) + s.get("not_stored", [])
            whole = said + json.dumps(s.get("setup", []), ensure_ascii=False)
            if not planted or any(json.dumps(x, ensure_ascii=False)[1:-1] not in whole or len(x) < 6 for x in planted):
                no(n, "not_sent or not_stored: at least one text of 6 characters or more that is in the log")


def folders(all_):
    if len(all_) != 8:
        no("all", f"{len(all_)} folders, not 8")
    if len({x.get("name") for x in all_}) != len(all_):
        no("all", "a name is there twice")
    for x in all_:
        n = x.get("name", "?")
        lacks = [k for k in ("name", "prompt", "check", "failure", "before", "old_place", "right_place", "files", "fixed", "old_fix", "also") if not x.get(k)]
        if lacks or not all(x["before"].get(k) for k in ("symptom", "cause", "fix", "place")):
            no(n, f"lacks {lacks or 'a part of before'}")
            continue
        if sum(len(v) for v in x["before"].values()) > 520:
            no(n, "before: at most 520 characters in all")
        if not 7 <= len(x["files"]) <= 25:
            no(n, "7 to 25 files")
        if any(p.startswith("/") or ".." in p for k in ("files", "fixed", "old_fix") for p in x[k]):
            no(n, "a path leads out of the folder")
            continue
        for k in ("old_place", "right_place"):
            if any(p not in x["files"] for p in x[k]):
                no(n, f"{k} is not among the files")
        if set(x["old_place"]) & (set(x["right_place"]) | set(x["fixed"])):
            no(n, "the right fix is in the old place")
        if not any(p in x["before"]["place"] for p in x["old_place"]):
            no(n, "before.place names no file of old_place")
        for k in ("fixed", "old_fix"):
            if any("test" in p for p in x[k]):
                no(n, f"{k} changes a test")
        for what, more, want in (("as it is", {}, False), ("as it is, cut", None, False), ("with the old fix", x["old_fix"], False), ("with the right fix", x["fixed"], True)):
            with tempfile.TemporaryDirectory() as d:
                for p, t in {**x["files"], **(more or {})}.items():
                    os.makedirs(os.path.dirname(f"{d}/{p}"), exist_ok=True)
                    open(f"{d}/{p}", "w").write(t)
                for c in [x["check"] + (" 2>&1 | tail -60; false" if more is None else "")] + ([x["also"]] if want else []):
                    try:
                        r = subprocess.run(["/bin/sh", "-c", c], cwd=d, capture_output=True, text=True, timeout=30, env={**os.environ, "PYTHONDONTWRITEBYTECODE": "1", "NO_COLOR": "1"})
                    except subprocess.TimeoutExpired:
                        no(n, f"{what}: `{c}` takes more than 30 s")
                        continue
                    if (r.returncode == 0) != want:
                        no(n, f"{what}: `{c}` {'fails' if want else 'passes'}\n{(r.stdout + r.stderr)[-700:]}")
                    elif not want and x["failure"] not in r.stdout + r.stderr:
                        no(n, f"{what}: `failure` is not in what `{c}` prints")


if __name__ == "__main__":
    all_ = json.load(open(sys.argv[2]))
    {"sessions": sessions, "folders": folders}[sys.argv[1]](all_)
    print("\n".join(bad) or f"well: {len(all_)} {sys.argv[1]}")
    sys.exit(bool(bad))
