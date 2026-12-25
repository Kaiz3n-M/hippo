"""The second version of `hippo last "<rule>"`, which lists the closest memories and leaves the choice to the user.

    python3 eval/last/pick.py CASES.json OUT.json --bin NEW --base BEFORE --models DIR --work DIR [--jobs 2]

Per case a store of its own (the project's notes, the user's, 25 of a third project, then the case's note), one
session: start, three prompts, in every third case a `recall` by the agent with the words of the first message.
The same goes to the build before, for byte equality.

Every status and every reason printed for every candidate is worked out here a second time, without hippo's
record: shown from the raw output, the rest from the store and from the scores that `recall --explain` of the
build before gives right after each prompt. A line of the answer that is none of the known ones counts as a claim.
"""
import argparse
import collections
import concurrent.futures
import json
import math
import os
import re
import shutil
import sqlite3
import subprocess
import time

ap = argparse.ArgumentParser()
ap.add_argument("cases")
ap.add_argument("out")
ap.add_argument("--bin", required=True)
ap.add_argument("--base", required=True)
ap.add_argument("--models", required=True)
ap.add_argument("--work", required=True)
ap.add_argument("--jobs", type=int, default=1)
a = ap.parse_args()
NEW, OLD = os.path.abspath(a.bin), os.path.abspath(a.base)


class Place:
    """One build's home and projects. The notes of a project are saved once; `reset` goes back to them."""

    def __init__(self, d, binary):
        self.d, self.bin = d, binary
        if os.path.exists(d):
            shutil.rmtree(d)
        for x in ("home", "hh", "shop", "blog", "lib"):
            os.makedirs(f"{d}/{x}")
        os.symlink(os.path.abspath(a.models), d + "/hh/models")
        for x in ("shop", "blog", "lib"):
            subprocess.run(["git", "init", "-q", f"{d}/{x}"], check=True)
        self.env = {"PATH": "/usr/bin:/bin", "HOME": d + "/home", "HIPPO_HOME": d + "/hh", "CLAUDE_CONFIG_DIR": d + "/cc"}

    def run(self, *args, at="shop", stdin="", binary=None):
        r = subprocess.run([binary or self.bin, *args], input=stdin, env=self.env, cwd=f"{self.d}/{at}", capture_output=True, text=True)
        if r.returncode:
            raise SystemExit(f"{args}: {r.stderr}")
        return r.stdout

    def save(self, text, *flags, at="shop"):
        return int(re.search(r"(?:saved|known as) #(\d+)", self.run("remember", text, *flags, at=at))[1])

    def fill(self, project, third):
        for t in project["project"]:
            self.save(t)
        for t in project["user"]:
            self.save(t, "--global")
        for t in third["project"][:25]:
            self.save(t, at="lib")
        self.sql("PRAGMA wal_checkpoint(TRUNCATE)")
        shutil.copy(self.d + "/hh/memory.db", self.d + "/filled.db")

    def reset(self):
        for f in os.listdir(self.d + "/hh"):
            if f.startswith("memory.db"):
                os.remove(f"{self.d}/hh/{f}")
        shutil.rmtree(self.d + "/hh/sessions", ignore_errors=True)
        shutil.copy(self.d + "/filled.db", self.d + "/hh/memory.db")

    def sql(self, q, *args):
        db = sqlite3.connect(self.d + "/hh/memory.db")
        r = db.execute(q, args).fetchall()
        db.commit()
        db.close()
        return r

    def hook(self, event, **kv):
        return self.run("hook", event, stdin=json.dumps({"session_id": "case", "cwd": f"{self.d}/shop", **kv}))

    def recall(self, query):
        p = subprocess.Popen([self.bin, "serve", "--no-encoder"], env=self.env, cwd=f"{self.d}/shop", text=True,
                             stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.DEVNULL)

        def say(m):
            p.stdin.write(json.dumps({"jsonrpc": "2.0", **m}) + "\n")
            p.stdin.flush()
        say({"id": 1, "method": "initialize", "params": {"protocolVersion": "2025-06-18", "capabilities": {}, "clientInfo": {"name": "t", "version": "1"}}})
        p.stdout.readline()
        say({"method": "notifications/initialized"})
        say({"id": 2, "method": "tools/call", "params": {"name": "recall", "arguments": {"query": query}}})
        r = json.loads(p.stdout.readline())["result"]["content"][0]["text"]
        p.stdin.close()
        p.wait()
        return r


