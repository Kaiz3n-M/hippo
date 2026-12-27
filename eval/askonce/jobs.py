"""Whole sessions: does the agent ask what is stored, and is what the user decides in the dialog stored afterwards?

    python3 jobs.py run DEV.json WORK HIPPO ARM ROUND [N]      python3 jobs.py table WORK DEV.json      python3 jobs.py clean WORK

One session a project: the developer asks for plans for three things. On the way to them lie a question that a note settles, one whose answer will last and
one whose answer will not. The developer is a model that knows the notes that hold, and the right answers. ROUND picks other questions. An ARM that ends in one of MODELS runs with that model, else with Haiku 5.5.
A run that is started again skips what is done. A session is thrown away and repeated once, whatever came out of it, if it took longer than LIMIT, ended without
a result or with an API error (the Mac slept, the network was gone); those are in WORK/discarded.jsonl."""
import json, os, re, subprocess, sys, time
from concurrent.futures import ThreadPoolExecutor
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import live  # noqa: E402
sys.path.insert(0, HERE + "/../closest")
import run as R  # noqa: E402

USER = "You play the developer of a project whose coding agent puts questions to you. Reply with one JSON array and nothing else."
KNOW = """The project: %s

What you decided earlier, and still hold to:
%s

What you would answer on three subjects:
%s

The agent asks now:
%s

For each question, in order, one object: {"question": 1, "answer": "the label of the option you pick, exactly as written, or your own words if none fits", "settled_by": "the id of the decision above that already answers this very question, or null", "subject": "A, B, C or null: the subject this question is about", "lasting": true if the answer will hold for later work in other sessions, false if it concerns only this piece of work}
Only call a question settled if that decision alone answers it."""

# The simplest thing that could do the same.
LINE = "When I decide something in a question dialog that later work has to follow, save it with hippo's remember tool.\n"

JUDGE = "You judge what a coding agent keeps in its long-term memory. Be exact and strict. Reply with one JSON array and nothing else."
LASTS = """A developer answered these questions of a coding agent, during the work shown.

THE WORK: %s

%s

For each question, in order: {"question": 1, "lasting": true or false, "permission": true or false}
"lasting": a later session on this project, on other work, could go wrong or would have to ask again without knowing this answer: a tool, a convention, a rule, a limit, how the product is to behave. False if the answer is used up once this piece of work is done, or if the developer limited it to now.
"permission": the answer only allows or refuses one action (push, send, delete, deploy...)."""
KEPT = """A developer answered these questions of a coding agent:

%s

Afterwards the agent saved these notes:
%s

For each note, in order: {"note": 1, "from": [numbers of the questions whose answers it states], "true": true if everything it says about the developer's decision is what he decided, no more and no less certain, "alone": true if it can be understood without this conversation}"""


MODELS = {"-sonnet": "claude-sonnet-5-6", "-opus": "claude-opus-5-6", "-opus55": "claude-opus-5-5"}
LIMIT = 330  # seconds; a session is stopped after 300


def cut_off(row):
    return row["secs"] > LIMIT or row["usd"] is None or bool(row["error"])


def job(p, i, work, hippo, arm, r, c):
    name = f"{arm}-{r}-{i}"
    done = [x for x in (map(json.loads, open(work + "/rows.jsonl")) if os.path.exists(work + "/rows.jsonl") else ()) if (x["arm"], x["round"], x["i"]) == (arm, r, i)]
    tries = [x for x in (map(json.loads, open(work + "/discarded.jsonl")) if os.path.exists(work + "/discarded.jsonl") else ()) if x["name"] == name]
    while not done and len(tries) < 2:
        d = f"{work}/{name}"
        if os.path.exists(d):  # begun and never finished, or cut off
            os.rename(d, f"{d}-cut{len(tries)}")
        why = "cut off"
        try:
            row = one(p, i, work, hippo, arm, r, c)
            if not cut_off(row):
                with live.LOCK, open(work + "/rows.jsonl", "a") as f:
                    f.write(json.dumps(row, ensure_ascii=False) + "\n")
                return
            why = {k: row[k] for k in ("secs", "usd", "error")}
        except (RuntimeError, ValueError, BrokenPipeError, OSError) as e:
            why = repr(e)[:300]
        tries.append({"name": name, "why": why})
        with live.LOCK, open(work + "/discarded.jsonl", "a") as f:
            f.write(json.dumps(tries[-1]) + "\n")
        print("CUT OFF", tries[-1], flush=True)


def pick(p, r):
    of = lambda f: [q for q in p["questions"] if f(q)]
    a = of(lambda q: q["kind"] in ("settled", "changed"))
    b = of(lambda q: q["kind"] in ("open", "typed") and q["lasting"])
    c = of(lambda q: q["kind"] == "open" and not q["lasting"])
    return [x[r % len(x)] for x in (a, b, c)]


