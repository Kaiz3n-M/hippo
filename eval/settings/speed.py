"""Time of a save and of a recall, two builds in turn, in repositories of 500 and 20,000 files.

    speed.py --old BIN --new BIN --home DIR --work DIR [--rounds 15]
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
    ap.add_argument("--rounds", type=int, default=15)
    a = ap.parse_args()
    for n in (500, 20000):
        t = {}
        servers = {}
        for arm, binary in (("old", a.old), ("new", a.new)):
            home = f"{a.work}/speed-{n}-{arm}"
            shutil.rmtree(home, ignore_errors=True)
            os.makedirs(home + "/.hippo")
            os.symlink(os.path.abspath(a.home) + "/models", f"{home}/.hippo/models")
            root = os.path.realpath(home) + "/shop"
            repo(root, n)
            servers[arm] = (Mcp(os.path.abspath(binary), home, root), root)

        def timed(arm, what, name, **args):
            s = time.perf_counter()
            r = servers[arm][0].call(name, **args)
            t.setdefault((what, arm), []).append((time.perf_counter() - s) * 1000)
            return r
        for arm in servers:
            for x in ("Staging Postgres is on 5433.", "The connection pool size is 20.", "Requests time out after 30 seconds (request_timeout)."):
                servers[arm][0].call("remember", text=x)
            servers[arm][0].call("recall", query="which port is staging Postgres on?")
        for i in range(a.rounds):
            for arm in (("old", "new") if i % 2 else ("new", "old")):
                timed(arm, "save, no value", "remember", text=f"The {['blue', 'red', 'green'][i % 3]} team {chr(97 + i)} owns the checkout page and its tests.")
                timed(arm, "save, a value", "remember", text=f"Worker {chr(97 + i)} of the invoice queue retries {i + 2} times and waits {i + 11} seconds.")
        ask = "Postgres port, pool size and request timeout"
        for arm in servers:
            servers[arm][0].call("recall", query=ask)
        for i in range(a.rounds * 3):
            for arm in (("old", "new") if i % 2 else ("new", "old")):
                timed(arm, "recall, nothing changed", "recall", query=ask)
        for i in range(a.rounds):
            for arm in (("old", "new") if i % 2 else ("new", "old")):
                root = servers[arm][1]
                write(root, "docker-compose.yml", f"services:\n  postgres:\n    ports:\n      - \"{5500 + i}:5432\"\n")
                timed(arm, "recall, a new mark", "recall", query=ask)
                for _ in range(3):
                    r = timed(arm, "recall, the same mark", "recall", query=ask)
                assert (f"is now {5500 + i}" in r) == (arm == "new"), r
        for what in dict.fromkeys(k for k, _ in t):
            o, w = (statistics.median(t[what, arm]) for arm in ("old", "new"))
            worst = max(t[what, "new"])
            print(f"{n} files, {what}: {o:.1f} ms, {w:.1f} ms ({w - o:+.1f}; slowest {worst:.0f})")
        for m, _ in servers.values():
            m.close()


if __name__ == "__main__":
    main()
