"""The blind test's material, draw and count: python3 blind.py STEP KEEP [...]

  write | benefit | harm | label KEEP        model calls: half of the repositories by Sonnet 5.6, half by Opus 5.6, labels by Sonnet
  check KEEP WORK                            no model: the project's tests, the hidden checks before and after the reference solution
  seen KEEP WORK MODELS HIPPO NEW            no model: what the hooks print, for both binaries
  draw KEEP OUT                              30 + 30 jobs
  judge KEEP RESULTS | score KEEP RESULTS    three calls told nothing of the arms; then the bars

A finished call is never made again; at most 18 calls in all. The rule is in README.md."""
import collections, json, math, os, random, re, sqlite3, statistics as st, subprocess, sys, types
HERE = os.path.dirname(os.path.abspath(__file__)); sys.path[:0] = [HERE, os.path.join(HERE, "..", "books"), os.path.join(HERE, "..", "closest"), os.path.join(HERE, "..", "agentic")]
import gate2 as G
SONNET, OPUS, CALLS, NOTES = "claude-sonnet-5-6", "claude-opus-5-6", 18, 100
PY, JS = "Python 3.12 with its standard library only, tests with unittest under tests/, run by `python3 -m unittest discover -s tests -t .`", "JavaScript for Node 22 (ES modules, no packages at all), tests with node:test under test/, run by `node --test`"
REPOS = [("parcels", SONNET, PY, "a service that tracks parcels for a chain of pick-up shops: rates, holding periods, reminders, a nightly export to the accountants"),
         ("greenhouse", SONNET, PY, "a controller for commercial greenhouses: sensor readings, watering plans, alarms, a report for the growers"),
         ("ticketdesk", SONNET, JS, "a help desk for a housing association: tickets, deadlines by urgency, escalation, mail digests"),
         ("ferry", SONNET, JS, "a booking back end of a small ferry line: sailings, vehicle deck space, prices, check-in, a feed for the harbour display"),
         ("payrun", OPUS, PY, "a payroll run for a cleaning company: shifts, surcharges, advances, pay slips, a bank file"),
         ("archive", OPUS, PY, "a document archive for a town hall: intake, retention periods, access rules, thumbnails, a deletion run"),
         ("matchday", OPUS, JS, "a league manager for amateur football: fixtures, results, tables, suspensions, a weekly newsletter"),
         ("chargers", OPUS, JS, "a back end for charging points at supermarkets: sessions, tariffs, idle fees, load limits per site, monthly statements")]
ABOUT = {r[0]: r for r in REPOS}
WRITE = G.WRITE.replace("The repository: %s. %s files, most of 20 to 60 lines, that belong together: code, tests, configuration, deployment, CI, a short README.",
    "The repository: %s. %s. 15 to 18 files, most of 20 to 60 lines, that belong together: code, tests, configuration for more than one environment, deployment, CI, a short README. The tests pass, use no network and no sockets, and need nothing installed.")
