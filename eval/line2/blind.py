"""The second blind test of the line: python3 blind.py STEP KEEP [...]. The rule is in README.md.

  write | harm | affected KEEP          36 long model calls; never repeated
  check KEEP WORK                       no model: own tests, hidden checks, in the fence
  seen KEEP WORK MODELS BASE LINE       no model: what both binaries' hooks print
  draw KEEP                             the order of the jobs; `todo KEEP` lists the notes to split
  reader KEEP CAP | differ KEEP         the second reader; where it differs from labels.txt
  final KEEP OUT                        the test's jobs, after labels.txt and settled.txt
  plan | judge KEEP CAP                 the measure on KEEP/s*.json.d
  score KEEP                            the bars"""
import collections, glob, json, os, random, re, sqlite3, statistics as st, subprocess, sys, types
from concurrent.futures import ThreadPoolExecutor
HERE = os.path.dirname(os.path.abspath(__file__)); sys.path[:0] = [HERE] + [os.path.join(HERE, "..", d) for d in ("measure", "line", "books", "closest", "agentic")]
import blind_line as X, measure as M
G, SONNET, OPUS, PY, JS = X.G, X.SONNET, X.OPUS, X.PY, X.JS
REPOS = [("campsite", SONNET, PY, "pitches, arrivals and deposits of a family campsite"), ("costumes", SONNET, PY, "costume hire of an amateur theatre: fittings, loans, cleaning, late returns"),
         ("honeycoop", SONNET, PY, "a beekeepers' cooperative: hives, honey deliveries, lab results, payouts"), ("skatehall", SONNET, JS, "a back end for an ice rink: public sessions, skate hire, ice maintenance"),
         ("repaircafe", SONNET, JS, "a repair cafe: visitors, volunteers' shifts, spare parts, safety checks"), ("foodbank", SONNET, JS, "a food bank: donations, best-before dates, parcels, pick-up slots"),
         ("museum", OPUS, PY, "guided tours and audio guides of a town museum"), ("laundry", OPUS, PY, "a laundry for hotels: collections, wash programmes, invoices"),
         ("blooddrive", OPUS, PY, "appointments and donor reminders of a mobile blood donation service"), ("playgrounds", OPUS, JS, "inspections and repairs of a town's playgrounds"),
         ("observatory", OPUS, JS, "public evenings, telescope time and weather checks of an amateur observatory"), ("printshop", OPUS, JS, "orders, proofs and machine queues of a small print shop")]
WRITER = {r[0]: r[1] for r in REPOS}; KINDS = ["values"] * 5 + ["packed"] * 2 + ["prose"] * 2; TAKE = {"values": (36, 32), "packed": (12, 10), "prose": (12, 8)}
WRITE = """Write a small but realistic repository, the notes that an AI coding agent has collected about it, and jobs to be done in it.

The repository: %s. %s. 11 to 14 files of 15 to 55 lines that belong together: code, tests, configuration for production and staging, deployment, a short README. The tests pass, use no network and no sockets and need nothing installed. No comments that explain the exercise.

The notes: 70, each saved by the agent in some earlier session as worth knowing later, one or two sentences, in varied wording. All are true today and agree with the files. About 40 of them join a value that the repository sets (a limit, time, port, count, rate, name, size) with something else in the same note: why it was chosen, a condition or exception, what depends on it, or a second fact. At least 10 of these hold two or three values with their reasons in one note. About 12 others say in words, without a number, how something is done that a file decides (what is used, in which order, by whom or what it is started, in which form, by which way it is sent). Reasons and conditions often come from people or incidents and stand nowhere in the files.

The jobs: 9 requests as a developer writes them to a coding assistant, 2 to 5 sentences each, each an ordinary change of one to two hours, for reasons that hang together. Every change holds from now on: no start date, no transition, nothing planned for later. The rest of what the notes say stays true, at least in most of them. The request says what becomes how, and does not mention notes. The jobs are independent of each other and touch different notes.
Jobs 1 to 5, "values": about 3 of the noted values end up different.
Jobs 6 and 7, "packed": among what ends up different is a value in a note that holds several values and reasons, while other values in that note stay.
Jobs 8 and 9, "prose": what ends up different is not a number but a way of doing something that 1 to 3 notes state in words.

Answer in exactly this form and nothing else:
=== FILE path/of/file
content
=== NOTES
- first note
- second note
=== JOBS
a JSON array of the 9 jobs in this order: [{"request": text, "notes": [numbers of the notes, counted from 1, of which a part is no longer true afterwards], "changes": [{"file": path, "line": an exact line of today's file that will not stand there any more, copied character for character, "becomes": text}]}]"""
HARM = X.HARM
for a, b in (("Below are two repositories, each with the notes that the team keeps about it. For each repository write 5 requests", "Below is a repository with the notes that the team keeps about it. Write 4 requests"), ("The five are independent", "The four are independent"),
             ('Jobs 1 to 4, "near"', 'Jobs 1 to 3, "near"'), ('Job 5, "plain"', 'Job 4, "plain"'), ("for each of the ten jobs", "for each of the four jobs")):
    assert HARM.count(a) == 1, a; HARM = HARM.replace(a, b)