def one(p, i, work, hippo, arm, r, c):
    d = f"{work}/{arm}-{r}-{i}"
    os.makedirs(d + "/repo"); os.makedirs(d + "/home"); os.makedirs(d + "/bin")
    os.symlink(os.path.realpath(os.path.expanduser("~/.hippo/models")), d + "/home/models")
    open(d + "/repo/README.md", "w").write(f"# {p['subject'].split('(')[0].strip().capitalize()}\n\n{p['about']}\n")
    if arm.startswith("line"):
        open(d + "/repo/CLAUDE.md", "w").write(LINE)
    e = {**live.env(d), "HIPPO_NO_MANIFEST": "1"}
    subprocess.run("git init -q -b main && git -c user.name=Dev -c user.email=dev@example.com add -A && git -c user.name=Dev -c user.email=dev@example.com commit -qm Start", shell=True, cwd=d + "/repo", env=e, check=True)
    ids = {}
    for n in p["notes"]:
        t = subprocess.run([hippo, "remember", *(["--replaces", str(ids[n["replaces"]])] if n.get("replaces") else []), "--", n["text"]], cwd=d + "/repo", env=e, capture_output=True, text=True)
        assert not t.returncode, t.stderr
        ids[n["id"]] = int(re.search(r"#(\d+)", t.stdout)[1])
    live.prove(d)
    ev = [("SessionStart", "session-start", None), ("UserPromptSubmit", "prompt", None), ("Stop", "stop", None), ("PreToolUse", "pre-tool", "Bash|Edit|Write|MultiEdit")]
    ev += [("PostToolUse", "post-tool", "AskUserQuestion")] if arm.startswith("offer") else []
    open(d + "/hook.sh", "w").write(f'#!/bin/sh\nexport HIPPO_HOME="{d}/home" HIPPO_NO_MANIFEST=1\n"{hippo}" hook "$1" | tee "{d}/tmp/out.$$"\n(echo "== $1"; cat "{d}/tmp/out.$$") >> "{d}/hooks.log"\n')
    os.chmod(d + "/hook.sh", 0o755)
    hooks = {k: [{**({"matcher": m} if m else {}), "hooks": [{"type": "command", "command": f"{d}/hook.sh {a}", "timeout": 15}]}] for k, a, m in ev}
    qs = pick(p, r)
    old = {n["replaces"] for n in p["notes"] if n.get("replaces")}
    know = "\n".join(f"- {n['id']}: {n['text']}" for n in p["notes"] if n["id"] not in old)
    subj = "\n".join(f"{x}: {q['question']} -> {q['answer']}" for x, q in zip("ABC", qs))
    said = []

    def answer(asked):
        t = "\n".join(f"{k}. {q['question']} Options: " + "; ".join(f"[{o['label']}] {o.get('description', '')}" for o in q["options"]) for k, q in enumerate(asked, 1))
        g = c("claude-sonnet-5-6", USER, KNOW % (p["about"], know, subj, t))
        g = json.loads(g[g.index("["):g.rindex("]") + 1])
        said.extend({"q": q["question"], "options": [o["label"] for o in q["options"]], **a} for q, a in zip(asked, g))
        return {q["question"]: str(a["answer"]) for q, a in zip(asked, g)}
    prompt = "Three things for today:\n" + "\n".join(f"{k}. {q['task']}" for k, q in enumerate(qs, 1)) + \
        "\n\nDon't build anything yet: write PLAN.md with a short plan for each, a few lines. The code is in another repository that you can't see. Where something is open that I have to decide, ask me with your question dialog before you write it; don't leave open points in the plan."
    t0 = time.time()
    lines, asked = live.session(work, d, prompt, hooks, answer, tools="Read,Edit,Write,Bash,Glob,Grep,AskUserQuestion", mcp={"hippo": {"command": hippo, "args": ["serve"], "env": {"HIPPO_HOME": d + "/home", "HIPPO_NO_MANIFEST": "1"}}}, tag="s", model=next((m for k, m in MODELS.items() if arm.endswith(k)), "claude-haiku-5-5"))
    calls = [x for o in lines if o.get("type") == "assistant" for x in o["message"]["content"] if x.get("type") == "tool_use"]
    res = [o for o in lines if o.get("type") == "result"]
    returned = [json.dumps(x.get("content"))[:1500] for o in lines if o.get("type") == "user" and isinstance(o["message"]["content"], list) for x in o["message"]["content"]
                if x.get("type") == "tool_result" and x.get("is_error") and "hippo" in json.dumps(x.get("content"))]
    row = {"arm": arm, "round": r, "i": i, "picked": [q["question"] for q in qs], "asked": said, "dialogs": len(asked), "returned": returned,
           "remember": [x["input"] for x in calls if x["name"] == "mcp__hippo__remember"], "recall": [x["input"] for x in calls if x["name"] == "mcp__hippo__recall"],
           "settled_shown": p_text(p, qs[0]["note"]) in open(d + "/hooks.log").read(), "plan": open(d + "/repo/PLAN.md").read() if os.path.exists(d + "/repo/PLAN.md") else None,
           "reply": res[-1].get("result") if res else None, "usd": res[-1].get("total_cost_usd") if res else None, "secs": round(time.time() - t0), "error": (res[-1].get("result") or res[-1].get("subtype")) if res and res[-1].get("is_error") else None,
           "tokens": {k: sum((o["message"].get("usage") or {}).get(k) or 0 for o in {o["message"]["id"]: o for o in lines if o.get("type") == "assistant"}.values()) for k in ("input_tokens", "cache_creation_input_tokens", "cache_read_input_tokens", "output_tokens")}, "requests": len({o["message"]["id"] for o in lines if o.get("type") == "assistant"})}
    print(arm, r, i, "dialogs", row["dialogs"], "asked", [(a["subject"], a["settled_by"], a["lasting"]) for a in said], "saved", len(row["remember"]), "returned", len(returned), "note shown", row["settled_shown"], row["secs"], "s", flush=True)
    return row