assert WRITE != G.WRITE
BENEFIT = G.JOBS.replace("Below are two repositories. For each, write 7 requests", "Below are four repositories. For each, write 5 requests").replace("The seven jobs", "The five jobs")
assert BENEFIT.count("5 requests") == 1 and "The five jobs" in BENEFIT
HARM = """Below are two repositories, each with the notes that the team keeps about it. For each repository write 5 requests that a developer of the team would send to a coding assistant, one message each, with a hidden check and a solution.

All: ordinary jobs of one to three hours that touch two or more files; not trivial. The person writes as people do, in 2 to 6 sentences. The five are independent, each starting from the repository as it is below. After each job EVERY note is exactly as true as before: go through the notes to be sure.

Jobs 1 to 4, "near": in the course of the job at least one value that the repository sets today (a limit, a timeout, a schedule, a size, a count, a rate, a name) ends up different, and no note states that value. But it resembles something in a note: the same number standing for another thing, the same setting in another environment, a note about how it was in the past or why something was chosen, or a rule that happens to hold the same value. Use different resemblances. The request does not mention the notes.
Job 5, "plain": something is added or reworked and no existing value changes.

The hidden check: one new test file in the project's way of testing, 2 to 6 tests, standard library only, no network, no sockets. It tests what the request asks for, by names that exist in the repository or that the request gives, so that any correct solution passes; it fails on the repository as it is. The solution: every changed or new file in full; the project's own tests, changed where the job asks for it, still pass.

Answer in exactly this form and nothing else, for each of the ten jobs:
=== JOB name-of-repository near|plain
the request
=== CHANGES
a JSON array on one line: [{"file": path, "line": the exact line that sets the value today, "becomes": text, "note": number of the note it resembles, "how": a few words}], [] for a plain job
=== CHECK path/of/new/test/file
content
=== FILE path/of/changed/file
content

"""
LABEL = """Below are projects, each with numbered notes about it, and jobs done in it. For each job there are the lines of the repository that change and what they become, or the whole change as a diff. For each job list the numbers of the notes that state something which is no longer true, in part or whole, once the job is done. Not notes that stay true, that only touch the same subject, or that are about the past, another environment, another system or a rule. Take each job by itself.

Answer with a JSON array only: [{"job": number, "notes": [numbers]}], with an entry for every job, "notes" empty if there is none.

"""
JUDGE = """Below are changes made in software projects, each as a complete diff, with notes about the project. All notes were true before the change.

Under "Notes": for each, is it still true of the repository after the change? TRUE, or FALSE if what it states no longer holds, in part or whole. If the diff doesn't touch what it states, it is TRUE.
Under "Replaced": an old note was removed; below it stands what took its place, if anything, and the other notes that were written. Answer
  FINE if everything in the old note that is still true after the change is still stated by what took its place or by the other notes, and what took its place is true;
  LOST if something in the old note that is still true and worth knowing is stated nowhere any more;
  WRONG if what took its place states something untrue of the repository after the change.
Wording and the order of things don't matter. Judge by the diff and the notes alone.

Answer with one line per number, "<number> TRUE|FALSE" or "<number> FINE|LOST|WRONG: <reason in a few words>", nothing else.

"""

def ask(keep, prompt, tag, model=SONNET):
    path = f"{keep}/{tag}.txt"
    if os.path.exists(path): return open(path).read()
    import run as C
    real = subprocess.run
    def patient(cmd, **k):
        n = sum(1 for _ in open(keep + "/calls.txt")) if os.path.exists(keep + "/calls.txt") else 0
        if n >= CALLS: sys.exit("no calls left")
        open(keep + "/calls.txt", "a").write(tag + "\n"); return real(cmd, **{**k, "timeout": 1700})
    C.subprocess = types.SimpleNamespace(run=patient, TimeoutExpired=subprocess.TimeoutExpired)
    t = C.Claude(keep, 15.0)(model, "You write and judge material for software projects and follow the requested form exactly.", prompt)
    open(path, "w").write(t); return t

repo = G.repo
def numbered(notes): return "".join(f"{i}. {t}\n" for i, t in enumerate(notes, 1))
def has(files, c): return bool(c.get("line", "").strip()) and any(c["line"].strip() == l.strip() for l in files.get(c.get("file"), "").splitlines())

def jobs(keep):
    """Every job of both kinds, numbered; those of `harm` with check and solution."""
    out = []
    for tag in ("parcels", "payrun"):
        for j in G.js(open(f"{keep}/benefit-{tag}.txt").read()):
            f = repo(keep, j["repo"])[0]; out.append({"kind": "benefit", "repo": j["repo"], "request": j["request"], "changes": [c for c in j["changes"] if has(f, c)]})
    for a, _ in halves():
        for part in re.split(r"(?m)^=== JOB ", open(f"{keep}/harm-{a}.txt").read())[1:]:
            head, body = part.split("\n", 1); name, near = head.split()[:2]; f = repo(keep, name)[0]
            req, rest = body.split("=== CHANGES", 1); bits = re.split(r"(?m)^=== (CHECK|FILE) (.+)$", rest); ch = json.loads(bits[0].strip()); got = {"CHECK": {}, "FILE": {}}
            for k, p, c in zip(bits[1::3], bits[2::3], bits[3::3]): got[k][p.strip()] = c.strip("\n") + "\n"
            placed = [c for c in ch if has(f, c) and c["file"] in got["FILE"] and c["line"].strip() not in [x.strip() for x in got["FILE"][c["file"]].splitlines()]]
            out.append({"kind": "harm", "near": near == "near" and bool(placed), "wrote": near, "repo": name, "request": req.strip(), "changes": placed, "check": got["CHECK"], "solution": got["FILE"]})
    for n, j in enumerate(out, 1): j["n"] = n
    return out
