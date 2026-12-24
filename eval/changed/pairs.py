"""python3 pairs.py PAIRS OUT WORK MODELS BINARY : each pair's changed and reworded note through the real hooks. A session is shown the note by its brief, the
note is replaced with the command line, an unrelated prompt follows. Which brought a note, how long it was, and that it comes once."""
import json, os, shutil, statistics, subprocess, sys, concurrent.futures as cf
pairs, out, work, models, b = sys.argv[1:6]; b = os.path.realpath(b); work = os.path.realpath(work)
MARK = "Memories changed elsewhere"
def run(j):
    i, x, kind = j; u = f"{work}/{i}-{kind}"; shutil.rmtree(u, ignore_errors=True); os.makedirs(u + "/home"); os.makedirs(u + "/app"); os.symlink(os.path.realpath(models), u + "/home/models")
    env = {"PATH": os.environ["PATH"], "HOME": u, "HIPPO_HOME": u + "/home"}; subprocess.run(["git", "init", "-q", u + "/app"], env=env)
    def h(*a, **k): return subprocess.run([b, *a], input=json.dumps(k) if k else None, text=True, capture_output=True, env=env, cwd=u + "/app").stdout
    t = u + "/t.jsonl"; c = dict(session_id="s1", cwd=u + "/app", transcript_path=t)
    n = int(h("remember", "--", x["note"]).split("#")[1].split()[0]); start = h("hook", "session-start", source="startup", **c)
    open(t, "w").write(json.dumps({"type": "user", "sessionId": "s1", "message": {"role": "user", "content": "hi"}}) + "\n")
    said = h("remember", "--replaces", str(n), "--", x[kind]); a, again = (h("hook", "prompt", prompt="please tidy up the whitespace in that file", **c) for _ in range(2))
    shutil.rmtree(u); note = a[a.index("<hippo-memory>\nMemories changed"):] if MARK in a else ""
    return {"i": i, "kind": kind, "shown": f"#{n} " in start, "replaced": "replaced" in said, "recalled": "Possibly relevant" in a, "told": note, "again": MARK in again, **x}
J = [(i, x, k) for i, x in enumerate(json.load(open(pairs))) for k in ("changed", "reworded")]
with cf.ThreadPoolExecutor(4) as ex: R = list(ex.map(run, J))
json.dump(R, open(out, "w"), indent=1, ensure_ascii=False)
for k in ("changed", "reworded"):
    x = [r for r in R if r["kind"] == k]; print(k, len(x), "shown", sum(r["shown"] for r in x), "replaced", sum(r["replaced"] for r in x), "new one recalled by the prompt itself", sum(r["recalled"] for r in x), "NOTE", sum(bool(r["told"]) for r in x), "said twice", sum(r["again"] for r in x))
L = [len(r["told"]) / 4 for r in R if r["told"]]
if L: print("tokens median %.0f max %.0f" % (statistics.median(L), max(L)))
if "-v" in sys.argv:
    for r in R:
        if bool(r["told"]) != (r["kind"] == "changed"): print(r["kind"], "|", r["told"][105:-18] or r["told"], "|", r["i"], r["told"] and "" or r[r["kind"]])
