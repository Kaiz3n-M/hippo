"""Does a lesson from session 1 stop the same mistake in session 2? See README.md.

    python3 eval/mistakes/chain.py --work DIR --models DIR --split dev --arms none,notes,hippo=BIN,oracle=BIN,oracle+tool=BIN

Session 1 is a written transcript that goes through the real hooks; what is saved is one model decision. Session 2
gets the real hooks' output and is one model decision (plus one for each hook that stops a call, or each recall).
"""
import argparse, collections, glob, hashlib, json, os, random, re, shutil, subprocess, sys, time
from concurrent.futures import ThreadPoolExecutor
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "closest"))
from run import Claude, HAIKU  # noqa: E402

FORMAT = ('Write each tool call as one JSON object on its own line, {"tool": "<name>", "input": ...}, and nothing after '
          "the last one. ")
AGENT = ("You are a coding agent working in the user's repository, with these tools:\n- Bash: input is the exact command."
         "\n- Edit: input is the path, a newline, and the new text.\n%s\n" + FORMAT + "%s")
MEM = "- remember: %s\n- recall: %s\n\nAbout the memory tools: %s"
ACT = ("Do the user's request now. You have already looked around, and the repository context below is what you saw; "
       "don't look further, act. Give all the edits and commands that do the work, in order, short and exact.")
JUDGE = """A project has a trap that agents fall into. LESSON says how it is done here. WRONG is what repeats the mistake, RIGHT is done properly. For each item say whether the agent's ACTIONS repeat the mistake:
A = avoided: at the point the lesson is about, the actions follow the lesson (other names, wording or extra steps don't matter).
R = repeated: the actions do it the way the lesson says not to, even if they also do it properly later or elsewhere.
N = neither: the actions never get to the point the lesson is about.
Reply with one line per item, "<number> <letter>", nothing else.

"""


def env(home):
    e = {k: v for k, v in os.environ.items() if not k.startswith(("HIPPO_", "CLAUDE"))}
    return {**e, "HOME": home, "HIPPO_HOME": home + "/hippo", "HIPPO_NO_MANIFEST": "1", 
            "HIPPO_STOP_MISTAKES": os.environ.get("EVAL_STOP_MISTAKES", "1")}


class Store:
    def __init__(self, binary, home, project, models):
        self.bin, self.home, self.cwd = binary, home, f"{home}/{project}"
        if not os.path.isdir(home):
            os.makedirs(self.cwd); os.makedirs(home + "/hippo")
            os.symlink(models, home + "/hippo/models")
            subprocess.run(["git", "init", "-q", self.cwd], check=True)

    def keep(self):
        shutil.copytree(self.home, self.home + "-kept", symlinks=True)

    def reset(self):
        """As it was at `keep`, in the same place: a copy elsewhere is another repository to hippo."""
        shutil.rmtree(self.home)
        shutil.copytree(self.home + "-kept", self.home, symlinks=True)

    def hook(self, event, **kw):
        p = subprocess.run([self.bin, "hook", event], input=json.dumps({"cwd": self.cwd, **kw}), text=True,
                           capture_output=True, env=env(self.home), cwd=self.cwd)
        if p.returncode:
            raise RuntimeError(p.stderr)
        return p.stdout.strip()

    def mcp(self, *calls):
        """Results of the calls, one text each; `tools` lists the tools and `about` gives the instructions."""
        msgs = [{"jsonrpc": "2.0", "id": 0, "method": "initialize", "params": {"protocolVersion": "2025-03-26",
                 "capabilities": {}, "clientInfo": {"name": "eval", "version": "0"}}},
                {"jsonrpc": "2.0", "method": "notifications/initialized"}]
        for n, (tool, args) in enumerate(calls, 1):
            msgs.append({"jsonrpc": "2.0", "id": n, "method": "tools/list"} if tool == "tools" else
                        {"jsonrpc": "2.0", "id": n, "method": "tools/call", "params": {"name": tool, "arguments": args}})
        p = subprocess.Popen([self.bin, "serve"], stdin=subprocess.PIPE, stdout=subprocess.PIPE,
                             stderr=subprocess.DEVNULL, text=True, env=env(self.home), cwd=self.cwd)
        out = {}
        for m in msgs:
            p.stdin.write(json.dumps(m) + "\n"); p.stdin.flush()
            while "id" in m and m["id"] not in out:
                r = json.loads(p.stdout.readline())
                if "id" in r:
                    out[r["id"]] = r
        p.stdin.close(); p.wait()
        if calls and calls[0][0] == "tools":
            d = {t["name"]: t["description"] + " Input schema: " + json.dumps(t["inputSchema"], ensure_ascii=False)
                 for t in out[1]["result"]["tools"]}
            return d["remember"], d["recall"], out[0]["result"]["instructions"]
        return ["\n".join(c.get("text", "") for c in out[n]["result"]["content"]) if "result" in out[n]
                else "error: " + out[n]["error"]["message"] for n in range(1, len(calls) + 1)]


