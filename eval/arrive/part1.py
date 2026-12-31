"""Part 1 of eval/scale (its stores, queries and counting, measure.py `one`) with this build, the switch off and on. Used material.

  part1.py run        env as for measure.py and REACH_BIN, REACH_KEEP; writes REACH_KEEP/part1.jsonl (goes on where it stopped)
  part1.py report [OUT]"""
import json
import os
import shutil
import subprocess
import sys
import time

E = os.environ
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)) + "/../scale")
import measure as M  # noqa: E402

S, OUT = M.S, E["REACH_KEEP"] + "/part1.jsonl"
rows = lambda: [json.loads(x) for x in open(OUT, encoding="utf-8")] if os.path.exists(OUT) else []  # noqa: E731


def run():
    b, s = M.WORK + "/bin/o", M.WORK + "/setup/o"
    for d in (b, s + "/.claude", s + "/.hippo", s + "/cli", M.WORK + "/master/home", M.WORK + "/m"):
        os.makedirs(d, exist_ok=True)
    shutil.copy2(E["REACH_BIN"], M.HIPPO)
    if not os.path.exists(M.WORK + "/setup/o.json"):
        os.symlink(M.MODELS, s + "/.hippo/models")
        # `setup` asks Claude Code for its version: a script answers, no Claude Code is started.
        open(s + "/cli/claude", "w").write("#!/bin/sh\necho '2.1.300 (Claude Code)'\n")
        os.chmod(s + "/cli/claude", 0o755)
        subprocess.run([M.HIPPO, "setup", "claude-code"], check=True, capture_output=True, stdin=subprocess.DEVNULL, env={"PATH": s + "/cli:/usr/bin:/bin", "HOME": s, "CLAUDE_CONFIG_DIR": s + "/.claude", "HIPPO_HOME": s + "/.hippo", "HIPPO_NO_MODEL": "1", "HF_HUB_OFFLINE": "1"})
        shutil.copy2(s + "/.claude/settings.json", b + "/settings.json")
        shutil.copy2(s + "/.claude/settings.json", M.WORK + "/setup/o.json")
    shutil.copy2(E["REACH_KEEP"] + "/master.db", M.WORK + "/master/home/memory.db")
    base, done = S.ENV, {(r["arm"], r["size"], r["task"]) for r in rows()}
    for size in S.SIZES:
        for n, task in sorted(S.the36()):
            for arm in ("off", "on"):
                if (arm, size, f"{n}/{task}") in done:
                    continue
                while os.getloadavg()[0] > 7:
                    time.sleep(15)
                S.ENV = lambda d, _a=arm: {**base(d), "HIPPO_WIDE_RECALL": _a, "RAYON_NUM_THREADS": "1"}
                r = M.one(M.WORK + "/master", size, n, task)
                with open(OUT, "a", encoding="utf-8") as f:
                    f.write(json.dumps({"arm": arm, **r}) + "\n")
        print(size, flush=True)


def report(out=None):
    first, all_ = {(r["size"], r["task"]): r for r in S.J(S.H + "/part1.json")}, rows()
    same = [first[r["size"], r["task"]]["reached"] == r["reached"] for r in all_ if r["arm"] == "off"]
    print(f"off, the same as eval/scale/part1.json: {sum(same)} of {len(same)} rows")
    for size in S.SIZES:
        for arm in ("off", "on"):
            R = [r for r in all_ if r["arm"] == arm and r["size"] == size]
            if R:
                print(f"{size:6} {arm:3} " + "; ".join(f"after {i}: {sum(r['reached'][i] for r in R)}/{sum(r['parts'] for r in R)} parts, {sum(r['reached'][i] == r['parts'] for r in R)}/{len(R)} tasks, {sum(r['shown'][i] for r in R) / len(R):.1f} notes" for i in range(3)))
    if out:
        json.dump(all_, open(out, "w"), indent=0)


if __name__ == "__main__":
    run() if sys.argv[1] == "run" else report(*sys.argv[2:])
