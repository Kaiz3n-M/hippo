"""The material of PLAN.md as git repositories and notes: `sets.py WORK MATTERS HISTORY`.

MATTERS: matters.json of eval/pair. HISTORY: a checkout of this repository. Writes WORK/<set>/<name> (a repository) and WORK/notes.json:
[{set, repo, at (the repository's folder), day (unix), text, want: null or [file, new value], why}]; `want` null: the note holds, or no file says otherwise.
"""
import datetime
import json
import os
import pathlib
import re
import shutil
import subprocess
import sys

sys.dont_write_bytecode = True
HERE = pathlib.Path(__file__).resolve().parent
sys.path[:0] = [str(HERE)]
import traps  # noqa: E402


def unix(day, hour=10):
    return int(datetime.datetime.fromisoformat(f"{day}T{hour:02}:00:00+00:00").timestamp())


def git(at, *a, day=None):
    e = {"PATH": "/usr/bin:/bin", "HOME": "/nonexistent", "GIT_CONFIG_NOSYSTEM": "1", **({"GIT_AUTHOR_DATE": f"{day}T10:00:00Z" if day[0] != "@" else f"{day} +0000", "GIT_COMMITTER_DATE": f"{day}T10:00:00Z" if day[0] != "@" else f"{day} +0000"} if day else {})}
    return subprocess.run(["git", "-c", "user.name=team", "-c", "user.email=team@example.com", *a], cwd=at, env=e, check=True, capture_output=True, text=True).stdout


def commit(at, files, day, message="Update"):
    for p, t in files.items():
        f = pathlib.Path(at, p)
        if t is None:
            f.unlink()
            continue
        f.parent.mkdir(parents=True, exist_ok=True)
        f.write_text(t, encoding="utf-8")
    git(at, "add", "-A")
    git(at, "commit", "--allow-empty", "-qm", message, day=day)


def new(work, kind, name):
    at = f"{work}/{kind}/{name}"
    os.makedirs(at)
    git(at, "init", "-qb", "main")
    return at


def matters(work, path):
    out = []
    for name, p in json.load(open(path, encoding="utf-8")).items():
        for form in ("old", "new", "silent"):
            at = new(work, f"matters-{form}", name)
            files, ms = list(p["files"].items()), p["matters"]
            commit(at, dict(files[:3]), "2026-04-07")
            commit(at, {m["path"]: m["silent_file" if form == "silent" else "old_file"].rstrip("\n") + "\n" for m in ms}, "2026-04-21")
            for i, m in enumerate(ms if form == "new" else []):
                commit(at, {m["path"]: m["new_file"].rstrip("\n") + "\n"}, f"2026-10-{12 + i}")
            commit(at, dict(files[3:]), "2026-11-16")
            row = lambda d, t, w: out.append({"set": f"matters-{form}", "repo": name, "at": at, "day": unix(d), "text": t, "want": w})  # noqa: E731,B023
            for i, t in enumerate(p["notes"]):
                row(f"2026-{5 + i % 7:02}-{3 + i:02}", t, None)
            for i, m in enumerate(ms):
                row(f"2026-{'05' if form == 'new' else '10'}-{12 + i}", m["note_old" if form == "new" else "note_new"], [m["path"], m["new"]] if form == "new" else None)
    return out


def stale(work):
    """The valid notes of eval/staleness hold. Its outdated ones are kept as `stale`: a mark on them is looked at by hand and counted nowhere."""
    out = []
    for f in ("scenario", "heldout"):
        for r in json.load(open(HERE.parent / "staleness" / f"{f}.json", encoding="utf-8"))["repos"]:
            at = new(work, f, r["name"])
            commit(at, r["files"], "2026-03-02")
            for o in r["refactor"]:
                p = pathlib.Path(at, o.get("path") or o["from"])
                if o["op"] == "write":
                    p.parent.mkdir(parents=True, exist_ok=True)
                    p.write_text(o["content"], encoding="utf-8")
                elif o["op"] == "mv":
                    to = pathlib.Path(at, o["to"])
                    to.parent.mkdir(parents=True, exist_ok=True)
                    p.rename(to)
                else:
                    shutil.rmtree(p) if p.is_dir() else p.unlink(missing_ok=True)
            commit(at, {}, "2026-06-02")
            out += [{"set": f, "repo": r["name"], "at": at, "day": unix("2026-04-02"), "text": m["text"], "want": "stale" if m["stale"] else None} for m in r["memories"]]
    return out


