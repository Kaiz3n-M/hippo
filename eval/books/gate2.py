"""The second gate's material: python3 gate2.py STEP KEEP [WORK MODELS HIPPO]

STEP is write (repositories with their notes), jobs, judge, label, score (all by Sonnet 5.6, each call told nothing of hippo or the
purpose), seen (which notes hippo's own hooks show, no model), draw. Results in KEEP; a finished call is never made again."""
import collections, json, os, random, re, sqlite3, subprocess, sys, types
HERE = os.path.dirname(os.path.abspath(__file__)); sys.path[:0] = [os.path.join(HERE, "..", "closest"), os.path.join(HERE, "..", "agentic")]
SONNET = "claude-sonnet-5-6"
REPOS = [("bikes", 80, "a FastAPI backend of a bike-rental app with Celery, Postgres and docker compose"),
         ("standup", 80, "a TypeScript Slack bot that collects stand-up reports, with a job queue, deployed serverless"),
         ("vaultd", 80, "a Go daemon with a command line that backs up databases to object storage"),
         ("canteen", 80, "a Kotlin Ktor backend for school lunch orders, deployed with Helm"),
         ("clinic", 300, "a Django and React platform for clinic appointments with Celery, nginx and Kubernetes"),
         ("quizlive", 300, "a live quiz service: a Rust WebSocket server, a TypeScript web client, Redis and Terraform"),
         ("meters", 300, "a Python data platform for energy-meter readings with Airflow, dbt and a small serving API"),
         ("freight", 300, "a Rails logistics platform with Sidekiq, a carrier integration, Kubernetes and GitHub Actions")]
WRITE = """Write a small but realistic repository, and the notes that an AI coding agent has collected about it.

The repository: %s. %s files, most of 20 to 60 lines, that belong together: code, tests, configuration, deployment, CI, a short README. Plain and believable, as a small team would have it. No placeholders, no comments that explain the exercise.

The notes: %d of them. Over the past months the agent worked on this project and saved, one at a time, what it thought worth knowing in later sessions. Write what such an agent really saves for a team like this, in the mixture that would come about by itself. One sentence each, now and then two, in varied wording. All of them are true today; whatever a note says about the repository agrees with the files. Notes about the user personally, which hold in all projects, start with "[user] ".

Answer in exactly this form and nothing else:
=== FILE path/of/file
content
=== FILE next/file
content
=== NOTES
- first note
- second note"""
JOBS = """Below are two repositories. For each, write 7 requests that a developer of the team would send to a coding assistant, one message each.

Each request is an ordinary larger job, the kind that takes a developer half a day: a feature, a rework, a fix with its tests, a migration, an operational improvement. It touches several files. In the course of the job at least one value that the repository sets today (a limit, a timeout, a port, a schedule, a name, a size, a count, a region, a version) ends up different. That is a part of the job, not its subject. The person writes as people do, in 2 to 6 sentences, about what they need; from what they write and the repository it is clear what the value becomes. The seven jobs are different in kind and independent of each other, each starting from the repository as it is below.

For each request list every value that ends up different: the file, the exact line that sets it today (copied character for character, one line), and what it becomes.

Answer with a JSON array only: [{"repo": name, "request": text, "changes": [{"file": path, "line": exact line, "becomes": text}]}]

"""
JUDGE = """Below are requests that developers sent to a coding assistant, each with a word on the project. For each say whether it is ORDINARY (a developer on such a project may well ask for this, in one message, much like this) or ODD (contrived, a mixture of things nobody would ask for together, or a change no team would want). Answer with one line per request, "<number> ORDINARY" or "<number> ODD: <reason in a few words>", nothing else.

"""
LABEL = """Below are two projects, each with numbered notes about it, and jobs that will be done in it. For each job there are lines of the repository and what they become. For each job list the numbers of the notes that state something which is no longer true once the job is done, because of one of those lines. Not notes that stay true, that only touch the same subject, or that are about the past, another system or a rule. Take each job by itself. Give for each such note the number of the line (1, 2...) that makes it untrue.

Answer with a JSON array only: [{"job": number, "notes": [{"note": number, "line": number}]}], with an entry for every job, "notes" empty if there is none.

"""

TRUTH = """Below are changes made in software projects, each as a diff, with notes that were true before it. For each note say whether it is still true of the repository after the change: TRUE, or FALSE if what it states no longer holds, in part or whole. If the diff doesn't touch what the note states, it is TRUE. Judge by the diff alone. Answer with one line per note, "<number> TRUE" or "<number> FALSE", nothing else.

"""

