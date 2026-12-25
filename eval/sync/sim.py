"""Points 1 and 2 of the rule: random runs of three machines, judged by a log
of who had heard of what. usage: sim.py HIPPO WORKDIR FIRST_SEED RUNS [JOBS] [OLD_HIPPO,...]
With OLD_HIPPO one step in twenty of a machine that syncs is done by one of those: outside what is promised,
reported beside the runs that count.
SLOW_LIB: slow.c, built. STRICT: this hippo built after strict.sh, which masks one word more; machine c runs it in a
quarter of the runs. Both are needed.
With SIM_DENSE=1 there are only a few texts, so that machines contradict each other all the time.
A run fails also if it does not end in time or the driver itself fails. All of them fail together if one kind of event
(EVENTS) came less than once in a hundred runs. An event is counted when its effect was seen, not when it was tried."""

import json
import os
import random
import shutil
import signal
import subprocess
import sys
import time
import traceback
from collections import Counter
from concurrent.futures import ProcessPoolExecutor
from pathlib import Path

from box import SLOW, Failed, Machine, Server, entries, fresh, raw_key

WORDS = "zqalpha zqbravo zqcedar zqdelta zqember zqfjord zqgrove zqheron zqivory zqjuniper".split()
NOTES = [f"User keeps the {w} notebook in drawer {i}" for i, w in enumerate(WORDS)]
# One says all of another: tidy merges them.
MORE = " at home"
NOTES += [n + MORE for n in NOTES[:3]]
KEYS = {f"user.{k}": [f"User's {k} is {v}" for v in vs] for k, vs in
        {"city": ["zqlisbon", "zqparis", "zqoslo"], "shell": ["zqfish", "zqbash", "zqnu"]}.items()}
if os.environ.get("SIM_DENSE"):
    NOTES, KEYS = [NOTES[0], NOTES[6]], {"user.shell": KEYS["user.shell"]}
SECRET = "ghp_zq9Kd72Lm4Xw8Tn5Rb3Yc6Vf1Hj0Pa2Se4Gu"
STRICT, MASKED = os.environ.get("STRICT"), "zqgrove"
CUES = [f"zqcue {w}" for w in ("one", "two", "three", "four")]
# What has to come often enough for a result to say anything.
EVENTS = """note key replace forget history tidy undo hidden sync cues tags moved server
deliver last,deliver old,deliver copy,deliver cut,deliver damage,deliver lose,clone,folder away,backup,backup back
rows lost,new key,backup with the old key,went on with the old key,slow folder,forgot beside a slow sync
replaced beside a slow sync,killed,killed before it saved,killed after it saved,off and on
off and on with the others damaged,folder moved,folder moved empty,other program few,other program all
other program in steps,not downloaded,own file not downloaded,folder late,runs that mask,texts masked on arrival
new key after off,new key and own file damaged,new key and own file replaced,new key and folder moved
new key and a conflict copy,cues checked"""
EVENTS = [e for l in EVENTS.splitlines() for e in (l.split(",") if "," in l else l.split())]
HIDDEN = ["zqproject", "zqdated", SECRET]