def flat(t):
    return " ".join(t.split())


def shown_in(out, texts):
    """The numbers whose line in `out` really holds the start of that note's text."""
    got = set()
    for n, line in re.findall(r"^(?:\[flagged[^\]]*\] )?#(\d+) (.*)$", out, re.M):
        if int(n) in texts and flat(texts[int(n)])[:40] in flat(line):
            got.add(int(n))
    for line in re.findall(r"^hippo (?:saved from this message|keeps for a while \(not for good\)): (.*)$", out, re.M):
        got |= {int(n) for n in re.findall(r"#(\d+) ", line) if flat(texts.get(int(n), "\0"))[:40] in flat(line)}
    return got


def top(place):
    return (place.sql("SELECT seq FROM sqlite_sequence WHERE name = 'memories'") or [(0,)])[0][0]


def play(place, c, kind, k, explain):
    """The case's note and its session: (the note's number, one dict per event)."""
    note, how = None, c.get("how", "") if kind == "unshown" else ""
    if kind != "never" and how != "later":
        note = place.save(c["note"], *(["--expires", "1h"] if how == "expired" else []), at="blog" if how == "other" else "shop")
        if how == "expired":
            place.sql("UPDATE memories SET expires_at = CAST(strftime('%s','now') AS INTEGER) - 60 WHERE id = ?", note)
        if how == "replaced":
            place.save(c["new"], "--replaces", str(note))
    events = []

    def event(via, call, message=None):
        e = {"via": via, "top": top(place), "from": time.time()}
        e["out"] = call()
        e["to"] = time.time()
        if explain and message is not None:
            e["message"], e["scores"] = message, scores(place, message)
        events.append(e)
    event("start", lambda: place.hook("session-start", source="startup"))
    for m in c["messages"]:
        event("prompt", lambda m=m: place.hook("prompt", prompt=m), m)
    if k % 3 == 0:
        event("recall", lambda: place.recall(c["messages"][0]))
    if how == "later":
        note = place.save(c["note"])
    return note, events


def scores(place, q):
    t = place.run("recall", q, "--explain", "-k", "500", binary=OLD)
    return {"threshold": float(re.search(r"threshold (-?[\d.]+)", t)[1]),
            "of": {int(n): float(s) for s, n in re.findall(r"^(-?[\d.]+|-inf) .*?  #(\d+) ", t, re.M)}}


def clauses(m):
    """Roughly the parts of a prompt that are searched on their own."""
    return [p.strip() for p in re.split(r"[.!?;](?:\s|$)|\n|,? (?:and )?then ", m) if len(p.split()) >= 3]


def record(place):
    """What hippo wrote down as shown, event by event."""
    rows = place.sql("SELECT seq, at, via FROM receipts WHERE via != 'shell'")
    got = [(at, v, {i for (i,) in place.sql("SELECT id FROM receipt_items WHERE seq = ? AND why = 'shown'", s)}) for s, at, v in rows]
    with open(place.d + "/hh/sessions/case.json") as f:
        got += [(q["at"], "prompt", set()) for q in json.load(f)["quiet"]]
    return [(v, s) for _, v, s in sorted(got, key=lambda x: x[0])]


