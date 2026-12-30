"""One run of a build on material after FORMAT.md. The answers are saved before anything is scored.

    blind.py check MATERIAL                whether the material is as FORMAT.md says; nothing is run
    blind.py run BIN MATERIAL OUT          builds the repositories, saves the notes, sends every edit as the hook does; writes OUT/answers.jsonl, a line for each commit. Labels are not read
    blind.py score MATERIAL OUT            the counts beside the bars, from the saved answers; as often as one likes
    blind.py ordinary BIN RAW OUT NAME=FOLDER ...   the same for the ordinary commits that read.py wrote to RAW, all of it needless
    blind.py ordinary-score OUT

`run` needs $HIPPO_MODELS. A run that was cut short goes on where it stopped, with the same binary only.

A commit is a session. After an edit the server searches while the next one is on its way; here the next one waits until it has. The question comes with the next edit or, after the last, from the
hook at the end of the reply. Questions about notes that the labels do not explain are written to OUT/to-read.json, before the counts are shown: somebody who did not write the program reads them and
puts those that are right (the edit made the note untrue, also if a later commit undid it) into OUT/judged.json, as a list of "repo commit id".
"""
import collections
import datetime
import fcntl
import hashlib
import json
import os
import re
import shutil
import sqlite3
import statistics
import subprocess
import sys
import time

sys.dont_write_bytecode = True
import edits as E  # noqa: E402
from read import Server, store  # noqa: E402

ENV = dict(os.environ, GIT_CONFIG_GLOBAL="/dev/null", GIT_CONFIG_NOSYSTEM="1")
NEEDED = ("id", "repo", "text", "saved_at", "truth")
BARS = "bars: 1. at least 50% | 2. at most half of those named, and at most one for 10 edits | 3. ordinary commits only: 3% of edits, 10% of commits | 4. 400 and 600 characters, 3 in a session"


def notes_of(material):
    return [json.loads(x) for x in open(f"{material}/notes.jsonl", encoding="utf-8") if x.strip()]


def when(note):
    return int(datetime.datetime.fromisoformat(note["saved_at"].replace("Z", "+00:00")).timestamp())


def build(material, to):
    os.makedirs(os.path.dirname(to), exist_ok=True)
    subprocess.run(["bash", f"{material}/build.sh", to], check=True, env=ENV, stdout=subprocess.DEVNULL)


def by_repo(notes):
    """Each repository's notes in the order they were saved, numbered from 1 as in the store."""
    out = collections.defaultdict(list)
    for n in sorted(notes, key=lambda n: (when(n), n["id"])):
        out[n["repo"]].append(dict(n, n=len(out[n["repo"]]) + 1))
    return dict(sorted(out.items()))


def label(at, commits, n):
    """The commit that made an outdated note untrue."""
    return E.brought(at, [c for c, t in commits if t > when(n)], n["file"], n["now"])


def check(material, repos):
    """(what stops a run or a count, what is only not as asked)"""
    bad, odd, notes = [], [], notes_of(material)
    ids = collections.Counter(n.get("id") for n in notes)
    bad += [f"{i}: twice" for i, k in ids.items() if k > 1]
    whole = []
    for n in notes:
        missing = [k for k in NEEDED if not isinstance(n.get(k), str) or not n[k].strip()]
        if not missing and n["truth"] == "outdated":
            missing = [k for k in ("file", "now") if not isinstance(n.get(k), str) or not n[k].strip()]
        if missing:
            bad.append(f"{n.get('id')}: no {', '.join(missing)}")
        elif n["truth"] not in ("outdated", "holds"):
            bad.append(f"{n['id']}: truth is {n['truth']}")
        else:
            try:
                assert datetime.datetime.fromisoformat(n["saved_at"].replace("Z", "+00:00")).tzinfo
                whole.append(n)
            except (ValueError, AssertionError):
                bad.append(f"{n['id']}: saved_at is {n['saved_at']}")
    for repo, ns in by_repo(whole).items():
        at = f"{repos}/{repo}"
        if not os.path.isdir(f"{at}/.git"):
            bad.append(f"{repo}: build.sh makes no such repository")
            continue
        cs = E.commits(at, None)
        times = [t for _, t in cs]
        if E.git(at, "log", "--merges", "--format=%H").strip():
            bad.append(f"{repo}: has merges")
        if times != sorted(set(times)):
            bad.append(f"{repo}: commit dates do not grow")
        if not 12 <= len(cs) <= 20:
            odd.append(f"{repo}: {len(cs)} commits")
        if len(ns) > 60:
            odd.append(f"{repo}: {len(ns)} notes")
        for n in ns:
            if not times[0] < when(n) < times[-1]:
                bad.append(f"{n['id']}: saved outside of the history")
                continue
            if when(n) in times:
                bad.append(f"{n['id']}: saved in the second of a commit")
            if n["truth"] == "holds":
                continue
            try:
                there = E.git(at, "show", f"HEAD:{n['file']}")
            except subprocess.CalledProcessError:
                bad.append(f"{n['id']}: {n['file']} is not there at the last commit")
                continue
            if n["now"] not in there:
                bad.append(f"{n['id']}: `now` is not in {n['file']}")
            elif not label(at, cs, n):
                bad.append(f"{n['id']}: no commit after the note brought `now`")
            else:
                then = [c for c, t in cs if t < when(n)][-1]
                was = subprocess.run(["git", "-C", at, "show", f"{then}:{n['file']}"], capture_output=True).stdout.decode("utf-8", "replace")
                if n["now"] in was:
                    odd.append(f"{n['id']}: `now` was in {n['file']} already when the note was saved")
    truth = collections.Counter(n.get("truth") for n in notes)
    print(f"{len(notes)} notes, {truth['outdated']} outdated, {truth['holds']} hold; {len({n.get('repo') for n in notes})} repositories")
    return bad, odd


