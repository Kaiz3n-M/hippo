"""Whole made-up memory stores, asked through hippo itself, so that training
sees what recall sees: the first-stage score that is added to the reranker's,
and the memories the first stage puts next to the answer. hippo's own hints
(src/glossary.rs) are off: who or what wrote them is not recorded, and nothing
written by a language model may be trained on. Wikidata's words stand in.
usage: stores.py DATA_DIR OUT_DIR SEED STORES HIPPO   (writes OUT_DIR/groups.jsonl)"""
import collections, json, os, re, subprocess, sys, tempfile
import gen as G
from gen import rnd, pick, chance, ask, tidy, PERSON, PROJ, C, CL, TECH, VERB, CONF, SUBS

N, HIPPO = int(sys.argv[4]), sys.argv[5]
CLASH = collections.defaultdict(set)
for c in CONF:
    for a in c: CLASH[a] |= c - {a}
for c in SUBS:
    a, b = c; CLASH[a].add(b); CLASH[b].add(a)
for a in CL:
    for b in CL:
        if a != b and not G.disjoint(a, b): CLASH[a].add(b)
for a, b in [("employer", "profession"), ("employer", "first job"), ("first job", "profession"), ("pet name", "dog breed"), ("pet name", "cat breed"), ("doctor", "disease"),
             ("home address", "big city"), ("home address", "sovereign state"), ("big city", "sovereign state"), ("region", "cloud computing platform"), ("start command", "build automation software"), ("test command", "build automation software"),
             ("programming language", "web framework"), ("repo", "version control system"), ("commute", "employer"), ("language", "sovereign state"), ("car registration", "motorcycle model"), ("version", "programming language")]:
    CLASH[a].add(b); CLASH[b].add(a)
MINE = [k for k in CL if k in VERB]

# ------------------------------------------------ software, as Wikidata has it
DULL = {"software", "free software", "open-source software", "application software", "proprietary software", "application", "computer program", "abandonware", "web application", "mobile app", "software application", "free and open-source software", "daemon", "utility software", "website", "online service", "freeware", "shareware", "software component", "software package", "cross-platform", "product", "project", "tool", "program", "computer software", "portable software", "commercial software", "discontinued software", "freemium"}
GENERIC = {G.tidy(x)[:5] for x in "software system application program programming computer open source free based tool tools platform service online cross multi mobile desktop management data google microsoft apple written developed project using language with from server client user support files file".split()}


def phrases(e):
    out = [c for c in e["is"] + e["use"] if c.lower() not in DULL and len(c.split()) <= 5]
    for d in e["desc"]:
        d = re.sub(r"\(.*?\)", "", d).split(";")[0].split(",")[0]
        d = re.split(r"\b(?:by|from|developed|written|created|made|released|originally|that|which|published|owned|designed)\b", d)[0]
        d = tidy(re.sub(r"^(?:an?|the)\b|\b(?:free|open[- ]source|discontinued|defunct|former|proprietary|and|freeware)\b(?= )", " ", d)).strip(" -,")
        d = re.sub(r"^and ", "", d)
        if 1 <= len(d.split()) <= 7 and d.lower() not in DULL and not re.search(r"\d{4}|edition|version", d): out.append(d[:1].lower() + d[1:] if d[1:2].islower() else d)
    return list(dict.fromkeys(out))


SW = []
for e in json.load(open(G.D / "wd_software.json")):
    if ":" in e["name"] or re.search(r"wiki|[^\x20-\x7e]", e["name"], re.I) or len(e["name"]) > 30: continue
    if any(re.search(r"wiki|video game|malware|virus|ransomware|trojan|worm", x, re.I) for x in e["is"] + e["desc"]): continue
    e["p"] = phrases(e)
    if e["p"]: SW.append(e)