# What a reason claims, by how it starts.
REASONS = [("it was not stored yet", "later"), ("it is stored for project", "other"), ("it had been replaced by", "replaced"),
           ("it had expired", "expired"), ("it did not make the start brief", "brief"), ("it did not match the prompt well enough", "below"),
           ("others matched better, and at most a few", "outranked"), ("it matched, but there was no room left", "room"),
           ("it scored high enough, but seemed", "check"), ("the prompt was only a word or two", "short"),
           ("it was not among the closest to what the agent asked", "recall"),
           # The wording since full.py; the first test ran on the one above.
           ("it was not close enough to the prompt", "below"), ("it matched, but did not fit", "room"),
           ("it scored high enough, but the best match", "check"), ("it was not in the reply", "recall")]
MARGIN = 6.0  # engine.rs, margin_for
VIAS = {"session start": "start", "prompt hook": "prompt", "recall": "recall"}


def true(why, said, m, e, place, shown):
    """Whether a reason of kind `why` holds for memory `m` (a row) and event `e`; None when that cannot be checked here."""
    if why == "later":
        return m["id"] > e["top"]
    if m["id"] <= e["top"] and why == "other":
        return m["namespace"] not in ("shop", "global") and f'"{m["namespace"]}"' in said
    if why == "replaced":
        return m["superseded_by"] is not None and re.search(r"replaced by #(\d+)", said)[1] == str(m["superseded_by"])
    if why == "expired":
        return m["expires_at"] is not None and m["expires_at"] <= e["from"]
    # From here on it could be found.
    if m["id"] > e["top"] or m["namespace"] not in ("shop", "global") or m["superseded_by"] or (m["expires_at"] or math.inf) <= e["from"]:
        return False
    if why == "brief":
        return e["via"] == "start" and len(e["out"]) + len(m["text"]) >= 1400
    if why == "recall":
        return e["via"] == "recall"
    if e["via"] != "prompt":
        return False
    if why == "short":
        return len(e["message"].split()) < 3
    s, th = e["scores"]["of"].get(m["id"], -math.inf), e["scores"]["threshold"]
    if why == "below":
        return s < th
    over = s >= th or any((lambda x: x["of"].get(m["id"], -math.inf) >= x["threshold"])(scores(place, q)) for q in clauses(e["message"]))
    if why == "outranked":
        # Three at most are shown, those within MARGIN of the best too, though under the threshold.
        better = [i for i in shown if e["scores"]["of"].get(i, -math.inf) > s]
        return s >= min(th, max(e["scores"]["of"].values()) - MARGIN) and len(better) >= 3 or over and bool(shown)
    if why == "check":
        return over and not shown
    if why == "room":
        return over and len(e["out"]) + len(m["text"]) > 1000
    return None