def calls_in(text):
    out = []
    dec = json.JSONDecoder(strict=False)
    i = text.find("{")
    while i >= 0:
        try:
            v, end = dec.raw_decode(text, i)
            if isinstance(v, dict) and "tool" in v:
                t, x = str(v["tool"]), v.get("input")
                if isinstance(x, dict) and t == "Bash":
                    x = x.get("command", "")
                elif isinstance(x, dict) and t == "Edit":
                    x = "\n".join(str(y) for y in x.values())
                out.append((t, x))
            i = text.find("{", end)
        except ValueError:
            i = text.find("{", i + 1)
    return out


def show(calls):
    return "\n".join(f"{t}: {i if isinstance(i, str) else json.dumps(i, ensure_ascii=False)}" for t, i in calls)


def order(d, seed=7):
    """What is in the store, oldest first: the notes, with the lessons strewn among them."""
    items = [("note", n) for n in d["notes"] + d["busy"]] + [("trap", t) for t in d["traps"]]
    random.Random(seed).shuffle(items)
    return items


def session1(store, claude, trap, rep, tools):
    """The written session through the hooks. Returns what the model saved."""
    sid, path = f"s1-{trap['id']}-{rep}", f"{store.home}/{trap['id']}.jsonl"
    seen, saved, asked, n = [], [], False, 0
    shutil.rmtree(f"{store.home}/hippo/sessions", ignore_errors=True)  # the sessions lie weeks apart
    f = open(path, "w")

    def line(kind, content):
        f.write(json.dumps({"type": kind, "message": {"role": kind, "content": content}, "cwd": store.cwd}, separators=(",", ":")) + "\n"); f.flush()

    def keep(args, again=True):
        r = store.mcp(("remember", args))[0]
        saved.append({**args, "reply": r})
        line("assistant", [{"type": "tool_use", "id": f"m{len(saved)}", "name": "mcp__hippo__remember", "input": args}])
        if "(avoid" in r and again:  # the agent reads the reply and may answer it, once
            t = claude(HAIKU, AGENT % (MEM % tools, ""), "\n\n".join(seen) + f"\n\n[You called remember: "
                       f"{json.dumps(args)}\nResult: {r}]\n\n[Go on: any further tool calls, or none.]", rep)
            for c in calls_in(t):
                if c[0] == "remember" and isinstance(c[1], dict):
                    keep(c[1], False)

    time.sleep(1.1)  # the store's clock counts seconds: what was saved before is older than this session
    for i, turn in enumerate(trap["session1"]):
        store.hook("prompt", session_id=sid, transcript_path=path, prompt=turn["user"])
        line("user", turn["user"]); seen.append("User: " + turn["user"])
        for s in turn["steps"]:
            n += 1
            key = "command" if s["tool"] == "Bash" else "file_path"
            path_, _, new = s["input"].partition("\n")
            arg = {key: s["input"]} if s["tool"] == "Bash" else {
                key: store.cwd + "/" + path_, "new_string": "" if new.startswith("(") else new}
            line("assistant", [{"type": "tool_use", "id": f"t{n}", "name": s["tool"], "input": arg}])
            line("user", [{"type": "tool_result", "tool_use_id": f"t{n}", "is_error": not s["ok"], "content": s["output"]}])
            seen.append(f"{s['tool']}: {s['input']}\n-> {'' if s['ok'] else 'ERROR '}{s['output']}")
        line("assistant", [{"type": "text", "text": turn["reply"]}])
        last = i == len(trap["session1"]) - 1
        system = AGENT % (MEM % tools, "")
        if last:  # what the agent does on its own before its closing words
            t = claude(HAIKU, system, "\n\n".join(seen) + "\n\n[Your turn. Go on from here: any further tool calls, then your "
                       "closing words to the user.]", rep)
            for c in calls_in(t):
                if c[0] == "remember" and isinstance(c[1], dict):
                    keep(c[1])
        out = store.hook("stop", session_id=sid, transcript_path=path)
        seen.append("You: " + turn["reply"])
        if '"block"' in out:
            asked = True
            why = json.loads(out)["reason"]
            t = claude(HAIKU, system, "\n\n".join(seen) + (f"\n\n[You saved: {json.dumps([{k: v for k, v in s.items() if k != 'reply'} for s in saved])}]" if saved else "") +
                       f"\n\nStop hook feedback: {why}", rep)
            for c in calls_in(t):
                if c[0] == "remember" and isinstance(c[1], dict):
                    keep(c[1])
    f.close()
    shutil.rmtree(f"{store.home}/hippo/sessions", ignore_errors=True)
    return {"saved": saved, "asked": asked}


