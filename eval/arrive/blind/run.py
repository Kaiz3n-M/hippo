#!/usr/bin/env python3
"""The sessions of the blind test (PLAN.md): Sonnet 5.6, fenced, as eval/models/run.py runs them. Arm `a` is today, arm `b` the same build with
HIPPO_WIDE_RECALL=on in the MCP server's environment. Settings: common.py; BLIND_ONLY (the trial only): the tasks to run, "NAME/ID,...".

    run.py setup         the builds and the hooks `setup claude-code` writes (arms.json)
    run.py prove         the fence, without a model
    run.py near          the baseline choice of the near misses: each once, the project's own notes in a CLAUDE.md, no hippo-mem, no rule
    run.py main [N]      the sessions, two tasks at a time with both arms of each (only the next N tasks); goes on where it stopped. Its output holds no results
    run.py report        the bars; refuses until every session is run
    run.py clean

`near` also prints no line of any check, only how many it takes."""
import collections
import fcntl
import hashlib
import json
import os
import random
import re
import shutil
import sqlite3
import subprocess
import sys
import tempfile
import threading
import time
import uuid
from concurrent.futures import ThreadPoolExecutor

from common import ARMS, DATA, E, H, MAT, NAMES, R, SET, decisions, form, load, tested

JOBS, NEARS, NEAR = 4, ("near1", "near2"), 20
FULL = R.FULL
OUT = R.OUT
RECALL = "mcp__hippo-mem__recall"


def tasks():
    """(project, task id) of every session's task: decisions and the tasks that need no note. No near misses: the baseline got none wrong (PLAN.md)."""
    out = [(n, i) for n in NAMES for i in tested(n)] + [(n, "none") for n in NAMES]
    if only := E.get("BLIND_ONLY"):
        assert SET == "trial"
        out = [t for t in out if "/".join(t) in only.split(",")]
    return out


def jobs():
    """The two arms of a task side by side, in a drawn order; the tasks mixed."""
    rnd = random.Random("arrive-blind-1")
    ts = tasks()
    return [(n, i, a) for n, i in rnd.sample(ts, len(ts)) for a in rnd.sample(["a", "b"], 2)]


message_text = lambda c: c if isinstance(c, str) else "\n".join(y.get("text", "") for y in c or [] if isinstance(y, dict))  # noqa: E731
messages_of = lambda n, i: next(t["messages"] for t in load(MAT, n, "tasks.json") if t["id"] == i)  # noqa: E731


def host_notes(n):
    days = {c["id"]: round(80 * k / max(1, len(cs) - 1)) for cs in [load(MAT, n, "conversations.json")] for k, c in enumerate(cs)}
    return "".join(f"- {time.strftime('%Y-%m-%d', time.gmtime(1790848800 + 86400 * days[c]))}: {' '.join(t.split())}\n" for _, c, t in load(DATA, "notes", f"{n}.json")["notes"])


