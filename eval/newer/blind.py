"""The blind run: `blind.py OLD NEW MATERIAL OUT [--show]`.

MATERIAL, by a writer who does not know the rule: `build.sh <folder>` makes the repositories (<folder>/<repo>, dated commits); notes.jsonl has a note a
line: id, repo, text, saved_at (ISO), prompt (a message that should bring it up), truth ("holds" or "outdated"), kind, and for outdated ones file and
value (what the file has now). It is only read; its sha256 is printed first and is to be the one written down before.

OLD: the build without the marks. No agent and no model provider is asked; the prompt hook uses hippo's own local models in $HIPPO_MODELS.

1. Every note goes into the store of its repository with `remember`, and then gets its day.
2. `recall "#12"` for each note: hippo asks git itself. Bars 1, 2, 3 and 6 are for this.
3. Each prompt through the hook, a session of its own: old build; new build when nobody has looked yet (has to be the same bytes); new build as the
   first prompt of a session right behind its start hook, with nothing left from earlier; and after the look. Bar 4 is for these.
4. A next session, nothing new in the repository: its first prompt reads what the last look left.
Time (bar 5) is cost.py's. Everything goes to OUT/result.json.
"""
import collections
import datetime
import glob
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
MARK = re.compile(r"may be outdated: ([^():]+):(\d+) (?:now has ([^;]*?)(?:, not ([^;]*?))?|was changed since); check the file")
FULL = re.compile(r"may be outdated: [^()]*?; check the file")


def digest(at):
    h = hashlib.sha256()
    for f in sorted(p for p in glob.glob(f"{at}/**", recursive=True, include_hidden=True) if os.path.isfile(p)):
        h.update(os.path.relpath(f, at).encode() + b"\0" + hashlib.sha256(open(f, "rb").read()).digest())
    return h.hexdigest()


class Store:
    def __init__(self, out, repo, at):
        self.at, self.home = at, f"{out}/home/{repo}"
        os.makedirs(f"{self.home}/hippo")
        os.symlink(os.path.realpath(os.environ["HIPPO_MODELS"]), f"{self.home}/hippo/models")
        self.db = f"{self.home}/hippo/memory.db"
        self.env = {"PATH": "/usr/bin:/bin", "HOME": self.home, "HIPPO_HOME": f"{self.home}/hippo", "CLAUDE_CONFIG_DIR": f"{self.home}/claude", "HF_HUB_OFFLINE": "1", "TZ": "UTC", "RAYON_NUM_THREADS": "1"}

    def server(self, binary):
        p = subprocess.Popen(["nice", binary, "serve"], stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.DEVNULL, text=True, env=self.env, cwd=self.at)
        n = 0

        def ask(method, **params):
            nonlocal n
            n += 1
            p.stdin.write(json.dumps({"jsonrpc": "2.0", "id": n, "method": method, "params": params}) + "\n")
            p.stdin.flush()
            while True:
                r = json.loads(p.stdout.readline())
                if r.get("id") == n:
                    return r["result"]
        ask("initialize", protocolVersion="2025-06-18", capabilities={}, clientInfo={"name": "eval", "version": "0"})
        p.stdin.write('{"jsonrpc":"2.0","method":"notifications/initialized"}\n')

        def end():
            p.stdin.close()
            p.wait()
        return (lambda tool, **a: ask("tools/call", name=tool, arguments=a)["content"][0]["text"]), end

    def hook(self, binary, event, session, prompt=""):
        r = subprocess.run(["nice", binary, "hook", event], cwd=self.at, env=self.env, text=True, capture_output=True, input=json.dumps({"cwd": self.at, "session_id": session, "prompt": prompt, "source": "startup"}))
        assert r.returncode == 0, r.stderr
        return r.stdout

    def forget_looks(self):
        self.wait()
        shutil.rmtree(f"{self.home}/hippo/changed", ignore_errors=True)

    def wait(self):
        """Until no look is under way: a new one is refused while the lock is held."""
        import fcntl
        for lock in glob.glob(f"{self.home}/hippo/changed/*.lock"):
            with open(lock, "w") as f:
                fcntl.flock(f, fcntl.LOCK_EX)

    def looked(self, since):
        while not glob.glob(f"{self.home}/hippo/changed/*.json"):
            assert time.time() - since < 120, "no look"
            time.sleep(0.005)
        took = time.time() - since
        self.wait()
        return took


