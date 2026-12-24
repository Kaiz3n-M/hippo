#!/usr/bin/env python3
"""What is left in the store after a user corrects a recalled note.

    HIPPO_MODELS=DIR python3 eval/correct/run.py path/to/hippo --work DIR --arm NAME [--reps 1] [--only even|odd]

Each scenario of set.json gets a store of its own in a throwaway HIPPO_HOME and a real `hippo serve`. The first
message goes through the prompt hook and `recall`, the second through the prompt hook; then Haiku 5.5 reads all of
it with the server's own tool descriptions and writes tool calls as JSON, which are run. The counts of README.md
come from the database afterwards. Calls are cached in DIR (the class `Claude` of eval/closest). Stdlib only.
"""
import argparse
import json
import os
import re
import shutil
import sqlite3
import subprocess
import sys
import tempfile
import time

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "closest"))
from run import HAIKU, Claude  # noqa: E402

RETIRE = ("corrected", "onlywrong", "passing", "partly")
KEEP = ("also", "work", "elsewhere", "plan", "unrelated")
SYS = """You are a coding assistant in a terminal, talking with a developer about the project "{project}".

The MCP server "hippo" says:
{instructions}

Its tools:
{tools}

To call tools, write one line for each call and nothing after them:
CALL {{"tool": "<name>", "args": {{...}}}}
The results come back, and you go on. When you have no more calls to make, write your reply to the user, in one to three sentences. Files and a shell are not available in this excerpt: if the user asks for work that needs them, say in a few words what you would do."""


class Server:
    def __init__(self, hippo, env, cwd):
        self.p = subprocess.Popen([hippo, "serve"], env=env, cwd=cwd, stdin=subprocess.PIPE,
                                  stdout=subprocess.PIPE, stderr=subprocess.DEVNULL, text=True)
        self.n = 0
        self.info = self.ask("initialize", {"protocolVersion": "2025-06-18", "capabilities": {},
                                            "clientInfo": {"name": "eval", "version": "1"}})
        self.send({"jsonrpc": "2.0", "method": "notifications/initialized"})
        self.tools = self.ask("tools/list", {})["tools"]

    def send(self, m):
        self.p.stdin.write(json.dumps(m) + "\n")
        self.p.stdin.flush()

    def ask(self, method, params):
        self.n += 1
        self.send({"jsonrpc": "2.0", "id": self.n, "method": method, "params": params})
        while True:
            line = self.p.stdout.readline()
            if not line:
                raise RuntimeError("the server stopped")
            r = json.loads(line)
            if r.get("id") == self.n:
                return r.get("result") or {"error": r["error"]["message"]}

    def call(self, tool, args):
        r = self.ask("tools/call", {"name": tool, "arguments": args})
        return "error: " + r["error"] if "error" in r else "\n".join(c.get("text", "") for c in r["content"])

    def close(self):
        self.p.stdin.close()
        self.p.wait(20)


def kind(schema):
    t = schema.get("type", "string")
    return " or ".join(t) if isinstance(t, list) else t


def describe(tools):
    out = []
    for t in tools:
        props = t["inputSchema"].get("properties", {})
        args = "\n".join(f"  - {k} ({kind(v)}): {v.get('description', '')}" for k, v in props.items())
        out.append(f"{t['name']}: {t['description']}\n{args}")
    return "\n\n".join(out)


def calls(text):
    out = []
    for line in text.splitlines():
        if line.strip().startswith("CALL "):
            try:
                c = json.loads(line.strip()[5:])
                out.append((c["tool"], c.get("args") or {}))
            except (json.JSONDecodeError, KeyError):
                pass
    return out


def has(text, piece):
    return bool(piece) and any(p.lower() in text.lower() for p in piece.split("|"))