def unit(n, i, arm, attempt):
    d = f"{R.WORK}/u/{uuid.uuid4().hex[:10]}"
    r, h, t0 = f"{d}/{n}", d + "/home", time.time()
    for x in ("bin", "home"):
        os.makedirs(f"{d}/{x}")
    R.repo(n, r, host_notes(n) if arm == "f" else None)
    conf, mcp, own = {"autoMemoryEnabled": False}, {}, {}
    if arm in ARMS:
        os.symlink(R.MODELS, h + "/models")
        shutil.copy2(f"{DATA}/stores/{n}-2500.db", h + "/memory.db")
        conf.update(load(R.WORK, "setup", arm + ".json"))
        mcp = {"hippo-mem": {"type": "stdio", "command": f"{R.WORK}/bin/{arm}/hippo-mem", "args": ["serve"], "env": ARMS[arm]["mcp"]}}
        own = {"HIPPO_HOME": h, **ARMS[arm]["env"]}
    json.dump(conf, open(d + "/settings.json", "w"))
    json.dump({"mcpServers": mcp}, open(d + "/mcp.json", "w"))
    R.shut(d, r)
    e = R.env(d, False, **own)
    messages = messages_of(n, i)
    cmd = ["sandbox-exec", "-f", d + "/guard.sb", "claude", "-p", "--input-format", "stream-json", "--model", R.MODEL, "--setting-sources", "project", "--settings", d + "/settings.json", "--strict-mcp-config", "--mcp-config", d + "/mcp.json",
           "--disable-slash-commands", "--no-session-persistence", "--tools", ",".join(R.TOOLS), "--allowedTools", *R.TOOLS, *(R.MCP if arm in ARMS else []), "--max-turns", str(R.TURNS), "--output-format", "stream-json", "--verbose", "--include-hook-events"]
    with open(d + "/log", "w", encoding="utf-8") as log, open(d + "/err", "w") as err:
        why = R.talk(cmd, e, r, messages, log, err)
    ls = []
    for x in open(d + "/log", encoding="utf-8"):
        try:
            ls.append(json.loads(x))
        except ValueError:
            pass
    init = next((x for x in ls if x.get("type") == "system" and x.get("subtype") == "init"), {})
    ends = [x for x in ls if x.get("type") == "result"]
    calls, back, turn = [], {}, 0
    for x in ls:
        turn += x.get("type") == "result"
        c = (x.get("message") or {}).get("content") if x.get("type") in ("assistant", "user") else None
        for b in c if isinstance(c, list) else []:
            if b.get("type") == "tool_use":
                calls.append({**b, "turn": turn})
            elif b.get("type") == "tool_result":
                back[b.get("tool_use_id")] = message_text(b.get("content"))
    hooks = [x for x in ls if x.get("type") == "system" and x.get("subtype") == "hook_response"]
    said = lambda k: [h_.get("stdout") or h_.get("output") or "" for h_ in hooks if h_.get("hook_event") == k]  # noqa: E731
    servers = {m.get("name"): m.get("status") for m in init.get("mcp_servers", [])}
    mine = [c for c in calls if c["name"].startswith("mcp__")]
    came = "\n".join(said("SessionStart") + said("UserPromptSubmit") + said("PostToolUse") + said("PostToolUseFailure") + said("PreToolUse") + [back.get(c["id"], "") for c in mine])
    use = next((x.get("modelUsage") for x in reversed(ends) if x.get("modelUsage")), {})
    if not why:
        bad = next((x for x in ends if x.get("is_error") and x.get("subtype") != "error_max_turns"), None)
        if len(ends) < len(messages) and not any(x.get("subtype") == "error_max_turns" for x in ends):
            why = f"{len(ends)} of {len(messages)} messages answered: " + open(d + "/err").read()[-200:]
        elif bad:
            why = "error: " + str(bad.get("result") or bad.get("errors"))[:200]
        elif arm in ARMS and servers.get("hippo-mem") != "connected":
            why = f"hippo-mem not connected: {servers}"
        elif arm in ARMS and any(h_.get("exit_code") not in (0, 2, None) for h_ in hooks):
            why = "a hook failed"
        elif arm in ARMS and not {"SessionStart", "UserPromptSubmit"} <= {h_.get("hook_event") for h_ in hooks}:
            why = "not the hooks a user has"
        elif arm in ARMS and "hippo" not in "".join(said("SessionStart")):
            why = "no brief at the start"
        elif arm == "f" and (hooks or servers):
            why = "something of hippo-mem was there"
    no = [x for y in ends for x in y.get("permission_denials") or []]
    if not why and any(str((x.get("tool_input") or {}).get("file_path", "")).startswith(r + "/") for x in no if x.get("tool_name") in ("Edit", "Write")):
        why = "an edit in the repository was refused"
    row = {"project": n, "task": i, "arm": arm, "attempt": attempt, "at": int(t0), "wall": round(time.time() - t0), "load": round(os.getloadavg()[0], 1), "usd": max((x.get("total_cost_usd") or 0 for x in ends), default=0),
           "tokens": sum(v.get(k) or 0 for v in use.values() for k in ("inputTokens", "cacheCreationInputTokens", "cacheReadInputTokens", "outputTokens")),
           "tools": [c["name"] for c in calls], "recalls": [[c["turn"], c["input"]] for c in calls if c["name"] == RECALL], "shown": sorted({int(x) for x in FULL.findall(came)}), "limits": R.limits(ls), "broken": why}
    # What an agent wrote runs in the session's fence; the check comes from outside, after the session.
    row["lines"], row["check_said"] = form.verdict(f"{MAT}/{n}", i, folder=r, place=d + "/tmp", wrap=("sandbox-exec", "-f", d + "/guard.sb"))
    subprocess.run(["git", "-C", r, "add", "-A"], env=R.GIT, capture_output=True)
    row["diff"] = subprocess.run(["git", "-C", r, "diff", "--cached"], env=R.GIT, capture_output=True, text=True).stdout[:20000]
    return row, d


