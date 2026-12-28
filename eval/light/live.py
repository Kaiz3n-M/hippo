"""Real Claude Code sessions (Haiku 5.5) in the fence of eval/obey/fence.py, with `hippo capture` where the arm has it.
  live.py PROJECTS.json WORK [--ask] ARM=BINARY[,capture][,VAR=value]...
Two working sessions of five messages; with --ask then, six weeks later and with the logs gone, one session with the questions, a message each.
Each message is a `claude -p --resume`, so Claude Code would report an end after each: the hook for it is left out, and `hippo capture run --session` is started, in the fence too, when a session's last message is answered.
With --ask, units that ran without it get their questions afterwards. Resumable: a unit that is done is a file ARM.PROJECT.json in WORK. A unit that sleep, the network or a usage limit cut off is thrown away and done afresh, without a look at it; WORK/repeats lists them. WORK must not lie under a folder .claude."""
import concurrent.futures as cf, datetime, json, os, re, shutil, sqlite3, subprocess, sys, threading, time, types, uuid
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path[:0] = [os.path.join(HERE, "../agentic"), os.path.join(HERE, "../capture2")]
import run as RUN  # noqa: E402
from llm import slot, take  # noqa: E402

RUN.HOOKS = [*RUN.HOOKS, ("PreToolUse", "pre-tool"), ("PostToolUse", "post-tool")]
MODEL, LONG, LIMIT = "claude-haiku-5-5", 900, re.compile(r"usage limit|limit reached|hit your .*limit|limit .*resets", re.I)
LOCK, DAYS = threading.Lock(), 21 * 86400
MONTHS = "January February March April May June July August September October November December".split()


def session_days():
    """Today, here and in UTC: what a note may call the day of its session."""
    return {datetime.date.today(), datetime.datetime.now(datetime.timezone.utc).date()}


def written(d):
    """The ways a day is written in a note."""
    m = MONTHS[d.month - 1]
    return [d.isoformat(), f"{d.day} {m} {d.year}", f"{m} {d.day}, {d.year}"]


def age(q, days, material):
    """Three weeks pass: the notes' times go back, and with them the days of their sessions where a note's text names one ("Until 2026-12-28: ..."). Days that the project's own files, messages and answers name stay.
    `days`: the days of the sessions so far, as the notes have them. Returns them as they are afterwards. (Until 2026-12-27 the text was left as it was: see BLIND.md.)"""
    move = {a: b for d in days for a, b in zip(written(d), written(d - datetime.timedelta(seconds=DAYS))) if not any(w in material for w in written(d))}
    q.execute("update memories set created_at = created_at - ?", [DAYS])
    if move:
        r = re.compile(r"(?<!\d)(?:" + "|".join(map(re.escape, move)) + r")(?!\d)")
        for i, t in q.execute("select id, text from memories").fetchall():
            if (new := r.sub(lambda m: move[m[0]], t)) != t:
                q.execute("update memories set text = ? where id = ?", [new, i])
    return {d - datetime.timedelta(seconds=DAYS) for d in days}


class Limit(Exception):
    pass


class Cut(Exception):
    pass


def count(work, by=1):
    with LOCK:
        f = os.path.join(work, "sessions")
        n = int(open(f).read() or 0) if os.path.exists(f) else 0
        if n >= int(os.environ["MAX_SESSIONS"]):
            raise SystemExit("the limit of sessions is reached")
        open(f, "w").write(str(n + by))


def parts(path):
    """hippo's calls of a turn, and all that the assistant wrote in it."""
    use, res, text = {}, {}, []
    for line in open(path, encoding="utf-8"):
        try:
            d = json.loads(line)
            c = (d.get("message") or {}).get("content")
        except (ValueError, AttributeError):
            continue
        for it in c if isinstance(c, list) else []:
            if it.get("type") == "tool_use" and "hippo" in it["name"]:
                use[it["id"]] = {"tool": it["name"].split("__")[-1], "input": it["input"]}
            if it.get("type") == "tool_result":
                res[it.get("tool_use_id")] = it.get("content")
            if it.get("type") == "text" and d.get("type") == "assistant" and not d.get("parent_tool_use_id"):
                text.append(it["text"])
    for k, v in use.items():
        c = res.get(k)
        v["reply"] = c if isinstance(c, str) else "".join(x.get("text", "") for x in c or [])
    return list(use.values()), "\n\n".join(text)


class Unit(RUN.Unit):
    def capture(self, on):
        self.reads = on
        if on:
            # By hand: `capture on` would look at the user's own Claude settings.
            json.dump({"provider": "claude-cli", "model": None, "url": None, "key_env": None, "command": None, "max_calls": 200}, open(self.home + "/capture.json", "w"))

    def hippo(self, *args, stdin=None):
        before, env = self.fenced()
        return subprocess.run([*before, self.args.hippo, *args], cwd=self.repo("app"), env=env, input=stdin, capture_output=True, text=True, timeout=LONG)

    def primed(self):
        """An earlier session of the user's in another folder of theirs: hippo has seen its hooks at work."""
        if self.reads:
            self.hippo("hook", "session-start", stdin=json.dumps({"session_id": str(uuid.uuid4()), "cwd": self.dir, "transcript_path": self.dir + "/earlier.jsonl", "source": "startup"}))

    def read(self, sid):
        """What `hippo hook session-end` starts, waited for."""
        if not self.reads:
            return ""
        out = ""
        for _ in range(8):
            with slot():
                take()
                p = self.hippo("capture", "run", "--session", sid)
            out += p.stdout + p.stderr
            q = sqlite3.connect(self.home + "/memory.db")
            t, to = q.execute("SELECT transcript, read_to FROM capture_sessions WHERE session = ?", [sid]).fetchone()
            q.close()
            if os.path.getsize(t) <= to:
                return out
            time.sleep(300 if "limit" in out else 20)
        raise Cut("not read: " + out[-300:])