class Run:
    def __init__(self, seed, root, exe, old):
        self.r = random.Random(seed)
        self.root, self.exe, self.old = root, exe, old
        self.m = [Machine(root, n, exe) for n in "abc"]
        self.knows = [set() for _ in self.m]
        self.at = [{} for _ in self.m]  # file name -> (what its text knows, None if damaged; the key it needs)
        self.sent = [[] for _ in self.m]  # versions of each machine's file: (name, bytes, knows, key)
        self.came = [{} for _ in self.m]  # file name -> how it was delivered, until a command reads it
        self.says, self.forgets, self.replaces, self.dropped, self.edits = [], [], [], [], []
        self.n = 0
        self.stats = Counter()
        self.log = []
        self.skew = [0, self.r.randint(-400, 400) * 86400, self.r.randint(-400, 400) * 86400]
        self.before = set()  # events from before sync was on: nobody wrote down what was forgotten
        self.on, self.begun = [False] * 3, [False] * 3
        self.key = None  # the newest; and the one each machine has
        self.has = [None] * 3
        self.earlier = set()  # keys that a new one took the place of
        self.meddled = set()  # machines another program wrote to
        self.twins = False
        self.server = [None] * 3
        self.serves = [not old and self.r.random() < 0.12 for _ in self.m]
        self.off = self.r.randrange(3) if self.r.random() < 0.5 else None
        self.backup = None
        self.strict = bool(STRICT and not old and self.r.random() < 0.25)
        if self.strict:
            self.m[2].exe = STRICT

    def masked(self, t):
        return (t[0], t[1].replace(MASKED, "[redacted]"))

    # -- what machines do --

    def clock(self, i):
        self.m[i].sql("DROP TRIGGER IF EXISTS skew", write=True)
        self.m[i].sql(
            "CREATE TRIGGER skew AFTER INSERT ON memories WHEN NEW.source <> 'sync' BEGIN UPDATE memories SET "
            f"created_at = created_at + {self.skew[i]} WHERE id = NEW.id; END", write=True)

    def heard(self, i, but=()):
        """Every command of a machine reads the folder first: what is there and opens with its key."""
        if self.on[i]:
            for name, (k, key) in self.at[i].items():
                if k and key == self.has[i] and name not in but and (self.m[i].files / name).exists():
                    self.knows[i] |= k
            for name in self.came[i].keys() - set(but):
                how = self.came[i].pop(name)
                if (self.m[i].files / name).exists() == (how != "lose"):
                    self.stats["deliver " + how] += 1

    def wrote(self, i):
        if not self.on[i]:
            return
        own = self.m[i].own()
        if not own.exists():
            return
        blob = own.read_bytes()
        if not self.sent[i] or self.sent[i][-1][1] != blob:
            self.sent[i].append((own.name, blob, frozenset(self.knows[i]), self.has[i]))
            self.stats["went on with the old key"] += self.has[i] in self.earlier
            if self.strict and i == 2 and any(MASKED in json.dumps(e) for e in entries(self.has[i], blob) or ()):
                raise Failed("2: masked here, and in the file")
            told = entries(self.has[i], blob)
            if told is None:
                raise Failed("own file not readable")
            for e in told:
                text = json.dumps(e)
                if any(h in text for h in HIDDEN):
                    raise Failed(f"2: hidden text in the folder: {text}")
            if any(w.encode() in blob for w in WORDS + HIDDEN + ["User"]):
                raise Failed("2: readable text in the raw file")
        self.at[i][own.name] = (frozenset(self.knows[i]), self.has[i])
        self.came[i].pop(own.name, None)

    def sync(self, i):
        self.heard(i)
        before = self.m[i].rows()
        self.m[i].run("sync")
        self.stats["sync"] += self.m[i].rows() != before
        self.wrote(i)

    def event(self, i, kind, *what):
        self.n += 1
        if not self.begun[i]:
            self.before.add(self.n)
        name = next(k for k in ("says", "forgets", "replaces", "dropped", "edits") if getattr(self, k) is kind)
        self.log.append(f"{self.n} {'abc'[i]} {name} {what}")
        kind.append((self.n, *what, frozenset(self.knows[i])))
        self.knows[i].add(self.n)

    def do(self, i, args, exe=None):
        """A command, or in some runs the same through a server that stays."""
        m = self.m[i]
        if exe or not self.serves[i] or self.r.random() < 0.3:
            return m.run(*args, exe=exe)
        a = {"remember": self.asked, "forget": lambda x: {"id": x[0]}}.get(args[0], lambda x: None)(list(args[1:]))
        if a is None:
            return m.run(*args)
        if self.server[i] is None:
            self.server[i] = Server(m)
        tagged = lambda: m.sql("SELECT count(*) FROM memories WHERE tags LIKE ?", f"%{a['tags'][0]}%")[0][0]
        if args[0] == "remember" and self.r.random() < 0.3:
            a["tags"] = [self.r.choice(["zqred", "zqblue", "zqgreen"])]
            had = tagged()
        rows = m.rows()
        self.server[i].tool(args[0], **a)
        self.stats["server"] += m.rows() != rows
        self.stats["tags"] += "tags" in a and tagged() > had

    @staticmethod
    def asked(args):
        """The arguments of the tool for those of the command."""
        out = {"scope": "global"}
        while args:
            a = args.pop(0)
            if a == "--global":
                continue
            if a == "--cue":
                out.setdefault("cues", []).append(args.pop(0))
            elif a in ("--key", "--replaces"):
                out[a[2:]] = args.pop(0)
            else:
                out["text"] = a
        return out

    def stop(self, i):
        """Before its database is put in the place of another."""
        if self.server[i]:
            self.server[i].stop()
            self.server[i] = None

    def act(self, i, args, said=None, exe=None):
        """One command, and what it did to the statements here. Returns which kinds of event it was, and "rows" if a
        row changed."""
        m = self.m[i]
        if said and self.strict and i == 2:
            said = self.masked(said)
        if self.on[i]:
            self.sync(i)
        before = {r[0]: r for r in m.rows()}
        kinds = {k: len(getattr(self, k)) for k in ("forgets", "replaces", "dropped")}
        self.do(i, args, exe)
        did = {"rows"} if {r[0]: r for r in m.rows()} != before else set()
        self.saw(i, before, said)
        if self.on[i]:
            if exe:
                m.run("sync")
            self.wrote(i)
        return did | {k for k, n in kinds.items() if len(getattr(self, k)) > n}

    def saw(self, i, before, said, must=True):
        after = {r[0]: r for r in self.m[i].rows()}
        s = lambda r: (r[1], r[2])
        live = lambda rows: {s(r) for r in rows.values() if r[3] is None}
        for t in sorted(live(before) - live(after), key=str):
            ids = [r[0] for r in before.values() if s(r) == t and r[3] is None]
            if ids[0] in after:
                end = after[ids[0]]
                while end[3] is not None:
                    end = after[end[3]]
                self.event(i, self.replaces, t, s(end))
            else:
                self.event(i, self.forgets, t)
        gone = {s(r) for r in before.values()} - {s(r) for r in after.values()} - live(before)
        for t in sorted(gone, key=str):
            self.event(i, self.dropped, t)
        if said and said in live(after):
            if must or said not in live(before):
                self.event(i, self.says, said)
        elif said and must:
            raise Failed(f"said but not live: {said}")
        for t in sorted(live(after) - live(before) - {said}, key=str):
            self.event(i, self.says, t)  # tidy --undo

    def step(self, i):
        r, m = self.r, self.m[i]
        exe = r.choice(self.old.split(",")) if self.old and self.on[i] and r.random() < 0.05 else None
        self.stats["steps by an older hippo"] += bool(exe)
        if self.on[i]:
            self.sync(i)
        live = [x for x in m.rows() if x[3] is None] if m.db.exists() else []
        what = r.choices(["note", "key", "replace", "forget", "history", "tidy", "undo", "hidden", "sync", "cues",
                          "moved"], [22, 22, 14, 16, 3, 5, 2, 6, 10, 6, 0 if self.old else 2])[0]
        did, want = set(), "rows"
        if what == "note":
            t = r.choice(NOTES)
            did = self.act(i, ["remember", "--global", t], (None, t), exe)
        elif what == "key":
            k = r.choice(list(KEYS))
            t = r.choice(KEYS[k])
            did = self.act(i, ["remember", "--global", "--key", k, t], (k, t), exe)
        elif what == "replace" and live:
            old = r.choice(live)
            t = r.choice(NOTES)
            want = "replaces"
            if t != old[2]:
                did = self.act(i, ["remember", "--global", "--replaces", old[0], t], (None, t), exe)
        elif what == "forget" and live:
            want = "forgets"
            did = self.act(i, ["forget", r.choice(live)[0]], exe=exe)
        elif what == "history":
            past = [x for x in m.rows() if x[3] is not None] if m.db.exists() else []
            want = "dropped"
            if past:
                did = self.act(i, ["forget", r.choice(past)[0]])
        elif what == "tidy":
            if r.random() < 0.7:
                # Something to merge: one says all of another.
                for t in (NOTES[0], NOTES[0] + MORE):
                    self.act(i, ["remember", "--global", t], (None, t))
            did = self.act(i, ["tidy", "--apply"])
            if did and r.random() < 0.5:
                self.stats["undo"] += "rows" in self.act(i, ["tidy", "--undo"])
        elif what == "undo":
            did = self.act(i, ["tidy", "--undo"])
        elif what == "cues" and live:
            _, k, t, _ = r.choice(live)
            if t != "The zqtoken is [redacted]" and "[redacted]" not in t:
                cues = r.sample(CUES, r.randrange(1, 3))
                args = ["remember", "--global", *(["--key", k] if k else []), t]
                given = "\n".join(cues)
                here = lambda: [c for k2, t2, _, _, c in m.shown() if (k2 or None, t2) == (k, t)]
                had = here()
                self.act(i, args + [x for c in cues for x in ("--cue", c)], (k, t))
                self.event(i, self.edits, (k, t), given)
                self.wrote(i)
                did = {"rows"} if here() == [given] != had else set()
        elif what == "moved" and live:
            # A project cannot take it from the others: refused, and it stays (on the others too, by 1a).
            mid, had = r.choice(live)[0], (m.rows(), m.shown())
            said = m.run("project", "move", mid)
            if f"not moved: #{mid} is the user's own, for every project" not in said or "moved 0 " not in said:
                raise Failed(f"1q: not refused: {said}")
            if (m.rows(), m.shown()) != had:
                raise Failed(f"1q: not as before: {had} {m.rows()} {m.shown()}")
            did = {"rows"}
            if self.on[i]:
                self.wrote(i)
        elif what == "hidden":
            # Dated, project and secret memories.
            q = "SELECT count(*) FROM memories WHERE text LIKE '%zqdated%' OR text LIKE '%zqproject%'"
            had = m.sql(q)[0][0] if m.db.exists() else 0
            m.run("remember", "--global", "--expires", "30d", f"For now the zqdated {r.randrange(99)} rule holds")
            m.run("remember", f"The zqproject {r.randrange(99)} listens on 8080", cwd=m.repo)
            did = {"rows"} if m.sql(q)[0][0] > had else set()
            if r.random() < 0.3:
                t = "The zqtoken is " + SECRET
                self.act(i, ["remember", "--global", t])
            if self.on[i]:
                self.heard(i)
                self.wrote(i)
        elif what == "sync" and self.on[i]:
            self.sync(i)
        self.stats[what] += want in did

    # -- what the service does --

    def deliver(self, frm, to, last=False):
        if not self.on[to] or not self.sent[frm]:
            return
        r, files = self.r, self.m[to].files
        how = "last" if last else r.choices(["last", "old", "copy", "cut", "damage", "lose"], [50, 12, 12, 9, 9, 8])[0]
        self.log.append(f"  {'abc'[frm]} to {'abc'[to]}: {how}")
        files.mkdir(exist_ok=True)
        sent = r.choice(self.sent[frm]) if how in ("old", "copy") else self.sent[frm][-1]
        if how == "old" and sent is self.sent[frm][-1]:
            how = "last"
        name, blob, *knows = sent
        if how == "copy":
            stem = name.removesuffix(".hippo")
            name = r.choice([f"{stem} (conflicted copy {r.randrange(9)}).hippo", f"{stem} {r.randrange(9)}.hippo",
                             f"{stem}.sync-conflict-20261224-{r.randrange(9)}.hippo"])
        elif how == "cut":
            blob, knows = blob[: r.randrange(len(blob))], (None, None)
        elif how == "damage":
            blob, knows = self.damaged(blob), (None, None)
        there = (files / name).read_bytes() if (files / name).exists() else None
        self.came[to].pop(name, None)
        if how == "lose":
            if there is not None:
                self.came[to][name] = how
            (files / name).unlink(missing_ok=True)
            self.at[to].pop(name, None)
            return
        if blob != there:
            self.came[to][name] = how
        (files / name).write_bytes(blob)
        self.at[to][name] = tuple(knows)

    def damaged(self, blob):
        b = bytearray(blob)
        b[self.r.randrange(len(b))] ^= 1 << self.r.randrange(8)
        return bytes(b)

    def trouble(self, i):
        """The folder goes away for a while, or a backup comes back; and what the review of d3c8eff added."""
        r, m = self.r, self.m[i]
        if not self.on[i]:
            return
        if self.twins and r.random() < 0.4:
            return self.replaced()
        if not self.old and r.random() < 0.8:
            kinds = [self.lose, self.rekey, self.slowly, self.offon, self.move, self.kill, self.foreign, self.away]
            return r.choices(kinds, [12, 12, 16, 14, 12, 12, 12, 12])[0](i)
        self.log.append(f"  trouble {'abc'[i]}")
        if r.random() < 0.25:
            self.sync(i)
            away = m.root / "away"
            m.folder.rename(away)
            held, self.at[i] = self.at[i], {}
            t = r.choice(NOTES)
            on, self.on[i] = self.on[i], False
            self.act(i, ["remember", "--global", t], (None, t))
            live = [x for x in m.rows() if x[3] is None]
            self.stats["folder away"] += "rows" in self.act(i, ["forget", r.choice(live)[0]])
            self.on[i] = on
            if m.folder.exists():
                raise Failed("the folder was made anew")
            away.rename(m.folder)
            self.at[i] = held
            self.sync(i)
        elif self.backup and self.on[self.backup[0]] and r.random() < 0.9:
            i = self.backup[0]
            self.sync(i)
            self.stats["backup back"] += self.knows[i] > self.backup[2]
            self.restore(i, self.backup[1], self.backup[2])
            self.sync(i)
        else:
            to = self.root / "backup"
            shutil.rmtree(to, ignore_errors=True)
            self.sync(i)
            self.stop(i)
            shutil.copytree(m.hippo, to)
            self.backup = (i, to, frozenset(self.knows[i]))
            self.stats["backup"] += 1

    def restore(self, i, saved, knew, first=False):
        """A copy of the database comes back, with the key and the folder it had."""
        m = self.m[i]
        self.stop(i)
        shutil.rmtree(m.hippo)
        shutil.copytree(saved, m.hippo)
        self.knows[i] = set(knew)
        self.has[i] = raw_key(m.run("sync", "key"))
        if m.config("folder") != str(m.folder.resolve()):
            self.again(i, self.r.random() < 0.5)
        if first:
            self.sync(i)
        if self.has[i] != self.key:
            self.join(i)

    def again(self, i, given=False):
        """Sync goes on with the key this machine has, through the folder it now has."""
        m = self.m[i]
        self.on[i] = True
        self.heard(i)
        key = {"HIPPO_SYNC_KEY": "hippo-sync-" + self.has[i].hex()} if given else {}
        m.run("sync", "on", m.folder, "--yes", *(["--key"] if given else []), **key)
        self.heard(i)
        self.wrote(i)

    def lose(self, i):
        """The database of one machine loses rows. All it had told comes back, and nothing goes elsewhere."""
        self.log.append(f"  rows lost {'abc'[i]}")
        self.sync(i)
        had = self.m[i].shown()
        self.stats["rows lost"] += self.m[i].lose(self.r) > 0
        self.sync(i)
        if self.m[i].shown() != had:
            raise Failed(f"1g: not as before: {had} {self.m[i].shown()}")

    def foreign(self, i):
        """Another program deletes rows: a few, all, or a few and again. It is as if they were lost."""
        m, r = self.m[i], self.r
        how = r.choice(["few", "all", "in steps"])
        self.log.append(f"  other program {how} {'abc'[i]}")
        self.meddled.add(i)
        self.sync(i)
        had, gone = m.shown(), 0
        for _ in range(r.randrange(2, 5) if how == "in steps" else 1):
            ids = [x[0] for x in m.rows()]
            for d in ids if how == "all" else r.sample(ids, min(len(ids), r.randrange(1, 4))):
                m.sql("DELETE FROM memories WHERE id = ?", d, write=True)
            gone += len(ids) > len(m.rows())
            self.sync(i)
            if m.shown() != had:
                raise Failed(f"1l: not as before: {had} {m.shown()}")
        if ids and m.config("older") is None:
            raise Failed("1l: another program not noticed")
        self.stats["other program " + how] += gone > (how == "in steps")

    def kill(self, i):
        """A command is killed while it saves or syncs."""
        m, r = self.m[i], self.r
        self.log.append(f"  killed {'abc'[i]}")
        self.sync(i)
        before = {x[0]: x for x in m.rows()}
        live = [x for x in before.values() if x[3] is None]
        t = (None, r.choice(NOTES))
        args = ["remember", "--global", t[1]]
        if live and r.random() < 0.4:
            t, args = None, ["forget", str(r.choice(live)[0])]
        p = subprocess.Popen([m.exe, *args], env=m.env(DYLD_INSERT_LIBRARIES=SLOW, SLOW_MS=r.choice([40, 100])),
                             cwd=m.root, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        time.sleep(r.random() * r.choice([0.1, 0.5]))
        p.kill()
        p.wait()
        if t and self.strict and i == 2:
            t = self.masked(t)
        saved = {x[0]: x for x in m.rows()} != before
        if p.returncode == -signal.SIGKILL:  # else it had ended
            self.stats["killed"] += 1
            self.stats["killed after it saved" if saved else "killed before it saved"] += 1
        self.saw(i, before, t, must=False)
        if m.own().exists() and m.own().read_bytes() != self.sent[i][-1][1]:
            self.wrote(i)
        if r.random() < 0.5:
            self.sync(i)

    def offon(self, i):
        """Sync is off for a while, and on again with the key it had."""
        m, r = self.m[i], self.r
        self.log.append(f"  off {'abc'[i]}")
        self.sync(i)
        m.run("sync", "off")
        if m.own().exists():
            raise Failed("3: its file is still there")
        self.at[i].pop(m.own().name, None)
        self.on[i] = False
        told = {(x[1], x[2]) for x in m.rows() if x[3] is None}
        for _ in range(r.randrange(4)):
            n = self.n
            live = [x for x in m.rows() if x[3] is None]
            if live and r.random() < 0.4:
                self.act(i, ["forget", r.choice(live)[0]])
            elif live and r.random() < 0.4:
                self.act(i, ["remember", "--global", "--replaces", r.choice(live)[0], NOTES[0]], (None, NOTES[0]))
            else:
                t = r.choice(NOTES)
                self.act(i, ["remember", "--global", t], (None, t))
            # What was saved and forgotten without sync is not known to the others, as from before it was on.
            self.before |= {e[0] for e in self.forgets + self.dropped if e[0] > n and e[1] not in told}
        if r.random() < 0.4:
            self.log.append("  the others damaged")
            files = [n for n in self.at[i] if (m.files / n).exists()]
            self.stats["off and on with the others damaged"] += bool(files)
            for name in files:
                (m.files / name).write_bytes(self.damaged((m.files / name).read_bytes()))
                self.at[i][name] = (None, None)
        self.again(i, r.random() < 0.5)
        self.stats["off and on"] += 1
        self.log.append(f"  on {'abc'[i]}")

    def move(self, i):
        """Another folder, with what was in the first or empty; the first is deleted."""
        m = self.m[i]
        whole = self.r.random() < 0.5
        self.log.append(f"  folder moved {'whole' if whole else 'empty'} {'abc'[i]}")
        self.sync(i)
        old, own = m.folder, m.own().name
        m.folder = m.root / f"drive{self.n}x{len(self.log)}"
        m.files = m.folder / "hippo-memory"
        if whole:
            shutil.copytree(old, m.folder)
        else:
            m.folder.mkdir()
            self.at[i] = {}
        self.again(i, self.r.random() < 0.5)
        if (old / "hippo-memory" / own).exists():
            raise Failed("3: its file is still in the first folder")
        shutil.rmtree(old)
        self.stats["folder moved" if whole else "folder moved empty"] += 1

    def away(self, i):
        """A file has come but is not downloaded: a command goes on without it, and hears it later."""
        m, r = self.m[i], self.r
        j = r.choice([j for j in range(3) if j != i])
        if not self.sent[j] or self.off in (i, j):
            return
        self.sync(i)
        self.deliver(j, i, last=True)
        names = {self.sent[j][-1][0]}
        if r.random() < 0.4:
            names.add(m.own().name)
        self.log.append(f"  not downloaded {'abc'[i]}: {names}")
        self.heard(i, but=names)
        lag = {"DYLD_INSERT_LIBRARIES": SLOW, "AWAY": ",".join(names)}
        had = m.own().read_bytes()
        said = m.run("list", ok=False, **lag)
        if f"{len(names)} file{'s' * (len(names) > 1)} not downloaded yet" not in said:
            raise Failed(f"1m: not said that a file is not downloaded: {said}")
        self.stats["not downloaded"] += 1
        before = {x[0]: x for x in m.rows()}
        live = [x for x in before.values() if x[3] is None]
        t = (None, r.choice(NOTES))
        if live and r.random() < 0.4:
            t = None
            m.run("forget", r.choice(live)[0], **lag)
        else:
            m.run("remember", "--global", t[1], **lag)
            t = self.masked(t) if self.strict and i == 2 else t
        self.saw(i, before, t)
        if m.own().name not in names:
            self.wrote(i)
        elif m.own().read_bytes() != had:
            raise Failed("1m: its own file written over unread")
        else:
            self.stats["own file not downloaded"] += {x[0]: x for x in m.rows()} != before
        if r.random() < 0.7:
            self.sync(i)

    def newest(self, j):
        """The last file of a machine with the newest key."""
        return next((s for s in reversed(self.sent[j]) if s[3] == self.key), None)

    def arrive(self, i):
        m = self.m[i]
        # One with the newest key last: a clone's of the old one may have the same name.
        for j in sorted(range(3), key=lambda j: bool(self.newest(j)) and self.newest(j) is self.sent[j][-1]):
            sent = j != i and self.sent[j] and (self.newest(j) or self.sent[j][-1])
            if sent:
                name, blob, *knows = sent
                m.files.mkdir(exist_ok=True)
                there = (m.files / name).read_bytes() if (m.files / name).exists() else None
                mine = next((s for s in self.sent[i] if there and s[1] == there), None)
                if mine:
                    # A clone's file, and this machine wrote its own since: a service keeps both, one of them as a
                    # conflict copy.
                    copy = name.replace(".hippo", f" (conflicted copy {len(self.log)}).hippo")
                    if self.r.random() < 0.5:
                        name = copy
                    else:
                        (m.files / copy).write_bytes(there)
                        self.at[i][copy] = tuple(mine[2:])
                (m.files / name).write_bytes(blob)
                self.at[i][name] = tuple(knows)
                self.came[i].pop(name, None)

    def join(self, i, how=None):
        """The user takes the newest key to a machine, after a file with it has arrived. Whatever became of its own file
        and wherever the folder is by then, what only its key until now opens must be heard first."""
        m, r = self.m[i], self.r
        how = how or r.choice(["", "own file damaged", "after off", "folder moved"])
        if not self.on[i] or self.old:
            how = ""
        old = self.has[i]
        self.log.append(f"  joins {'abc'[i]} {how}")
        if how == "after off":
            self.sync(i)
            own = m.own()
            m.run("sync", "off")
            if own.exists():
                raise Failed("3: its file is still there")
            self.at[i].pop(own.name, None)
        self.arrive(i)
        own, last = m.own(), self.sent[i] and self.sent[i][-1]
        if how == "own file damaged":
            # Only one that says nothing its database does not, which would be lost by the damage; nor one it wrote
            # with the new key before a backup came back, perhaps the only file that key opens.
            if own.exists() and own.read_bytes() == last[1] and last[2] <= self.knows[i] and last[3] == old:
                own.write_bytes(last[1][:-1])
                self.at[i][own.name] = (None, None)
            else:
                how = ""
        first, read = m.folder, own.exists() and entries(old, own.read_bytes()) is not None
        if how == "folder moved":
            m.folder = m.root / f"drive{self.n}x{len(self.log)}"
            m.files = m.folder / "hippo-memory"
            shutil.copytree(first, m.folder)
            if r.random() < 0.5:
                shutil.rmtree(first)
        files = {n: k - self.knows[i] for n, (k, key) in self.at[i].items()
                 if k and key == old and (m.files / n).exists()}
        said = [e for n in files for e in entries(old, (m.files / n).read_bytes()) or ()]
        self.heard(i)
        self.has[i] = self.key
        self.heard(i)
        m.turn_on(self.key)
        known = {x for x, in m.sql("SELECT id FROM sync_state")}
        # Asked at once: at the end another machine may have told it again.
        if not self.old and {e["id"] for e in said} - known:
            raise Failed("1k: only the old key opened it, and it is lost here: "
                         + str([e for e in said if e["id"] not in known]))
        if any(files.values()) and old in self.earlier:
            self.stats[f"new key {how if how == 'after off' else 'and ' + how}"] += bool(how)
            self.stats["new key and a conflict copy"] += any(k for n, k in files.items() if "conflicted copy" in n)
        if first != m.folder and first.exists():
            # One it could not read, of a key from before a backup, it leaves and names.
            if read and (first / "hippo-memory" / own.name).exists():
                raise Failed("3: its file is still in the first folder")
            shutil.rmtree(first)
        self.wrote(i)

    def replaced(self):
        """One of two copies of a machine saves something. The other makes a new key. The first one's database is put
        back from a backup, and in its folder the other's file has taken the place of its own, now a conflict copy."""
        i, j = self.r.sample([0, 1], 2)
        m = self.m[i]
        if self.off in (i, j) or not (self.on[i] and self.on[j] and self.has[i] == self.has[j] == self.key):
            return
        self.sync(i)
        self.sync(j)
        shared = m.own().name
        if self.m[j].own().name != shared:
            return
        self.log.append(f"  replaced {'abc'[i]}")
        self.stop(i)
        saved = self.root / "before it saved"
        shutil.rmtree(saved, ignore_errors=True)
        shutil.copytree(m.hippo, saved)
        knew = set(self.knows[i])
        t = self.r.choice(NOTES)
        self.act(i, ["remember", "--global", t], (None, t))
        _, mine, *knows = self.sent[i][-1]
        self.stop(i)
        self.renew(j)
        if self.m[j].own().name != shared:
            raise Failed("a new name for a new key")
        shutil.rmtree(m.hippo)
        shutil.copytree(saved, m.hippo)
        self.knows[i] = knew
        for name, blob, k in ((shared, self.sent[j][-1][1], self.sent[j][-1][2:]),
                              (shared.replace(".hippo", " (conflicted copy).hippo"), mine, knows)):
            (m.files / name).write_bytes(blob)
            self.at[i][name] = tuple(k)
        self.join(i, "own file replaced")

    def renew(self, i):
        """The new key itself."""
        self.stop(i)
        old = self.has[i]
        self.has[i] = self.key = raw_key(self.m[i].run("sync", "key", "--new"))
        if self.key == old or entries(self.key, self.m[i].own().read_bytes()) is None:
            raise Failed("1k: no new key, or its file is not of it")
        self.earlier.add(old)
        self.stats["new key"] += 1
        self.wrote(i)

    def rekey(self, i):
        """A new key on one machine, carried to the others now or later."""
        self.log.append(f"  new key {'abc'[i]}")
        self.sync(i)
        self.stop(i)
        saved = self.root / "before the key"
        shutil.rmtree(saved, ignore_errors=True)
        shutil.copytree(self.m[i].hippo, saved)
        knew = set(self.knows[i])
        self.renew(i)
        for j in range(3):
            if j != i and self.on[j] and self.r.random() < 0.5:
                self.join(j)
        if self.r.random() < 0.3:
            # The backup from before it comes back, after more was said.
            self.log.append(f"  backup with the old key {'abc'[i]}")
            t = self.r.choice(NOTES)
            self.act(i, ["remember", "--global", t], (None, t))
            self.sync(i)
            self.stats["backup with the old key"] += self.knows[i] > knew
            self.restore(i, saved, knew, first=self.r.random() < 0.5)

    def slowly(self, i):
        """One process syncs through a slow folder while others work."""
        self.log.append(f"  slow {'abc'[i]}")
        self.sync(i)
        m, r = self.m[i], self.r
        ms, began = r.choice([20, 60, 150]), time.time()
        lag = {"DYLD_INSERT_LIBRARIES": SLOW, "SLOW_MS": ms}
        p = subprocess.Popen([m.exe, "sync"], env=m.env(**lag), cwd=m.root, stdout=subprocess.PIPE,
                             stderr=subprocess.STDOUT, text=True)
        for _ in range(r.randrange(1, 4)):
            live = [x for x in m.rows() if x[3] is None]
            what = r.choice(["say", "forget", "replace"]) if live else "say"
            t = r.choice(NOTES)
            if what == "forget":
                did = self.act(i, ["forget", r.choice(live)[0]])
                self.stats["forgot beside a slow sync"] += "forgets" in did and p.poll() is None
            elif what == "replace":
                did = self.act(i, ["remember", "--global", "--replaces", r.choice(live)[0], t], (None, t))
                self.stats["replaced beside a slow sync"] += "replaces" in did and p.poll() is None
            else:
                self.act(i, ["remember", "--global", t], (None, t))
        out = p.communicate(timeout=60)[0]
        if time.time() - began < ms / 1000:
            raise Failed("the slow folder was not slow")
        self.stats["slow folder"] += 1
        if p.returncode or "panicked" in out:
            raise Failed(f"1d: the slow one failed: {out}")
        # Nothing else is run here: whichever of the two ended last left all of it.
        held = {(e.get("key"), e["text"]) for e in entries(self.has[i], m.own().read_bytes()) if "text" in e}
        live = {(k or None, t) for k, t, *_ in m.shown()}
        if held != live:
            raise Failed(f"1h: an older file was left behind: {held ^ live}")
        self.wrote(i)

    def start(self, i):
        if self.on[i]:
            return
        m = self.m[i]
        if self.key and not self.old and self.r.random() < 0.15:
            # Turned on before the folder has arrived: a key of its own, for now.
            self.log.append(f"  folder late {'abc'[i]}")
            if "No file of another machine is there" not in m.run("sync", "on", m.folder, "--yes"):
                raise Failed("1i: not said that no other machine is there")
            self.stats["folder late"] += 1
            self.has[i] = raw_key(m.run("sync", "key"))
            self.on[i] = self.begun[i] = True
            self.wrote(i)
            t = self.r.choice(NOTES)
            self.act(i, ["remember", "--global", t], (None, t))
            return self.join(i)
        # An empty copy of the folder, or what has come so far.
        self.arrive(i)
        self.on[i] = self.begun[i] = True
        self.has[i] = self.key
        self.heard(i)
        self.has[i] = m.turn_on(self.key)
        self.key = self.key or self.has[i]
        self.wrote(i)

    def clone(self, i, j):
        """A new machine set up from a copy of another's hippo folder."""
        self.log.append("  clone")
        self.sync(i)
        self.stop(i)
        self.stop(j)
        shutil.rmtree(self.m[j].hippo, ignore_errors=True)
        shutil.copytree(self.m[i].hippo, self.m[j].hippo)
        self.m[j].files.mkdir(exist_ok=True)
        self.m[j].sql("UPDATE sync_config SET v=? WHERE k='folder'", str(self.m[j].folder.resolve()), write=True)
        self.knows[j], self.on[j], self.at[j] = set(self.knows[i]), True, {}
        self.begun[j], self.has[j] = True, self.has[i]
        self.clock(j)
        self.sync(j)
        self.twins = self.m[i].own().name == self.m[j].own().name
        self.stats["clone"] += self.twins

    def play(self):
        r = self.r
        for i, m in enumerate(self.m):
            m.run("sync")
            self.clock(i)
        # Memories from before sync; the same ones on two machines, sometimes.
        clone = r.random() < 0.15
        for i in range(3):
            for _ in range(0 if clone and i == 1 else r.randrange(4)):
                self.step(i)
        self.start(0)
        if clone:
            self.clone(0, 1)
        for _ in range(r.randint(15, 40)):
            i = r.randrange(3)
            if not self.on[i] and r.random() < 0.6:
                self.start(i)
                continue
            if self.on[i] and self.has[i] != self.key and r.random() < 0.3:
                self.join(i)
            x = r.random()
            if x < 0.55:
                self.step(i)
            elif x < 0.88:
                j = r.choice([j for j in range(3) if j != i])
                if self.off not in (i, j):
                    self.deliver(j, i)
            else:
                self.trouble(i)
        for i in range(3):
            self.start(i)
        for i in range(3):
            if self.has[i] != self.key:
                self.join(i)
            for f in self.m[i].files.glob(".*.tmp"):  # what a killed one left is cleared after ten minutes
                self.stats["left by a kill"] += 1
                os.utime(f, (time.time() - 3600,) * 2)
        # Everything arrives.
        for rounds in range(1, 8):
            was = [len(s) for s in self.sent]
            for i in range(3):
                for j in range(3):
                    if i != j:
                        self.deliver(j, i, last=True)
                self.sync(i)
            if was == [len(s) for s in self.sent]:
                break
        for i in range(3):
            self.stop(i)
        self.stats[f"rounds {rounds}"] += 1
        self.judge(rounds)

    def judge(self, rounds):
        bad = []
        if rounds > 6:
            bad.append("1a: did not settle in 6 rounds")
        shown = [m.shown() for m in self.m]
        # What machine c masks is replaced by what is left of it.
        mask = {}
        if self.strict:
            mask = {t: self.masked(t) for _, t, _ in self.says if MASKED in t[1]}
            here = {x[2] for x in self.m[2].rows()}
            arrived = {t[1] for t in mask.values()} & here  # nobody types a masked text
            self.stats["runs that mask"] += bool(arrived)
            self.stats["texts masked on arrival"] += len(arrived)
            if MASKED in str(shown):
                bad.append("1j: masked on one machine and live")
        if shown[1:] != shown[:-1]:
            bad.append(f"1a: machines differ: {shown}")
        lives = [{(k or None, t) for k, t, *_ in v} for v in shown]
        for i, (m, live) in enumerate(zip(self.m, lives)):
            held = {(e.get("key"), e["text"]) for e in entries(self.key, m.own().read_bytes()) if "text" in e}
            if held != live:
                bad.append(f"1b: file of {i} says {held ^ live} apart from what is live")
        live = set().union(*lives)
        by = {}
        for _, s, to, _ in self.replaces:
            by.setdefault(s, set()).add(to)
        for t, to in mask.items():
            by.setdefault(t, set()).add(to)

        def after(t):
            """All that replaced it, one after the other: itself too, if two replaced each other."""
            seen, todo = set(), list(by.get(t, ()))
            while todo:
                x = todo.pop()
                if x not in seen:
                    seen.add(x)
                    todo += by.get(x, ())
            return seen

        def crossed(t):
            """Whether what replaced it was, one after the other, replaced by it on a machine that did not know."""
            return any(s == t and to2 == t and (y == x or y in after(x)) and e not in k2 and e2 not in k
                       for e, s, x, k in self.replaces for e2, y, to2, k2 in self.replaces)

        for t in live - set(mask.values()):
            said = [k for _, s, k in self.says if s == t]
            for f, s, _ in self.forgets:
                if s == t and f not in self.before and not any(f in k for k in said):
                    bad.append(f"1b: forgotten and live: {t}")
            ends = {n for n, s, _, _ in self.replaces if s == t} | {n for n, s, _ in self.forgets if s == t}
            for f, s, _ in self.dropped:
                if crossed(t):
                    continue  # two machines, not knowing of each other, replaced each other's: one stays, by 1c
                if s == t and ends and f not in self.before and not any(k & ends or f in k for k in said):
                    bad.append(f"1b: forgotten with what replaced it, and live: {t}")
        gone = {s for _, s, _ in self.forgets}
        for t in {s for _, s, _ in self.says} - live:
            ends = {n for n, s, *_ in self.forgets + self.replaces if s == t}
            # Of a text that is masked, what is left of it must be somewhere: below.
            if t not in mask and t not in mask.values() and any(s == t and ends <= k for _, s, k in self.says):
                bad.append(f"1c: said last, and not live: {t}")
            if not ({t} | after(t)) & (live | gone):
                bad.append(f"1c: lost: {t}")
        ended = {e[1] for e in self.forgets + self.replaces + self.dropped}
        for t in {t for _, t, *_ in self.edits} & live - ended - set(mask) - set(mask.values()):
            mine = [(n, c, k) for n, s, c, k in self.edits if s == t]
            if all(a in k for x, (_, _, k) in enumerate(mine) for a, _, _ in mine[:x]):
                self.stats["cues checked"] += 1
                now = {c for v in shown for k, x, _, _, c in v if (k or None, x) == t}
                if now != {mine[-1][1]}:
                    bad.append(f"1n: cues not as last given: {t} {now} {mine[-1][1]}")
        for i, m in enumerate(self.m):
            pairs = {(a, b) for a, b in m.sql("SELECT memory_id, other FROM sync_apart")}
            rows = {x[0]: x for x in m.rows() if x[3] is None}
            want = {(a, b) for a in rows for b in rows if a != b and rows[a][1] and rows[a][1] == rows[b][1]}
            if want - pairs:
                bad.append(f"1e: two values not marked: {want - pairs}")
            self.stats["marked"] += bool(want) and m is self.m[0]
            noticed = m.config("older") is not None
            self.stats["machines that noticed an older hippo"] += noticed
            if noticed and not self.old and i not in self.meddled:
                bad.append("1f: an older hippo noticed that is not there")
            left = {p.name for p in m.folder.iterdir()} - {"hippo-memory"}
            odd = [p.name for p in m.files.iterdir() if p.suffix != ".hippo"]
            if left or odd:
                bad.append(f"2: left in the folder: {left} {odd}")
        self.stats["live"] += len(live)
        self.stats["forgets"] += len(self.forgets)
        self.stats["replaces"] += len(self.replaces)
        if bad:
            raise Failed("\n".join(bad))


LIMIT = 600  # seconds for one run


def late(*_):
    raise TimeoutError(f"not done in {LIMIT} s")


def one(a):
    seed, work, exe, old = a
    root = fresh(Path(work) / f"r{seed}")
    run = None
    signal.signal(signal.SIGALRM, late)
    signal.alarm(LIMIT)
    try:
        run = Run(seed, root, exe, old)
        run.play()
        bad = None
    except Failed as e:
        bad = str(e)
    except Exception:
        bad = traceback.format_exc()
    signal.alarm(0)
    for s in run.server if run else ():
        if s:
            s.p.kill()
            s.p.wait()
    if bad:
        (root / "log").write_text("\n".join(run.log if run else []) + "\n" + bad)
    else:
        shutil.rmtree(root, ignore_errors=True)
    return seed, bad, run.stats if run else Counter()


if __name__ == "__main__":
    exe, work, first, runs = sys.argv[1], sys.argv[2], int(sys.argv[3]), int(sys.argv[4])
    jobs = int(sys.argv[5]) if len(sys.argv) > 5 else 6
    old = sys.argv[6] if len(sys.argv) > 6 else None
    if not (SLOW and STRICT and Path(SLOW).is_file() and Path(STRICT).is_file()):
        sys.exit("SLOW_LIB and STRICT are needed: a part of the runs would not happen")
    total, failed, kinds, ended = Counter(), [], Counter(), 0
    with ProcessPoolExecutor(jobs) as pool:
        for seed, bad, stats in pool.map(one, [(first + i, work, exe, old) for i in range(runs)], chunksize=4):
            total += stats
            ended += 1
            if bad:
                failed.append(seed)
                kinds[bad[:3] if bad[0] in "12" else "err"] += 1
                if len(failed) <= 5:
                    print(f"seed {seed}: {bad[:1500]}\n")
    least = -(-runs // 100)
    few = {} if old else {e: total[e] for e in EVENTS if total[e] < least}
    ok = ended == runs and not failed and not few
    print(json.dumps({"passed": ok, "runs": ended, "failed": len(failed), "kinds": kinds, "seeds": failed[:20],
                      "least of each event": least, "too few": few, "did": dict(sorted(total.items()))}, indent=1))
    sys.exit(not ok)
