"""Real Claude Code sessions (Haiku 5.5) in the fence of eval/obey/fence.py.   live.py PROJECTS.json OUT WORK ARM=binary[,VAR=value]...
Two working sessions of five messages, then, six weeks later and with the logs gone, one session with the questions, a message each. The repository is there all the time.
At a usage limit it waits, then starts the unit afresh; a session refused before its first reply is not counted.
A unit that sleep or the network cut off (an error reply, or a message of more than LONG seconds) is thrown away and repeated once, without a look at it; WORK/repeats lists them. WORK must not lie under a folder .claude: Claude Code would refuse the edits.
RULES: a checkout with eval/agentic/run.py that has the fence (p-rules2, or main from 0.19 on). MAX_SESSIONS stops it."""
import concurrent.futures as cf, json, os, re, shutil, sqlite3, subprocess, sys, threading, time, types, uuid
sys.path.insert(0, os.environ["RULES"] + "/eval/agentic")
import run as RUN  # noqa: E402

src, out, work = sys.argv[1:4]
arms = dict(a.split("=", 1) for a in sys.argv[4:])
LOCK, COUNT = threading.Lock(), os.path.join(work, "sessions")
LIMIT = re.compile(r"usage limit|limit reached|hit your .*limit|limit .*resets", re.I)
MODEL = "claude-haiku-5-5"
os.makedirs(work, exist_ok=True)
assert "/.claude/" not in os.path.realpath(work)


class Limit(Exception):
    pass


def take(by=1):
    with LOCK:
        n = int(open(COUNT).read() or 0) if os.path.exists(COUNT) else 0
        if by > 0 and n >= int(os.environ.get("MAX_SESSIONS", 60)):
            raise RuntimeError("the limit of sessions is reached")
        open(COUNT, "w").write(str(n + by))


def hippo_calls(path):
    use, res = {}, {}
    for line in open(path, encoding="utf-8"):
        try:
            c = (json.loads(line).get("message") or {}).get("content")
        except (ValueError, AttributeError):
            continue
        for it in c if isinstance(c, list) else []:
            if it.get("type") == "tool_use" and "hippo" in it["name"]:
                use[it["id"]] = {"tool": it["name"].split("__")[-1], "input": it["input"]}
            if it.get("type") == "tool_result":
                res[it.get("tool_use_id")] = it.get("content")
    for k, v in use.items():
        c = res.get(k)
        v["reply"] = c if isinstance(c, str) else "".join(x.get("text", "") for x in c or [])
    return list(use.values())


def texts(path):
    """All that the assistant wrote in a turn: after a hook's question its last words are not the answer."""
    out = []
    for line in open(path, encoding="utf-8"):
        try:
            d = json.loads(line)
        except ValueError:
            continue
        if d.get("type") == "assistant" and not d.get("parent_tool_use_id"):
            out += [c["text"] for c in (d.get("message") or {}).get("content") or [] if c.get("type") == "text"]
    return "\n\n".join(out)


def one(job):
    """One unit, repeated once when it was cut off."""
    k = 1
    while k <= 2:
        try:
            row = unit(job)
            bad = [t for t in row["turns"] if t["err"] or t["reply"] is None or t["wall"] > int(os.environ.get("LONG", 900))]
        except Limit:
            with LOCK, open(os.path.join(work, "repeats"), "a") as f:
                f.write(f"{job[1]} {job[0]['name']} usage limit\n")
            time.sleep(600)
            continue
        except (subprocess.TimeoutExpired, ValueError, KeyError, TypeError) as e:
            row, bad = None, [repr(e)[:200]]
        if not bad or k == 2:
            if row is None:
                print(job[1], job[0]["name"], "cut off twice", bad, flush=True)
            return row
        with LOCK, open(os.path.join(work, "repeats"), "a") as f:
            f.write(f"{job[1]} {job[0]['name']}\n")
        f = os.path.join(work, f"{job[1]}.{job[0]['name']}.json")
        if os.path.exists(f):
            os.rename(f, f + ".cut")
        k += 1


def unit(job):
    p, arm = job
    f = os.path.join(work, f"{arm}.{p['name']}.json")
    if os.path.exists(f):
        return json.load(open(f))
    binary, *more = arms[arm].split(",")
    a = types.SimpleNamespace(work=os.path.join(os.path.realpath(work), "u", arm), hippo=binary, models=os.path.realpath(os.environ["S1"] + "/models"), model=MODEL)
    u = RUN.Unit(a, {"name": p["name"], "kind": "x", "repos": {"app": p["files"]}}, "hippo", 0)
    u.setup()
    u.env.update(dict(x.split("=", 1) for x in more))
    r, turns, saved = u.repo("app"), [], []
    try:
        for n, msgs in enumerate([*p["sessions"], [q["question"] for q in p["facts"]] + p["nothing"]]):
            take()
            sid = str(uuid.uuid4())
            u.sids.append(sid)
            for k, t in enumerate(msgs):
                c = u.claude(r, t, sid, k == 0)
                if c.get("is_error") and LIMIT.search(str(c["result"])):
                    if k == 0:
                        take(-1)
                    raise Limit
                turns.append({"session": n, "said": t, "reply": c["result"], "all": texts(os.path.join(u.logs, c["log"])), "steps": c["turns"], "tools": [x["name"] for x in c["tools"]], "hippo": hippo_calls(os.path.join(u.logs, c["log"])),
                              "cost": c["cost"], "usage": c["usage"], "wall": c["wall_s"], "err": c.get("is_error"), "mcp": c.get("init", {}).get("mcp")})
            q = sqlite3.connect(u.home + "/memory.db")
            if n == 1:
                saved = [dict(zip(("id", "text", "key", "tags", "expires", "gone"), x)) for x in q.execute("select id, text, key, tags, expires_at, superseded_by from memories")]
                shutil.rmtree(r + "/logs", ignore_errors=True)
            # Three weeks pass after the first session, three after the second.
            q.execute("update memories set created_at = created_at - 1814400")
            q.commit()
            q.close()
            subprocess.run(["git", "-C", r, "add", "-A"], check=True)
            subprocess.run(["git", "-C", r, "commit", "-qm", f"Work {n + 1}", "--allow-empty"], check=True)
    finally:
        u.cleanup_transcripts()
    row = {"arm": arm, "name": p["name"], "turns": turns, "saved": saved, "refused": list(RUN.fence.REFUSED)}
    json.dump(row, open(f, "w", encoding="utf-8"), ensure_ascii=False)
    print(arm, p["name"], "saved", len(saved), "$%.3f" % sum(t["cost"] for t in turns), "errors", sum(bool(t["err"]) for t in turns), flush=True)
    return row


if __name__ == "__main__":
    ps = json.load(open(src, encoding="utf-8"))
    with cf.ThreadPoolExecutor(int(os.environ.get("JOBS", 4))) as ex:
        rows = [r for r in ex.map(one, [(p, a) for p in ps for a in arms]) if r]
    json.dump(rows, open(out, "w", encoding="utf-8"), ensure_ascii=False, indent=0)