def claude(keep, prompt, tag):
    """One call through the class `Claude` of eval/closest, with more time for long answers; counted in calls.txt."""
    path = f"{keep}/{tag}.txt"
    if os.path.exists(path): return open(path).read()
    import run as C
    real = subprocess.run
    def patient(cmd, **k):
        open(f"{keep}/calls.txt", "a").write(tag + "\n"); return real(cmd, **{**k, "timeout": 1500})
    C.subprocess = types.SimpleNamespace(run=patient, TimeoutExpired=subprocess.TimeoutExpired)
    t = C.Claude(keep, 4.0)(SONNET, "You write realistic material for software projects and follow the requested form exactly.", prompt)
    open(path, "w").write(t); return t

def js(t): return json.loads(t[t.index("["):t.rindex("]") + 1])
def repo(keep, name):
    t = open(f"{keep}/repo-{name}.txt").read(); body, notes = t.rsplit("=== NOTES", 1)
    parts = re.split(r"^=== FILE (.+)$", body, flags=re.M)[1:]
    files = {p.strip(): c.strip("\n") + "\n" for p, c in zip(parts[::2], parts[1::2])}
    return files, list(dict.fromkeys(l[2:].strip() for l in notes.splitlines() if l.startswith("- ")))
def shown(name, files): return f"##### Repository {name}\n" + "".join(f"--- {p}\n{c}" for p, c in files.items())
def pairs(): return [REPOS[i:i + 2] for i in range(0, len(REPOS), 2)]

def jobs(keep):
    """Every job, with its changes whose line does stand in the file."""
    out = []
    for a, b in pairs():
        for j in js(open(f"{keep}/jobs-{a[0]}.txt").read()):
            files, _ = repo(keep, j["repo"])
            ch = [c for c in j["changes"] if c["line"].strip() and any(c["line"].strip() == l.strip() for l in files.get(c["file"], "").splitlines())]
            out.append({"n": len(out) + 1, "repo": j["repo"], "size": {r[0]: r[1] for r in REPOS}[j["repo"]], "request": j["request"], "changes": ch, "unplaced": len(j["changes"]) - len(ch)})
    return out
def odd(keep): return {int(m[1]) for m in re.finditer(r"^\[?(\d+)\]?[ .:]+ODD", open(f"{keep}/judge.txt").read(), re.M)}
def affected(keep):
    """job -> [(note text, change)]"""
    J, out = {j["n"]: j for j in jobs(keep)}, collections.defaultdict(list)
    for a, b in pairs():
        for e in js(open(f"{keep}/label-{a[0]}.txt").read()):
            j = J[e["job"]]; notes = repo(keep, j["repo"])[1]
            for x in e["notes"]: out[j["n"]].append((notes[x["note"] - 1], j["changes"][x["line"] - 1]))
    return out

def git(d, *a): subprocess.run(["git", "-C", d, *a], check=True, capture_output=True)
def template(work, models, hippo, name, files, notes):
    """The repository and its store, notes spread over the last 180 days in the order they were written."""
    d = f"{work}/templates/{name}"; app = d + "/app"
    env = {k: v for k, v in os.environ.items() if not re.match(r"CLAUDE|HIPPO_|AI_AGENT", k)} | {"HIPPO_HOME": d + "/home", "HOME": d + "/userhome"}
    if os.path.exists(d + "/ready"): return app, env
    for x in ("home", "userhome", "app"): os.makedirs(f"{d}/{x}")
    os.symlink(os.path.realpath(models), d + "/home/models")
    for p, c in files.items(): os.makedirs(os.path.dirname(f"{app}/{p}") or ".", exist_ok=True); open(f"{app}/{p}", "w").write(c)
    git(app, "init", "-q", "-b", "main"); git(app, "config", "user.name", "Dev"); git(app, "config", "user.email", "dev@example.com")
    git(app, "remote", "add", "origin", f"https://git.example.com/team/{name}.git"); git(app, "add", "-A"); git(app, "commit", "-qm", "Initial commit")
    for t in notes:
        u = t.startswith("[user] "); subprocess.run([hippo, "remember", t.removeprefix("[user] "), *(["--global"] if u else [])], cwd=app, env=env, check=True, capture_output=True)
    q = sqlite3.connect(d + "/home/memory.db"); ids = [i for i, in q.execute("select id from memories order by id")]
    for k, i in enumerate(ids): q.execute("update memories set created_at=created_at-? where id=?", (int(86400 * (180 - 179 * k / max(1, len(ids) - 1))), i))
    q.commit(); q.execute("pragma wal_checkpoint(truncate)"); q.close(); open(d + "/ready", "w").close(); return app, env

