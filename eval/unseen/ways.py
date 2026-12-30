"""Which further question would have brought a needed note that was never shown. No model but hippo-mem's own.

    ways.py KEEP WORK BIN

For every counted session of sde-bench with hippo-mem: the module as it stood (what an agent reads before it writes), the failing test, and what the
agent had written at its end, each put to the search of the second look (`look`, HIPPO_LOOK_DUMP; with trace.patch UNSEEN_CLIP and UNSEEN_NEAR widen it).
Written to WORK/ways.json; reach.py reads it."""
import json
import os
import re
import sqlite3
import subprocess
import sys
import time

sys.dont_write_bytecode = True
from replay import BIN, FULL, K, W, env, flat, home  # noqa: E402,F401

TASKS = {t["task_id"]: t for t in map(json.loads, open(K + "sdebench/data/tasks.jsonl", encoding="utf-8"))}


def lacking(db):
    """How many notes have no vector yet, of the first encoder or of the further two."""
    c = sqlite3.connect(db)
    try:
        return c.execute("SELECT count(*) FROM memories WHERE superseded_by IS NULL AND (enc IS NULL OR enc2 IS NULL)").fetchone()[0]
    except sqlite3.OperationalError:
        return 1  # not even the column
    finally:
        c.close()


class Server:
    def __init__(self, tag, db, ns, near=40):
        self.h = home(tag, db)
        e = env(self.h) | {"HIPPO_LOOK_DUMP": "1", "UNSEEN_CLIP": "6000", "UNSEEN_NEAR": str(near)}
        self.p = subprocess.Popen(["nice", BIN, "serve", "--namespace", ns], cwd=self.h + "/cwd", env=e, stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.DEVNULL, text=True)
        self.n = 0
        self.call("initialize", {"protocolVersion": "2025-06-18", "capabilities": {}, "clientInfo": {"name": "x", "version": "1"}})
        self.p.stdin.write('{"jsonrpc":"2.0","method":"notifications/initialized"}\n')
        # The encoders are loaded in the background; the second and third count only when every note has its vector of them, which in a store without takes most of a minute. Each moves every score.
        # Until 30 December 2026 this did not look for those vectors, and went on with the first encoder alone.
        was, same = None, 0
        for _ in range(2400):
            now = self.near("Bash", {"command": "make test"})
            same = same + 1 if now and now == was and not lacking(self.h + "/hippo/memory.db") else 0
            if same == 6:
                break
            was = now
            time.sleep(0.25)
        else:
            raise SystemExit("the encoders never came")

    def call(self, method, params):
        self.n += 1
        self.p.stdin.write(json.dumps({"jsonrpc": "2.0", "id": self.n, "method": method, "params": params}) + "\n")
        self.p.stdin.flush()
        while True:
            d = json.loads(self.p.stdout.readline())
            if d.get("id") == self.n:
                return d

    def near(self, tool, given, error=""):
        """[(note, what the gate says, closeness, the gate's own numbers)], nearest first."""
        d = self.call("tools/call", {"name": "look", "arguments": {"tool": tool, "input": json.dumps(given), "error": error, "dump": "1"}})
        d = json.loads(d["result"]["content"][0]["text"])
        w, base = (7.0593, -0.1967, 1.7852, 1.1667, -0.9189, 0.8849, 0.3242), -2.3366 - 1.75
        return [(x["id"], round(sum(a * b for a, b in zip(x["f"], w)) + base, 3), [round(v, 3) for v in x["f"]]) for x in d.get("top") or []]

    def close(self):
        self.p.stdin.close()
        self.p.wait()


def written(path, module):
    """What the agent wrote into the module, in order, and the output of the first failing test it ran."""
    out, failed, name = [], "", module.split("/")[-1]
    for line in open(path, encoding="utf-8"):
        d = json.loads(line)
        for b in (d.get("message") or {}).get("content") or [] if d.get("type") in ("assistant", "user") else []:
            if not isinstance(b, dict):
                continue
            if b.get("type") == "tool_use":
                i = b["input"]
                if b["name"] == "Edit" and i["file_path"].endswith(module):
                    out.append(i["new_string"])
                elif b["name"] == "Write" and i["file_path"].endswith(module):
                    out.append(i["content"])
                elif b["name"] == "Bash" and name in i.get("command", "") and re.search(r"write_text|\.write\(|sed -i|>\s*\S*" + re.escape(name), i["command"]):
                    out.append(i["command"])
            if b.get("type") == "tool_result" and not failed:
                c = b["content"]
                c = c if isinstance(c, str) else "\n".join(x.get("text", "") for x in c)
                if "FAILED tests/" in c or "AssertionError" in c:
                    failed = c[-1500:]
    return out, failed


def main():
    out = []
    for b in sorted({t.removeprefix("boltons-") for t in TASKS if os.path.exists(f"{K}sdebench/stores/{t}.plain.db")}):
        t = "boltons-" + b
        x, s = TASKS[t], Server("w" + b, f"{K}sdebench/stores/{t}.plain.db", "boltons")
        c = sqlite3.connect(f"file:{K}sdebench/stores/{t}.plain.db?mode=ro&immutable=1", uri=True)
        at = {flat(y): i for i, y in c.execute("SELECT id, text FROM memories")}
        said = re.split(r"(?m)^## ", open(K + "sdebench/live/stored.md", encoding="utf-8").read())
        said = next(z for z in said if z.startswith(t + "\n"))
        own = {int(i): at[flat(y)] for i, y in re.findall(r"(?m)^- #(\d+) [\d-]+ (.*)$", said)}
        base = {"module": s.near("Edit", {"file_path": x["module"], "new_string": x["head_module_source"] or ""}),
                "test": s.near("Edit", {"file_path": x["module"], "new_string": x["regression_test"]}),
                "both": s.near("Edit", {"file_path": x["module"], "new_string": x["bug_report"] + "\n" + (x["head_module_source"] or "")})}
        for run, arms in (("live", ("hippo",)), ("parts", ("a", "b"))):
            for r in map(json.loads, open(f"{K}sdebench/{run}/main.jsonl", encoding="utf-8")):
                if r["task"] != t or r["arm"] not in arms:
                    continue
                w, failed = written(f"{K}sdebench/{run}/logs/main-{t}-{r['arm']}-{r['rep']}-{r['attempt']}.jsonl", x["module"])
                shown = {int(i) for i in FULL.findall(r["start"] + "\n" + r["prompt"])}
                to = own if run == "live" else {v: v for v in own.values()}
                shown = {to.get(i, i) for i in shown}
                out.append({"task": b, "run": run + "-" + r["arm"], "rep": r["rep"], "solved": r["solved"], "own": sorted(own.values()), "shown": sorted(shown), "map": {str(k): v for k, v in own.items()},
                            "edits": len(w), "final": s.near("Edit", {"file_path": x["module"], "new_string": "\n".join(w[-3:])}), "each": [s.near("Edit", {"file_path": x["module"], "new_string": v})[:6] for v in w], "error": s.near("Bash", {"command": "python -m pytest tests/test_regression.py"}, failed) if failed else []} | {"base": base})
        s.close()
        print(b, len(out), flush=True)
    json.dump(out, open(WAYS, "w"))


WAYS = W + "/ways.json"
if __name__ == "__main__":
    main()
