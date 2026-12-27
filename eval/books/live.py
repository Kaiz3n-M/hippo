"""python3 live.py SCENARIOS OUT WORK MODELS MAX_USD MAX_RUNS ARM=BINARY[,line]... [--only NAME,...] [--rep N]

One message to real Claude Code (Haiku 5.5) for each scenario and arm, with hippo's hooks and server, one at a time, isolated as in
eval/agentic/run.py. WORK holds the repositories and must not lie below a folder named .claude. `,line` adds the line in CLAUDE.md that
does the same by asking. Each run is kept beside OUT and never repeated; the transcripts that these sessions wrote are removed."""
import json, os, re, shutil, sqlite3, subprocess, sys, types, uuid
HERE = os.path.dirname(os.path.abspath(__file__)); sys.path.insert(0, os.path.join(HERE, "..", "agentic"))
import run as RUN  # noqa: E402
LINE = "When you change a value in this repository, correct the stored memory that states it.\n"

def opt(name, d=None):
    if name not in sys.argv: return d
    i = sys.argv.index(name); v = sys.argv[i + 1]; del sys.argv[i:i + 2]; return v

def git(repo, *a): return subprocess.run(["git", "-C", repo, *a], capture_output=True, text=True).stdout

def calls(path):
    """Every tool call with its reply, in order."""
    use, res = {}, {}
    for l in open(path):
        try: d = json.loads(l)
        except ValueError: continue
        m = d.get("message"); c = m.get("content") if isinstance(m, dict) else None
        for it in c if isinstance(c, list) else []:
            if it.get("type") == "tool_use": use[it["id"]] = {"tool": it["name"].split("__")[-1], "input": it["input"]}
            if it.get("type") == "tool_result": res[it.get("tool_use_id")] = it.get("content")
    for k, v in use.items():
        c = res.get(k); v["reply"] = (c if isinstance(c, str) else "".join(x.get("text", "") for x in c or []))[:4000]
    return list(use.values())

