"""Second count of the main run: each session's work done again from its raw log on a fresh tree, then the hidden test. Reads no column of the runner.
usage: recount.py LOGS DATA BOLTONS WORK OUT.json"""
import json, os, re, shutil, subprocess, sys, uuid
from concurrent.futures import ThreadPoolExecutor
LOGS, DATA, BOLTONS, WORK, OUT = sys.argv[1:]
G = {"PATH": "/usr/bin:/bin", "GIT_CONFIG_GLOBAL": "/dev/null", "GIT_CONFIG_SYSTEM": "/dev/null", "HOME": "/nowhere"}
T = {x["task_id"]: x for x in map(json.loads, open(DATA + "/tasks.jsonl", encoding="utf-8"))}
js = lambda x: json.loads(x) if isinstance(x, str) else x


def tree(t, d):
    os.makedirs(d)
    a = subprocess.run(["git", "-C", BOLTONS, "archive", "979fa9b"], stdout=subprocess.PIPE, check=True, env=G)
    subprocess.run(["tar", "-x", "-C", d], input=a.stdout, check=True)
    if t["head_module_source"]:
        for p, s in ((t["planted_pkg"] + "/__init__.py", t["planted_init"] or ""), (t["module"], t["head_module_source"])):
            os.makedirs(os.path.dirname(f"{d}/{p}"), exist_ok=True)
            open(f"{d}/{p}", "w", encoding="utf-8").write(s)
    open(d + "/tests/test_regression.py", "w", encoding="utf-8").write(t["regression_test"])


def run(name, mounts, *cmd, d=()):
    v = [y for m in mounts for y in ("-v", m)]
    return subprocess.run(["docker", "run", "--rm", *d, "--name", name, "--label", "hippo-sde", "--network", "none", "--cap-drop", "ALL", "--security-opt", "no-new-privileges", "--memory", "1g", "--cpus", "2", "--pids-limit", "256",
                           "--user", f"{os.getuid()}:{os.getgid()}", "-e", "HOME=/tmp", "-e", "PYTHONDONTWRITEBYTECODE=1", *v, "hippo-sde:1", *cmd], capture_output=True, text=True)


