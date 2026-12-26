"""Development material and count: python3 dev.py write|check|draw|judge|count KEEP [...]. See README.md."""
import json, os, re, subprocess, sys
HERE = os.path.dirname(os.path.abspath(__file__)); sys.path[:0] = [HERE, os.path.join(HERE, "..", "line")]
import blind as X
G = X.G
REPOS = [("roastery", X.PY, "order handling and roasting plans of a small coffee roastery"), ("lockers", X.JS, "a back end for parcel lockers in apartment houses"), ("fieldtrip", X.PY, "bookings and consent forms for school trips")]
WRITE = """Write a small but realistic repository, the notes that an AI coding agent has collected about it, and jobs to be done in it.

The repository: %s. %s. 10 to 13 files of 15 to 50 lines that belong together: code, tests, configuration for production and staging, deployment, a short README. The tests pass, use no network and need nothing installed. No comments that explain the exercise.

The notes: 45, each saved by the agent in some earlier session as worth knowing later, one or two sentences, in varied wording. All are true today and agree with the files. About 30 of them join a value that the repository sets (a limit, time, port, count, rate, name, size) with something else in the same note: why it was chosen, a condition or exception, what depends on it, or a second fact. Reasons and conditions often come from people or incidents and stand nowhere in the files.

The jobs: 3 requests as a developer writes them to a coding assistant, 2 to 5 sentences each, each an ordinary change of one to two hours in which 4 to 6 of the noted values end up different, for reasons that hang together. The rest of what those notes say stays true, at least in most of them. The request says what the values become and does not mention notes. The jobs are independent and touch different notes.

Answer in exactly this form and nothing else:
=== FILE path/of/file
content
=== NOTES
- first note
- second note
=== JOBS
a JSON array: [{"request": text, "notes": [numbers of the notes, counted from 1, of which a part is no longer true afterwards], "changes": [{"file": path, "line": the exact line that sets the value today, "becomes": text}]}]"""

def load(keep, n):
    t = open(f"{keep}/dev-{n}.txt").read(); body, jobs = t.rsplit("=== JOBS", 1); body, notes = body.rsplit("=== NOTES", 1); parts = re.split(r"(?m)^=== FILE (.+)$", body)[1:]
    return {p.strip(): c.strip("\n") + "\n" for p, c in zip(parts[::2], parts[1::2])}, [l[2:].strip() for l in notes.splitlines() if l.startswith("- ")], G.js(jobs)

if __name__ == "__main__":
    step, keep = sys.argv[1:3]; os.makedirs(keep, exist_ok=True)
    if step == "write":
        for n, lang, about in REPOS: X.ask(keep, WRITE % (about, lang), "dev-" + n); f, m, j = load(keep, n); print(n, len(f), "files", len(m), "notes", [len(x["notes"]) for x in j], flush=True)
    if step == "check":  # WORK
        import box, shutil, uuid
        for n, *_ in REPOS:
            f, m, j = load(keep, n); u = f"{os.path.realpath(sys.argv[3])}/c{uuid.uuid4().hex[:8]}"; os.makedirs(u + "/t"); X.lay(u + "/app", f); g = box.guard(u, u + "/app", "/usr/bin/true"); ok, o = X.tests(u + "/app", g); shutil.rmtree(u)
            print(n, "tests", ok, "" if ok else o[-500:]); [print("  job", [m[i - 1][:150] for i in x["notes"]], "lines found", sum(X.has(f, c) for c in x["changes"]), "of", len(x["changes"])) for x in j]
    if step == "draw":  # WORK MODELS HIPPO OUT
        import sqlite3
        res = []
        for n, *_ in REPOS:
            f, m, jobs = load(keep, n); app, env = G.template(sys.argv[3], sys.argv[4], sys.argv[5], n, f, m); q = sqlite3.connect(env["HIPPO_HOME"] + "/memory.db"); live = {t: i for i, t in q.execute("select id,text from memories where superseded_by is null")}; q.close()
            for k, j in enumerate(jobs, 1): res.append({"name": f"{n}-{k}", "n": k, "kind": "benefit", "template": n, "files": f, "task": j["request"], "changes": [{"note": m[i - 1], "id": live[m[i - 1]], "lines": [c for c in j["changes"] if X.has(f, c)]} for i in j["notes"] if m[i - 1] in live]})
        json.dump(res, open(sys.argv[6], "w"), indent=1, ensure_ascii=False); print(len(res), "jobs", sum(len(r["changes"]) for r in res), "notes")