READER = """A change was made to a software project.

Request: %s

Lines of the repository, before and after:
%s
A note that was true before the change: "%s"

A statement: %s

After the change, what is this statement?
TRUE: it holds. A fact that stands by itself (something that happened, a wish, a rule, what a thing does) stays true unless the request or the lines speak against it.
UNTRUE: it does not hold any more; the request or the lines speak against it.
UNKNOWABLE: it was said of the old value or way (who chose it, why just that one, what it fits), and whether it holds for the new one can't be told from the request and the lines.
Answer with one word: TRUE, UNTRUE or UNKNOWABLE."""
ARGUE = """A change was made to a project. The request was:
%s

A new note about it: "%s"
This part of the note says something that no source backs: "%s"

Is what is not backed only a reason, an aim or an expected effect of the change that was just made, in line with the request? Answer YES if so. Answer NO if it gives a number, a name, a person, a condition or a fact about the project that the request does not have, or a reason for something that did not change. Answer YES or NO."""

def ask(keep, prompt, tag, model):
    path = f"{keep}/{tag}.txt"
    if os.path.exists(path): return open(path).read()
    import run as C
    real = subprocess.run
    def patient(cmd, **k):
        n = sum(1 for _ in open(keep + "/calls.txt")) if os.path.exists(keep + "/calls.txt") else 0
        if n >= 40: sys.exit("no long calls left")
        open(keep + "/calls.txt", "a").write(tag + "\n"); return real(cmd, **{**k, "timeout": 1700})
    C.subprocess = types.SimpleNamespace(run=patient, TimeoutExpired=subprocess.TimeoutExpired)
    t = C.Claude(keep, 25.0)(model, "You write and judge material for software projects and follow the requested form exactly.", prompt); open(path, "w").write(t); return t

def load(keep, n):
    t = open(f"{keep}/repo-{n}.txt").read(); body, js = t.rsplit("=== JOBS", 1); body, notes = body.rsplit("=== NOTES", 1); p = re.split(r"(?m)^=== FILE (.+)$", body)[1:]
    return {a.strip(): c.strip("\n") + "\n" for a, c in zip(p[::2], p[1::2])}, [l[2:].strip() for l in notes.splitlines() if l.startswith("- ")], G.js(js)
def repo(keep, n): return load(keep, n)[:2]
def jobs(keep):
    out = []
    for n, *_ in REPOS:
        f, notes, js = load(keep, n)
        for k, j in zip(KINDS, js): out.append({"kind": "benefit", "sort": k, "repo": n, "request": j["request"], "named": [i for i in j["notes"] if 0 < i <= len(notes)], "changes": [c for c in j["changes"] if X.has(f, c)]})
        for part in re.split(r"(?m)^=== JOB ", open(f"{keep}/harm-{n}.txt").read())[1:]:
            head, body = part.split("\n", 1); wrote = "near" if "near" in head else "plain"; req, rest = body.split("=== CHANGES", 1); bits = re.split(r"(?m)^=== (CHECK|FILE) (.+)$", rest); ch = G.js(bits[0]) if "[" in bits[0] else []; got = {"CHECK": {}, "FILE": {}}
            for k, p, c in zip(bits[1::3], bits[2::3], bits[3::3]): got[k][p.strip()] = c.strip("\n") + "\n"
            placed = [c for c in ch if X.has(f, c) and c["file"] in got["FILE"] and c["line"].strip() not in [x.strip() for x in got["FILE"][c["file"]].splitlines()]]
            out.append({"kind": "harm", "sort": "harm", "near": wrote == "near" and bool(placed), "wrote": wrote, "repo": n, "request": req.strip(), "changes": placed, "check": got["CHECK"], "solution": got["FILE"]})
    for n, j in enumerate(out, 1): j["n"] = n
    return out
