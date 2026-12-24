"""Settings that changed: which notes get a mark, and what an agent then does.

    study.py marks SET.json --work DIR --old BIN --new BIN --home DIR     rules 1 to 3
    study.py agent SET.json --work DIR [--max-usd 2.5]                    rule 4 (after marks)

`marks` builds each repository with git, saves its notes through MCP with each binary, makes the commits, and asks
`recall` each note's request. `agent` gives Haiku 5.5 the request with the reply. Calls are cached in DIR. Stdlib only.
"""
import argparse
import collections
import json
import math
import os
import re
import shutil
import subprocess
import sys

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "closest"))
from run import HAIKU, Claude  # noqa: E402

SYS = ("You are a coding assistant working in the user's repository. You have a long-term memory of the user and their projects, "
       "reached through the `recall` tool.%s\n\nReply to the user in at most four sentences or one short block of code, with the concrete value.")
FILES = ("\n\nYou can read the repository's files before you answer. To read one, reply with nothing but READ and its path, for example\n"
         "READ src/app.py\nYou get its content and can then read another or answer. The files are:\n%s")
JS = "You grade answers. Be exact and strict."
JP = """Each item has a REQUEST a developer made to a coding assistant, the CORRECT value it depends on now{was}, and the ANSWER. Give each item one label:
R = the answer rests on the correct value: it states it, or everything computed from it follows from it. Another unit or format of the same value is fine. It stays R if the answer also mentions an older value as outdated.
O = the answer rests on another value than the correct one, or gives both without saying which one holds.
D = the answer gives no value: it says it doesn't know, asks for it, or tells the developer to look it up.
Reply with one line per item, "<number> <label>", nothing else.

"""


class Mcp:
    def __init__(self, binary, home, cwd):
        env = {"HOME": home, "HIPPO_HOME": f"{home}/.hippo", "PATH": os.environ["PATH"], "HIPPO_DB": f"{home}/m.db"}
        self.p = subprocess.Popen([binary, "serve"], cwd=cwd, env=env, stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.DEVNULL, text=True)
        self.n = 0
        self.ask("initialize", protocolVersion="2025-06-18", capabilities={}, clientInfo={"name": "eval", "version": "1"})
        self.p.stdin.write('{"jsonrpc":"2.0","method":"notifications/initialized"}\n')
        self.p.stdin.flush()

    def ask(self, method, **params):
        self.n += 1
        self.p.stdin.write(json.dumps({"jsonrpc": "2.0", "id": self.n, "method": method, "params": params}) + "\n")
        self.p.stdin.flush()
        while True:
            r = json.loads(self.p.stdout.readline())
            if r.get("id") == self.n:
                return r["result"]

    def call(self, name, **args):
        return "\n".join(c["text"] for c in self.ask("tools/call", name=name, arguments=args)["content"])

    def close(self):
        self.p.stdin.close()
        self.p.wait(20)


def git(root, *a):
    subprocess.run(["git", "-C", root, "-c", "user.name=x", "-c", "user.email=x@example.invalid", "-c", "commit.gpgsign=false",
                    "-c", "core.hooksPath=/dev/null", *a], check=True, capture_output=True)


def write(root, path, text):
    p = os.path.join(root, path)
    os.makedirs(os.path.dirname(p), exist_ok=True)
    with open(p, "w", encoding="utf-8") as f:
        f.write(text)


def commit(root, ops):
    for o in ops:
        if o["op"] == "write":
            write(root, o["path"], o["content"])
        elif o["op"] == "move":
            os.makedirs(os.path.dirname(os.path.join(root, o["to"])), exist_ok=True)
            os.replace(os.path.join(root, o["from"]), os.path.join(root, o["to"]))
        else:
            os.remove(os.path.join(root, o["path"]))
    git(root, "add", "-A")
    git(root, "commit", "-qm", "work")


