"""Point 5 of the third rule: what sync costs a hook. Arms take turns in a new random order each round.

usage: prompt.py NEW BASE WORKDIR ROUNDS EVENT [BAR_NOTHING_NEW BAR_CHANGED CONTROL]
EVENT: prompt or session-start. Without the bars: everything is printed, with two more arms, for development.
With them the verdict: the build before is also measured against itself, and if the 95% interval of that median
is not within CONTROL ms of zero the noise is too large to tell. Then nothing else is shown, and it is no pass."""

import json
import math
import os
import random
import re
import shutil
import statistics as st
import subprocess
import sys
import time
from pathlib import Path

from box import Machine, fresh, raw_key

ASK = {"prompt": "Where did I put notebook zq0123 about tea?"}


def once(m, event, exe):
    inp = json.dumps({"session_id": "s", "cwd": str(m.repo), **(ASK if event == "prompt" else {"source": "startup"})})
    t = time.perf_counter()
    p = subprocess.run([exe, "hook", event], input=inp.encode(), stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL,
                       env=m.env(), cwd=m.root)
    assert p.returncode == 0
    return (time.perf_counter() - t) * 1000


def interval(d):
    """The median, and its 95% interval by the order of the values."""
    d, n = sorted(d), len(d)
    k = max(0, math.floor(n / 2 - 0.98 * math.sqrt(n)))
    return st.median(d), d[k], d[n - 1 - k]


def main(new, base, work, rounds, event, bars):
    root = fresh(Path(work) / "prompt").resolve()
    lines = "\n".join(json.dumps({"namespace": "global", "text": f"User keeps notebook zq{i:04} about {w} in drawer {i}"})
                      for i, w in enumerate(["ships", "maps", "tea", "owls", "bread"] * 200))
    arms = {}

    def arm(name, exe, on):
        m = Machine(root, re.sub(r"\W", "", name), base)
        m.run("import", "-", stdin=lines)
        if on:
            m.run("sync", "on", m.folder, "--yes", exe=new)
        arms[name] = (m, exe)
        return m

    arm("base", base, False)
    arm("base again", base, False)
    if not bars:
        arm("new, off", new, False)
        arm("base, on a synced database", base, True)
    arm("nothing new", new, True)
    wait = arm("changed file", new, True)
    other = Machine(root, "other", new)
    other.files.mkdir()
    shutil.copy(wait.own(), other.files)
    other.turn_on(raw_key(wait.run("sync", "key", exe=new)))
    for m, exe in arms.values():
        for _ in range(3):
            once(m, event, exe)
    r = random.Random(1)
    wall = {n: [] for n in arms}
    for i in range(rounds):
        if event == "session-start" or i % 10 == 0:
            # One memory changed over and over, so that the live ones stay as many.
            other.run("remember", "--global", "--key", "user.thing", f"User changed thing zz{i:04}")
        shutil.copy(other.own(), wait.files)
        for n in r.sample(list(arms), len(arms)):
            wall[n].append(once(arms[n][0], event, arms[n][1]))
    shutil.rmtree(root)
    diff = {n: [x - y for x, y in zip(wall[n], wall["base"])] for n in arms if n != "base"}
    told = {n: interval(d) for n, d in diff.items()}

    def line(n):
        q = st.quantiles(diff[n], n=4)
        m, lo, hi = told[n]
        return f"{n:28} {m:+6.2f} ms, 95% interval {lo:+.2f} to {hi:+.2f}, quartiles {q[0]:+.2f} to {q[2]:+.2f}"

    print(f"{event}, {rounds} rounds, base {st.median(wall['base']):.1f} ms, load {os.getloadavg()[0]:.1f}")
    print(line("base again"))
    if not bars:
        print("\n".join(line(n) for n in diff if n != "base again"))
        return 0
    if max(abs(x) for x in told["base again"][1:]) > bars[2]:
        print("cannot tell: too noisy")
        return 2
    missed = 0
    for n, bar in (("nothing new", bars[0]), ("changed file", bars[1])):
        _, lo, hi = told[n]
        ok = hi <= bar
        missed |= not ok
        print(line(n), f"| bar {bar:g}: {'met' if ok else 'missed' if lo > bar else 'missed: not shown to be within it'}")
    return missed


if __name__ == "__main__":
    sys.exit(main(*sys.argv[1:4], int(sys.argv[4]), sys.argv[5], [float(x) for x in sys.argv[6:9]]))