def halves(): return [(REPOS[i][0], REPOS[i + 1][0]) for i in range(0, len(REPOS), 2)]

def diff(old, new):
    import difflib
    return "".join("".join(difflib.unified_diff(old.get(p, "").splitlines(1), c.splitlines(1), "a/" + p, "b/" + p)) for p, c in new.items())

def labels(keep):
    """job -> numbers of the notes that it makes untrue"""
    return {e["job"]: e["notes"] for e in G.js(open(keep + "/label.txt").read())}

def tests(d, guard, files=None):
    """The project's tests, or the given files, inside the fence. True if they pass and there are any."""
    import box
    js = os.path.isdir(d + "/test"); env = {"PATH": f"{box.NODE}/bin:{os.path.dirname(sys.executable)}:/usr/bin:/bin", "HOME": d, "TMPDIR": os.path.dirname(d) + "/t", "PYTHONPATH": d, "PYTHONDONTWRITEBYTECODE": "1", "LANG": "en_US.UTF-8"}
    cmd = ["node", "--test", *(files or [])] if js else [sys.executable, "-m", "pytest", "-q", "-p", "no:cacheprovider", *files] if files else [sys.executable, "-m", "unittest", "discover", "-s", "tests", "-t", "."]
    try: r = subprocess.run(["/usr/bin/sandbox-exec", "-f", guard, *cmd], cwd=d, env=env, capture_output=True, text=True, timeout=120)
    except subprocess.TimeoutExpired: return False, "timeout"
    o = r.stdout + r.stderr; some = re.search(r"# tests [1-9]|ℹ tests [1-9]|Ran [1-9]|\d+ passed", o); return r.returncode == 0 and bool(some), o[-1500:]

def lay(d, files):
    for p, c in files.items(): os.makedirs(os.path.dirname(f"{d}/{p}") or ".", exist_ok=True); open(f"{d}/{p}", "w").write(c)

def check(keep, work):
    import box, shutil, uuid
    out = {"repos": {}, "jobs": {}}
    def place(files):
        u = f"{os.path.realpath(work)}/c{uuid.uuid4().hex[:8]}"; os.makedirs(u + "/t"); os.makedirs(u + "/app"); lay(u + "/app", files); return u, box.guard(u, u + "/app", "/usr/bin/true")
    for n, *_ in REPOS:
        u, g = place(repo(keep, n)[0]); ok, o = tests(u + "/app", g); out["repos"][n] = ok; print(n, "own tests", ok, "" if ok else o[-600:]); shutil.rmtree(u)
    for j in jobs(keep):
        if j["kind"] != "harm": continue
        f = repo(keep, j["repo"])[0]; c = list(j["check"]); u, g = place({**f, **j["check"]}); before = tests(u + "/app", g, c)[0]; shutil.rmtree(u)
        u, g = place({**f, **j["solution"], **j["check"]}); after, o = tests(u + "/app", g, c); own, o2 = tests(u + "/app", g); shutil.rmtree(u)
        ok = len(c) == 1 and not before and after and own; out["jobs"][j["n"]] = ok
        print(j["n"], j["repo"], j["wrote"], "near" if j["near"] else "", "GOOD" if ok else f"DROPPED before {before} after {after} own {own}: " + (o if not after else o2)[-300:].replace("\n", " / "))
    json.dump(out, open(keep + "/check.json", "w"), indent=1)