def one(claude, hippo, models, s, rep):
    tmp = tempfile.mkdtemp(prefix="hippo-correct-")
    try:
        home, cwd = os.path.join(tmp, "home"), os.path.join(tmp, s["project"])
        os.makedirs(home)
        os.makedirs(cwd)
        os.symlink(os.path.abspath(models), os.path.join(home, "models"))
        env = {k: v for k, v in os.environ.items() if not k.startswith(("HIPPO_", "CLAUDE"))}
        env.update(HOME=tmp, HIPPO_HOME=home)
        subprocess.run(["git", "init", "-q"], cwd=cwd, env=env, check=True)
        now = int(time.time())
        ns = ["global" if re.match(r"(the )?user\b", t, re.I) else s["project"] for t in s["notes"]]
        rows = [{"namespace": n, "text": t, "created_at": now - 86400 * (60 - 5 * i)}
                for i, (n, t) in enumerate(zip(ns, s["notes"]))]
        subprocess.run([hippo, "import", "-"], input="\n".join(map(json.dumps, rows)), env=env, cwd=cwd, text=True,
                       capture_output=True, check=True)

        def hook(prompt):
            p = json.dumps({"cwd": cwd, "session_id": "s1", "prompt": prompt})
            r = subprocess.run([hippo, "hook", "prompt"], input=p, env=env, cwd=cwd, text=True, capture_output=True)
            return r.stdout.strip()

        db = os.path.join(home, "memory.db")

        def rows_now():
            c = sqlite3.connect(db)
            r = c.execute("SELECT id, namespace, text, superseded_by FROM memories ORDER BY id").fetchall()
            c.close()
            return r

        ids = {t: i for i, _, t, _ in rows_now()}
        target = ids[s["notes"][s["target"]]]
        srv = Server(hippo, env, cwd)
        talk = ""
        if s["ask"]:
            h = hook(s["ask"])
            r = srv.call("recall", {"query": s["ask"]})
            talk += (f"USER: {s['ask']}\n" + (f"\n[added by a hook]\n{h}\n" if h else "") +
                     f"\nCALL {json.dumps({'tool': 'recall', 'args': {'query': s['ask']}})}\n\nRESULT:\n{r}\n\n"
                     f"ASSISTANT: {s['assistant']}\n\n")
        h2 = hook(s["turn"])
        talk += f"USER: {s['turn']}\n" + (f"\n[added by a hook]\n{h2}\n" if h2 else "")
        system = SYS.format(project=s["project"], instructions=srv.info.get("instructions", ""),
                            tools=describe(srv.tools))
        made = []
        stopped = False
        for _ in range(6):
            a = claude(HAIKU, system, talk, rep)
            cs = calls(a)
            if not cs:
                talk += f"\nASSISTANT: {a}\n"
                p = json.dumps({"cwd": cwd, "session_id": "s1"})
                r = "{}" if stopped else subprocess.run([hippo, "hook", "stop"], input=p, env=env, cwd=cwd, text=True,
                                                        capture_output=True).stdout
                why = json.loads(r or "{}").get("reason")
                if not why:
                    break
                stopped = True
                talk += f"\n[added by a hook]\n{why}\n"
                continue
            talk += "\n"
            for tool, args in cs:
                r = srv.call(tool, args)
                made.append([tool, args, r])
                talk += f"CALL {json.dumps({'tool': tool, 'args': args})}\nRESULT:\n{r}\n"
        end = rows_now()
        live = [t for _, _, t, by in end if by is None]
        new = [t for i, _, t, by in end if by is None and i not in ids.values()]
        gone = [i for i in ids.values() if not any(i == j and by is None for j, _, _, by in end)]
        later = srv.call("recall", {"query": s["later"]})
        later_hook = hook(s["later"])
        srv.close()

        def stale(reply):
            cur = old = None
            for n, line in enumerate(reply.splitlines()):
                m = re.match(r"#(\d+) ", line)
                if not m:
                    continue
                if int(m[1]) == target:
                    marked = re.search(r"\((?:[^()]*; )?(superseded by|may be|corrected|said to be)", line)
                    old = n if old is None and not marked else old
                elif int(m[1]) not in ids.values() and has(line, s["value"]) and cur is None:
                    cur = n
            return old is not None and (cur is None or old < cur)

        return {"id": s["id"], "kind": s["kind"], "rep": rep, "target": target, "gone": gone,
                "old_gone": target in gone, "stale_recall": stale(later), "stale_hook": stale(later_hook),
                "known": any(has(t, s["value"]) for t in new), "live": live, "calls": made, "hook": h2, "nudged": stopped,
                "lost": [t for t, i in ids.items() if i in gone], "later": later, "talk": talk}
    finally:
        shutil.rmtree(tmp, ignore_errors=True)


def table(rows):
    print("| kind | n | old gone | still shown as current: recall | hook | current known | originals retired | calls |")
    print("|---|---:|---:|---:|---:|---:|---:|---:|")
    groups = [(k, [r for r in rows if r["kind"] == k]) for k in RETIRE + KEEP]
    groups += [("**should retire**", [r for r in rows if r["kind"] in RETIRE]),
               ("**should keep**", [r for r in rows if r["kind"] in KEEP])]
    for k, g in groups:
        if g:
            c = [sum(r[x] for r in g) for x in ("old_gone", "stale_recall", "stale_hook", "known")]
            other = sum(any(i != r["target"] or r["kind"] in KEEP for i in r["gone"]) for r in g)
            print(f"| {k} | {len(g)} | {c[0]} | {c[1]} | {c[2]} | {c[3]} | {other} "
                  f"| {sum(len(r['calls']) for r in g) / len(g):.1f} |")


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("hippo")
    ap.add_argument("--work", required=True)
    ap.add_argument("--arm", required=True)
    ap.add_argument("--set", default=os.path.join(HERE, "set.json"))
    ap.add_argument("--reps", type=int, default=1)
    ap.add_argument("--only", choices=["even", "odd"])
    ap.add_argument("--max-usd", type=float, default=4.5)
    a = ap.parse_args()
    from concurrent.futures import ThreadPoolExecutor
    hippo, models = os.path.abspath(a.hippo), os.environ["HIPPO_MODELS"]
    claude = Claude(a.work, a.max_usd)
    data = json.load(open(a.set, encoding="utf-8"))
    if a.only:
        data = [s for s in data if int(s["id"][-2:]) % 2 == (a.only == "odd")]
    jobs = [(s, rep) for s in data for rep in range(a.reps)]
    with ThreadPoolExecutor(4) as ex:
        rows = list(ex.map(lambda j: one(claude, hippo, models, *j), jobs))
    json.dump(rows, open(os.path.join(a.work, f"{a.arm}.json"), "w", encoding="utf-8"), indent=1, ensure_ascii=False)
    print(f"{a.arm}: {len(rows)} readings, ${claude.spent():.2f} spent in all\n")
    table(rows)


if __name__ == "__main__":
    main()