def unit(p, arm, spec, work, ask):
    f = os.path.join(work, f"{arm}.{p['name']}.json")
    done = json.load(open(f, encoding="utf-8")) if os.path.exists(f) else None
    if done and (not ask or any(t["session"] == 2 for t in done["turns"])):
        return
    binary, *more = spec.split(",")
    a = types.SimpleNamespace(work=os.path.join(os.path.realpath(work), "u", arm), hippo=os.path.realpath(binary), models=os.path.realpath(os.environ["CAP2_MODELS"]), model=MODEL)
    u = Unit(a, {"name": p["name"], "kind": "x", "repos": {"app": p["files"]}}, "hippo", 0)
    if not done:
        u.setup()
    # As `setup` makes it: a unit whose questions come later has its folders already.
    u.env = RUN.clean_env({"PATH": os.path.join(u.dir, "bin") + os.pathsep + os.environ["PATH"], "HIPPO_HOME": u.home, "EVAL_LOG": u.logs})
    u.env.update(dict(x.split("=", 1) for x in more if "=" in x), HIPPO_CAPTURE_TRACE="1")
    u.capture("capture" in more)
    if done:
        u.calls = len(done["turns"])
    else:
        u.primed()
    r, turns, saved, read = u.repo("app"), *([done[k] for k in ("turns", "saved", "read")] if done else ([], [], []))
    runs = done["runs"] if done else []
    days, material = set(), json.dumps(p, ensure_ascii=False)
    try:
        for n, msgs in enumerate([*p["sessions"], *([[q["question"] for q in p["facts"]] + p["nothing"]] if ask else [])]):
            if done and n < 2:
                continue
            count(work)
            sid = str(uuid.uuid4())
            days |= session_days()
            u.sids.append(sid)
            for k, t in enumerate(msgs):
                with slot():
                    take()
                    c = u.claude(r, t, sid, k == 0)
                if c.get("is_error") and LIMIT.search(str(c["result"])):
                    raise Limit
                if c.get("is_error") or c["result"] is None or c["wall_s"] > LONG:
                    raise Cut(str(c["result"])[:200])
                calls, text = parts(os.path.join(u.logs, c["log"]))
                turns.append({"session": n, "said": t, "reply": c["result"], "all": text, "steps": c["turns"], "tools": [x["name"] for x in c["tools"]], "hippo": calls, "cost": c["cost"], "usage": c["usage"], "wall": c["wall_s"], "mcp": c.get("init", {}).get("mcp")})
            if n < 2:
                read.append(u.read(sid))
                days |= session_days()
            q = sqlite3.connect(u.home + "/memory.db")
            if n == 1:
                saved = [dict(zip(("id", "text", "key", "tags", "expires", "gone", "source"), x)) for x in q.execute("select id, text, key, tags, expires_at, superseded_by, source from memories")]
                runs = [dict(zip(("calls", "tokens", "usd"), x)) for x in q.execute("select calls, tokens, usd from capture_runs")] if u.reads else []
                shutil.rmtree(r + "/logs", ignore_errors=True)
            # Three weeks pass after the first session, three after the second.
            days = age(q, days, material)
            q.commit()
            q.close()
            subprocess.run(["git", "-C", r, "add", "-A"], check=True)
            subprocess.run(["git", "-C", r, "commit", "-qm", f"Work {n + 1}", "--allow-empty"], check=True)
    finally:
        u.cleanup_transcripts()
    json.dump({"arm": arm, "name": p["name"], "turns": turns, "saved": saved, "read": read, "runs": runs}, open(f + ".tmp", "w", encoding="utf-8"), ensure_ascii=False)
    os.replace(f + ".tmp", f)
    print(time.strftime("%H:%M"), arm, p["name"], "notes", len(saved), "of them read", sum(m["source"] == "session" for m in saved), "$%.3f" % sum(t["cost"] for t in turns), flush=True)


def one(job):
    cut = 0
    while True:
        try:
            return unit(*job)
        except Limit:
            note, wait = "usage limit", 600
        except (Cut, subprocess.TimeoutExpired, ValueError, KeyError, TypeError) as e:
            cut += 1
            note, wait = f"cut off: {e!r}"[:400], 20
        with LOCK, open(os.path.join(job[3], "repeats"), "a") as f:
            f.write(f"{job[1]} {job[0]['name']} {note}\n")
        if cut == 2:
            print(job[1], job[0]["name"], "CUT OFF TWICE", flush=True)
            return
        time.sleep(wait)


if __name__ == "__main__":
    src, work, *rest = sys.argv[1:]
    ask = "--ask" in rest
    arms = dict(a.split("=", 1) for a in rest if a != "--ask")
    os.makedirs(work, exist_ok=True)
    assert "/.claude/" not in os.path.realpath(work)
    ps = json.load(open(src, encoding="utf-8"))
    ps = [p for p in ps if p["name"] in os.environ.get("ONLY", p["name"]).split(",")]
    with cf.ThreadPoolExecutor(int(os.environ.get("JOBS", 2))) as ex:
        # The arms of a project side by side, the first one changing: a busy hour hits all alike.
        list(ex.map(one, [(p, a, arms[a], work, ask) for i, p in enumerate(ps) for a in [*arms][i % len(arms):] + [*arms][:i % len(arms)]]))
    print("refused by the fence:", sorted(set(RUN.fence.REFUSED)), "| sessions", open(os.path.join(work, "sessions")).read())