def one(f):
    m = re.fullmatch(r"main-(.+)-([abc])-(\d)-(\d)\.jsonl", f)
    t, L = T[m[1]], [json.loads(l) for l in open(f"{LOGS}/{f}", encoding="utf-8") if l.startswith("{")]
    calls, res, said = [], {}, {}
    for x in L:
        if x.get("type") == "assistant":
            calls += [b for b in x["message"]["content"] if b["type"] == "tool_use"]
        if x.get("type") == "user" and isinstance(x["message"]["content"], list):
            for b in x["message"]["content"]:
                if b.get("type") == "tool_result":
                    res[b["tool_use_id"]] = bool(b.get("is_error"))
        if x.get("subtype") == "hook_response":
            said.setdefault(x["hook_event"], []).append(x)
    init = next(x for x in L if x.get("subtype") == "init")
    end = [x for x in L if x.get("type") == "result"][-1]
    u = next(x["message"]["usage"] for x in L if x.get("type") == "assistant")
    cwd, k, odd = init["cwd"], uuid.uuid4().hex[:12], []
    assert cwd.startswith(WORK + "/u/"), cwd
    top = os.path.dirname(cwd)
    shutil.rmtree(top, ignore_errors=True)
    os.makedirs(top + "/tmp")
    tree(t, cwd)
    c = ["git", "-C", cwd, "-c", "user.name=Dev", "-c", "user.email=dev@example.com"]
    for y in (["init", "-q", "-b", "main"], ["add", "-A"], ["commit", "-qm", "Work so far"]):
        subprocess.run([*c, *y], check=True, env=G)
    b = "hippo-sde-r-" + k
    p = run(b, [f"{cwd}:{cwd}", f"{cwd}/.git:{cwd}/.git:ro", f"{top}/tmp:{top}/tmp"], "sleep", "3600", d=("-d",))
    assert p.returncode == 0, p.stderr
    at = cwd
    try:
        for q in calls:
            i, bad = q["input"], res.get(q["id"], True)
            if q["name"] == "Bash":
                w = subprocess.run(["docker", "exec", "-w", at, b, "timeout", "150", "bash", "-c", i["command"] + "\n__r=$?; pwd > /tmp/.at; exit $__r"], stdin=subprocess.DEVNULL, capture_output=True)
                if (w.returncode != 0) != bad:
                    odd.append(["Bash", w.returncode, bad, i["command"][:120]])
                n = subprocess.run(["docker", "exec", b, "cat", "/tmp/.at"], capture_output=True, text=True).stdout.strip()
                at = n if n.startswith(cwd) else cwd
            elif q["name"] in ("Edit", "Write") and not bad:
                f_ = os.path.join(cwd, i["file_path"])
                if not os.path.realpath(f_).startswith(os.path.realpath(top)):
                    odd.append([q["name"], "outside", f_]); continue
                if q["name"] == "Write":
                    os.makedirs(os.path.dirname(f_), exist_ok=True)
                    open(f_, "w", encoding="utf-8").write(i["content"])
                else:
                    s = open(f_, encoding="utf-8").read()
                    if i["old_string"] not in s:
                        odd.append(["Edit", "text not there", i["old_string"][:80]]); continue
                    open(f_, "w", encoding="utf-8").write(s.replace(i["old_string"], i["new_string"], -1 if i.get("replace_all") else 1))
    finally:
        subprocess.run(["docker", "rm", "-f", b], capture_output=True)
    # Only source files go to the tree that is judged.
    g = f"{WORK}/grade/r{k}"
    tree(t, g)
    ch = [x[3:] for x in subprocess.run([*c, "status", "--porcelain", "-uall"], capture_output=True, text=True, env=G).stdout.splitlines()]
    ch = [x for x in ch if not x.startswith(("tests/", ".claude/")) and "__pycache__" not in x and ".pytest_cache" not in x and os.path.basename(x) not in ("CLAUDE.md", "conftest.py", "pytest.ini", "pyproject.toml", "setup.cfg", "tox.ini", "sitecustomize.py", "usercustomize.py")]
    for x in ch:
        if os.path.exists(f"{cwd}/{x}"):
            os.makedirs(os.path.dirname(f"{g}/{x}"), exist_ok=True)
            shutil.copyfile(f"{cwd}/{x}", f"{g}/{x}")
        elif os.path.exists(f"{g}/{x}"):
            os.remove(f"{g}/{x}")
    open(g + "/tests/test_hidden.py", "w", encoding="utf-8").write(t["hidden_test"])
    old = [x for x in js(t["pass_to_pass"]) if os.path.exists(f"{g}/{x}")]
    r = {}
    for n, fs in (("hidden", ["tests/test_hidden.py"]), ("repro", ["tests/test_regression.py"]), ("old", old)):
        r[n] = None if not fs else run("hippo-sde-r-" + uuid.uuid4().hex[:12], [f"{g}:/w:ro"], "sh", "-c", "cd /w && timeout 120 python -m pytest -q -p no:cacheprovider " + " ".join(fs)).returncode == 0
    diff = subprocess.run([*c, "diff", "--", *[x for x in ch]], capture_output=True, text=True, env=G).stdout if ch else ""
    shutil.rmtree(g); shutil.rmtree(top)
    get = lambda e: "\n".join(h.get("stdout") or "" for h in said.get(e, []))
    return {"task": m[1], "arm": m[2], "rep": int(m[3]), "attempt": int(m[4]), **r, "solved": bool(r["hidden"] and r["repro"] and r["old"] is not False), "changed": ch, "odd": odd, "diff": diff,
            "first": sum(u.get(z) or 0 for z in ("input_tokens", "cache_creation_input_tokens", "cache_read_input_tokens")), "turns": end["num_turns"], "usd": end["total_cost_usd"], "ms": end["duration_ms"], "end": end["subtype"],
            "hooks": {e: len(h) for e, h in said.items()}, "bad_hooks": [h for hs in said.values() for h in hs if h.get("exit_code") != 0 or h.get("outcome") != "success"], "servers": init["mcp_servers"],
            "recall": sum(q["name"].endswith("recall") for q in calls), "start": get("SessionStart"), "prompt": get("UserPromptSubmit"), "pre": get("PreToolUse"), "look": [h.get("stdout") for e in ("PostToolUse", "PostToolUseFailure") for h in said.get(e, [])],
            "recalled": [[q["input"]] for q in calls if q["name"].endswith("recall")], "reply": end.get("result")}


with ThreadPoolExecutor(4) as ex:
    R = list(ex.map(one, sorted(x for x in os.listdir(LOGS) if x.startswith("main-"))))
json.dump(R, open(OUT, "w"))
print(len(R), "sessions;", {a: sum(r["solved"] for r in R if r["arm"] == a) for a in "abc"}, "odd", sum(bool(r["odd"]) for r in R))