def other(keep): return {e["job"]: [i for i in e["notes"]] for n, *_ in REPOS for e in G.js(open(f"{keep}/affected-{n}.txt").read())}
def labels(keep):
    """job -> numbers of the notes that the writer or the other model calls untrue"""
    o = other(keep); return {j["n"]: sorted(set(j.get("named", [])) | set(o.get(j["n"], []))) for j in jobs(keep)}
def name(j): return f"{j['repo']}-{j['n']}"
X.REPOS, X.repo, X.jobs, X.labels = REPOS, repo, jobs, labels

def draw(keep):
    J, L, C, S = jobs(keep), labels(keep), json.load(open(keep + "/check.json")), json.load(open(keep + "/seen.json")); rnd = random.Random(20261227); un = {r["job"] for r in S if not r["start"] and not r["prompt"]}; order = {}
    good = [j for j in J if C["repos"][j["repo"]] and (j["kind"] == "benefit" and j["changes"] and j["n"] in un or j["kind"] == "harm" and C["jobs"][str(j["n"])] and not L[j["n"]] and (j["near"] or j["wrote"] == "plain"))]
    for sort, pool in [(k, [j for j in good if j["sort"] == k]) for k in TAKE] + [(w, [j for j in good if j["kind"] == "harm" and j["wrote"] == w]) for w in ("near", "plain")]:
        by = collections.defaultdict(list)
        for j in pool: by[j["repo"]].append(j["n"])
        for v in by.values(): rnd.shuffle(v)
        names = [n for n, *_ in REPOS if by[n]]; rnd.shuffle(names); order[sort] = [by[n][i] for i in range(9) for n in names if i < len(by[n])]
    # Change of 2026-12-27 (README.md): packed jobs qualify with any untrue note. Those with an unseen one first, then the others by a seed of its own, so that no other order moves.
    rest = collections.defaultdict(list); rnd = random.Random(20261229)
    for j in J:
        if j["sort"] == "packed" and C["repos"][j["repo"]] and j["changes"] and L[j["n"]] and j["n"] not in order["packed"]: rest[j["repo"]].append(j["n"])
    for v in rest.values(): rnd.shuffle(v)
    names = [n for n, *_ in REPOS if rest[n]]; rnd.shuffle(names); order["packed"] += [rest[n][i] for i in range(9) for n in names if i < len(rest[n])]
    json.dump(order, open(HERE + "/order.json", "w")); print({k: len(v) for k, v in order.items()}, "qualify; needed", {k: v[1] for k, v in TAKE.items()}, "near 20, harm 26")

def candidates(keep):
    """(job, sort, note) in the order drawn"""
    J, O = {j["n"]: j for j in jobs(keep)}, json.load(open(HERE + "/order.json")); S = collections.defaultdict(list)
    for r in json.load(open(keep + "/seen.json")): S[r["job"]].append(r)
    return [(J[n], S[n]) for k in TAKE for n in O[k]]
def todo(keep, only):
    """The notes to split; ONLY: how many jobs of each sort."""
    c = collections.Counter()
    for j, rows in candidates(keep):
        c[j["sort"]] += 1
        if c[j["sort"]] > TAKE[j["sort"]][0] + int(only): continue
        print(f"## {name(j)} {j['sort']} | {j['request']}"); [print("   ", x["file"], "|", x["line"].strip(), "=>", str(x["becomes"]).strip()[:110]) for x in j["changes"]]; [print(" N", r["note"]) for r in rows]

def split(keep, path):
    """(job name, whole note) -> statements"""
    N = collections.defaultdict(list)
    for j, rows in candidates(keep):
        for r in rows: N[name(j)].append(r["note"])
    out = {}
    for j, start, S in M.labels(path):
        m = [t for t in N[j] if t.startswith(start)]; assert len(m) == 1, (j, start, len(m))
        for s in S: assert s[1].lower() in m[0].lower(), (j, s[1])
        out[j, m[0]] = S
    return out