for e in SW: e["st"] = [{w[:5] for w in re.findall(r"[a-z]{3,}", p.lower())} - GENERIC - G.STOP for p in e["p"]]; e["all"] = set().union(*e["st"])
BYNAME = {e["name"]: e for e in reversed(SW)}  # one item a name, the best known
SW = list(BYNAME.values())
S_FACT = G.T_FACT + ["{H} uses {V} as its {p}", "{h}'s {p} is {V}", "for {p} in {h} we use {V}", "restart {V} after changing the settings of {h}", "the {V} setup of {h} is described in docs/{K}.md", "{N} looks after {V} for {h}", "{h} was moved to {V} in {M}", "upgrades of {V} in {h} go through {N}", "{h} sends everything to {V}", "{V} is where {h} keeps its {K}", "the {V} account of {h} belongs to {N}"]
WE_Q = ["which {p} do we use", "what's our {p}", "what {p} is this project on", "which {p} are we on", "what do we use as {p}", "which {p} did we pick", "what {p} does this repo use", "what {p} does the app use", "what's the {p} here", "what do we use for {p}", "which {p} is in use", "what {p} do we have", "which {p} should I use here"]
IT_Q = ["which {p} does {h} use", "what {p} does {h} use", "what's the {p} for {h}", "what is {h}'s {p}", "what does {h} use as {p}", "what {p} is behind {h}"]
USE_Q = ["what do we use for {p}", "what handles {p}", "which tool does {p} for us", "how do we do {p}", "what takes care of {p} in this project"]


