"""Plays the cases of write.py through real hooks and a real server, and asks `hippo last` about each.

    python3 eval/last/run.py CASES.json OUT.json --bin NEW --base BEFORE --models DIR --work DIR

Per case a store of its own (the project's notes, the user's, 25 of another project), one session: start, three
prompts, and in every third case a `recall` by the agent with the words of the first message. The same goes to
the build before, for byte equality. What was shown is read from the raw output, never from hippo's record: a note
counts as shown when a line of it starts with its number and holds the first 40 characters of its text.
"""
import argparse
import collections
import json
import os
import re
import shutil
import sqlite3
import subprocess

ap = argparse.ArgumentParser()
ap.add_argument("cases")
ap.add_argument("out")
ap.add_argument("--bin", required=True)
ap.add_argument("--base", required=True)
ap.add_argument("--models", required=True)
ap.add_argument("--work", required=True)
a = ap.parse_args()
os.makedirs(a.work, exist_ok=True)
WANT = {"other": "it is stored for project", "expired": "it had expired", "replaced": "it had been replaced by",
        "later": "it was not stored yet"}


class Place:
    def __init__(self, name, binary):
        self.d, self.bin = os.path.join(a.work, name), binary
        if os.path.exists(self.d):
            shutil.rmtree(self.d)
        for x in ("home", "hh", "shop", "blog", "lib"):
            os.makedirs(os.path.join(self.d, x))
        os.symlink(os.path.abspath(a.models), self.d + "/hh/models")
        for x in ("shop", "blog", "lib"):
            subprocess.run(["git", "init", "-q", f"{self.d}/{x}"], check=True)
        self.env = {"PATH": "/usr/bin:/bin", "HOME": self.d + "/home", "HIPPO_HOME": self.d + "/hh",
                    "CLAUDE_CONFIG_DIR": self.d + "/cc"}

    def run(self, *args, at="shop", stdin="", binary=None):
        r = subprocess.run([binary or self.bin, *args], input=stdin, env=self.env, cwd=f"{self.d}/{at}",
                           capture_output=True, text=True)
        if r.returncode:
            raise SystemExit(f"{args}: {r.stderr}")
        return r.stdout

    def save(self, text, *flags, at="shop"):
        return int(re.search(r"(?:saved|known as) #(\d+)", self.run("remember", text, *flags, at=at))[1])

    def hook(self, event, **kv):
        # The directory's own name must not make the two builds differ.
        return self.run("hook", event, stdin=json.dumps({"session_id": "case", "cwd": f"{self.d}/shop", **kv}))

    def recall(self, query):
        p = subprocess.Popen([self.bin, "serve", "--no-encoder"], env=self.env, cwd=f"{self.d}/shop", text=True,
                             stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.DEVNULL)
        def say(m):
            p.stdin.write(json.dumps({"jsonrpc": "2.0", **m}) + "\n")
            p.stdin.flush()
        say({"id": 1, "method": "initialize", "params": {"protocolVersion": "2025-06-18", "capabilities": {},
                                                          "clientInfo": {"name": "t", "version": "1"}}})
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
        t = texts.get(int(n))
        if t and flat(t)[:40] in flat(line):
            got.add(int(n))
    for line in re.findall(r"^hippo (?:saved from this message|keeps for a while \(not for good\)): (.*)$", out, re.M):
        got |= {int(n) for n in re.findall(r"#(\d+) ", line) if flat(texts.get(int(n), "\0"))[:40] in flat(line)}
    return got


def play(place, project, other, kind, c, k):
    note = None
    if kind != "never" and c.get("how") != "later":
        how = c.get("how")
        note = place.save(c["note"], *(["--expires", "1h"] if how == "expired" else []),
                          at="blog" if how == "other" else "shop")
        if how == "expired":
            db = sqlite3.connect(place.d + "/hh/memory.db")
            db.execute("UPDATE memories SET expires_at = CAST(strftime('%s','now') AS INTEGER) - 60 WHERE id = ?", (note,))
            db.commit()
            db.close()
    for t in project["project"]:
        place.save(t)
    for t in project["user"]:
        place.save(t, "--global")
    # Not of the project that "other" notes are from: the writer did not see that one's notes, which may say the same.
    for t in other["project"][:25]:
        place.save(t, at="lib")
    if c.get("how") == "replaced":
        place.save(c["new"], "--replaces", str(note))
    outs = [("start", place.hook("session-start", source="startup"))]
    outs += [("prompt", place.hook("prompt", prompt=m)) for m in c["messages"]]
    if k % 3 == 0:
        outs.append(("recall", place.recall(c["messages"][0])))
    if c.get("how") == "later":
        note = place.save(c["note"])
    return note, outs