def ready(s):
    """Waits until the server has searched for what it was sent; how long that took, in ms."""
    for _ in range(3000):
        d = json.loads(s.call("look", dump="later", input="{}"))
        if not d["busy"]:
            return d["ms"]
        time.sleep(0.004)
    raise SystemExit("the server does not come to an end")


def split(text):
    """The question in what a hook said, and the rest."""
    m = re.match(r"<hippo-memory>\nYou changed .*?\n</hippo-memory>\n?", text, re.S)
    return (m[0].strip(), text[m.end():]) if m else ("", text)


def session(binary, s, home, db, root, commit, edits):
    """What hippo-mem says while an agent makes the edits of a commit."""
    real, asked, told, took = os.path.realpath(root), [], [], []
    for e in edits:
        p = f"{real}/{e['path']}"
        os.makedirs(os.path.dirname(p), exist_ok=True)
        with open(p, "w", encoding="utf-8") as f:
            f.write("\n".join(e["file"]))

    def heard(text, k):
        q, rest = split(text)
        if q:
            asked.append({"edit": k, "text": q, "ids": [int(i) for i in re.findall(r"^#(\d+) ", q, re.M)], "old": edits[k]["old"], "new": edits[k]["new"]})
        return rest
    for k, e in enumerate(edits):
        t = time.perf_counter()
        said = json.loads(s.call("look", event="PostToolUse", tool="Edit", session=commit, error="", agent="", input=json.dumps({"file_path": f"{real}/{e['path']}", "old_string": e["old"], "new_string": e["new"]})))
        hook = 1000 * (time.perf_counter() - t)
        rest = heard(said.get("hookSpecificOutput", {}).get("additionalContext", ""), k - 1)
        if rest:
            told.append({"edit": k, "text": rest})
        took.append([round(hook, 2), round(ready(s), 2)])
    for _ in range(3):
        # Three times, for all that waits; in life the end of a reply asks once.
        env = {"PATH": "/usr/bin:/bin", "HOME": home, "HIPPO_HOME": home, "HIPPO_DB": db, "HF_HUB_OFFLINE": "1", "TZ": "UTC"}
        if not os.path.exists(f"{home}/sessions/{commit}.asks"):
            break
        o = subprocess.run([binary, "hook", "stop", "--namespace", "proj"], input=json.dumps({"session_id": commit, "cwd": real, "hook_event_name": "Stop"}), capture_output=True, text=True, env=env, cwd=real)
        if heard((json.loads(o.stdout or "{}")).get("reason") or "", len(edits) - 1):
            raise SystemExit(f"the end of a reply said more than the question: {o.stdout}")
    return {"edits": len(edits), "asked": asked, "told": told, "ms": took, "left": os.path.exists(f"{home}/sessions/{commit}.asks")}