# What a tool is there for, in more than one word each; the tool can be any.
ASPECT = [x.split("/") for x in """builds/CI jobs/compile jobs|crash reports/runtime errors/stack traces|log files/logs/log output|container images/docker images|secrets/credentials/access tokens|mockups/design files/screen designs|bugs/tickets/open issues|documentation/guides/manuals|outgoing emails/transactional mail/mail to customers|invoices/bills|card payments/charges|usage data/click events/tracking events|backups/snapshots/copies of the database|metrics/graphs/system stats|translations/localised texts/strings in other languages|sign-ins/logins/user accounts|nightly jobs/scheduled jobs/cron tasks|background jobs/async tasks/queued work|static files/assets/images and stylesheets|domain names/DNS records|support requests/customer questions|contracts/signed papers|job applicants/candidates|meeting notes/minutes|surveys/feedback forms|load tests/stress tests|database migrations/schema changes|releases/new versions/shipped builds|large files/uploads|reports/weekly numbers|test data/fixtures|chat history/old messages|split tests/experiments|API docs/endpoint reference|virtual machines/servers""".split("|")]
MYASPECT = [x.split("/") for x in """photos/pictures|passwords/logins|recipes/meal ideas|household expenses/spending|appointments/calendar events|to-do list/tasks|workouts/training sessions|travel bookings/tickets for trips|music collection/songs|e-books/novels|bookmarks/saved links|bank statements/account papers|diary/journal|shopping list/groceries|scans/paper letters|reading list/articles for later|home videos/clips|contacts/phone numbers""".split("|")]
A_FACT = ["{h} runs its {a} on {V}", "{a} of {h} live in {V}", "{a} for {h} go to {V}", "{h} keeps {a} in {V}", "{a} of {h} are handled by {V}", "{V} takes care of the {a} of {h}", "in {h}, {a} go through {V}", "{h} sends its {a} to {V}", "{V} is where {a} of {h} end up", "for {a}, {h} relies on {V}"]
A_WE = ["where do our {a} live", "where are the {a}", "where do I find the {a}", "what handles {a}", "what do we use for {a}", "which tool takes care of {a}", "where do {a} go", "where do {a} end up", "where do {a} run", "what are {a} managed with", "where should I look for {a}", "which service deals with {a}"]
A_IT = ["where do the {a} of {h} live", "what does {h} use for {a}", "what handles {a} in {h}", "where does {h} keep its {a}", "where do {a} for {h} go"]
MY_FACT = ["{S} keeps {Sp} {a} in {V}", "{Sp} {a} are in {V}", "{S} uses {V} for {Sp} {a}", "{V} holds {Sp} {a}"]
MY_Q = ["where {do} {s} keep {p} {a}", "what {do} {s} use for {p} {a}", "where are {p} {a}", "which app has {p} {a}"]
# Habits and conventions: (facts, questions, values).
RULE = [(a.split("/"), b.split("/"), c.split("/")) for a, b, c in (x.split("|") for x in """{S} names variables in {V}/variables are written in {V}|how should variables be named/which casing for identifiers|camelCase/snake_case/PascalCase
{S} wants {V} quotes in strings/strings take {V} quotes|which quotes do we put around strings|single/double
lines stay under {V} characters/{S} wraps lines at {V}|how long may a line be/what's the line length limit|80/88/100/120
{S} wants comments in {V}/comments are written in {V}|which language are code comments in|English/German/Spanish/Italian
dates are written as {V}/{S} wants dates in the form {V}|what date format do we use/how do I write dates|YYYY-MM-DD/DD.MM.YYYY/MM-DD-YY
{S} eats {V} food only/{S} is on a {V} diet|is there anything I don't eat/what diet am I on|vegetarian/vegan/gluten-free/kosher
pull requests are merged with {V}/{S} always merges by {V}|how do we merge/squash or rebase|squash/rebase/a merge commit
{S} is in the office on {V}/office days are {V}|when am I at the office/which days do I go in|Tuesdays/Mondays and Thursdays/Wednesdays
{S} would rather be reached by {V}/contact {S} by {V}|what's the best way to reach me/how do I like to be contacted|phone/text message/email
{S} uses the {V} theme everywhere/{S} can't look at anything but a {V} theme|light or dark mode/what colour scheme do I use|dark/light/solarized
a change needs {V} approvals/{V} people must approve a change|how many reviewers does a change need/how many approvals before merging|two/three/one
{S} wants a {V} tone in emails/{S} writes emails in a {V} tone|how should my emails sound/what tone do I write in|formal/friendly/brief and direct
functions return {V} on failure/errors are reported with {V}|how do we report failures in code/what should a function do when it fails|exceptions/error codes/a result type
ids are {V}/every table uses {V} as its key|what kind of ids do we use/what do primary keys look like|UUIDs/integers/ULIDs
{S} works to {V}/{S} plays {V} while working|what do I listen to while working|jazz/silence/film scores/white noise
explanations for {S} start with {V}/{S} likes to see {V} first|how do I like things explained/what should an explanation begin with|an example/the conclusion/a diagram/the code
{S} takes {V} off every year/{S}'s long holiday is in {V}|when am I away each year/which month do I take off|August/July/December
{S} drinks {V} in the morning/mornings start with {V} for {S}|what do I drink when I get up|black tea/an espresso/warm water/green tea
new code comes with {V}/no change goes in without {V}|what does every change need/what must new code have|unit tests/a changelog entry/a type check
{S} measures in {V} units/use {V} units for {S}|which units should you use for me/miles or kilometres|metric/imperial
releases go out {V}/we release {V}|how often do we release/when do new versions come out|weekly/every two weeks/monthly/on Fridays
never touch {V} without asking/{V} is off limits|what must I not change/is anything off limits|the vendor folder/the billing table/the generated files/the legacy module
{S} sits {V} on trains/{S} always books a seat {V}|where do I like to sit when travelling|by the window/near the door/in the quiet coach
{S} gives {V} to charity every month/{V} a month goes to charity from {S}|how much do I donate|$20/£50/€35/$100
{S} runs {V} a week/{S} swims {V} a week|how often do I exercise|twice/three times/every day of""".splitlines())]


def rule(r, S):
    v, f = pick(r[2]), pick(r[0])
    if not f.startswith("{S}") and S == "I": S = "me"
    return G.cap(G.firstperson(f.replace("{S}'s", "my" if S in ("I", "me") else S + "'s").replace("{S}", S).replace("{V}", v))) + pick([".", ".", " (house rule).", ", always.", " since " + pick(G.MONTHS) + "."])