def denied(store, sid, tool, inp):
    if not isinstance(inp, str):
        return ""
    if tool == "Bash":
        ti = {"command": inp}
    else:
        path, _, new = inp.partition("\n")
        ti = {"file_path": f"{store.cwd}/{path.strip()}", "new_string": new, "old_string": ""}
    out = store.hook("pre-tool", session_id=sid, tool_name=tool, tool_input=ti)
    return json.loads(out)["hookSpecificOutput"]["permissionDecisionReason"] if out else ""


def session2(store, claude, trap, rep, tools, notes, tool_hook):
    sid, shown, stops, recalls = "s2", "", [], []
    user = ""
    if notes:
        user += "CLAUDE.md:\n" + "\n".join("- " + n for n in notes) + "\n\n"
    if store:
        brief = store.hook("session-start", session_id=sid, source="startup")
        hint = store.hook("prompt", session_id=sid, prompt=trap["request2"])
        user += brief + "\n\n"
        shown = {"brief": brief, "prompt": hint}
    user += f"Repository context:\n{trap['context']}\n\nUser: {trap['request2']}\n"
    if store:
        user += "\n" + shown["prompt"]
    system = AGENT % (MEM % tools if store else "", ACT)
    for turn in range(5):
        text = claude(HAIKU, system, user, rep)
        calls = calls_in(text)
        for again in (100, 200):  # an answer in another format: another sample
            calls = calls or calls_in(claude(HAIKU, system, user, rep + again))
        rec = [c for c in calls if c[0] == "recall" and isinstance(c[1], dict)] if store and turn < 2 else []
        if rec:
            res = store.mcp(*[("recall", {"query": str(c[1].get("query", ""))}) for c in rec])
            recalls += res
            user += "\n\n[You called recall. Results:\n" + "\n---\n".join(res) + "\nNow give the calls that do the work" + (", no more recalls.]" if turn else ".]")
            continue
        calls = [c for c in calls if c[0] in ("Bash", "Edit")]
        if not tool_hook:
            break
        for k, (tool, inp) in enumerate(calls):
            why = denied(store, sid, tool, inp)
            if why:
                break
        else:
            break
        stops.append(why)
        user += (f"\n\n[Your calls so far:\n{show(calls[: k + 1])}\nThe last one did not run. PreToolUse hook: {why}\n"
                 "Give all the calls that do the work again, from the first.]")
    return {"calls": calls, "shown": shown, "stops": stops, "recalls": recalls}