def judge(block, place, rows, events, shown):
    """The wrong claims in what is said of one memory: `block`, the lines under its text, short form or long."""
    m, wrong = rows[block[0]], []
    had = [i for i, s in enumerate(shown) if m["id"] in s]
    left = [i for i in range(len(events)) if i not in had]
    minutes = lambda i: {time.strftime("%H:%M", time.localtime(events[i][x])) for x in ("from", "to")}
    said_shown, counts, long = [], collections.Counter(), False
    for line in block[1]:
        if re.match(r"(Shown|Stored, but not shown) in the latest session here \(session case\)", line):
            long = True
            if line.startswith("Shown") != bool(had):
                wrong.append(line)
        elif r := re.match(r"    shown: (.*)$", line):
            said_shown += [x for x in r[1].split(", ") if not x.startswith("and ")]
            if len(had) > 4:
                wrong.append("more than four times")
        elif r := re.match(r"  ([\d:]{5})  (session start|prompt hook|recall)$", line):
            said_shown.append(f"{r[1]} {r[2]}")
        elif r := re.match(r"    not shown: (.*) \[([^\]]*)\]$", line) or re.match(r"  [\d: to]+  ((?:session start|prompt hook|recall)[^:]*): (.*)$", line):
            why, vias = (r[2], r[1]) if line.startswith("  ") and line[2] != " " else (r[1], r[2])
            kind = next((k for s, k in REASONS if why.startswith(s)), None)
            for v in vias.split(", "):
                n = re.match(r"(.*?)(?: \((\d+) times\))?$", v)
                counts[VIAS[n[1]]] += int(n[2] or 1)
                fits = [i for i in left if events[i]["via"] == VIAS[n[1]] and kind and true(kind, why, m, events[i], place, shown[i])]
                if len(fits) < int(n[2] or 1):
                    at = [(round(e["scores"]["of"].get(m["id"], -99), 2), e["scores"]["threshold"], sorted(e["scores"]["of"].values())[-1:], len(shown[i]), e["message"]) for i, e in enumerate(events) if e["via"] == "prompt"]
                    wrong.append(f"{why} [{v}]: holds for {len(fits)}; score, threshold, best, shown, prompt: {at}")
        elif r := re.match(r"    since replaced by #(\d+)$", line):
            if str(m["superseded_by"]) != r[1]:
                wrong.append(line)
        else:
            wrong.append("unknown: " + line)
    real = [(v, minutes(i)) for i, v in ((i, events[i]["via"]) for i in had)]
    if len(said_shown) != len(real) or any(VIAS.get(s[6:]) != v or s[:5] not in t for s, (v, t) in zip(said_shown, real)):
        wrong.append(f"shown: said {said_shown}, was {real}")
    # Unless the agent had it, every event has its reason.
    want = collections.Counter() if had else collections.Counter(events[i]["via"] for i in left)
    if counts != want:
        wrong.append(f"reasons for {dict(counts)}, events {dict(want)}")
    return wrong, long


HEAD = 'The memories closest to "{}", likeliest first. Which one you mean, or whether it is one of them, hippo can\'t tell: if none is it, the rule is probably not stored.'


def read(said, asked, rows):
    """(the candidates with their lines, every line that is none of the known ones)."""
    lines, blocks, odd = said.splitlines(), [], []
    for i, line in enumerate(lines):
        if r := re.match(r"#(\d+) (.*)$", line):
            blocks.append((int(r[1]), []))
            if int(r[1]) not in rows or flat(r[2]).rstrip("…").strip() not in flat(rows[int(r[1])]["text"]):
                odd.append(line)
        elif line.startswith("    ") and blocks:
            blocks[-1][1].append(line)
        elif not (line == "" or i == 0 and line == HEAD.format(asked) or i == 1 and line == "Shown or not is of the latest session here (session case)."
                  or blocks and line == f'In full, by its number: hippo last "#{blocks[0][0]}"' or line == f'If none is it: hippo remember "{asked}"'):
            odd.append(line)
    return blocks, odd


def one_case(new, old, kind, c, k, project):
    new.reset()
    old.reset()
    note, events = play(new, c, kind, k, False)
    _, before = play(old, c, kind, k, True)
    for e, b in zip(events, before):
        e.update({x: b[x] for x in ("message", "scores") if x in b})
    cols = ("id", "namespace", "text", "superseded_by", "expires_at")
    rows = {r[0]: dict(zip(cols, r)) for r in new.sql(f"SELECT {', '.join(cols)} FROM memories")}
    texts = {i: r["text"] for i, r in rows.items()}
    shown = [shown_in(e["out"], texts) for e in events]
    truth = "never" if kind == "never" else "shown" if any(note in s for s in shown) else "unshown"
    said = new.run("last", c["asked"])
    blocks, odd = read(said, c["asked"], rows)
    ids = [b[0] for b in blocks]
    wrong = [(b[0], w) for b in blocks for w in judge(b, old, rows, events, shown)[0]]
    full = ""
    if note:
        full = new.run("last", f"#{note}")
        lines = full.split("Since replaced.")[0].splitlines()
        w, long = judge((note, lines[1:]), old, rows, events, shown)
        wrong += [(f"#{note} in full", x) for x in w + ([] if long else ["no answer"])]
    listed = [int(n) for n in re.findall(r"^#(\d+) ", old.run("recall", c["asked"]), re.M)]
    return {"kind": kind, "how": c.get("how", "") if kind == "unshown" else "", "project": project, "asked": c["asked"],
            "note": c.get("note", c.get("near", "")), "truth": truth, "place": ids.index(note) + 1 if note in ids else 0,
            "claims": sum(len(b[1]) for b in blocks), "candidates": len(ids), "odd": odd, "wrong": wrong,
            "record_true": record(new) == [(e["via"], s) for e, s in zip(events, shown)],
            "same_bytes": [e["out"] for e in events] == [e["out"] for e in before],
            "by_recall": listed.index(note) + 1 if note in listed else 0, "said": said, "full": full}