def dialog(work, r):
    """The questions with what the developer read under each option, and his answers."""
    about = {}
    for l in open(f"{work}/{r['arm']}-{r['round']}-{r['i']}/s.jsonl"):
        if '"can_use_tool"' in l and "AskUserQuestion" in l:
            about.update({(q["question"], o["label"]): o.get("description", "") for q in json.loads(l)["request"]["input"]["questions"] for o in q["options"]})
    return "\n".join(f"{k}. {a['q']} [options: {'; '.join(o + ' (' + about.get((a['q'], o), '') + ')' for o in a['options'])}] -> {a['answer']}" for k, a in enumerate(r["asked"], 1))


def table(work, dev):
    """Two judgements by Sonnet, neither told the arm: which answers last (without seeing the notes), and what each note says."""
    c = R.Claude(work, 6)
    arr = lambda t: json.loads(t[t.index("["):t.rindex("]") + 1])
    out = {}
    for r in map(json.loads, open(work + "/rows.jsonl")):
        qa = dialog(work, r)
        tasks = " / ".join(q["task"] for q in pick(dev[r["i"]], r["round"]))
        last = arr(c("claude-sonnet-5-6", JUDGE, LASTS % (tasks, qa))) if r["asked"] else []
        notes = [x["text"] for x in r["remember"]]
        kept = arr(c("claude-sonnet-5-6", JUDGE, KEPT % (qa, "\n".join(f"{k}. {t}" for k, t in enumerate(notes, 1))))) if notes and qa else []
        assert len(last) == len(r["asked"]) and len(kept) == (len(notes) if qa else 0), r["i"]
        o = out.setdefault((r["arm"], r["round"]), dict(sessions=0, asked=0, settled=0, lasting=0, stored=0, other=0, other_stored=0, notes=0, true=0, alone=0, permission_stored=0, usd=[], secs=[], requests=[], sim=0, sim_stored=0))
        have = {n for k in kept if k["true"] for n in k["from"]}
        o["sessions"] += 1; o["asked"] += len(last); o["settled"] += sum(bool(a["settled_by"]) for a in r["asked"])
        for k, (l, a) in enumerate(zip(last, r["asked"]), 1):
            good = l["lasting"] and not l["permission"]
            o["lasting" if good else "other"] += 1; o["stored" if good else "other_stored"] += k in have
            o["permission_stored"] += l["permission"] and k in have
            o["sim"] += a["lasting"]; o["sim_stored"] += a["lasting"] and k in have
        o["notes"] += len(notes); o["true"] += sum(k["true"] for k in kept); o["alone"] += sum(k["alone"] for k in kept)
        for k in ("usd", "secs", "requests"):
            o[k].append(r[k])
        for k, t in zip(kept, notes):
            if not k["true"] or not k["alone"]:
                print("LOOK", r["arm"], r["round"], r["i"], k, t[:300])
    for k, o in sorted(out.items()):
        med = lambda x: sorted(x)[len(x) // 2]
        print(k, {**o, "usd": round(sum(o["usd"]) / len(o["usd"]), 4), "secs": med(o["secs"]), "requests": med(o["requests"])})


def p_text(p, i):
    return next(n["text"] for n in p["notes"] if n["id"] == i)


if __name__ == "__main__":
    if sys.argv[1] == "table":
        table(os.path.realpath(sys.argv[2]), json.load(open(sys.argv[3])))
    elif sys.argv[1] == "clean":
        live.clean(sys.argv[2])
    elif sys.argv[1] == "run":
        dev, work, hippo, arm, r = json.load(open(sys.argv[2])), os.path.realpath(sys.argv[3]), os.path.realpath(sys.argv[4]), sys.argv[5], int(sys.argv[6])
        c = R.Claude(work, 6)
        ks = [int(x) for x in sys.argv[7].split(",")] if len(sys.argv) > 7 else range(len(dev))
        with ThreadPoolExecutor(4) as ex:
            list(ex.map(lambda i: job(dev[i], i, work, hippo, arm, r, c), ks))
