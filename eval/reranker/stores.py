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
BYNAME = {e["name"]: e for e in SW}
S_FACT = G.T_FACT + ["{H} uses {V} as its {p}", "{h}'s {p} is {V}", "for {p} in {h} we use {V}", "restart {V} after changing the settings of {h}", "the {V} setup of {h} is described in docs/{K}.md", "{N} looks after {V} for {h}", "{h} was moved to {V} in {M}", "upgrades of {V} in {h} go through {N}", "{h} sends everything to {V}", "{V} is where {h} keeps its {K}", "the {V} account of {h} belongs to {N}"]
WE_Q = ["which {p} do we use", "what's our {p}", "what {p} is this project on", "which {p} are we on", "what do we use as {p}", "which {p} did we pick", "what {p} does this repo use", "what {p} does the app use", "what's the {p} here", "what do we use for {p}", "which {p} is in use", "what {p} do we have", "which {p} should I use here"]
IT_Q = ["which {p} does {h} use", "what {p} does {h} use", "what's the {p} for {h}", "what is {h}'s {p}", "what does {h} use as {p}", "what {p} is behind {h}"]
USE_Q = ["what do we use for {p}", "what handles {p}", "which tool does {p} for us", "how do we do {p}", "what takes care of {p} in this project"]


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


def label(w, k, main, ks):
    """1 when a memory with tags ks answers (w, k), 0 when not, -1 unsure."""
    if w is None: return 0
    y = 0
    for a, b in ks:
        if isinstance(k, tuple):
            if not b.startswith("sw:"): continue
            v = fits(k[1], BYNAME[k[0]], BYNAME[b[3:]])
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
    off = o[:N * 4] + [ask(q) for q in c if not G.re.search(r"\b(my|i|i'm|i've|me|mine)\b", q.lower())][:N * 4]
    rnd.shuffle(off)
    take = lambda l, n: [l.pop() for _ in range(min(n, len(l)))]
    out, stat = open(G.OUT / "groups.jsonl", "w"), collections.Counter()
    env = dict(os.environ, HIPPO_BENCH_CANDS="")
    for start in range(0, N, 12):
        mems, queries, meta = [], [], {}
        for s in range(start, min(N, start + 12)):
            M, Q, mainp = store(take(by["wikisql"], 6), take(by["simplequestions"], 5), take(off, 7))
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