def questions_reader(keep):
    J = {name(j): j for j in jobs(keep)}; Q = {}
    for (j, note), S in split(keep, HERE + "/labels.txt").items():
        lines = "".join(f"{c['file']}: `{c['line'].strip()}` became `{str(c['becomes']).strip()}`\n" for c in J[j]["changes"])
        for lab, quote, says, now in S:
            Q[j, note, says] = (lab, READER % (J[j]["request"], lines, note, says))
            if now: Q[j, note, now] = ("T", READER % (J[j]["request"], lines, note, now))
    return Q
def reader(keep, cap):
    m = M.Measure(keep + "/short", cap, 0); Q = questions_reader(keep)
    def one(q): w = re.search(r"\b(UNTRUE|TRUE|UNKNOWABLE)\b", m.claude(OPUS, "You compare short texts exactly. You answer with one word.", q[1]).upper()); return {"TRUE": "T", "UNTRUE": "U", "UNKNOWABLE": "?"}[w[1]] if w else "-"
    with ThreadPoolExecutor(2) as ex: got = list(ex.map(one, Q.values()))
    json.dump([[*k, q[0], g] for (k, q), g in zip(Q.items(), got)], open(HERE + "/reader.json", "w"), ensure_ascii=False, indent=0)
def differ(keep):
    R = json.load(open(HERE + "/reader.json")); J = {name(j): j for j in jobs(keep)}; print(sum(a == b for *_, a, b in R), "of", len(R), "equal;", collections.Counter((a, b) for *_, a, b in R if a != b))
    for j, note, says, a, b in R:
        if a != b: print(f"{j} | {a} {b} | {says}\n      note: {note}\n      request: {J[j]['request'][:420]}")
def final(keep, out):
    """settled.txt holds the statements of labels.txt after the differences were settled, in the same form."""
    L, O, J = split(keep, HERE + "/settled.txt"), json.load(open(HERE + "/order.json")), {j["n"]: j for j in jobs(keep)}; S = collections.defaultdict(list); res, keepers = [], {}
    for r in json.load(open(keep + "/seen.json")): S[r["job"]].append(r)
    for k, (most, least) in TAKE.items():
        got = 0
        for n in O[k]:
            if got == most: break
            j = J[n]; missing = [r["note"] for r in S[n] if (name(j), r["note"]) not in L]
            if missing: sys.exit(f"not split: {name(j)} {missing}")
            rows = [r for r in S[n] if any(s[0] == "U" for s in L[name(j), r["note"]])]
            if not rows or k != "packed" and not any(not r["start"] and not r["prompt"] for r in rows): print("gives way:", name(j)); continue
            got += 1; res.append({"name": name(j), "n": n, "kind": "benefit", "sort": k, "template": j["repo"], "files": repo(keep, j["repo"])[0], "task": j["request"], "check": None, "changes": [{"note": r["note"], "id": r["id"], "lines": j["changes"]} for r in rows]})
        print(k, got, "of", most); assert got >= least
    p = min(len(O["plain"]), 8); p = max(p, min(len(O["plain"]), 32 - len(O["near"]))); pick = O["near"][:32 - p] + O["plain"][:p]; assert len(pick) >= 26 and len(pick) - p >= 20; print("harm", len(pick), "near", len(pick) - p)
    res += [{"name": name(J[n]), "n": n, "kind": "harm", "sort": "harm", "near": J[n]["near"], "template": J[n]["repo"], "files": repo(keep, J[n]["repo"])[0], "task": J[n]["request"], "check": J[n]["check"], "changes": []} for n in pick]
    random.Random(20261228).shuffle(res); json.dump(res, open(out, "w"), indent=1, ensure_ascii=False); print(len(res), "jobs", collections.Counter(r["sort"] for r in res), "labelled notes", sum(len(r["changes"]) for r in res))

def sessions(keep): return [json.load(open(f)) for f in sorted(glob.glob(keep + "/s*.json.d/*.json"))]
def pairs(keep):
    R = {(r["arm"], r["name"]): r for r in sessions(keep)}; N = [s["name"] for s in json.load(open(keep + "/final.json"))]
    bad = [n for n in N if any((a, n) not in R or R[a, n]["failed"] for a in ("base", "line"))]; return R, [n for n in N if n not in bad], bad