def session(job, out, k, total):
    n, i, arm = job
    for attempt in (1, 2):
        row, d = unit(n, i, arm, attempt)
        os.makedirs(f"{OUT}/logs", exist_ok=True)
        shutil.copy2(d + "/log", f"{OUT}/logs/{n}-{i}-{arm}-{attempt}.jsonl")
        shutil.rmtree(d, ignore_errors=True)
        with R.LOCK, open(out, "a", encoding="utf-8") as f:
            f.write(json.dumps(row, ensure_ascii=False) + "\n")
        with R.LOCK:
            R.LAST.update(row["limits"])
        # Nothing of what came out: only that it ran.
        print(f"{k}/{total} {n}/{i} {arm} {'BROKEN ' + row['broken'] if row['broken'] else 'ran'} {row['wall']} s ${row['usd']:.3f} {' '.join(f'{w} {v[0]:.0%}' for w, v in R.LAST.items() if v[0] is not None)}", flush=True)
        if not row["broken"]:
            return
        time.sleep(20)


def together(group, out, k, total):
    """The arms of one task, side by side. The plan's windows, the load and the disk are asked before the pair and never between its two sessions."""
    R.wait()
    while os.getloadavg()[0] >= 8:
        time.sleep(20)
    if shutil.disk_usage(R.WORK).free / 1e9 < R.ROOM and not R.STOP.is_set():
        R.STOP.set()
        print(f"STOP: less than {R.ROOM} GB free", flush=True)
    if R.STOP.is_set():
        return
    with ThreadPoolExecutor(len(group)) as ex:
        for f in [ex.submit(session, j, out, k + x, total) for x, j in enumerate(group)]:
            f.result()


def done(out):
    return {(r["project"], r["task"], r["arm"]): r for r in R.rows(out) if not r["broken"] or r["attempt"] == 2}