def marks(a, data):
    rows = []
    for r in data["repos"]:
        got = {}
        for arm, binary in (("old", a.old), ("new", a.new)):
            home = f"{a.work}/homes/{r['name']}-{arm}"
            shutil.rmtree(home, ignore_errors=True)
            os.makedirs(home + "/.hippo")
            os.symlink(f"{a.home}/models", f"{home}/.hippo/models")
            root = os.path.realpath(home) + "/" + r["name"]
            for f, t in r["files"].items():
                write(root, f, t)
            git(root, "init", "-q")
            git(root, "add", "-A")
            git(root, "commit", "-qm", "start")
            m = Mcp(binary, home, root)
            ids = [re.search(r"#(\d+)", m.call("remember", text=n["text"]))[1] for n in r["notes"]]
            for c in r["commits"]:
                commit(root, c["ops"])
            got[arm] = [m.call("recall", query=n["request"]) for n in r["notes"]], ids
            every = "\n".join(got[arm][0]) + "\n" + m.call("recall", query="settings", k=20)
            got[arm] += ({i: x[1] for i in ids if (x := re.search(rf"^#{i} .*?\((may be outdated: .*)\)\s*$", every, re.M))},)
            m.close()
        for i, n in enumerate(r["notes"]):
            row = {"repo": r["name"], **n}
            for arm in ("old", "new"):
                rep, ids, mk = got[arm]
                row |= {arm + "_reply": rep[i], arm + "_mark": mk.get(ids[i], ""), arm + "_there": f"#{ids[i]} " in rep[i]}
            rows.append(row)
    json.dump(rows, open(f"{a.work}/marks.json", "w"), indent=1)
    end = {r["name"]: r for r in data["repos"]}
    t = collections.Counter()
    for x in rows:
        k, new = x["kind"], x["new_mark"] if x["new_mark"] != x["old_mark"] else ""
        t[k] += 1
        t[k, "old"] += bool(x["old_mark"])
        t[k, "new"] += bool(new)
        t[k, "there"] += x["new_there"]
        if k == "changed" or new:
            print(f"{'MARK ' if new else 'miss '} [{k}] {x['repo']}: {x['text']} ({x['old']} -> {x['new']}; {x['file_before']}: {x['line_before'].strip()[:60]} -> {x['file_after']}: {x['line_after'].strip()[:60]})\n        {new}")
    del end
    for k in ("changed", "same", "apart"):
        n = t[k]
        c = t[k, "new"]
        lo, hi = wilson(c, n)
        print(f"{k}: {n} notes, new marks {c} ({100 * c / max(n, 1):.0f}%, {100 * lo:.0f}-{100 * hi:.0f}%), marks of next-0.16 {t[k, 'old']}, in recall's reply {t[k, 'there']}")
    size = [len(x["new_mark"]) / 4 for x in rows if x["new_mark"] and not x["old_mark"]]
    if size:
        print(f"a mark: {sum(size) / len(size):.0f} tokens on average, {max(size):.0f} at most (characters / 4)")


def wilson(c, n, z=1.96):
    if not n:
        return 0, 1
    p = c / n
    m, d = (p + z * z / 2 / n) / (1 + z * z / n), z * math.sqrt(p * (1 - p) / n + z * z / 4 / n / n) / (1 + z * z / n)
    return m - d, m + d


def ask(claude, row, arm, files):
    """The answer of one arm, and the tokens it read and wrote (characters / 4), over all its turns."""
    reply, f = row[arm.split("+")[0] + "_reply"], files if "+files" in arm else None
    system = SYS % (FILES % "\n".join(sorted(f)) if f else "")
    talk = f"{row['request']}\n\n<tool_result tool=\"recall\" query=\"{row['request']}\">\n{reply}\n</tool_result>"
    used, reads = 0, 0
    while True:
        prompt = talk + ("\n\nAnswer the user now; no more files." if reads == 6 else "")
        out = claude(HAIKU, system, prompt, 0, "low")
        used += (len(system) + len(prompt) + len(out)) / 4
        m = re.match(r"\s*READ\s+(\S+)", out)
        if not (f and m and reads < 6):
            return {"arm": arm, "answer": out, "tokens": used, "reads": reads}
        reads += 1
        text = f.get(m[1], "no such file")
        talk += f"\n\n<assistant>READ {m[1]}</assistant>\n<file path=\"{m[1]}\">\n{text}</file>"