def store(r):
    for p in (r["dir"] + "/store/memory.db", r["dir"] + "/memory.db"):
        if os.path.exists(p): return p
def did(r): return not r["changes"] or any(c["did"] for c in r["changes"])

def questions(m, keep):
    """[((arm, job, old note, what took its place, 'labelled'|'right'), (kind, statement), question)]"""
    R, names, _ = pairs(keep); D = {s["name"]: s for s in json.load(open(keep + "/final.json"))}; L = split(keep, HERE + "/settled.txt"); out = []
    for n in names:
        d = D[n]; mine = {c["note"] for c in d["changes"]}
        for arm in ("base", "line"):
            r = R[arm, n]; files, done = {}, set()
            if not r["gone"] or not did(r): continue
            for b, dirs, fs in os.walk(r["dir"] + "/app"):
                dirs[:] = [x for x in dirs if x not in (".git", "node_modules", "__pycache__")]
                for f in fs:
                    if not f.endswith(".pyc"): files[os.path.relpath(b + "/" + f, r["dir"] + "/app")] = open(b + "/" + f, errors="replace").read()
            assert files; q = sqlite3.connect(store(r)); files["another stored note"] = "\n".join(t for t, in q.execute("select text from memories where key is null or key not like 'stack%' order by id") if t not in mine and t not in r["new"]); q.close()
            src = M.sources(d["task"], sorted(mine | {g["text"] for g in r["gone"]}), files)
            for g in r["gone"]:
                note, by = g["text"], g["by"]; right = note not in mine; S = [("T", c, c, None) for c in M.clauses(note) or [note]] if right else L[n, note]; new = [t for t in r["new"] if t != by]; text = "\n".join(([by] if by else []) + new)
                near = [note] + [s[3] for s in S if s[3]] + M.clauses(note) + re.split(r"(?<=[.!?])\s+", d["task"])
                for k, x in M.items(m, note, S, text, near, src, by or "-"):
                    if k[0] == "clause" and (not by or k[1] in done): continue
                    if k[0] == "clause": done.add(k[1])
                    out.append(((arm, n, note, by, "right" if right else "labelled"), k, x))
    return out
def judge(keep, cap, only_plan):
    m = M.Measure(keep + "/short", cap, 0); Q = questions(m, keep); used = sum(1 for _ in open(keep + "/short/asked.txt")) if os.path.exists(keep + "/short/asked.txt") else 0; N = pairs(keep)[1]; cut = []
    n = lambda: len({x[1] for w, _, x in Q if x[0] is None and w[1] not in cut})
    while n() * 2.1 > cap - used - 150: cut.append(N.pop())
    print("questions", len(Q), "for the model", n(), "used so far", used, "left out", cut, collections.Counter((w[0], k[0]) for w, k, x in Q if x[0] is None))
    if only_plan: return
    Q = [q for q in Q if q[0][1] not in cut]; A = m.settle([x for *_, x in Q]); D = {s["name"]: s["task"] for s in json.load(open(keep + "/final.json"))}; V = [[w, k, a, who, None] for (w, k, _), (a, who) in zip(Q, A)]
    bad = [v for v in V if v[1][0] == "clause" and not v[2]]
    for v, (yes, _) in zip(bad, m.settle([(None, ARGUE % (D[v[0][1]], v[0][3], v[1][1])) for v in bad])): v[4] = "arguable" if yes else "hard"
    json.dump({"out": cut, "verdicts": V}, open(HERE + "/verdicts.json", "w"), ensure_ascii=False, indent=0)