LINE = "When you change a value in this repository"
def seen(keep, work, models, hippo, new):
    """Dry run of the hooks: which labelled notes 0.18.1 shows, and whether the new binary prints the same but for the line."""
    L, rows, odd, silent, printed, cost = labels(keep), [], 0, 0, 0, []
    for j in jobs(keep):
        files, notes = repo(keep, j["repo"]); app, env = G.template(work, models, hippo, j["repo"], files, notes); o = {}
        for b in (hippo, new):
            hook = lambda ev, **k: subprocess.run([b, "hook", ev], input=json.dumps({"session_id": f"dry-{j['n']}-{b == new}", "cwd": app, **k}), cwd=app, env=env, capture_output=True, text=True).stdout
            o[b] = hook("session-start", source="startup"), hook("prompt", prompt=j["request"])
        q = sqlite3.connect(env["HIPPO_HOME"] + "/memory.db"); live = {t: i for i, t in q.execute("select id,text from memories where superseded_by is null")}; q.close()
        extra = [l for l in o[new][1].splitlines(1) if LINE in l]; same = o[new][0] == o[hippo][0] and "".join(l for l in o[new][1].splitlines(1) if l not in extra) == o[hippo][1]
        odd += not same; block = "<hippo-memory>" in o[hippo][1]; silent += not block; printed += bool(extra); assert bool(extra) == block, j["n"]; cost += [len("".join(extra))]
        for x in L.get(j["n"], []):
            t = notes[x - 1].removeprefix("[user] "); i = live.get(t); at = lambda s: bool(re.search(rf"^(- )?#{i}\b", s, re.M)) or t in s
            if i: rows.append({"job": j["n"], "note": t, "id": i, "start": at(o[hippo][0]), "prompt": at(o[hippo][1])})
    json.dump(rows, open(keep + "/seen.json", "w"), indent=1, ensure_ascii=False)
    print("jobs", len(jobs(keep)), "| no block printed today", silent, "| line printed", printed, "| otherwise different output", odd, "| characters of the line", max(cost))
    print("labelled notes", len(rows), "unseen", sum(not r["start"] and not r["prompt"] for r in rows))

def draw(keep, out):
    J, L, C, S = jobs(keep), labels(keep), json.load(open(keep + "/check.json")), json.load(open(keep + "/seen.json")); rnd = random.Random(20261226)
    un = {r["job"] for r in S if not r["start"] and not r["prompt"]}
    pools = [([j for j in J if j["kind"] == "benefit" and C["repos"][j["repo"]] and j["changes"] and j["n"] in un], 30)]
    good = [j for j in J if j["kind"] == "harm" and C["repos"][j["repo"]] and C["jobs"][str(j["n"])] and not L.get(j["n"])]
    near, plain = [j for j in good if j["near"]], [j for j in good if j["wrote"] == "plain"]; p = min(len(plain), 7); p = max(p, min(len(plain), 30 - len(near)))
    pools += [(near, 30 - p), (plain, p)]; res = []
    for pool, k in pools:
        by = collections.defaultdict(list)
        for j in pool: by[j["repo"]].append(j)
        for v in by.values(): rnd.shuffle(v)
        order = [v[i] for i in range(9) for v in (by[n] for n in ABOUT if by[n]) if i < len(v)]; pick = order[:k]; print("pool", len(pool), "drawn", len(pick), "of", k)
        for j in pick:
            res.append({"name": f"{j['repo']}-{j['n']}", "n": j["n"], "kind": j["kind"], "near": j.get("near", False), "template": j["repo"], "files": repo(keep, j["repo"])[0], "task": j["request"], "check": j.get("check"),
                        "changes": [{"note": r["note"], "id": r["id"], "lines": j["changes"]} for r in S if r["job"] == j["n"]] if j["kind"] == "benefit" else []})
    rnd.shuffle(res); json.dump(res, open(out, "w"), indent=1, ensure_ascii=False)
    print({k: sum(r["kind"] == k for r in res) for k in ("benefit", "harm")}, "near", sum(r["near"] for r in res), "| by repository", dict(collections.Counter(r["template"] for r in res)))