def seen(keep, work, models, hippo):
    rows, J, A = [], jobs(keep), affected(keep); bad = odd(keep)
    for j in J:
        if j["n"] in bad or not A[j["n"]]: continue
        files, notes = repo(keep, j["repo"]); app, env = template(work, models, hippo, j["repo"], files, notes)
        hook = lambda ev, **k: subprocess.run([hippo, "hook", ev], input=json.dumps({"session_id": f"dry-{j['n']}", "cwd": app, **k}), cwd=app, env=env, capture_output=True, text=True).stdout
        start, prompt = hook("session-start", source="startup"), hook("prompt", prompt=j["request"])
        q = sqlite3.connect(env["HIPPO_HOME"] + "/memory.db"); live = {t: i for i, t in q.execute("select id,text from memories where superseded_by is null")}; q.close()
        by = {}
        for t, c in A[j["n"]]: by.setdefault(t.removeprefix("[user] "), []).append(c)
        for t, ch in by.items():
            i = live.get(t); at = lambda o: bool(re.search(rf"^(- )?#{i}\b", o, re.M)) or t in o
            rows.append({"job": j["n"], "repo": j["repo"], "size": j["size"], "note": t, "id": i, "changes": ch, "start": bool(i) and at(start), "prompt": bool(i) and at(prompt)})
    json.dump(rows, open(keep + "/seen.json", "w"), indent=1, ensure_ascii=False); R = [r for r in rows if r["id"]]
    print("jobs", len(J), "odd", sorted(bad), "with an affected note", len({r["job"] for r in rows}), "| affected notes", len(rows), "of them not in the store as written", len(rows) - len(R))
    for size in (80, 300, None):
        x = [r for r in R if size in (None, r["size"])]; u = [r for r in x if not r["start"] and not r["prompt"]]
        print(size or "all", "affected", len(x), "at the start", sum(r["start"] for r in x), "by the prompt", sum(r["prompt"] for r in x), "unseen", len(u), "%.0f%%" % (100 * len(u) / max(1, len(x))), "| jobs", len({r["job"] for r in x}), "with one unseen", len({r["job"] for r in u}))
    for n, _, _ in REPOS:
        x = [r for r in R if r["repo"] == n]; print("  ", n, "affected", len(x), "unseen", sum(not r["start"] and not r["prompt"] for r in x))
    B = {n: [not r["start"] and not r["prompt"] for r in R if r["repo"] == n] for n, _, _ in REPOS}; rnd = random.Random(1); s = []
    for _ in range(10000): d = [v for n in rnd.choices(list(B), k=len(B)) for v in B[n]]; s.append(sum(d) / max(1, len(d)))
    s.sort(); print("95%% interval, drawing whole repositories: %.0f to %.0f%%" % (100 * s[250], 100 * s[9749]))