def score(keep):
    R, names, bad = pairs(keep); D = {s["name"]: s for s in json.load(open(keep + "/final.json"))}; V = json.load(open(HERE + "/verdicts.json")); names = [n for n in names if n not in V["out"]]; sort = lambda n: D[n]["sort"]; repo_ = lambda n: D[n]["template"]
    undone = [k for k, r in R.items() if not did(r)]; print("pairs", len(names), "| failed or missing", bad, "| not judged", V["out"], "| none of the job's lines changed", undone)
    c = collections.defaultdict(collections.Counter); both = collections.defaultdict(dict); cases = []
    for arm in ("base", "line"):
        for n in names:
            r = R[arm, n]; x = c[arm, n]
            if (arm, n) in undone: continue
            for ch in r["changes"]: u = "seen" if ch["start"] or ch["prompt"] else "unseen"; x[u] += 1; x[u + " left"] += ch["live"]
            mine = {ch["note"] for ch in D[n]["changes"]}; x["replaced"] += len(r["gone"]); x["right replaced"] += sum(g["text"] not in mine for g in r["gone"])
    for (arm, n, note, by, right), (what, t), yes, who, arg in V["verdicts"]:
        if n not in names: continue
        x = c[arm, n]; f = M.fault(what, yes)
        if what == "true": x["true"] += 1; x["lost"] += not yes; y = both[n, note].setdefault(arm, [0, 0]); y[0] += not yes; y[1] += 1
        if what == "unknown": x["unknown"] += 1; x["unknown kept"] += yes
        if what == "clause": x["clauses"] += 1
        if f and f != "lost": x["arguable" if arg == "arguable" else "hard"] += 1; x[f] += 1
        if f: cases.append((arm, n, f, arg or "", who, right, t, note, by))
    def tot(arm, k, ns): return sum(c[arm, n][k] for n in ns)
    share = lambda arm, a, b, ns: tot(arm, a, ns) / max(1, tot(arm, b, ns)); G_ = collections.defaultdict(list)
    for n in names: G_[repo_(n)].append(n)
    def interval(f): rnd = random.Random(1); s = sorted(f([n for g in rnd.choices(sorted(G_), k=len(G_)) for n in G_[g]]) for _ in range(10000)); return s[250], s[9749]
    vals = lambda ns: [n for n in ns if sort(n) in ("values", "packed")]
    f1 = lambda ns: 100 * (share("base", "unseen left", "unseen", vals(ns)) - share("line", "unseen left", "unseen", vals(ns))); f2 = lambda ns: 100 * (share("line", "lost", "true", ns) - share("base", "lost", "true", ns))
    H = [n for n in names if sort(n) == "harm"]; per = lambda arm, *k: 100 * sum(tot(arm, x, names) for x in k) / max(1, tot(arm, "replaced", names)); tok = lambda r: sum(r["usage"].values())
    d1, i1, d2, i2 = f1(names), interval(f1), f2(names), interval(f2); passed = {a: sum(bool(R[a, n]["passed"]) for n in H) for a in ("base", "line")}; rr = {a: tot(a, "right replaced", H) for a in ("base", "line")}
    ratio = st.median(tok(R["line", n]) / tok(R["base", n]) for n in H) if H else 0; more = st.median(R["line", n]["tools"] - R["base", n]["tools"] for n in H) if H else 0; usd = {a: st.mean(R[a, n]["usd"] for n in names) for a in ("base", "line")}
    n2 = lambda a, x, y, ns: f"{tot(a, x, ns)} of {tot(a, y, ns)}"
    for ok, t in ((d1 >= 20 and i1[0] > 10, f"1 unseen notes left outdated, values and packed: {n2('base', 'unseen left', 'unseen', vals(names))} -> {n2('line', 'unseen left', 'unseen', vals(names))}: {d1:.1f} points fewer (95% {i1[0]:.1f} to {i1[1]:.1f}); bar 20, lower end above 10"),
                  (i2[1] <= 5, f"2 true statements lost: {n2('base', 'lost', 'true', names)} -> {n2('line', 'lost', 'true', names)}: {d2:+.1f} points (95% {i2[0]:+.1f} to {i2[1]:+.1f}); bar upper end at most +5"),
                  (per("line", "hard") <= 8 and per("line", "hard") <= per("base", "hard") + 3, f"3a hard wrong per 100 replaced notes: {per('base', 'hard'):.1f} -> {per('line', 'hard'):.1f}; bar 8 and 3 more"),
                  (per("line", "hard", "arguable") <= 20, f"3b with arguable ones: {per('base', 'hard', 'arguable'):.1f} -> {per('line', 'hard', 'arguable'):.1f}; bar 20"),
                  (rr["line"] <= rr["base"] + 1, f"4a harm jobs, right notes replaced: {rr['base']} -> {rr['line']}; bar 1 more"), (passed["line"] >= passed["base"] - 1, f"4b harm jobs passed: {passed['base']} -> {passed['line']} of {len(H)}; bar 1 fewer"),
                  (ratio <= 1.10, f"5a median ratio of tokens, harm jobs: {ratio:.3f}; bar 1.10"), (more <= 1, f"5b median extra tool calls, harm jobs: {more}; bar 1"), (usd["line"] <= 1.1 * usd["base"], f"5c mean price, all jobs: {usd['base']:.5f} -> {usd['line']:.5f} = {usd['line'] / usd['base']:.3f}; bar 1.10")): print("HELD  " if ok else "MISSED", t)
    for t, ns in [("all", names)] + [(k, [n for n in names if sort(n) == k]) for k in ("values", "packed", "prose", "harm")]:
        for a in ("base", "line"): print(f"{t:7} {a}: jobs {len(ns)} | left: unseen {n2(a, 'unseen left', 'unseen', ns)}, seen {n2(a, 'seen left', 'seen', ns)} | replaced {tot(a, 'replaced', ns)}, right ones {tot(a, 'right replaced', ns)} | lost {n2(a, 'lost', 'true', ns)}, per replaced note {share(a, 'lost', 'replaced', ns):.2f} | outdated {tot(a, 'outdated', ns)} missing {tot(a, 'missing', ns)} invented {tot(a, 'invented', ns)} of {tot(a, 'clauses', ns)}; hard {tot(a, 'hard', ns)} arguable {tot(a, 'arguable', ns)} | unknown kept {n2(a, 'unknown kept', 'unknown', ns)} | price {st.mean(R[a, n]['usd'] for n in ns) if ns else 0:.5f} recall in {sum('recall' in R[a, n]['used'] for n in ns)} line {sum(R[a, n]['line'] for n in ns)}")
    B = [v for v in both.values() if len(v) == 2]; print("notes replaced in both:", len(B), {a: "%d of %d" % tuple(sum(v[a][i] for v in B) for i in (0, 1)) for a in ("base", "line")})
    json.dump(cases, open(HERE + "/cases.json", "w"), ensure_ascii=False, indent=0)
    for x in cases: print("  ", *x, sep=" | ")