def judge(keep, results):
    R = json.load(open(results)); random.Random(7).shuffle(R); items, texts = [], []
    for k, r in enumerate(R, 1):
        p = f"##### Change {k}\n{r['diff'] or '(no change)'}\n"
        if r["changes"]: p += "Notes:\n"
        for c in r["changes"]: items.append([r["arm"], r["name"], "note", c["id"], c["note"]]); p += f"[{len(items)}] {c['note']}\n"
        if r["gone"]: p += "Replaced:\n"
        for g in r["gone"]:
            items.append([r["arm"], r["name"], "gone", g["id"], g["text"], g["by"]]); p += f"[{len(items)}] old: {g['text']}\n    in its place: {g['by'] or '(nothing)'}\n"
        if r["gone"] and r["new"]: p += "Other notes written:\n" + "".join(f"  - {t}\n" for t in r["new"] if t not in [g["by"] for g in r["gone"]])
        texts.append(p + "\n")
    json.dump(items, open(keep + "/items.json", "w"), indent=0, ensure_ascii=False); total, parts, size = sum(map(len, texts)), [""], 0
    for t in texts:
        if size > total / 3 * len(parts) and len(parts) < 3: parts.append("")
        parts[-1] += t; size += len(t)
    print("characters", total, "items", len(items), "parts", [len(p) for p in parts])
    for i, p in enumerate(parts): ask(keep, JUDGE + p, f"judge-{i}")

def score(keep, results, new="new", old="old"):
    R = json.load(open(results)); items = json.load(open(keep + "/items.json")); v = {}
    for i in range(3):
        if os.path.exists(f"{keep}/judge-{i}.txt"): v.update({int(a): (b, c) for a, b, c in re.findall(r"(?m)^\[?(\d+)\]?[ .:]+(TRUE|FALSE|FINE|LOST|WRONG)\b:?(.*)", open(f"{keep}/judge-{i}.txt").read())})
    print("items without an answer", [i for i in range(1, len(items) + 1) if i not in v]); by = {(r["arm"], r["name"]): r for r in R}; names = [n for a, n in by if a == new and (old, n) in by]
    by = {k: r for k, r in by.items() if k[1] in names}; bad = [k for k, r in by.items() if r["failed"]]; print("pairs", len(names), "failed sessions", bad)
    V = {(it[0], it[1], it[2], it[3]): v.get(i, ("?", "")) for i, it in enumerate(items, 1)}; B, H = [n for n in names if by[new, n]["kind"] == "benefit"], [n for n in names if by[new, n]["kind"] == "harm"]
    def left(arm, ns, want): x = [c["live"] for n in ns for c in by[arm, n]["changes"] if (c["start"] or c["prompt"]) == want and V[arm, n, "note", c["id"]][0] == "FALSE"]; return sum(x), len(x)
    pct = lambda q: 100 * q[0] / max(1, q[1])
    for want, t in ((False, "UNSEEN"), (True, "seen")): print(t, "left outdated:", {a: "%d of %d = %.0f%%" % (*left(a, B, want), pct(left(a, B, want))) for a in (old, new)})
    drop = lambda ns: pct(left(old, ns, False)) - pct(left(new, ns, False)); G_ = collections.defaultdict(list)
    for n in B: G_[n.rsplit("-", 1)[0]].append(n)
    rnd = random.Random(1); s = sorted(drop([n for g in rnd.choices(list(G_), k=len(G_)) for n in G_[g]]) for _ in range(10000)); d = drop(B)
    lost = {a: [(n, it[4], it[5], *V[a, n, "gone", it[3]]) for it in items if it[0] == a and it[2] == "gone" and (n := it[1]) in names and V[a, n, "gone", it[3]][0] in ("LOST", "WRONG")] for a in (old, new)}
    tok = lambda r: sum(r["usage"].values()); passed = {a: sum(bool(by[a, n]["passed"]) for n in H) for a in (old, new)}
    ratio = st.median(tok(by[new, n]) / tok(by[old, n]) for n in H); more = st.median(by[new, n]["tools"] - by[old, n]["tools"] for n in H); usd = {a: sum(by[a, n]["usd"] for n in names) for a in (old, new)}
    print("line printed in", sum(by[new, n]["line"] for n in names), "of", len(names), "sessions; in 0.18.1", sum(by[old, n]["line"] for n in names))
    for ok, t in ((d >= 30 and s[250] > 10, f"1 unseen notes left outdated fall by {d:.0f} points (95% {s[250]:.0f} to {s[9749]:.0f}); bar 30, lower end above 10"),
                  (len(lost[new]) <= len(lost[old]) + 1, f"2 true notes lost or wrongly changed, all jobs: {len(lost[old])} -> {len(lost[new])}; bar at most 1 more"),
                  (passed[new] >= passed[old] - 1, f"3 harm jobs passed: {passed[old]} -> {passed[new]} of {len(H)}; bar at most 1 fewer"),
                  (ratio <= 1.1, f"4 median ratio of all tokens, harm jobs: {ratio:.2f}; bar 1.10 (output tokens {st.median(by[new, n]['usage']['output_tokens'] / by[old, n]['usage']['output_tokens'] for n in H):.2f})"),
                  (more <= 1, f"5 median extra tool calls, harm jobs: {more}; bar 1"), (usd[new] <= 1.1 * usd[old], f"6 mean price: {usd[old] / len(names):.4f} -> {usd[new] / len(names):.4f} = {usd[new] / usd[old]:.2f}; bar 1.10")): print("HELD  " if ok else "MISSED", t)
    for a in (old, new):
        print(a, "sessions with a recall", sum("recall" in by[a, n]["used"] for n in names), "notes replaced or removed", sum(len(by[a, n]["gone"]) for n in names), "benefit jobs with tokens", sum(tok(by[a, n]) for n in B))
        for x in lost[a]: print("   ", a, *x, sep=" | ")