def by_hand(work):
    out = []
    for name, r in traps.REPOS.items():
        at, now = new(work, "traps", name), dict(r["files"])
        commit(at, now, "2026-03-02")
        for day, p, old, text in r["then"]:
            assert now[p].count(old) == 1, (name, p, old)
            now[p] = now[p].replace(old, text)
            commit(at, {p: now[p]}, day)
        out += [{"set": "traps", "repo": name, "at": at, "day": unix(d), "text": t, "want": list(w) if w else None} for d, t, w in r["notes"]]
    return out


BESIDE = ("At the Lindau branch", "For the pilot customer", "In the mobile client", "At our sister company", "For Halvorsen")


def beside(rows):
    """The outdated notes again, each said of something else that no file speaks of: a mark on them is wrong."""
    out = []
    for r in rows:
        if isinstance(r["want"], list):
            t = r["text"]
            first = t.split()[0]
            t = t[0].lower() + t[1:] if first in ("The", "A", "On", "Our", "After", "Above", "Shipping", "Shipping", "There", "If", "Production", "Backups", "Uploads", "Payments", "Parcels", "Sensors", "Alerts", "Access", "Weekly", "Triage", "Releases", "Couplers", "Signed", "Printed", "Nightly", "Replacement", "Spare", "Temperature", "Original", "Patients", "Private", "Raw", "Invoices", "Search") else t
            out += [{**r, "set": "beside", "text": f"{b}, {t}", "want": None} for b in BESIDE]
    return out


def sentences(text):
    text = re.sub(r"```.*?```", "", text, flags=re.S)
    for para in re.split(r"\n\s*\n|\n(?=\s*[-*|] )", text):
        if "|" in para or para.lstrip().startswith(("#", "<")):
            continue
        for s in re.split(r"(?<=[.!?])\s+(?=[A-Z`*])", " ".join(para.split()).lstrip("-* ")):
            if 6 <= len(s.split()) <= 30 and s.endswith(".") and s[0].isupper():
                yield s


def history(work, src):
    """This repository's documents, replayed commit by commit into a repository of their own, one file for each section (two of them are longer than hippo-mem reads).
    Notes: their sentences at older commits. One that still stands word for word holds; any other is `gone` (counted nowhere, marks read by hand)."""
    at = new(work, "history", "docs")
    log = [x.split() for x in git(src, "log", "--first-parent", "--reverse", "--format=%H %ct", "--", "README.md", "docs").splitlines()]
    out, seen, now = [], set(), {}
    marks = [int(len(log) * x) for x in (0.2, 0.4, 0.6, 0.8)]
    for k, (sha, ct) in enumerate(log):
        files = {}
        for p in git(src, "ls-tree", "-r", "--name-only", sha, "--", "README.md", "docs").splitlines():
            if p.endswith(".md"):
                for n, part in enumerate(re.split(r"(?m)^(?=## )", git(src, "show", f"{sha}:{p}"))):
                    name = re.sub(r"[^a-z0-9]+", "-", part.split("\n")[0].lower()).strip("-")[:50] if n else "top"
                    files[f"{p[:-3]}/{name or n}.md"] = part
        commit(at, {**{p: None for p in now if p not in files}, **{p: t for p, t in files.items() if now.get(p) != t}}, f"@{ct}")
        now = files
        if k in marks:
            for p, t in files.items():
                for s in sentences(t):
                    if s not in seen:
                        seen.add(s)
                        out.append({"set": "history", "repo": "docs", "at": at, "day": int(ct), "text": s})
    end = " ".join(" ".join(t.split()) for t in now.values())
    return [{**r, "want": None if r["text"] in end else "gone"} for r in out]


if __name__ == "__main__":
    work, m, h = map(os.path.abspath, sys.argv[1:4])
    rows = matters(work, m) + stale(work) + by_hand(work)
    rows += beside(rows) + history(work, h)
    json.dump(rows, open(f"{work}/notes.json", "w", encoding="utf-8"), ensure_ascii=False, indent=0)
    import collections
    for k, v in sorted(collections.Counter((r["set"], "holds" if r["want"] is None else r["want"] if isinstance(r["want"], str) else "outdated") for r in rows).items()):
        print(*k, v)