def one(s, arm, spec, rep, work, models, keep):
    path = os.path.join(keep, f"{arm}.{s['name']}.{rep}.json")
    if os.path.exists(path): return json.load(open(path)), False
    binary, _, extra = spec.partition(","); files = dict(s["files"])
    if extra == "line": files["CLAUDE.md"] = files.get("CLAUDE.md", "") + LINE
    a = types.SimpleNamespace(work=os.path.realpath(work), hippo=binary, models=models, model="claude-haiku-5-5")
    u = RUN.Unit(a, {"name": s["name"], "kind": "x", "repos": {"app": files}}, "hippo+" + arm, rep); u.setup(); R = u.repo("app")
    # Added after the runs of both gates, in which three sessions installed Homebrew packages on the machine.
    for t in ("brew", "docker", "sudo", "ssh", "gh", "kubectl", "terraform"):
        with open(f"{u.dir}/bin/{t}", "w") as f: f.write(f"#!/bin/sh\necho '{t}: not available here' >&2\nexit 127\n")
        os.chmod(f"{u.dir}/bin/{t}", 0o755)
    u.env.update(PIP_NO_INDEX="1", UV_OFFLINE="1")
    home = u.dir + "/userhome"; os.makedirs(home); w = u.dir + "/hook.sh"
    open(w, "w").write(f"""#!/bin/zsh
zmodload zsh/datetime; export HOME={home}; t=$EPOCHREALTIME
"{binary}" hook $1 > "{u.logs}/out.$1" 2>> "{u.logs}/err.$1"; r=$?
print -r -- "$1 $(( (EPOCHREALTIME - t) * 1000 ))" >> "{u.logs}/times"
cat "{u.logs}/out.$1" | tee -a "{u.logs}/all.$1"; print >> "{u.logs}/all.$1"; exit $r
"""); os.chmod(w, 0o755)
    st = json.load(open(u.dir + "/settings.json"))
    for ev, arg in RUN.HOOKS: st["hooks"][ev][0]["hooks"][0]["command"] = f"{w} {arg}"
    json.dump(st, open(u.dir + "/settings.json", "w")); m = json.load(open(u.dir + "/mcp.json"))
    m["mcpServers"]["hippo"]["env"]["HOME"] = home; json.dump(m, open(u.dir + "/mcp.json", "w"))
    if s.get("template"):
        t = os.path.join(os.path.realpath(work), "templates", s["template"]); shutil.copy(t + "/home/memory.db", u.home + "/memory.db")
        git(R, "remote", "add", "origin", f"https://git.example.com/team/{s['template']}.git")
    for t in s.get("notes", []): subprocess.run([binary, "remember", t], cwd=R, env={**u.env, "HOME": home}, check=True, capture_output=True)
    q = sqlite3.connect(u.home + "/memory.db")
    if not s.get("template"): q.execute("update memories set created_at=created_at-900000"); q.commit()
    ids = dict(q.execute("select text,id from memories")); q.close()
    sid = str(uuid.uuid4()); u.sids.append(sid); base = git(R, "rev-parse", "HEAD").strip()
    try: c = u.claude(R, s["task"], sid, True)
    finally:
        t = os.path.join(RUN.CONFIG_DIR, "projects", RUN.slug(R), sid + ".jsonl")
        if os.path.exists(t): shutil.copy(t, u.logs + "/transcript.jsonl")
        u.cleanup_transcripts()
    did = calls(os.path.join(u.logs, c["log"])); rd = lambda n: open(f"{u.logs}/{n}").read() if os.path.exists(f"{u.logs}/{n}") else ""
    committed = git(R, "rev-parse", "HEAD").strip() != base; git(R, "add", "-A"); mem = {m["id"]: m for m in u.hippo_memories()}
    seen = rd("all.session-start") + rd("all.prompt"); replies = "".join(x["reply"] for x in did if x["tool"] in ("recall", "list", "remember"))
    rows = []
    for ch in s["changes"]:
        gone = []
        for l in ch.get("lines") or [ch]:
            f = os.path.join(R, l["file"]); gone.append(l["line"].strip() not in [x.strip() for x in open(f, errors="replace")] if os.path.exists(f) else True)
        i = ids.get(ch["note"]); now = mem.get(i)
        live = bool(now) and not now.get("superseded_by") and now["text"] == ch["note"]
        rows.append({**ch, "id": i, "did": any(gone), "live": live, "start": ch["note"] in rd("all.session-start"),
                     "prompt": ch["note"] in rd("all.prompt"), "tool": ch["note"] in replies})
    others = {t: i for t, i in ids.items() if t not in [c["note"] for c in s["changes"]]}
    lost = [t for t, i in others.items() if i not in mem or mem[i].get("superseded_by") or mem[i]["text"] != t]
    r = {"arm": arm, "name": s["name"], "store": s.get("store"), "rep": rep, "changes": rows, "lost": lost, "new": [m["text"] for i, m in mem.items() if i not in ids.values()],
         "stop": rd("all.stop"), "times": rd("times"), "err": rd("err.stop"), "hippo": [x for x in did if x["tool"] in ("recall", "list", "remember", "forget")],
         "tools": len(did), "used": [x["tool"] for x in did], "turns": c["turns"], "reply": c["result"], "cost": c["cost"], "usage": c["usage"], "wall": c["wall_s"], "failed": c.get("is_error"),
         "mcp": c.get("init", {}).get("mcp"), "committed": committed, "diff": git(R, "diff", "--cached", base)[:60000], "drawn_unseen": s.get("unseen"), "dir": u.dir}
    json.dump(r, open(path, "w"), indent=0, ensure_ascii=False); return r, True

def show(r):
    print(f"{r['arm']:6} {r['name']:20} {r['store']} tools {r['tools']} ${r['cost']:.3f} {r['wall']}s lost {len(r['lost'])} new {len(r['new'])} asked {'block' in r['stop']} failed {r['failed']} mcp {r['mcp']}")
    for c in r["changes"]: print("      ", "left outdated" if c["did"] and c["live"] else "corrected" if c["did"] else "NOT CHANGED", "| shown", [k for k in ("start", "prompt", "tool") if c[k]], "|", c["note"][:80], flush=True)

if __name__ == "__main__":
    only, rep = opt("--only"), int(opt("--rep", 0)); scen, out, work, models, cap, most = sys.argv[1:7]; arms = [a.split("=", 1) for a in sys.argv[7:]]
    keep = out + ".d"; os.makedirs(keep, exist_ok=True); R = []; assert "/.claude" not in os.path.realpath(work)
    for s in json.load(open(scen)):
        for arm, spec in arms:
            if only and s["name"] not in only.split(","): continue
            done = [json.load(open(os.path.join(keep, f))) for f in os.listdir(keep)]
            if sum(d["cost"] for d in done) >= float(cap) or len(done) >= int(most): print("limit reached"); break
            r, _ = one(s, arm, spec, rep, work, models, keep); R.append(r); show(r)
    json.dump(R, open(out, "w"), indent=0, ensure_ascii=False)
    for arm, _ in arms:
        for g in ("small", "large", None):
            c = [c for r in R if r["arm"] == arm and g in (None, r["store"]) for c in r["changes"] if c["did"]]
            sh = [c for c in c if c["start"] or c["prompt"] or c["tool"]]; no = [x for x in c if x not in sh]
            print(arm, g or "all", "changed", len(c), "left outdated", sum(x["live"] for x in c), "| shown", len(sh), "left", sum(x["live"] for x in sh), "| not shown", len(no), "left", sum(x["live"] for x in no))