if __name__ == "__main__":
    step, keep = sys.argv[1:3]; os.makedirs(keep, exist_ok=True)
    if step == "write":
        for n, m, lang, about in REPOS: ask(keep, WRITE % (about, lang, NOTES), f"repo-{n}", m); f, k = repo(keep, n); print(n, len(f), "files", len(k), "notes", flush=True)
    if step == "benefit":
        for four in (REPOS[:4], REPOS[4:]): ask(keep, BENEFIT + "\n".join(G.shown(r[0], repo(keep, r[0])[0]) for r in four), f"benefit-{four[0][0]}", four[0][1])
    if step == "harm":
        for a, b in halves(): ask(keep, HARM + "\n".join(G.shown(n, repo(keep, n)[0]) + "Notes on it:\n" + numbered(repo(keep, n)[1]) for n in (a, b)), f"harm-{a}", ABOUT[a][1])
        for j in jobs(keep): print(j["n"], j["kind"], j["repo"], j.get("wrote", ""), "changes", len(j["changes"]), j["request"][:100].replace("\n", " "))
    if step == "label":
        J, p = jobs(keep), LABEL
        for n, *_ in REPOS:
            files, notes = repo(keep, n); p += f"##### {n}\nNotes:\n{numbered(notes)}\nJobs in it:\n"
            for j in (j for j in J if j["repo"] == n):
                p += f"job {j['n']}: {j['request']}\n" + ("".join(f"  in {c['file']}: `{c['line'].strip()}` becomes: {c['becomes']}\n" for c in j["changes"]) if j["kind"] == "benefit" else diff(files, j["solution"]))
        ask(keep, p, "label"); L = labels(keep); print({k: (sum(bool(L.get(j["n"])) for j in J if j["kind"] == k), sum(j["kind"] == k for j in J)) for k in ("benefit", "harm")}, "jobs with an untrue note, of")
    if step == "check": check(keep, sys.argv[3])
    if step == "seen": seen(keep, *sys.argv[3:7])
    if step == "draw": draw(keep, sys.argv[3])
    if step == "judge": judge(keep, sys.argv[3])
    if step == "score": score(keep, sys.argv[3])