def record(place):
    """What hippo wrote down as shown, note by note."""
    db = sqlite3.connect(place.d + "/hh/memory.db")
    rows = db.execute("SELECT seq, via FROM receipts WHERE via != 'shell' ORDER BY seq").fetchall()
    got = [(v, {i for (i,) in db.execute("SELECT id FROM receipt_items WHERE seq = ? AND why = 'shown'", (s,))})
           for s, v in rows]
    texts = dict(db.execute("SELECT id, text FROM memories"))
    db.close()
    return got, texts


def reasons(said):
    return re.findall(r"^  (?!\(|\S* ?\S*  maybe)(?:[\d:\- ]|to )+  (.*?): (.*)$", said.split("Since replaced.")[0], re.M)


def label(said):
    if said.startswith("Not stored"):
        return "never", None
    m = re.match(r"#(\d+) .*\n(\w+)", said)
    return {"Shown": "shown", "Stored": "unshown"}[m[2]], int(m[1])


def explain(place, c, note):
    """By the build before: whether the note scores over the threshold for each message, whole."""
    over = []
    for m in c["messages"]:
        t = place.run("recall", m, "--explain", "-k", "500", binary=a.base)
        th = float(re.search(r"threshold (-?[\d.]+)", t)[1])
        s = re.search(rf"^(-?[\d.]+|-inf) .* #{note} ", t, re.M)
        over.append(bool(s) and float(s[1]) >= th)
    return over


data = json.load(open(a.cases, encoding="utf-8"))
rows, k = [], 0
for i, p in enumerate(data):
    other = data[(i + 2) % len(data)]["notes"]
    for kind in ("never", "unshown", "shown"):
        for c in p["cases"][kind]:
            new, old = Place("new", os.path.abspath(a.bin)), Place("old", os.path.abspath(a.base))
            note, outs = play(new, p["notes"], other, kind, c, k)
            _, before = play(old, p["notes"], other, kind, c, k)
            rec, texts = record(new)
            real = [(v, shown_in(o, texts)) for v, o in outs]
            truth = "never" if kind == "never" else "shown" if any(note in s for _, s in real) else "unshown"
            said = new.run("last", c["asked"])
            lab, which = label(said)
            simple = "never" if old.run("recall", c["asked"]).strip() == "no memory" else "shown"
            r = {"kind": kind, "how": c.get("how", ""), "project": i, "asked": c["asked"], "note": c.get("note", c.get("near", "")),
                 "truth": truth, "label": lab, "right": lab == truth and which in (None, note), "simple": simple,
                 "false_shown": lab == "shown" and not any(which in x for _, x in real),
                 "same_bytes": outs == before, "record_true": rec == real, "said": said, "false_reason": []}
            if truth == "unshown" and which == note:
                rs = reasons(said)
                want = WANT.get(c["how"]) if kind == "unshown" else None
                over = explain(old, c, note)
                missed = 0
                for via, why in rs:
                    if want and want not in why:
                        r["false_reason"].append(why)
                    if not want and why.startswith("it did not match"):
                        n = re.search(r"prompt hook(?: \((\d+) times\))?", via)
                        missed += int(n[1] or 1)
                    if not want and "start brief" in why and len(outs[0][1]) + len(c["note"]) < 1400:
                        r["false_reason"].append(why)
                # A part of a message can match where the whole does not, so only this way round.
                if missed > over.count(False):
                    r["false_reason"].append(f"{missed} did not match, but {over.count(True)} of 3 score over the threshold")
                r["reasons"] = rs
                r["over"] = over
            rows.append(r)
            k += 1
            print("ok " if r["right"] else "NO ", kind, r["how"], "|", truth, lab, "|", c["asked"], "|", r["note"][:70],
                  "" if r["same_bytes"] else "BYTES", "" if r["record_true"] else "RECORD", r["false_reason"] or "", flush=True)

# The thirty of the rule: the first ten of each truth; of the unshown, the first two of each "how".
pick, hows = collections.defaultdict(list), collections.Counter()
for r in rows:
    if r["truth"] == "unshown":
        if r["kind"] != "unshown" or hows[r["how"]] >= 2:
            continue
        hows[r["how"]] += 1
    if len(pick[r["truth"]]) < 10:
        pick[r["truth"]].append(r)
for name, rs in (("the thirty", [r for v in pick.values() for r in v]), ("all", rows)):
    print(f"\n{name}: {sum(r['right'] for r in rs)} of {len(rs)} sorted right;",
          "by truth", {t: f"{sum(r['right'] for r in rs if r['truth'] == t)}/{sum(r['truth'] == t for r in rs)}" for t in ("never", "unshown", "shown")},
          "; 'shown' said of one not shown:", sum(r["false_shown"] for r in rs),
          "; false reasons:", sum(bool(r["false_reason"]) for r in rs),
          "; `recall` alone (no memory / something):", sum(r["simple"] == r["truth"] for r in rs))
print("record equals raw output:", sum(r["record_true"] for r in rows), "of", len(rows), "; same bytes as before:", sum(r["same_bytes"] for r in rows))
json.dump(rows, open(a.out, "w", encoding="utf-8"), indent=1, ensure_ascii=False)