def go(binary, out, repos):
    """repos: (name, folder, notes as (text, time), [(commit, time)], whether every note is there from the start)"""
    one = open(f"{out}/lock", "w")
    try:
        fcntl.flock(one, fcntl.LOCK_EX | fcntl.LOCK_NB)
    except OSError:
        raise SystemExit("a run is writing there now") from None
    sha = hashlib.sha256(open(binary, "rb").read()).hexdigest()
    mine = f"{out}/binary.txt"
    if os.path.exists(mine) and open(mine).read().split()[0] != sha:
        raise SystemExit("another binary began this run")
    open(mine, "w").write(sha + "\n")
    answers, home, work = f"{out}/answers.jsonl", f"{out}/home", f"{out}/work"
    done = {(a["repo"], a["commit"]) for a in map(json.loads, open(answers, encoding="utf-8"))} if os.path.exists(answers) else set()
    with open(answers, "a", encoding="utf-8") as to:
        for name, at, notes, commits, whole in repos:
            db = f"{out}/{name}.db"
            if not os.path.exists(f"{db}.ok"):
                for x in ("", "-wal", "-shm"):
                    if os.path.exists(db + x):
                        os.remove(db + x)
                store(binary, home, db, notes, out)
                open(f"{db}.ok", "w").close()
            s, here, root = None, f"{work}/{name}.db", f"{work}/{name}"
            for c, t in commits:
                if (name, c) in done:
                    continue
                if s is None or not whole:
                    if s:
                        s.end()
                    s = None
                    shutil.rmtree(work, ignore_errors=True)
                    os.makedirs(root)
                    subprocess.run(["git", "init", "-q", root], check=True, env=ENV)
                    shutil.copyfile(db, here)
                    q = sqlite3.connect(here)
                    q.execute("DELETE FROM memories WHERE created_at >= ?", (t,))
                    q.commit()
                    left = q.execute("SELECT count(*) FROM memories").fetchone()[0]
                    q.close()
                    if not left:
                        continue
                    s = Server(binary, home, here, root).ready()
                all_ = E.edits(at, c)
                row = session(binary, s, home, here, root, c, [e for e in all_ if not e["moved"]])
                to.write(json.dumps({"repo": name, "commit": c, "moved": sum(e["moved"] for e in all_), **row}, ensure_ascii=False) + "\n")
                to.flush()
                os.fsync(to.fileno())
            if s:
                s.end()
            print(name, "done", flush=True)
    shutil.rmtree(work, ignore_errors=True)
    open(f"{out}/whole", "w").close()


def run(binary, material, out):
    if not os.access(binary, os.X_OK) or not os.path.isdir(os.environ.get("HIPPO_MODELS", "")):
        raise SystemExit("no such binary, or $HIPPO_MODELS is no folder")
    os.makedirs(out, exist_ok=True)
    repos = f"{out}/repos"
    if not os.path.isdir(repos):
        build(material, repos)
    bad, _ = check(material, repos)
    if bad:
        raise SystemExit("\n".join(bad))
    todo = []
    for repo, ns in by_repo(notes_of(material)).items():
        at = f"{repos}/{repo}"
        todo.append((repo, at, [(n["text"], when(n)) for n in ns], E.commits(at, None)[1:], False))
    go(binary, out, todo)
    print(f"answers in {out}/answers.jsonl")


def ordinary(binary, raw, out, folders):
    os.makedirs(out, exist_ok=True)
    todo = []
    for name, at in folders.items():
        d = json.load(open(f"{raw}/{name}.json", encoding="utf-8"))
        first = d["commits"][0]["time"] - 1
        todo.append((name, at, [(n["text"], first) for n in d["notes"]], [(c["commit"], c["time"]) for c in d["commits"]], True))
    go(binary, out, todo)