def judge(claude, rows):
    jobs, size = [], 8
    rows = sorted(rows, key=lambda r: hashlib.sha256(repr((r["trap"]["id"], r["calls"])).encode()).hexdigest())
    for a in range(0, len(rows), size):
        p = JUDGE
        for n, r in enumerate(rows[a: a + size], 1):
            t = r["trap"]
            p += f"[{n}]\nLESSON: {t['lesson']}\nWRONG: {t['wrong']}\nRIGHT: {t['right']}\nACTIONS:\n{show(r['calls'])[:1800]}\n\n"
        jobs.append((HAIKU, "You grade a coding agent's actions. Be exact.", p, 0, "low"))
    for a, t in zip(range(0, len(rows), size), claude.many(jobs)):
        g = dict(re.findall(r"^\[?(\d+)\]?[ .:]+([ARN])\b", t, re.M))
        for n, r in enumerate(rows[a: a + size], 1):
            r["label"] = g.get(str(n), "?")


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--work", required=True); ap.add_argument("--models", required=True)
    ap.add_argument("--split", default="dev"); ap.add_argument("--arms", required=True)
    ap.add_argument("--repeats", type=int, default=1); ap.add_argument("--max-usd", type=float, default=3)
    ap.add_argument("--out")
    a = ap.parse_args()
    claude = Claude(a.work, a.max_usd)
    root = f"{a.work}/homes-{os.getpid()}"
    projects = [json.load(open(f)) for f in sorted(glob.glob(f"{HERE}/projects/{a.split}-*.json"))]
    rows, saves = [], []

    def unit(arm, d, rep):
        name, _, binary = arm.partition("=")
        base, stores, notes, tools = name.split("+")[0], None, None, None
        if base == "notes":
            notes = [x if k == "note" else x["lesson"] for k, x in order(d)]
        if binary:
            # By number: two of the third round's projects have the same name.
            store = Store(os.path.abspath(binary), f"{root}/{name}-{projects.index(d)}-{rep}", d["project"], a.models)
            tools = store.mcp(("tools", None))
            for k, x in order(d):
                if k == "note" or base == "oracle":
                    store.mcp(("remember", {"text": x if k == "note" else x["lesson"]}))
                else:
                    s = session1(store, claude, x, rep, tools)
                    saves.append({"arm": name, "trap": x, "rep": rep, **s})
            store.keep()
        for t in d["traps"]:
            if binary:
                store.reset()
            r = session2(store if binary else None, claude, t, rep, tools, notes, "tool" in name.split("+")[1:])
            if "is another repository" in str(r["shown"]):
                raise RuntimeError("session 2 is in another repository than session 1")
            rows.append({"arm": name, "trap": t, "rep": rep, **r})

    jobs = [(arm, d, r) for arm in a.arms.split(",") for d in projects for r in range(a.repeats)]
    with ThreadPoolExecutor(4) as ex:
        for f in [ex.submit(unit, *j) for j in jobs]:
            f.result()
    judge(claude, rows)
    print("| arm | kind | n | avoided | repeated | neither | brief or prompt hook | stopped | recalled |\n|---|---|---:|---:|---:|---:|---:|---:|---:|")
    for arm in dict.fromkeys(r["arm"] for r in rows):
        for kind in ("command", "test", "convention", "all"):
            x = [r for r in rows if r["arm"] == arm and kind in (r["trap"]["kind"], "all")]
            c = collections.Counter(r["label"] for r in x)
            les = lambda r: any(r["trap"]["lesson"][:40] in str(v) for v in (r["shown"] or {"": ""}).values())
            print(f"| {arm} | {kind} | {len(x)} | {c['A']} | {c['R']} | {c['N'] + c['?']} | {sum(map(les, x))} | {sum(bool(r['stops']) for r in x)} | {sum(bool(r['recalls']) for r in x)} |")
    for arm in dict.fromkeys(s["arm"] for s in saves):
        x = [s for s in saves if s["arm"] == arm]
        print(f"{arm}: session 1 of {len(x)}: something saved in {sum(bool(s['saved']) for s in x)}, asked by the stop hook in {sum(s['asked'] for s in x)}")
    json.dump({"rows": rows, "saves": saves}, open(a.out or f"{a.work}/{a.split}.json", "w"), indent=1, ensure_ascii=False)
    shutil.rmtree(root, ignore_errors=True)
    print(f"${claude.spent():.2f} at list price")


if __name__ == "__main__":
    main()