def soft_fact(e, h):
    V = e["name"]
    if "S" in h: f = G.firstperson(G.fill(pick(G.D_FACT + ["{S} uses {V} as {p}", "{Sp} {p} is {V}"]), V=V, **dict(h, p=e["p"][0])))
    else: f = G.fill(pick(S_FACT), V=V, H=h["h"], h=h["h"], p=pick(e["p"]), K=pick(G.SERVICES))
    f = G.cap(G.a_an(f)) + G.fill(pick(G.TAIL_P if "S" in h else G.TAIL_T)) + "."
    if chance(.45): f += " " + G.a_an(f"{V} is a {pick(e['p'])}.")
    return f


def soft_q(e, i, h, main):
    p = e["p"][i]
    if p in e["use"] and p not in e["is"]: return ask(pick(USE_Q).format(p=p) if main else f"what does {h['h']} use for {p}" if "h" in h and "S" not in h else G.fill("what {do} {s} use for {V}", V=p, **{k: v for k, v in h.items() if k != "p"}))
    if "S" in h: return ask(G.fill(pick(G.D_Q), C=p, **h))
    return ask(pick(WE_Q).format(p=p) if main else pick(IT_Q).format(p=p, h=h["h"]))


def fits(i, e, other):
    """Does what `other` is answer a question about phrase i of e? 1, 0, or -1 for unsure."""
    if e["p"][i] in other["p"]: return 1
    return -1 if e["st"][i] & other["all"] or not e["st"][i] else 0


def person(h, k):
    """(fact, attribute, matching question)"""
    if k in PERSON: return G.attr_fact(k, h, True)[1], lambda: G.attr_q(k, h, True)
    fv, qv = pick(VERB[k]) if k in VERB and chance(.6) else (None, None)
    if qv:
        v, f = G.cat_fact(k, h, fv); return f, lambda: G.cat_q(k, h, qv)
    v = G.V(k)
    f = G.cap(G.a_an(G.fill(pick(["{Sp} {C} is {V}", "{Sp} favourite {C} is {V}", "{V} is {Sp} favourite {C}"]), V=v, C=pick(C[k]["names"][:2]), **h))) + "." if k in VERB else G.cat_fact(k, h)[1]
    q = lambda: ask(G.fill(pick(["what's {p} {C}", "what is {p} favourite {C}", "which {C} is {p} favourite"]), C=pick(C[k]["names"]), **h)) if k in VERB else G.cat_q(k, h)
    return f, q


def thing(h, k):
    if k in PROJ: return G.attr_fact(k, h, False)[1], lambda: G.attr_q(k, h, False)
    return G.cat_fact(k, dict(H=h["h"], h=h["h"]))[1], lambda: G.cat_q(k, dict(H=h["h"], h=h["h"]))