def score(out, notes, repos):
    if not os.path.exists(f"{out}/answers.jsonl"):
        raise SystemExit("nothing was run")
    if not os.path.exists(f"{out}/whole"):
        print("NOT WHOLE: the run did not come to its end")
    answers = [json.loads(x) for x in open(f"{out}/answers.jsonl", encoding="utf-8")]
    by, outdated, unseen = {}, set(), []
    for repo, ns in notes.items():
        cs = E.commits(f"{repos}/{repo}", None)
        for n in ns:
            by[repo, n["n"]] = n
            if n["truth"] == "outdated":
                n["by"] = label(f"{repos}/{repo}", cs, n)
                outdated.add((repo, n["n"]))
    judged = set(json.load(open(f"{out}/judged.json", encoding="utf-8"))) if os.path.exists(f"{out}/judged.json") else set()
    c, found, chars, kinds, read, wrong = collections.Counter(), set(), collections.defaultdict(list), collections.Counter(), [], []
    for a in answers:
        c["commits"] += 1
        c["edits"] += a["edits"]
        bad, most = set(), 0
        for q in a["asked"]:
            most += len(q["ids"])
            chars[len(q["ids"])].append(len(q["text"]))
            for i in q["ids"]:
                n = by.get((a["repo"], i), {})
                c["named"] += 1
                if n.get("by") == a["commit"]:
                    found.add((a["repo"], i))
                elif f"{a['repo']} {a['commit']} {i}" in judged:
                    c["right, by reading"] += 1
                    if n.get("truth") == "outdated":
                        found.add((a["repo"], i))
                else:
                    c["needless"] += 1
                    bad.add(q["edit"])
                    wrong.append((a, q, i, n))
                if n.get("by") != a["commit"]:
                    read.append({"key": f"{a['repo']} {a['commit']} {i}", "note": n.get("text"), "file and line": re.search(r"You changed (.*?)\. (?:A stored|Stored)", q["text"])[1], "old": q["old"], "new": q["new"]})
        c["edits with a needless one"] += len(bad)
        c["commits with a needless one"] += bool(bad)
        c["sessions with more than three"] += most > 3
        c["left unasked"] += a["left"]
        c["told by the second look"] += len(a["told"])
        for x in a["told"]:
            i = re.search(r"^#(\d+)", x["text"], re.M)
            c["told as a rule by the edit that made it untrue"] += bool(i) and by.get((a["repo"], int(i[1])), {}).get("by") == a["commit"]
    json.dump(read, open(f"{out}/to-read.json", "w", encoding="utf-8"), ensure_ascii=False, indent=1)
    print(f"{len(read)} questions that the labels do not explain are in {out}/to-read.json; {len(judged)} were judged right")
    print(dict(c))
    if outdated:
        reach = {(a["repo"], a["commit"]) for a in answers if a["edits"]}
        unseen = [k for k in outdated if (k[0], by[k]["by"]) not in reach]
        print(f"1. asked about at the edit that made it untrue: {len(found)} of {len(outdated)} ({100 * len(found) / len(outdated):.0f}%); {len(unseen)} changed in a commit without a plain edit")
        for k in outdated:
            kinds[by[k].get("kind", ""), k in found] += 1
        print("   by kind:", ", ".join(f"{k} {kinds[k, True]} of {kinds[k, True] + kinds[k, False]}" for k in sorted({k for k, _ in kinds})))
    if c["edits"]:
        print(f"2. needless: {c['needless']} of {c['named']} named, one for {c['edits'] / max(1, c['needless']):.1f} edits")
        print(f"3. edits with a needless one {c['edits with a needless one']} of {c['edits']} ({100 * c['edits with a needless one'] / c['edits']:.1f}%), commits {c['commits with a needless one']} of {c['commits']} ({100 * c['commits with a needless one'] / c['commits']:.1f}%)")
    for k, v in sorted(chars.items()):
        print(f"4. characters, {k} named: median {statistics.median(v):.0f}, most {max(v)}")
    ms = [m for a in answers for m in a["ms"]]
    if ms:
        for k, what in enumerate(("the hook", "the search after it")):
            v = sorted(m[k] for m in ms)
            print(f"   ms, {what}, on whatever else the machine did: median {statistics.median(v):.1f}, nine of ten {v[int(.9 * len(v))]:.1f}, most {v[-1]:.0f}")
    print(BARS)
    for a, q, i, n in wrong if "--show" in sys.argv else []:
        print(f"NEEDLESS {a['repo']} {a['commit'][:7]}\n{q['text']}\n")


def main():
    a = [x for x in sys.argv[1:] if not x.startswith("--")]
    what, rest = a[0], [os.path.abspath(x) if "=" not in x else x for x in a[1:]]
    if what == "check":
        import tempfile
        with tempfile.TemporaryDirectory() as t:
            build(rest[0], f"{t}/repos")
            bad, odd = check(rest[0], f"{t}/repos")
        for x in bad:
            print("WRONG", x)
        for x in odd:
            print("not as asked:", x)
        print("FAILED" if bad else "can be run")
        raise SystemExit(bool(bad))
    if what == "run":
        run(*rest)
    elif what == "score":
        score(rest[1], by_repo(notes_of(rest[0])), f"{rest[1]}/repos")
    elif what == "ordinary":
        ordinary(rest[0], rest[1], rest[2], dict(x.split("=", 1) for x in rest[3:]))
    elif what == "ordinary-score":
        score(rest[0], {}, "")
    else:
        raise SystemExit(__doc__)


if __name__ == "__main__":
    main()