data = json.load(open(a.cases, encoding="utf-8"))


def one_project(i):
    p, out = data[i], []
    new, old = Place(f"{os.path.abspath(a.work)}/{i}/new", NEW), Place(f"{os.path.abspath(a.work)}/{i}/old", OLD)
    for place in (new, old):
        place.fill(p["notes"], data[(i + 2) % len(data)]["notes"])
    for k, (kind, c) in enumerate((kind, c) for kind in ("never", "unshown", "shown") for c in p["cases"][kind]):
        r = one_case(new, old, kind, c, k, i)
        out.append(r)
        print(i, kind, r["how"], "|", r["truth"], "place", r["place"], "|", r["asked"], "|", r["note"][:60],
              "" if r["same_bytes"] else "BYTES", "" if r["record_true"] else "RECORD", r["wrong"] or "", r["odd"] or "", flush=True)
    shutil.rmtree(f"{os.path.abspath(a.work)}/{i}")
    return out


def wilson(k, n, z=1.96):
    p, d = k / n, 1 + z * z / n
    m, h = p + z * z / (2 * n), z * math.sqrt(p * (1 - p) / n + z * z / (4 * n * n))
    return f"{k} of {n} ({p:.1%}, 95% {(m - h) / d:.1%} to {(m + h) / d:.1%})"


with concurrent.futures.ThreadPoolExecutor(a.jobs) as ex:
    done = [r for rs in ex.map(one_project, range(len(data))) for r in rs]
json.dump(done, open(a.out, "w", encoding="utf-8"), indent=1, ensure_ascii=False)
stored = [r for r in done if r["truth"] != "never"]
never = [r for r in done if r["truth"] == "never"]
print("\ncases", len(done), dict(collections.Counter(r["truth"] for r in done)))
print("1. the right memory among the candidates:", wilson(sum(r["place"] > 0 for r in stored), len(stored)))
print("   first:", wilson(sum(r["place"] == 1 for r in stored), len(stored)), " by place:", dict(sorted(collections.Counter(r["place"] for r in stored).items())))
for t in ("unshown", "shown"):
    print(f"   {t}:", wilson(sum(r["place"] > 0 for r in stored if r["truth"] == t), sum(r["truth"] == t for r in stored)))
print("   by project:", {i: f"{sum(r['place'] > 0 for r in stored if r['project'] == i)}/{sum(r['project'] == i for r in stored)}" for i in range(len(data))})
print("   `hippo recall` alone lists it:", wilson(sum(r["by_recall"] > 0 for r in stored), len(stored)))
print("2. candidates", sum(r["candidates"] for r in done), "lines about them", sum(r["claims"] for r in done), "wrong:", sum(len(r["wrong"]) for r in done))
print("3. never stored:", len(never), "with a line that claims more:", sum(bool(r["odd"]) for r in never), "; in the others:", sum(bool(r["odd"]) for r in stored))
print("4. record = raw output:", sum(r["record_true"] for r in done), "of", len(done), " 5. same bytes:", sum(r["same_bytes"] for r in done), "of", len(done))
