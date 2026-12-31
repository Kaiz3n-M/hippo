"""What a session got at its start counts as seen: the hooks as `setup claude-code` writes them, then the server's wide `recall`.

  start.py        env as built.py; the notes of the five projects with most of them, in one store each
  start.py same   what the hooks print with REACH_OLD and with REACH_BIN, off and on: every project, all notes and the newest, a start,
                  a message and a compaction"""
import json
import os
import re
import sqlite3
import subprocess
import sys
from collections import Counter

E, SAME = os.environ, sys.argv[1:] == ["same"]
sys.argv[1:] = ["none"]
import replay as P  # noqa: E402

R, base, exe = P.R, P.R.env, E["REACH_BIN"]
R.E["BLIND_BIN"] = exe
FULL = re.compile(r"(?m)^#(\d+) (?!.*\[a note of \d+ characters, not shown)")
total = Counter()


def ready(exe, tag, texts, limit, newest, env):
    """A store with these notes, and the hooks of a start as `setup` writes them."""
    h = R.home(tag)
    R.copy(P.K + "/master.db", h + "/hippo/memory.db")
    c = sqlite3.connect(h + "/hippo/memory.db")
    c.executemany("DELETE FROM memories WHERE id = ?", [(i,) for i, t in c.execute("SELECT id, text FROM memories").fetchall() if t not in texts])
    c.execute("UPDATE memories SET namespace = ?", (R.NS,))
    c.commit()
    c.close()
    os.makedirs(h + "/cli")
    open(h + "/cli/claude", "w").write("#!/bin/sh\necho '2.1.358 (Claude Code)'\n")  # no Claude Code is started
    os.chmod(h + "/cli/claude", 0o755)
    subprocess.run([exe, "setup", "claude-code", "--all-notes", str(limit), *(["--newest-notes"] if newest else [])], check=True, capture_output=True, stdin=subprocess.DEVNULL, env={**env(h), "PATH": h + "/cli:/usr/bin:/bin", "HIPPO_NO_MODEL": "1"})
    hooks = json.load(open(h + "/claude/settings.json"))["hooks"]

    def run(event, **said):
        out = []
        for x in [x for g in hooks[event] for x in g["hooks"] if x["type"] == "command"]:
            # The settings call the program by its path; the namespace is that of the replays.
            p = subprocess.run(["/bin/sh", "-c", x["command"] + f" --namespace {R.NS}"], input=json.dumps({"cwd": h + "/cwd", "session_id": "s", "hook_event_name": event, **said}), env=env(h), cwd=h + "/cwd", capture_output=True, text=True, check=True)
            out.append(p.stdout.replace(h, ""))
        return out
    return h, run


def same():
    small = os.path.dirname(os.path.abspath(__file__)) + "/../small/test/material/"
    n_same, n_all, told = Counter(), 0, Counter()
    for n, x in sorted(P.STORED.items()):
        texts, said = {t for _, _, t in x["all"]}, json.load(open(f"{small}{n}/tasks.json", encoding="utf-8"))[0]["messages"][0]
        for limit, newest in ((24000, False), (1000, True), (1600, True), (700, False)):
            got = {}
            for arm, exe, more in (("old", E["REACH_OLD"], {}), ("off", E["REACH_BIN"], {}), ("on", E["REACH_BIN"], {"HIPPO_WIDE_RECALL": "on"})):
                _, run = ready(exe, "same-" + arm, texts, limit, newest, lambda h, _m=more: {**base(h), **_m})
                got[arm] = run("SessionStart", source="startup") + run("UserPromptSubmit", prompt=said) + run("SessionStart", source="compact")
            n_all += len(got["old"])
            told["all notes" if any("notes that hold for this project" in t for t in got["old"]) else "the newest" if any("NOT here: only a search finds" in t for t in got["old"]) else "the brief"] += 1
            for arm in ("off", "on"):
                n_same[arm] += sum(a == b for a, b in zip(got["old"], got[arm])) if len(got[arm]) == len(got["old"]) else 0
                for a, b in zip(got["old"], got[arm]):
                    if a != b:
                        print(n, limit, newest, arm, "\n--- old\n" + a + "\n--- new\n" + b)
    print(f"{sum(told.values())} starts ({', '.join(f'{v} with {k}' for k, v in told.items())}), {n_all} outputs of hooks: the same bytes off {n_same['off']}, on {n_same['on']}")


def main():
    text = {n: {t for _, _, t in x["all"]} for n, x in P.STORED.items()}
    for n in sorted(text, key=lambda n: -len(text[n]))[:5]:
        for limit, newest in ((24000, False), (1600, True)):
            R.env = lambda h_, **kw: {**base(h_, **kw), "HIPPO_WIDE_RECALL": "on"}
            h, run = ready(exe, f"start-{n}-{limit}", text[n], limit, newest, R.env)
            said = "".join(run("SessionStart", source="startup"))
            c = sqlite3.connect(h + "/hippo/memory.db")
            given = {int(i) for i in FULL.findall(said)}
            shown = {i for i, in c.execute("SELECT id FROM receipt_items JOIN receipts USING (seq) WHERE via = 'start' AND why = 'shown'")}
            live = c.execute("SELECT count(*) FROM memories WHERE superseded_by IS NULL").fetchone()[0]
            c.close()
            assert given == shown, (n, limit, given ^ shown)
            s = R.Server(h).ready()
            out, bad, added = 0, 0, 0
            asks = [a for x in map(json.loads, open(P.K + "/scale.jsonl", encoding="utf-8")) for a, _ in x.get("recalled") or [] if a.get("query") and (a.get("k") or 0) > 10][:12]
            for a in asks:
                # Every search of a session of its own start: what the searches before it gave would count too.
                r = s.call("tools/call", {"name": "recall", "arguments": {**a, "k": 12}})
                _, _, more = r.partition("(From the same conversation as ")
                added += len(FULL.findall(more))
                bad += len({int(i) for i in FULL.findall(more)} & given)
                m = re.search(r"\(left out, shown earlier in this session: ([^;]*);", r)
                out += len(re.findall(r"#\d+", m[1])) if m else 0
            s.close()
            total.update(bad=bad)
            began = "the newest" if "NOT here: only a search finds" in said else "all notes" if "notes that hold for this project" in said else "the brief"
            print(f"{n}: {live} notes, limit {limit}{', newest' if newest else ''}, began with {began}: {len(given)} given in full at the start, all in the receipt; {len(asks)} searches: {added} notes added, {bad} of them given at the start; {out} left out and named", flush=True)
    sys.exit(bool(total["bad"]))


same() if SAME else main()