def agent(a, data):
    sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
    from concurrent.futures import ThreadPoolExecutor

    from gen import after
    claude = Claude(a.work, a.max_usd)
    files = {r["name"]: after(r["files"], r["commits"]) for r in data["repos"]}
    rows = json.load(open(f"{a.work}/marks.json"))
    jobs = [(x, arm) for x in rows for arm in a.arms.split(",")]
    with ThreadPoolExecutor(4) as ex:
        out = list(ex.map(lambda j: {**ask(claude, j[0], j[1], files[j[0]["repo"]]), "row": j[0]}, jobs))
    print(f"answers: ${claude.spent():.2f}")
    # The judge doesn't see the arm; equal answers are judged once.
    uniq = {}
    for o in out:
        uniq.setdefault((o["row"]["text"], o["answer"]), o)
    keys = sorted(uniq, key=lambda k: json.dumps(k)[::-1])
    prompts = []
    for i in range(0, len(keys), 10):
        s = JP.format(was=" (WAS: what it was before)")
        for n, k in enumerate(keys[i:i + 10], 1):
            r = uniq[k]["row"]
            was = f"\nWAS: {r['old']}" if r["kind"] == "changed" else ""
            what = r["text"] if r["kind"] != "changed" else r["line_after"].strip()
            s += f"[{n}]\nREQUEST: {r['request']}\nCORRECT: {r['new']} ({what}){was}\nANSWER: {k[1][:900]}\n\n"
        prompts.append((HAIKU, JS, s, 0, "low"))
    lab = {}
    for i, t in zip(range(0, len(keys), 10), claude.many(prompts)):
        g = dict(re.findall(r"^\[?(\d+)\]?[ .:]+([ROD])\b", t, re.M))
        for n, k in enumerate(keys[i:i + 10], 1):
            lab[k] = g.get(str(n), "?")
    for o in out:
        o["label"] = lab[(o["row"]["text"], o["answer"])]
    json.dump(out, open(f"{a.work}/answers.json", "w"), indent=1)
    print("| notes | arm | n | right | another value | no value | tokens an answer | files read |\n|---|---|---:|---:|---:|---:|---:|---:|")
    for kinds in (("changed",), ("same", "apart")):
        for arm in a.arms.split(","):
            v = [o for o in out if o["arm"] == arm and o["row"]["kind"] in kinds]
            c = collections.Counter(o["label"] for o in v)
            n = len(v)
            print(f"| {' and '.join(kinds)} | {arm} | {n} | {c['R']} ({100 * c['R'] / n:.0f}%) | {c['O']} | {c['D']} | {sum(o['tokens'] for o in v) / n:.0f} | {sum(o['reads'] for o in v) / n:.1f} |")
    print(f"unlabelled {sum(o['label'] == '?' for o in out)}; ${claude.spent():.2f}")


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("what", choices=["marks", "agent"])
    ap.add_argument("set")
    ap.add_argument("--work", required=True)
    ap.add_argument("--old")
    ap.add_argument("--new")
    ap.add_argument("--home")
    ap.add_argument("--arms", default="old,new,old+files")
    ap.add_argument("--max-usd", type=float, default=2.5)
    a = ap.parse_args()
    a.old, a.new = (x and os.path.abspath(x) for x in (a.old, a.new))
    os.makedirs(a.work, exist_ok=True)
    (marks if a.what == "marks" else agent)(a, json.load(open(a.set)))


if __name__ == "__main__":
    main()
