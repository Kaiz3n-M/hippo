"""Time of a save and of a recall, two builds in turn, call by call, in repositories of 500 and 20,000 files.

    speed.py --old BIN --new BIN --home DIR --work DIR [--rounds 60]
"""
import argparse
import os
import random
import shutil
import statistics
import time

from study import Mcp, git, write


def repo(root, n):
    rnd = random.Random(n)
    words = "order user cart item price stock batch event queue cache token page image email report search invoice label route store".split()
    for i in range(n):
        body = "".join(f"export function {rnd.choice(words)}{j}(x) {{\n  const {rnd.choice(words)} = x + {rnd.randrange(5000)};\n  return {rnd.choice(words)}(x, \"{rnd.choice(words)}\");\n}}\n" for j in range(12))
        write(root, f"src/{rnd.choice(words)}{i % 200}/{rnd.choice(words)}{i}.{rnd.choice(['ts', 'py', 'go'])}", body)
    for i in range(12):
        write(root, f"config/part{i}.yml", "".join(f"{rnd.choice(words)}_{j}:\n  size: {rnd.randrange(900)}\n" for j in range(40)))
    write(root, "docker-compose.yml", "services:\n  postgres:\n    ports:\n      - \"5433:5432\"\n")
    write(root, "config/app.yml", "http:\n  request_timeout: 30s\npool_size: 20\n")
    git(root, "init", "-q")
    git(root, "add", "-A")
    git(root, "commit", "-qm", "start")


def main():
    ap = argparse.ArgumentParser()
    for x in ("--old", "--new", "--home", "--work"):
        ap.add_argument(x, required=True)
    ap.add_argument("--rounds", type=int, default=60)
    ap.add_argument("--sizes", default="500,20000")
    a = ap.parse_args()
    ask = "Postgres port, pool size and request timeout"
    for n in map(int, a.sizes.split(",")):
        diffs, where, servers = {}, {}, {}

        def start(arm):
            servers[arm] = Mcp(os.path.abspath(getattr(a, arm)), *where[arm])

        for arm in ("old", "new"):
            home = f"{a.work}/speed-{n}-{arm}"
            shutil.rmtree(home, ignore_errors=True)
            os.makedirs(home + "/.hippo")
            os.symlink(os.path.abspath(a.home) + "/models", f"{home}/.hippo/models")
            where[arm] = (home, os.path.realpath(home) + "/shop")
            repo(where[arm][1], n)
        time.sleep(3)

        def pair(i, what, name, before=None, **args):
            """One call to each server, one right after the other, the first in turn."""
            took, said = {}, {}
            for arm in (("old", "new") if i % 2 else ("new", "old")):
                if before:
                    before(where[arm][1])
                s = time.perf_counter()
                said[arm] = servers[arm].call(name, **args)
                took[arm] = (time.perf_counter() - s) * 1000
            diffs.setdefault(what, []).append((took["new"] - took["old"], took["old"], took["new"]))
            return said

        for arm in where:
            start(arm)
            for x in ("Staging Postgres is on 5433.", "The connection pool size is 20.", "Requests time out after 30 seconds (request_timeout)."):
                servers[arm].call("remember", text=x)
            servers[arm].call("recall", query="which port is staging Postgres on?")
        for i in range(a.rounds):
            k = f"{chr(97 + i % 26)}{chr(97 + i // 26)}"
            pair(i, "save, no value", "remember", text=f"The {['blue', 'red', 'green'][i % 3]} team {k} owns the checkout page and its tests.")
            pair(i, "save, a value", "remember", text=f"Worker {k} of the invoice queue retries {i + 2} times and waits {i + 11} seconds.")
        for _ in range(2):
            for arm in where:
                servers[arm].call("recall", query=ask)
        for i in range(2 * a.rounds):
            pair(i, "recall, nothing changed", "recall", query=ask)
        for i in range(a.rounds):
            text = f"services:\n  postgres:\n    ports:\n      - \"{5500 + i}:5432\"\n"
            r = pair(i, "recall, a new mark", "recall", before=lambda root: write(root, "docker-compose.yml", text), query=ask)
            for j in range(2):
                r = pair(i + j, "recall, the same mark", "recall", query=ask)
            assert all((f"is now {5500 + i}" in r[arm]) == (arm == "new") for arm in r), r
        for i in range(a.rounds // 3):
            for arm in where:
                servers[arm].close()
                start(arm)
            # An agent does something else before it saves.
            time.sleep(3)
            pair(i, "first save of a session, a value", "remember", text=f"The label printer number {i} waits {i + 200} seconds and retries {i + 90} times.")
        for what, d in diffs.items():
            by = sorted(x for x, *_ in d)
            q = statistics.quantiles(by, n=4)
            old, new = (statistics.median(x[k] for x in d) for k in (1, 2))
            print(f"{n} files, {what}: {statistics.median(by):+.1f} ms (middle half {q[0]:+.1f} to {q[2]:+.1f}, all {by[0]:+.1f} to {by[-1]:+.1f}; "
                  f"{len(by)} pairs; medians {old:.1f} and {new:.1f}; load {os.getloadavg()[0]:.0f})", flush=True)
        for m in servers.values():
            m.close()


if __name__ == "__main__":
    main()
