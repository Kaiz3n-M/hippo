"""What a session got at its start counts as seen: the hooks as `setup claude-code` writes them, then the server's wide `recall`.

  start.py        env as built.py; the notes of the five projects with most of them, in one store each"""
import json
import os
import re
import sqlite3
import subprocess
import sys
from collections import Counter

E = os.environ
sys.argv[1:] = ["none"]
import replay as P  # noqa: E402

R, base, exe = P.R, P.R.env, E["REACH_BIN"]
R.E["BLIND_BIN"] = exe
FULL = re.compile(r"(?m)^#(\d+) (?!.*\[a note of \d+ characters, not shown)")
total = Counter()


def main():
    text = {n: {t for _, _, t in x["all"]} for n, x in P.STORED.items()}
    for n in sorted(text, key=lambda n: -len(text[n]))[:5]:
        for limit, newest in ((24000, False), (700, True)):
            h = R.home(f"start-{n}-{limit}")
            R.copy(P.K + "/master.db", h + "/hippo/memory.db")
            c = sqlite3.connect(h + "/hippo/memory.db")
            c.executemany("DELETE FROM memories WHERE id = ?", [(i,) for i, t in c.execute("SELECT id, text FROM memories").fetchall() if t not in text[n]])
            c.execute("UPDATE memories SET namespace = ?", (R.NS,))
            c.commit()
            os.makedirs(h + "/cli")
            open(h + "/cli/claude", "w").write("#!/bin/sh\necho '2.1.358 (Claude Code)'\n")  # no Claude Code is started
            os.chmod(h + "/cli/claude", 0o755)
            env = {**base(h), "HIPPO_WIDE_RECALL": "on"}
            R.env = lambda h_, **kw: {**base(h_, **kw), "HIPPO_WIDE_RECALL": "on"}
            subprocess.run([exe, "setup", "claude-code", "--all-notes", str(limit), *(["--newest-notes"] if newest else [])], check=True, capture_output=True, stdin=subprocess.DEVNULL, env={**env, "PATH": h + "/cli:/usr/bin:/bin", "HIPPO_NO_MODEL": "1"})
            said = ""
            for g in json.load(open(h + "/claude/settings.json"))["hooks"]["SessionStart"]:
                for x in g["hooks"]:
                    # The settings call the program by its path; the namespace is that of the replays.
                    said += subprocess.run(["/bin/sh", "-c", x["command"] + f" --namespace {R.NS}"], input=json.dumps({"cwd": h + "/cwd", "session_id": "s", "source": "startup", "hook_event_name": "SessionStart"}), env=env, cwd=h + "/cwd", capture_output=True, text=True, check=True).stdout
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
            print(f"{n}: {live} notes, limit {limit}{', newest' if newest else ''}: {len(given)} given in full at the start, all in the receipt; {len(asks)} searches: {added} notes added, {bad} of them given at the start; {out} left out and named", flush=True)
    sys.exit(bool(total["bad"]))


main()