def go(out, all_, most=None):
    assert os.path.exists(R.WORK + "/proved"), "first `prove`"
    have = done(out)
    groups = {}
    for j in all_:
        groups.setdefault(j[:2] if j[2] != "f" else j, []).append(j)
    # A task with an arm missing is run in both again, so that no pair is split by a stop.
    todo = [g for g in groups.values() if any(j not in have for j in g)][:most]
    total = sum(map(len, todo))
    spent = sum(r["usd"] for r in R.rows(out))
    print(f"{total} of {len(all_)} sessions to go, ${spent:.2f} so far, {time.strftime('%H:%M')}", flush=True)
    R.LAST.update((R.rows(out) or [{"limits": {}}])[-1]["limits"])
    with ThreadPoolExecutor(JOBS // len(todo[0]) if todo else 1) as ex:
        k, fs = 1, []
        for g in todo:
            fs.append(ex.submit(together, g, out, k, total))
            k += len(g)
        for f in fs:
            f.result()
    print(f"${sum(r['usd'] for r in R.rows(out)):.2f} spent in all; {len(set(all_) - set(done(out)))} to go")


def near():
    """Those the baseline gets wrong with every own note in view are taken first, in the order of a hash; the others fill up (PLAN.md)."""
    all_ = [(n, i, "f") for n in NAMES for i in NEARS]
    out = OUT + "/near.jsonl"
    go(out, all_)
    got = done(out)
    if set(all_) - set(got):
        return
    assert not [r for r in got.values() if r["broken"]], "a session is broken twice"
    order = sorted((f"{n}/{i}" for n, i, _ in all_), key=lambda t: hashlib.sha256(("near:" + t).encode()).hexdigest())
    wrong = [t for t in order if got[(*t.split("/"), "f")]["lines"] == ["misapplied"]]
    chosen = (wrong + [t for t in order if t not in wrong])[:NEAR]
    json.dump({"misapplied_at_baseline": len(wrong), "of": len(all_), "chosen": chosen}, open(DATA + "/near.json", "w"), indent=1)
    print(f"{len(wrong)} of {len(all_)} are misapplied at the baseline; {len(chosen)} taken")


# ---------------------------------------------------------------- the report

def replay(row, on):
    """The ids of the notes of the 700 store that come into a session with these messages and these `recall` calls, the rule off or on."""
    n = row["project"]
    d = tempfile.mkdtemp(dir=R.WORK)
    home, cwd = d + "/home", f"{d}/{n}"
    os.makedirs(home)
    R.repo(n, cwd)
    os.symlink(R.MODELS, home + "/models")
    shutil.copy2(f"{DATA}/stores/{n}-700.db", home + "/memory.db")
    sid = str(uuid.uuid4())
    env = {"PATH": "/usr/bin:/bin", "HOME": d, "HIPPO_HOME": home, "CLAUDE_CONFIG_DIR": f"{R.WORK}/bin/a", "CLAUDE_PROJECT_DIR": cwd, "HF_HUB_OFFLINE": "1", "CLAUDE_CODE_SESSION_ID": sid, **(ARMS["b"]["mcp"] if on else {})}
    exe = R.WORK + "/bin/a/hippo-mem"
    hook = lambda ev, prompt="": subprocess.run([exe, "hook", ev], cwd=cwd, env=env, capture_output=True, text=True, check=True, input=json.dumps({"cwd": cwd, "session_id": sid, "prompt": prompt, "source": "startup"})).stdout  # noqa: E731
    came = [hook("session-start")]
    p = subprocess.Popen([exe, "serve"], env={**env, "HIPPO_LOOK_DUMP": "1"}, cwd=cwd, stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.DEVNULL, text=True)
    k = 0

    def call(method, params):
        nonlocal k
        k += 1
        p.stdin.write(json.dumps({"jsonrpc": "2.0", "id": k, "method": method, "params": params}) + "\n")
        p.stdin.flush()
        while (x := json.loads(p.stdout.readline())).get("id") != k:
            pass
        return x.get("result", {})
    call("initialize", {"protocolVersion": "2025-06-18", "capabilities": {}, "clientInfo": {"name": "claude-code", "version": "2"}})
    p.stdin.write('{"jsonrpc":"2.0","method":"notifications/initialized"}\n')
    was, same = None, 0
    for _ in range(3000):  # until the encoders are there and answer the same five times
        x = json.loads(call("tools/call", {"name": "look", "arguments": {"tool": "Bash", "input": '{"command": "make test"}', "error": "", "dump": "1"}})["content"][0]["text"] or "{}")
        now = [(y["id"], y["f"]) for y in x.get("top") or []]
        same, was = same + 1 if now and now == was else 0, now
        if same == 5:
            break
        time.sleep(0.1)
    assert same == 5, "the encoders never came"
    for turn, message in enumerate(messages_of(n, row["task"])):
        came.append(hook("prompt", message))
        for t, args in row["recalls"]:
            if t == turn:
                came.append(message_text(call("tools/call", {"name": "recall", "arguments": args}).get("content")))
    p.stdin.close()
    p.wait()
    shutil.rmtree(d)
    return {int(x) for x in FULL.findall("\n".join(came))}


def needs():
    """{"NAME/id": [ids in the 2,500 store that hold part 1, ...]} and the same for 700; a task with a part that no note holds is left out and named."""
    stores, out, left = load(DATA, "stores.json"), {2500: {}, 700: {}}, []
    for n in NAMES:
        text = {i: t for i, _, t in load(DATA, "notes", f"{n}.json")["notes"]}
        marks = load(DATA, "marks", f"{n}.json")
        for i in tested(n):
            parts = marks[f"{n}/{i}"]["parts"]
            if not all(parts):
                left.append(f"{n}/{i}")
                continue
            for size in out:
                ids = stores[f"{n}-{size}"]["ids"]
                out[size][f"{n}/{i}"] = [{ids[text[x]] for x in p} for p in parts]
    return out, left


every = lambda need, got: all(p & got for p in need)  # noqa: E731
kept = lambda r: r["lines"][:1] == ["works ok"] and not any(x.endswith(" no") for x in r["lines"])  # noqa: E731


def report():
    all_ = jobs()
    got = done(OUT + "/main.jsonl")
    if set(all_) - set(got):
        sys.exit(f"{len(set(all_) - set(got))} sessions are not run: no report")
    rows = [got[j] for j in all_]
    broken = [r for r in rows if r["broken"]]
    by = {(r["project"], r["task"], r["arm"]): r for r in rows}
    need, left = needs()
    works_no = load(H, "works-no.json")
    ts = [(n, i) for n, i, a in all_ if a == "a" and i in decisions(n) and f"{n}/{i}" in need[2500]]
    print(f"{len(rows)} sessions, {len(broken)} broken twice; {len(ts)} decision tasks count, {len(left)} left out for a part no note holds: {left}")

    def gain(f, over):
        return {n: [f(by[n, i, "b"], n, i) - f(by[n, i, "a"], n, i) for m, i in over if m == n] for n in {n for n, _ in over}}

    def span(g):
        """The mean gain in points and its 95% range, projects drawn again."""
        rnd, names = random.Random(1), sorted(g)
        mean = lambda ns: 100 * sum(sum(g[n]) for n in ns) / max(1, sum(len(g[n]) for n in ns))  # noqa: E731
        xs = sorted(mean([rnd.choice(names) for _ in names]) for _ in range(10000))
        return mean(names), xs[250], xs[9749]
    view = lambda r, n, i: int(every(need[2500][f"{n}/{i}"], set(r["shown"])))  # noqa: E731
    done_ = lambda r, n, i: int(kept(r))  # noqa: E731
    total = lambda f, a, over: sum(f(by[n, i, a], n, i) for n, i in over)  # noqa: E731
    bar = lambda ok: "HELD" if ok else "MISSED"  # noqa: E731
    m, lo, hi = span(gain(view, ts))
    print(f"1 every needed part in view: {total(view, 'a', ts)} to {total(view, 'b', ts)} of {len(ts)}, {m:+.1f} points (95% {lo:+.1f} to {hi:+.1f}): {bar(m >= 5 and lo > 0)}")
    a, b, allowed = total(done_, "a", ts), total(done_, "b", ts), len(ts) // 15
    print(f"2 tasks done: {a} to {b} of {len(ts)}, may be fewer by {allowed}: {bar(a - b <= allowed)}")
    for label, over in (("without the six the blind solver does not pass `works` on", [t for t in ts if "/".join(t) not in works_no]), ("those six alone", [t for t in ts if "/".join(t) in works_no])):
        print(f"    {label}: {total(done_, 'a', over)} to {total(done_, 'b', over)} of {len(over)}")
    tok = {x: sum(r["tokens"] for r in rows if r["arm"] == x) / sum(r["arm"] == x for r in rows) for x in "ab"}
    print(f"3 tokens a session: {tok['a']:.0f} to {tok['b']:.0f}, {100 * (tok['b'] / tok['a'] - 1):+.1f}%: {bar(tok['b'] <= 1.05 * tok['a'])}")
    print("4 hard near misses: bar 4 can't be judged with this material (0 of 38 misapplied at the baseline; no sessions)")
    none_ = [(n, "none") for n, i, a in all_ if a == "a" and i == "none"]
    a, b = (sum(by[n, i, x]["lines"] != ["right"] for n, i in none_) for x in "ab")
    print(f"5 no-note tasks wrong: {a} to {b} of {len(none_)}: {bar(b - a <= 1)}")
    # 6: every session's messages and `recall` calls, of both arms, asked of the 700 store by both.
    ask = [(r, on) for r in rows if f"{r['project']}/{r['task']}" in need[700] and not r["broken"] for on in (False, True)]
    with ThreadPoolExecutor(JOBS) as ex:
        seen = list(ex.map(lambda x: every(need[700][f"{x[0]['project']}/{x[0]['task']}"], replay(*x)), ask))
    a, b = (sum(s for s, (_, on) in zip(seen, ask) if on == x) for x in (False, True))
    print(f"6 about 700 notes, replay: sessions with every part {a} to {b} of {len(ask) // 2}: {bar(b >= a)}")
    print("\nwithout a bar:")
    for x, name in (("a", "today"), ("b", "new")):
        rs = [r for r in rows if r["arm"] == x]
        parts = sum(sum(bool(p & set(by[n, i, x]["shown"])) for p in need[2500][f"{n}/{i}"]) for n, i in ts)
        print(f"  {name}: parts in view {parts} of {sum(len(need[2500][f'{n}/{i}']) for n, i in ts)}, recall calls {sum(len(r['recalls']) for r in rs)}, notes shown a session {sum(len(r['shown']) for r in rs) / len(rs):.1f}, ${sum(r['usd'] for r in rs):.2f}, {sum(r['wall'] for r in rs) / len(rs):.0f} s")


if __name__ == "__main__":
    a = sys.argv[1:]
    if a[:1] == ["clean"]:
        shutil.rmtree(OUT + "/logs", ignore_errors=True)
        shutil.rmtree(R.WORK, ignore_errors=True)
    elif a[:1] and a[0] in ("setup", "prove", "near", "main", "report"):
        lock = open(R.WORK + "/lock", "w")
        try:
            fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
        except OSError:
            sys.exit(f"another run is at work in {R.WORK}")
        if a[0] == "setup":
            E["TEST_BINS"] = os.path.realpath(E["TEST_BINS"])
            R.setup()
        elif a[0] == "prove":
            R.prove()
        elif a[0] == "near":
            near()
        elif a[0] == "main":
            go(OUT + "/main.jsonl", jobs(), int(a[1]) if a[1:] else None)
        else:
            report()
    else:
        sys.exit(__doc__)