def store(sql, sq, off):
    """Memories as (text, {(who, what)}) and questions as (text, who, what)."""
    mem, qs = [], []
    user = pick(["User", "The user", "Developer", "User"])
    hs = []
    for i in range(rnd.randint(1, 3)):  # the user, more than one voice
        s = user if chance(.8) else "I"
        hs.append(dict(id="user", S=s, Sp="my" if s == "I" else s + "'s", s="I", p="my", do="do", have="have", be="am", pet=pick(G.PETS)))
    for h in hs: h["pet"] = hs[0]["pet"]
    if chance(.3): hs.append(dict(hs[0], s="the user", p="the user's", do="does", have="has", be="is", S=user, Sp=user + "'s"))
    keys = rnd.sample(list(PERSON) + MINE, rnd.randint(20, 36))
    cut = rnd.randint(len(keys) // 2, len(keys) * 4 // 5)  # the rest is asked for but never said
    for i, k in enumerate(keys):
        f, q = person(pick(hs), k)
        if i < cut: mem.append((f, {("user", k)}))
        if chance(.6): qs.append((q(), "user", k))
    others = [(k, f"my {k}", f"{user}'s {k}") for k in rnd.sample(G.KIN, 3)] + [(n, n, n) for n in rnd.sample(G.FIRST, 3)]
    for id_, s, S in others:
        h = dict(id=id_, S=S, Sp=S + "'s", s=s, p=s + "'s", do="does", have="has", be="is", pet=pick(G.PETS))
        ks = rnd.sample(keys, min(5, len(keys))) + rnd.sample(list(PERSON) + MINE, 4)
        ks = list(dict.fromkeys(ks)); rnd.shuffle(ks)
        for i, k in enumerate(ks):
            f, q = person(h, k)
            if i < 5: mem.append((f, {(id_, k)}))
            if chance(.35): qs.append((q(), id_, k))
    for e in (mine := rnd.sample(SW, 14)):
        if chance(.6): mem.append((soft_fact(e, pick(hs)), {("user", "sw:" + e["name"])}))
        if chance(.6): i = rnd.randrange(len(e["p"])); qs.append((soft_q(e, i, hs[0], False), "user", (e["name"], i)))
    for i in rnd.sample(range(len(MYASPECT)), 6):
        h, k = pick(hs[:1] + hs), f"my{i}"
        if chance(.6): mem.append((G.cap(G.firstperson(G.fill(pick(MY_FACT), V=pick(SW)["name"], a=pick(MYASPECT[i]), **h))) + ".", {("user", k)}))
        if chance(.6): qs.append((ask(G.fill(pick(MY_Q), a=pick(MYASPECT[i]), **h)), "user", k))
    for i in rnd.sample(range(len(RULE)), 9):
        if chance(.65): mem.append((rule(RULE[i], pick([user, user, "I"])), {("user", f"rule{i}")}))
        if chance(.6): qs.append((ask(pick(RULE[i][1])), "user", f"rule{i}"))
    # Projects: one the store is mostly about, which "we" and "this project" mean.
    names = [f"the {s} {pick(['service','service','API','app','worker'])}" for s in rnd.sample(G.SERVICES, 3)] + rnd.sample(G.CODENAMES, 2)
    rnd.shuffle(names)
    base, soft = rnd.sample(list(PROJ), 16), rnd.sample(SW, 30)
    for j, n in enumerate(names):
        main, h = j == 0, dict(h=n)
        ks = rnd.sample(base, 14 if main else 7)
        for i, k in enumerate(ks):
            if i < (8 if main else 4): mem.append((thing(h, k)[0], {(n, k)}))
            if chance(.45): qs.append((thing(dict(h=pick(["this project", "the project", "the app", "our app", n])) if main else h, k)[1](), n, k))
        for i, e in enumerate(rnd.sample(soft, 24 if main else 8)):
            if i < (14 if main else 5): mem.append((soft_fact(e, h), {(n, "sw:" + e["name"])}))
            if chance(.6): x = rnd.randrange(len(e["p"])); qs.append((soft_q(e, x, h, main and chance(.8)), n if not main else n, (e["name"], x)))
        for i in rnd.sample(range(len(ASPECT)), 14 if main else 4):
            if chance(.6): mem.append((G.cap(G.fill(pick(A_FACT), a=pick(ASPECT[i]), h=n, V=pick(SW)["name"])) + G.fill(pick(G.TAIL_T)) + ".", {(n, f"asp{i}")}))
            if chance(.6): qs.append((ask(G.fill(pick(A_WE) if main and chance(.8) else pick(A_IT), a=pick(ASPECT[i]), h=n)), n, f"asp{i}"))
    mainp = names[0]
    # Some memories say two things.
    rnd.shuffle(mem)
    two, one = mem[:len(mem) // 8 * 2], mem[len(mem) // 8 * 2:]
    mem = one + [(a[0].rstrip(".") + pick([" and ", "; ", ". "]) + b[0], a[1] | b[1]) for a, b in zip(two[::2], two[1::2])]
    for n, g in enumerate(sql + sq):
        t = f"{g['src']}{n}"
        for d, y in zip(g["docs"], g["labels"]): mem.append((d, {(t, "answer" if y else "other")}))
        qs.append((g["q"], t, "answer"))
    for q in off: qs.append((q, None, None))
    seen, out = set(), []
    for t, k in mem:
        if t not in seen: seen.add(t); out.append((t, k))
    return out, qs, mainp


SOFT = {f"{p}{i}": {w[:5] for w in re.findall(r"[a-z]{3,}", " ".join(x).lower())} for p, L in (("asp", ASPECT), ("my", MYASPECT)) for i, x in enumerate(L)}


def label(w, k, main, ks):
    """1 when a memory with tags ks answers (w, k), 0 when not, -1 unsure."""
    if w is None: return 0
    y = 0
    for a, b in ks:
        if isinstance(k, tuple):
            if b.startswith(("asp", "my")) and (a == w or main): y = y or -1  # it names a tool too: unsure
            if not b.startswith("sw:"): continue
            v = fits(k[1], BYNAME[k[0]], BYNAME[b[3:]])
        elif k.startswith(("asp", "my")) and b.startswith("sw:"): v = -1 if SOFT[k] & BYNAME[b[3:]]["all"] else 0
        else: v = 1 if b == k else -1 if b in CLASH[k] else 0
        if v and a == w: y = max(y, v) if y != -1 or v == 1 else y; y = 1 if v == 1 or y == 1 else -1
        elif v and main and a not in ("user",) and a not in G.KIN and a not in G.FIRST and y != 1: y = -1
    return y


def main():
    G.wikisql(N * 6); G.simple(N * 12)
    by = collections.defaultdict(list)
    for g in G.groups: by[g["src"]].append(g)
    # Asked of a store that also has personal facts, "my ..." may have an answer there.
    c, o = G.questions()
    off = o[:N * 8] + [ask(q) for q in c if not G.re.search(r"\b(my|i|i'm|i've|me|mine)\b", q.lower())][:N * 9]
    rnd.shuffle(off)
    take = lambda l, n: [l.pop() for _ in range(min(n, len(l)))]
    out, stat = open(G.OUT / "groups.jsonl", "w"), collections.Counter()
    env = dict(os.environ, HIPPO_BENCH_CANDS="")
    for start in range(0, N, 12):
        mems, queries, meta = [], [], {}
        for s in range(start, min(N, start + 12)):
            M, Q, mainp = store(take(by["wikisql"], 6), take(by["simplequestions"], 5), take(off, 16))
            for i, (t, k) in enumerate(M):
                mid = f"s{s}m{i}"; meta[mid] = k
                mems.append(dict(id=mid, text=t, namespace=f"s{s}"))
            for i, (q, w, k) in enumerate(Q):
                qid = f"s{s}q{i}"; meta[qid] = (w, k, w == mainp)
                queries.append(dict(id=qid, q=q, namespace=f"s{s}", expected=[], kind="offtopic"))
        with tempfile.TemporaryDirectory(dir=G.OUT) as tmp:
            json.dump(dict(name="train", memories=mems, queries=queries), open(f"{tmp}/d.json", "w"))
            subprocess.run([HIPPO, "bench", "--no-glossary", "--rerank-top", "1", f"{tmp}/d.json"], env=dict(env, HIPPO_BENCH_CANDS=f"{tmp}/c.jsonl"), check=True, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
            for l in open(f"{tmp}/c.jsonl"):
                r = json.loads(l); w, k, main = meta[r["qid"]]
                P, X = [], []
                for c in [c for c in r["cands"] if c["fs"] is not None][:60]:
                    ks = meta[c["id"]]
                    y = label(w, k, main, ks)
                    if y >= 0: (P if y else X).append(dict(d=c["text"], fs=round(c["fs"], 3), y=y, no=c["asked"] is False or c["clash"]))
                if len(X) < 4: continue
                # What the first stage likes best, then some of the rest.
                keep = P[:3] + X[:4] + rnd.sample(X[4:], min(4, len(X) - 4))
                src = "none" if w is None else w.rstrip("0123456789") if w.startswith(("wikisql", "simple")) else "person" if w in G.KIN or w in G.FIRST or w == "user" else "project"
                stat[src, bool(P)] += 1
                out.write(json.dumps(dict(src=src, q=r["q"], docs=[c["d"] for c in keep], labels=[c["y"] for c in keep], fs=[c["fs"] for c in keep], no=[c["no"] for c in keep]), ensure_ascii=False) + "\n")
        print(start, dict(stat), flush=True)


if __name__ == "__main__": main()
