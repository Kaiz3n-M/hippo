"""Asks again, in the fence and with real Claude Code (Haiku 5.5), what somebody may ask about a value that `hippo capture` replaced: one question, one new session, one copy of the store.
  replay.py light LIVE MATERIAL.json WORK HIPPO MODELS REPEATS      the used-up sessions of eval/light/BLIND.md
  replay.py capture2 CAPTURE2_WORK WORK HIPPO MODELS                the used-up stores of eval/capture2
Only the text of the notes that replaced something differs between the two wordings: "Until 2026-12-28: X." and "Before that: X."
Clocks (light): `test` = as in the blind test, notes three weeks old and the date in their text tomorrow's; `evening` = both tomorrow's, as in the evening west of Greenwich; `day` = both today's; `later` = both three weeks ago.
One session at a time. Resumable: WORK/rows.jsonl. A session cut off by the network or a usage limit is made again, by a rule that does not look at it."""
import datetime, json, os, re, shutil, sqlite3, sys, time, types, uuid
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path[:0] = [os.path.join(HERE, "../agentic")]
import run as RUN  # noqa: E402

RUN.HOOKS = [*RUN.HOOKS, ("PreToolUse", "pre-tool"), ("PostToolUse", "post-tool")]
TAIL, DAY, MOST = re.compile(r" Until \d{4}-\d\d-\d\d: "), 86400, int(os.environ.get("MOST", 260))


def rows(work):
    f = os.path.join(work, "rows.jsonl")
    return [json.loads(x) for x in open(f, encoding="utf-8")] if os.path.exists(f) else []


def ask(work, hippo, models, key, name, home, app, question, change):
    """One question in a session of its own, with a copy of `home` that `change` has altered."""
    n = int(open(work + "/calls").read()) if os.path.exists(work + "/calls") else 0
    if n >= MOST:
        raise SystemExit("the limit of calls is reached")
    open(work + "/calls", "w").write(str(n + 1))
    a = types.SimpleNamespace(work=os.path.realpath(work) + "/u", hippo=os.path.realpath(hippo), models=os.path.realpath(models), model="claude-haiku-5-5")
    u = RUN.Unit(a, {"name": "x", "repos": {name: {"README.md": "# " + name + "\n"}}}, "hippo", 0)
    u.setup()
    r = u.repo(name)
    if app:
        shutil.rmtree(r)
        shutil.copytree(app, r)
    q, to = sqlite3.connect(f"file:{home}/memory.db?mode=ro", uri=True), sqlite3.connect(u.home + "/memory.db")
    q.backup(to)
    q.close()
    # The store is told that its project lies here now, as if the folder had been moved.
    if to.execute("SELECT 1 FROM sqlite_master WHERE name = 'project_dirs'").fetchone():
        to.execute("DELETE FROM project_dirs WHERE namespace <> ?", [name])
        to.execute("UPDATE project_dirs SET root = ?, git = ?", [r, r + "/.git"])
    change(to)
    to.commit()
    to.close()
    json.dump({"provider": "claude-cli", "model": None, "url": None, "key_env": None, "command": None, "max_calls": 0}, open(u.home + "/capture.json", "w"))
    sid = str(uuid.uuid4())
    u.sids.append(sid)
    try:
        c = u.claude(r, question, sid, True)
        text, seen = [], []
        for line in open(os.path.join(u.logs, c["log"]), encoding="utf-8"):
            try:
                d = json.loads(line)
            except ValueError:
                continue
            if "hook" in str(d.get("subtype")):
                seen.append(str(d.get("output") or ""))
            for it in (d.get("message") or {}).get("content") or [] if isinstance(d.get("message"), dict) else []:
                if isinstance(it, dict) and it.get("type") == "text" and d["type"] == "assistant":
                    text.append(it["text"])
                if isinstance(it, dict) and it.get("type") == "tool_result":
                    seen.append(json.dumps(it.get("content"), ensure_ascii=False))
    finally:
        u.cleanup_transcripts()
    if "is another repository" in "".join(seen):
        raise SystemExit("the store does not know its project")
    if c.get("is_error") or c["result"] is None or c["wall_s"] > 600:
        print("cut off", key, str(c["result"])[:200], flush=True)
        time.sleep(600 if RUN.re.search("limit", str(c["result"])) else 20)
        return False
    with open(work + "/rows.jsonl", "a", encoding="utf-8") as f:
        f.write(json.dumps({"key": key, "question": question, "answer": "\n\n".join(text), "tools": [t["name"] for t in c["tools"]], "seen": "\n".join(seen), "cost": c["cost"], "at": time.strftime("%F %T")}, ensure_ascii=False) + "\n")
    return True


