"""Model calls of this study: `claude -p`, isolated, counted, resumable. $CAP2 is the work folder, $CAP2_MAX the most calls in all."""
import concurrent.futures as cf
import contextlib
import fcntl
import hashlib
import json
import os
import re
import subprocess
import tempfile
import threading
import time

WORK = os.environ["CAP2"]
MAX = int(os.environ.get("CAP2_MAX", "8000"))
JOBS = int(os.environ.get("CAP2_JOBS", "4"))
MODELS = {"haiku": "claude-haiku-5-5", "sonnet": "claude-sonnet-5-6"}
FLAGS = ["--safe-mode", "--setting-sources", "", "--strict-mcp-config", "--mcp-config", '{"mcpServers":{}}',
         "--disable-slash-commands", "--no-session-persistence", "--tools", "", "--output-format", "json"]
LIMIT = re.compile(r"usage limit|limit reached|hit your .*limit|limit .*resets|overloaded|\b529\b|\b429\b", re.I)
LOCK, SLOTS, CACHE = threading.Lock(), threading.Semaphore(JOBS), {}
CWD = tempfile.mkdtemp(prefix="cap2-")


def path(*a):
    p = os.path.join(WORK, *a)
    os.makedirs(os.path.dirname(p), exist_ok=True)
    return p


def read(p):
    if not os.path.exists(p):
        return []
    with open(p, encoding="utf-8") as f:
        return [json.loads(x) for x in f if x.strip()] if p.endswith("l") else json.load(f)


def save(p, x):
    with open(p + ".tmp", "w", encoding="utf-8") as f:
        json.dump(x, f, ensure_ascii=False, indent=1)
    os.replace(p + ".tmp", p)


def add_line(p, row):
    with LOCK, open(p, "a", encoding="utf-8") as f:
        f.write(json.dumps(row, ensure_ascii=False) + "\n")


@contextlib.contextmanager
def slot():
    """One of the two calls that may run at a time on this machine, whichever of these programs makes it."""
    fs = [open(path(f"slot{i}"), "a") for i in range(int(os.environ.get("CAP2_AT_ONCE", 2)))]
    try:
        while True:
            for f in fs:
                try:
                    fcntl.flock(f, fcntl.LOCK_EX | fcntl.LOCK_NB)
                    yield
                    return
                except BlockingIOError:
                    pass
            time.sleep(0.5)
    finally:
        for f in fs:
            f.close()


def take():
    """Counts a call before it starts, across processes."""
    with open(path("count"), "a+") as f:
        fcntl.flock(f, fcntl.LOCK_EX)
        f.seek(0)
        n = int(f.read() or 0)
        if n >= MAX:
            raise SystemExit("call limit reached")
        f.seek(0)
        f.truncate()
        f.write(str(n + 1))


for _r in read(path("calls.jsonl")):
    CACHE[_r["k"]] = _r["reply"]


def ask(what, model, system, prompt, schema=None, rep=0):
    """One answer, from the cache if it was given before. `what` names the purpose in the log."""
    k = hashlib.sha256(json.dumps([model, system, prompt, schema, rep]).encode()).hexdigest()[:24]
    if k in CACHE:
        return CACHE[k]
    env = {x: os.environ[x] for x in ("HOME", "PATH", "USER", "CLAUDE_CONFIG_DIR", "LANG") if x in os.environ}
    env["HIPPO_CHILD"] = "1"
    cmd = ["claude", "-p", *FLAGS, "--model", MODELS[model], "--system-prompt", system]
    cmd += ["--json-schema", json.dumps(schema)] if schema else []
    err, tries = "", 0
    while tries < 4:
        with SLOTS, slot():
            take()
            t = time.time()
            try:
                p = subprocess.run(cmd, input=prompt, capture_output=True, text=True, cwd=CWD, env=env, timeout=900)
                d = json.loads(p.stdout)
            except (json.JSONDecodeError, subprocess.TimeoutExpired) as e:
                d, err = {}, repr(e)[:300]
        reply = d.get("structured_output") if schema else d.get("result")
        if d and not d.get("is_error") and reply is not None:
            u = d.get("usage") or {}
            CACHE[k] = reply
            add_line(path("calls.jsonl"), {"k": k, "what": what, "model": model, "s": round(time.time() - t, 1), "usd": d.get("total_cost_usd"),
                                           "in": sum(u.get(x) or 0 for x in ("input_tokens", "cache_creation_input_tokens", "cache_read_input_tokens")), "out": u.get("output_tokens"), "reply": reply})
            return reply
        err = str(d.get("result") or err or d)[:300]
        add_line(path("errors.jsonl"), {"what": what, "at": time.time(), "err": err})
        if LIMIT.search(err):
            time.sleep(600)
        else:
            tries += 1
            time.sleep(15 * tries)
    raise RuntimeError(f"{what}: {err}")


def each(f, items):
    with cf.ThreadPoolExecutor(JOBS) as ex:
        return list(ex.map(f, items))


def obj(**p):
    return {"type": "object", "properties": p, "required": list(p), "additionalProperties": False}


def arr(x, **k):
    return {"type": "array", "items": x, **k}


def enum(*v):
    return {"type": "string", "enum": list(v)}


STR, INT, BOOL = {"type": "string"}, {"type": "integer"}, {"type": "boolean"}