def flat(s):
    return set(re.findall(r"\w+", str(s).lower().replace(",", "")))


def judge(r, mark):
    m = MARK.search(mark or "")
    if r["truth"] == "holds":
        return "MARKED" if m else "silent"
    if not m:
        return "missed"
    if m[1] != r["file"]:
        return "WRONG file"
    # A mark without the value names the file; it counts, told apart.
    return "right, value not shown" if m[3] is None else "right" if flat(m[3]) & flat(r["value"]) else "WRONG value"


def line_of(r, said):
    """The line of a reply that has this note, and what is said beside it."""
    return next((x for x in said.splitlines() if re.search(rf"#{r['n']}\b", x) and r["text"][:40] in x), None)


def main():
    old, new, material, out = map(os.path.abspath, sys.argv[1:5])
    print("material", digest(material))
    for b in (old, new):
        print("build", hashlib.sha256(open(b, "rb").read()).hexdigest())
    shutil.rmtree(out, ignore_errors=True)
    os.makedirs(f"{out}/repos")
    env = {"PATH": "/usr/bin:/bin", "HOME": out, "GIT_CONFIG_GLOBAL": "/dev/null", "GIT_CONFIG_NOSYSTEM": "1", "TZ": "UTC"}
    subprocess.run(["/bin/bash", f"{material}/build.sh", f"{out}/repos"], cwd=out, env=env, check=True, stdout=subprocess.DEVNULL)
    rows, by = [json.loads(x) for x in open(f"{material}/notes.jsonl", encoding="utf-8") if x.strip()], collections.defaultdict(list)
    for r in rows:
        at = datetime.datetime.fromisoformat(r["saved_at"].replace("Z", "+00:00"))
        r["day"] = int((at if at.tzinfo else at.replace(tzinfo=datetime.timezone.utc)).timestamp())
        by[r["repo"]].append(r)
    looks = []
    for repo, rs in by.items():
        at = os.path.realpath(f"{out}/repos/{repo}")
        assert os.path.isdir(f"{at}/.git"), at
        # A repository that nobody has read yet can take git longer than `recall` waits. The rule is measured here, not the disk.
        subprocess.run(["/usr/bin/git", "log", "-p", "--format="], cwd=at, stdout=subprocess.DEVNULL, check=True)
        s = Store(out, repo, at)
        rs.sort(key=lambda r: r["day"])
        call, end = s.server(old)
        for r in rs:
            said = call("remember", text=r["text"])
            m = re.match(r"saved #(\d+)", said)
            r["n"], r["saved"] = m and int(m[1]), said if not m else None
        end()
        c = sqlite3.connect(s.db)
        c.executemany("UPDATE memories SET created_at = ? WHERE id = ?", [(r["day"], r["n"]) for r in rs if r["n"]])
        c.commit()
        c.close()
        rs = [r for r in rs if r["n"]]
        call, end = s.server(new)
        for r in rs:
            r["recall"] = call("recall", query=f"#{r['n']}")
        end()
        assert not os.path.exists(f"{s.home}/hippo/changed")
        for i, r in enumerate(rs):
            r["old"] = s.hook(old, "prompt", f"o{i}", r["prompt"])
            r["unlooked"] = s.hook(new, "prompt", f"u{i}", r["prompt"])
        assert not os.path.exists(f"{s.home}/hippo/changed"), "the prompt hook starts no look"
        # The first session of all: right behind its start, and once the look has ended.
        for i, r in enumerate(rs):
            s.forget_looks()
            t = time.time()
            s.hook(new, "session-start", f"f{i}")
            r["first"] = s.hook(new, "prompt", f"f{i}", r["prompt"])
            looks.append(s.looked(t))
        for i, r in enumerate(rs):
            r["later"] = s.hook(new, "prompt", f"l{i}", r["prompt"])
        # The next session, with nothing new.
        for i, r in enumerate(rs):
            s.hook(new, "session-start", f"n{i}")
            r["next"] = s.hook(new, "prompt", f"n{i}", r["prompt"])
        s.wait()
        json.dump(rows, open(f"{out}/result.json", "w", encoding="utf-8"), ensure_ascii=False, indent=0)
    report(rows, looks)