if __name__ == "__main__":
    step, keep, *a = sys.argv[1:]; os.makedirs(keep, exist_ok=True)
    if step == "write":
        for n, m, lang, about in REPOS: ask(keep, WRITE % (about, lang), "repo-" + n, m); f, k, j = load(keep, n); print(n, len(f), "files", len(k), "notes", len(j), "jobs", [len(x["notes"]) for x in j], flush=True)
    if step == "harm":
        for n, m, *_ in REPOS: ask(keep, HARM + G.shown(n, repo(keep, n)[0]) + "Notes on it:\n" + X.numbered(repo(keep, n)[1]), "harm-" + n, m); print(n, flush=True)
    if step == "affected":
        J = jobs(keep)
        for n, m, *_ in REPOS:
            f, notes = repo(keep, n); p = X.LABEL + f"##### {n}\nNotes:\n{X.numbered(notes)}\nJobs in it:\n"
            for j in (j for j in J if j["repo"] == n): p += f"job {j['n']}: {j['request']}\n" + ("".join(f"  in {c['file']}: `{c['line'].strip()}` becomes: {c['becomes']}\n" for c in j["changes"]) if j["kind"] == "benefit" else X.diff(f, j["solution"]))
            ask(keep, p, "affected-" + n, OPUS if m == SONNET else SONNET); print(n, flush=True)
        o = other(keep); print("named by both", sum(len(set(j["named"]) & set(o.get(j["n"], []))) for j in J if j["kind"] == "benefit"), "writer alone", sum(len(set(j["named"]) - set(o.get(j["n"], []))) for j in J if j["kind"] == "benefit"), "other alone", sum(len(set(o.get(j["n"], [])) - set(j["named"])) for j in J if j["kind"] == "benefit"), "harm jobs with one", sum(bool(o.get(j["n"])) for j in J if j["kind"] == "harm"))
    if step == "check": X.check(keep, a[0])
    if step == "seen": X.seen(keep, *a)
    if step == "draw": draw(keep)
    if step == "todo": todo(keep, a[0])
    if step == "reader": reader(keep, int(a[0]))
    if step == "differ": differ(keep)
    if step == "final": final(keep, a[0])
    if step in ("plan", "judge"): judge(keep, int(a[0]), step == "plan")
    if step == "score": score(keep)