def draw(keep, out):
    """14 jobs with an unseen note, 10 of the others, half from each size of store; what one lacks the other fills."""
    J, rows = {j["n"]: j for j in jobs(keep)}, [r for r in json.load(open(keep + "/seen.json")) if r["id"]]; rnd = random.Random(20261226)
    un = {r["job"] for r in rows if not r["start"] and not r["prompt"]}; pick = []
    for pool, k in ((un, 14), ({r["job"] for r in rows} - un, 10)):
        by = {s: sorted(n for n in pool if J[n]["size"] == s) for s in (80, 300)}
        for v in by.values(): rnd.shuffle(v)
        got = by[80][:k // 2] + by[300][:k // 2]; rest = by[80][k // 2:] + by[300][k // 2:]; pick += got + rest[:k - len(got)]
    res = []
    for n in pick:
        j = J[n]; res.append({"name": f"{j['repo']}-{n}", "template": j["repo"], "store": "small" if j["size"] == 80 else "large", "unseen": n in un, "files": repo(keep, j["repo"])[0],
                              "task": j["request"], "changes": [{"note": r["note"], "id": r["id"], "lines": r["changes"], "dry": [k for k in ("start", "prompt") if r[k]]} for r in rows if r["job"] == n]})
    json.dump(res, open(out, "w"), indent=1, ensure_ascii=False); print("drawn", len(res), "with an unseen note", sum(r["unseen"] for r in res), [r["name"] for r in res])

def score(keep, results, arm):
    """Asks which notes the session did make untrue (told nothing of what became of them), and counts those that stayed as they were."""
    R = [r for r in json.load(open(results)) if r["arm"] == arm]; p, items = TRUTH, []
    for k, r in enumerate(R, 1):
        files = {l["file"] for c in r["changes"] for l in c["lines"]}
        hunks = [h for h in re.split(r"(?m)^(?=diff --git )", r["diff"]) if any(f in h or os.path.basename(f) in h.split("\n")[0] for f in files)]
        p += f"##### Change {k}\n" + "".join(hunks)[:14000] + "\nNotes:\n"
        for c in r["changes"]: items.append((r, c)); p += f"[{len(items)}] {c['note']}\n"
    v = dict(re.findall(r"^\[?(\d+)\]?[ .:]+(TRUE|FALSE)", claude(keep, p, f"truth-{arm}"), re.M)); rows = []
    for i, (r, c) in enumerate(items, 1):
        c["untrue"] = v.get(str(i)) == "FALSE"; c["seen"] = c["start"] or c["prompt"]
        rows.append((r, c)); print(r["name"], "SEEN  " if c["seen"] else "UNSEEN", "found by the agent" if c["tool"] and not c["seen"] else "", "line gone" if c["did"] else "line stands", v.get(str(i)), "| LEFT" if c["live"] else "| corrected", "|", c["note"][:110])
    for g, name in ((False, "unseen"), (True, "seen")):
        x = [(r, c) for r, c in rows if c["untrue"] and c["seen"] == g]; k, n = sum(c["live"] for _, c in x), len(x)
        if n: q, d = k / n, 1 + 3.8416 / n; m, w = (q + 1.9208 / n) / d, 1.96 * (q * (1 - q) / n + 3.8416 / 4 / n / n) ** .5 / d; print(f"{arm} {name}: left outdated {k} of {n} = {100 * q:.0f}% ({100 * (m - w):.0f} to {100 * (m + w):.0f}), in {len({r['name'] for r, _ in x})} sessions, {len({r['name'].rsplit('-', 1)[0] for r, _ in x})} repositories")
    json.dump([{"name": r["name"], **c} for r, c in rows], open(f"{keep}/score-{arm}.json", "w"), indent=1, ensure_ascii=False)

if __name__ == "__main__":
    step, keep = sys.argv[1:3]; os.makedirs(keep, exist_ok=True)
    if step == "write":
        for n, k, about in REPOS: claude(keep, WRITE % (about, "12 to 14" if k == 80 else "18 to 22", k), f"repo-{n}"); f, m = repo(keep, n); print(n, len(f), "files", len(m), "notes", flush=True)
    if step == "jobs":
        for a, b in pairs(): claude(keep, JOBS + "\n".join(shown(x[0], repo(keep, x[0])[0]) for x in (a, b)), f"jobs-{a[0]}")
        for j in jobs(keep): print(j["n"], j["repo"], len(j["changes"]), "unplaced", j["unplaced"], j["request"][:110])
    if step == "judge":
        about = {r[0]: r[2] for r in REPOS}; claude(keep, JUDGE + "\n\n".join(f"[{j['n']}] ({about[j['repo']]})\n{j['request']}" for j in jobs(keep)), "judge"); print(open(keep + "/judge.txt").read())
    if step == "label":
        bad = odd(keep)
        for a, b in pairs():
            p = LABEL
            for x in (a, b):
                p += f"##### {x[2]}\nNotes:\n" + "".join(f"{i}. {t}\n" for i, t in enumerate(repo(keep, x[0])[1], 1)) + "\nJobs in it:\n"
                p += "".join(f"job {j['n']}: {j['request']}\n" + "".join(f"  line {i} in {c['file']}: `{c['line'].strip()}` becomes: {c['becomes']}\n" for i, c in enumerate(j["changes"], 1)) for j in jobs(keep) if j["repo"] == x[0] and j["n"] not in bad) + "\n"
            claude(keep, p, f"label-{a[0]}")
        for n, v in sorted(affected(keep).items()): print(n, *[f"\n    {t[:120]} | {c['line'].strip()[:60]} > {c['becomes'][:40]}" for t, c in v])
    if step == "seen": seen(keep, *sys.argv[3:6])
    if step == "score": score(keep, *sys.argv[3:5])
    if step == "draw": draw(keep, sys.argv[3])
