#!/usr/bin/env python3
"""recall on imported notes against the same facts saved by hand.

    python3 eval/import/run.py <hippo binary> <scratch dir> [models dir] [other memories]

With a file of other memories (JSON lines with a `text`), those go into the
project first, so that the answers have to be found among them.

Each arm gets a home folder and a store of its own.
"""
import json, math, os, shutil, sqlite3, subprocess, sys, time
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
from material import ASK, FILES, NONE

exe, scratch = os.path.abspath(sys.argv[1]), Path(sys.argv[2]).resolve()
models = sys.argv[3] if len(sys.argv) > 3 else None

other = [json.loads(l)["text"] for l in open(sys.argv[4])] if len(sys.argv) > 4 else []


def setup(arm):
    root = scratch / arm
    shutil.rmtree(root, ignore_errors=True)
    proj, home = root / "harborline", root / "home"
    (proj / ".git").mkdir(parents=True)
    enc = "".join(c if c.isalnum() and c.isascii() else "-" for c in str(proj))
    for p, text in FILES.items():
        top, rest = p.split("/", 1)
        base = {"project": proj, "home": home, "memory": home / ".claude/projects" / enc / "memory"}[top]
        f = base / rest
        f.parent.mkdir(parents=True, exist_ok=True)
        f.write_text(text)
    hh = home / ".hippo"
    hh.mkdir()
    if models:
        (hh / "models").symlink_to(models)
    env = {k: v for k, v in os.environ.items() if not k.startswith(("HIPPO_", "CLAUDE", "CODEX"))}
    env.update(HOME=str(home), HIPPO_HOME=str(hh))
    return proj, env


def run(proj, env, *args, stdin=None):
    r = subprocess.run([exe, *args], cwd=proj, env=env, input=stdin, capture_output=True, text=True)
    if r.returncode:
        sys.exit(f"{args}: {r.stderr}")
    return r.stdout


def jsonl(facts):
    return "".join(json.dumps({"namespace": ns, "text": t}) + "\n" for ns, t in facts)


def fill(arm, proj, env):
    if arm == "import":
        run(proj, env, "import", "--yes")
        return
    if arm == "hand":
        facts = [("harborline" if s == "p" else "global", t) for _, _, t, s in ASK]
    else:
        facts = []
        for p, text in FILES.items():
            ns = "global" if p.startswith("home/") or "user_role" in p else "harborline"
            parts = [text] if arm == "whole" else [l.strip() for l in text.splitlines()]
            facts += [(ns, t) for t in parts if t.strip()]
    run(proj, env, "import", "-", stdin=jsonl(facts))


def sign(a, b):
    """Exact two-sided sign test of paired hits."""
    w, l = sum(x and not y for x, y in zip(a, b)), sum(y and not x for x, y in zip(a, b))
    n = w + l
    p = min(1.0, 2 * sum(math.comb(n, i) for i in range(min(w, l) + 1)) / 2**n) if n else 1.0
    return w, l, p


res = {}
for arm in ["hand", "import", "lines", "whole"]:
    proj, env = setup(arm)
    if other:
        run(proj, env, "import", "-", stdin=jsonl(("harborline", t) for t in other))
    fill(arm, proj, env)
    # One server answers all, as an agent asks.
    msgs = [{"jsonrpc": "2.0", "id": 0, "method": "initialize", "params": {"protocolVersion": "2025-06-18", "capabilities": {}, "clientInfo": {"name": "eval", "version": "0"}}},
            {"jsonrpc": "2.0", "method": "notifications/initialized"}]
    p = subprocess.Popen([exe, "serve"], cwd=proj, env=env, stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=open(scratch / f"{arm}.log", "w"), text=True)

    def call(i, method, params):
        p.stdin.write(json.dumps({"jsonrpc": "2.0", "id": i, "method": method, "params": params}) + "\n")
        p.stdin.flush()
        while True:
            m = json.loads(p.stdout.readline())
            if m.get("id") == i:
                return m["result"]

    call(0, "initialize", msgs[0]["params"])
    p.stdin.write(json.dumps(msgs[1]) + "\n")
    p.stdin.flush()
    # Until the models are in and every memory has its vectors: the reply is
    # then the default one.
    db = sqlite3.connect(env["HIPPO_HOME"] + "/memory.db")
    for _ in range(600):
        left = db.execute("SELECT count(*) FROM memories WHERE superseded_by IS NULL AND (enc_model IS NULL OR enc2_model IS NULL)").fetchone()[0]
        if not left:
            break
        time.sleep(1)
    else:
        sys.exit(f"{arm}: the models did not load")
    db.close()
    qs = [q for q, *_ in ASK] + NONE
    out = [call(i + 1, "tools/call", {"name": "recall", "arguments": {"query": q}})["content"][0]["text"] for i, q in enumerate(qs)]
    p.stdin.close()
    p.wait()
    hooks = [run(proj, env, "hook", "prompt", stdin=json.dumps({"prompt": q, "cwd": str(proj), "session_id": "s%d" % i})) for i, q in enumerate(qs)]
    n = len(ASK)
    hit = lambda text, want: want.lower() in text.lower()
    res[arm] = r = {
        "recall": [hit(o, a[1]) for o, a in zip(out, ASK)],
        "hook": [hit(o, a[1]) for o, a in zip(hooks, ASK)],
        "chars": sum(map(len, out[:n])) / n,
        "hook_chars": sum(map(len, hooks[:n])) / n,
        "quiet": sum(not o.strip() for o in hooks[n:]),
        "stats": run(proj, env, "stats").strip(),
    }
    print(f"{arm:7} recall {sum(r['recall'])}/{n}  {r['chars']:.0f} chars   hook {sum(r['hook'])}/{n}  {r['hook_chars']:.0f} chars, quiet {r['quiet']}/{len(NONE)}")
    print("        ", r["stats"].replace("\n", " | "))
    (scratch / f"{arm}.json").write_text(json.dumps({"q": qs, "recall": out, "hook": hooks, "hits": r["recall"], "hook_hits": r["hook"]}, indent=1))
for arm in ["import", "lines", "whole"]:
    for m in ["recall", "hook"]:
        print(arm, "against hand,", m, "(only it, only hand, p): %d %d %.3f" % sign(res[arm][m], res["hand"][m]))
print("import missed:", [ASK[i][0] for i, h in enumerate(res["import"]["recall"]) if not h])