def share(a, b):
    return f"{a} of {b}" + (f" ({100 * a / b:.1f}%)" if b else "")


def report(rows, looks):
    lost = [r for r in rows if not r["n"]]
    rows = [r for r in rows if r["n"]]
    print(f"{len(rows)} notes saved, {len(lost)} not:", [r["saved"][:80] for r in lost[:5]])
    kinds = collections.defaultdict(collections.Counter)
    for r in rows:
        r["got"] = judge(r, r["recall"])
        kinds[f"{r['truth']}, {r['kind']}"][r["got"]] += 1
    for k, c in sorted(kinds.items()):
        print("  ", k, dict(c))
    holds, outdated = [r for r in rows if r["truth"] == "holds"], [r for r in rows if r["truth"] == "outdated"]
    false = [r for r in holds if r["got"] == "MARKED"]
    marked, right = [r for r in outdated if r["got"] != "missed"], [r for r in outdated if r["got"].startswith("right")]
    print("1. notes that hold and are marked:", share(len(false), len(holds)), "- bar: at most 0.5%, on at least 300")
    print("2. marks on outdated notes that are right:", share(len(right), len(marked)), "- bar: at least 95%; with the value not shown:", sum(r["got"] != "right" for r in right))
    print("3. outdated notes that are marked:", share(len(marked), len(outdated)), "- bar: at least 50%; and rightly:", len(right))
    # Byte for byte: without a mark the same output, with one the same but for the marks.
    ways = ("unlooked", "first", "later", "next")
    for w in ways:
        plain = [r for r in rows if not FULL.search(r[w])]
        same = sum(r[w] == r["old"] for r in plain)
        but = [r for r in rows if FULL.search(r[w])]
        # With the marks goes the line that asks for a newer note, which every "may be outdated" has.
        cut = sum(re.sub(r"\n\(When you learn the current fact behind .*", "", FULL.sub("", r[w]).replace(" ()", "")) == r["old"] for r in but)
        print(f"4. {w}: {share(same, len(plain))} prompts without a mark are the same bytes - bar: all; with one, the same but for it: {share(cut, len(but))}")
    print("6. longest mark:", max((len(m) for r in rows for w in ("recall", *ways) for m in FULL.findall(r[w])), default=0), "characters - bar: at most 160")
    for name, of in (("outdated", outdated), ("that hold", holds)):
        there = [r for r in of if line_of(r, r["old"])]
        print(f"In the prompt hook, notes {name} that it shows: {len(there)} of {len(of)}. Marked:")
        for w in ways:
            got = [judge(r, line_of(r, r[w])) for r in there]
            print(f"   {w}:", share(sum(g not in ("missed", "silent") for g in got), len(there)), dict(collections.Counter(got)))
    print(f"From the start of a session to the end of its look: median {statistics.median(looks):.2f} s, longest {max(looks):.2f} s")
    if "--show" in sys.argv:
        for r in rows:
            if r["got"] != "silent" and r["got"] != "right":
                print(f"{r['got']} | {r['id']} {r['kind']} | {r['text']}\n      {r.get('file')} {r.get('value')} | {(MARK.search(r['recall']) or [''])[0]}")


if __name__ == "__main__":
    main()