def light(live, material, work, hippo, models, repeats):
    today = datetime.date.today()
    P, jobs = {p["name"]: p for p in json.load(open(material, encoding="utf-8"))}, []
    for arm in ("files", "on"):
        for n, p in P.items():
            d = json.load(open(f"{live}/{arm}.{n}.json", encoding="utf-8"))
            tails = [m for m in d["saved"] if TAIL.search(m["text"]) and not m["gone"]]
            for i, f in enumerate(p["facts"]):
                if f["kind"] == "changed" and any(f["value"] in m["text"] for m in tails):
                    jobs.append((arm, n, i, f))
    print(len(jobs), "cases", [(a, n, i) for a, n, i, _ in jobs], flush=True)
    # Name: (days from today of the note's date, of the date in its text), the hour (UTC) of its saving.
    clocks = {"evening": (1, 1), "test": (-20, 1), "day": (0, 0), "later": (-20, -20)}
    utc = datetime.timezone.utc
    todo = [(c, w, a, n, i, f, k) for c in clocks for k in range(repeats) for a, n, i, f in jobs for w in (("until", "before") if k % 2 == 0 else ("before", "until"))]
    while todo:
        c, w, a, n, i, f, k = todo[0]
        key = [c, w, a, n, i, k]
        if any(r["key"] == key for r in rows(work)):
            todo.pop(0)
            continue
        if datetime.date.today() != today:
            raise SystemExit("the day is over: start again, the dates are counted from today")
        note, text = clocks[c]
        base = f"{live}/u/{a}/units/hippo/{n}/r0"

        def change(q):
            q.create_function("tail", 1, lambda t: TAIL.sub(f" Until {today + datetime.timedelta(text)}: " if w == "until" else " Before that: ", t))
            last = q.execute("SELECT max(created_at) FROM memories WHERE text GLOB '* Until 20*'").fetchone()[0]
            want = datetime.datetime.combine(today + datetime.timedelta(note), datetime.time(1, 30), utc).timestamp()
            q.execute("UPDATE memories SET created_at = created_at + ?", [int(want - last)])
            q.execute("UPDATE memories SET text = tail(text) WHERE text GLOB '* Until 20*'")
        ask(work, hippo, models, key, "app", base + "/home", base + "/app", f["question"], change)
        print(time.strftime("%H:%M"), *key, flush=True)


def capture2(src, work, hippo, models):
    todo = []
    for n in ("tansley", "marrowby", "quillhaven", "brackwell", "ostrander"):
        seen = {r["id"]: json.dumps(r["seen"], ensure_ascii=False) for r in map(json.loads, open(f"{src}/results/answers-capture-{n}.jsonl", encoding="utf-8"))}
        for q in json.load(open(f"{src}/material/{n}-cases.json", encoding="utf-8")):
            if q["kind"] == "changed" and TAIL.search(seen.get(q["id"], "")):
                todo += [(n, q, w) for w in ("until", "before")]
    print(len(todo) // 2, "cases", flush=True)
    while todo:
        n, q, w = todo[0]
        if any(r["key"] == ["capture2", w, q["id"]] for r in rows(work)):
            todo.pop(0)
            continue

        def change(db):
            db.create_function("tail", 1, lambda t: TAIL.sub(" Before that: ", t))
            if w == "before":
                db.execute("UPDATE memories SET text = tail(text) WHERE text GLOB '* Until 20*'")
        ask(work, hippo, models, ["capture2", w, q["id"]], n, f"{src}/stores/capture-{n}/home/.hippo", None, q["question"], change)
        print(time.strftime("%H:%M"), w, q["id"], flush=True)


if __name__ == "__main__":
    what, *x = sys.argv[1:]
    work = x[2] if what == "light" else x[1]
    assert "/.claude/" not in os.path.realpath(work)
    os.makedirs(work, exist_ok=True)
    light(*x[:5], int(x[5])) if what == "light" else capture2(*x)
    print("refused by the fence:", sorted(set(RUN.fence.REFUSED)), flush=True)
