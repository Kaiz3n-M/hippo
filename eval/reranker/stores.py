"""Whole made-up memory stores, asked through hippo itself, so that training
sees what recall sees: the text hippo gives the reranker (with its hints), the
first-stage score that is added to the reranker's, and the memories the first
stage puts next to the answer.
usage: stores.py DATA_DIR OUT_DIR SEED STORES HIPPO   (writes OUT_DIR/groups.jsonl)"""
import collections, json, os, subprocess, sys, tempfile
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
    keys = rnd.sample(list(PERSON) + MINE + TECH, rnd.randint(24, 44))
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
    names = [f"the {s} {pick(['service','service','API','app','worker'])}" for s in rnd.sample(G.SERVICES, 3)] + rnd.sample(G.CODENAMES, 2)
    base = rnd.sample(list(PROJ) + TECH, 20)
    for n in names:
        h = dict(h=n)
        ks = rnd.sample(base, 13); rnd.shuffle(ks)
        for i, k in enumerate(ks):
            f, q = thing(h, k)
            if i < 8: mem.append((f, {(n, k)}))
            if chance(.45): qs.append((q(), n, k))
    # Some memories say two things.
    rnd.shuffle(mem)
    two, one = mem[:len(mem) // 5 * 2], mem[len(mem) // 5 * 2:]
    mem = one + [(a[0].rstrip(".") + pick([" and ", "; ", ". "]) + b[0], a[1] | b[1]) for a, b in zip(two[::2], two[1::2])]
    for n, g in enumerate(sql + sq):
        t = f"{g['src']}{n}"
        for d, y in zip(g["docs"], g["labels"]): mem.append((d, {(t, "answer" if y else "other")}))
        qs.append((g["q"], t, "answer"))
    for q in off: qs.append((q, None, None))
    seen, out = set(), []
    for t, k in mem:
        if t not in seen: seen.add(t); out.append((t, k))
    return out, qs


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
            M, Q = store(take(by["wikisql"], 6), take(by["simplequestions"], 5), take(off, 7))
            for i, (t, k) in enumerate(M):
                mid = f"s{s}m{i}"; meta[mid] = k
                mems.append(dict(id=mid, text=t, namespace=f"s{s}"))
            for i, (q, w, k) in enumerate(Q):
                qid = f"s{s}q{i}"; meta[qid] = (w, k)
                queries.append(dict(id=qid, q=q, namespace=f"s{s}", expected=[], kind="offtopic"))
        with tempfile.TemporaryDirectory(dir=G.OUT) as tmp:
            json.dump(dict(name="train", memories=mems, queries=queries), open(f"{tmp}/d.json", "w"))
            subprocess.run([HIPPO, "bench", "--rerank-top", "1", f"{tmp}/d.json"], env=dict(env, HIPPO_BENCH_CANDS=f"{tmp}/c.jsonl"), check=True, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
            for l in open(f"{tmp}/c.jsonl"):
                r = json.loads(l); w, k = meta[r["qid"]]
                P, X = [], []
                for c in r["cands"][:60]:
                    ks = meta[c["id"]]
                    y = 1 if (w, k) in ks else -1 if any(a == w and b in CLASH[k] for a, b in ks) else 0
                    if y >= 0: (P if y else X).append(dict(d=c["text"], fs=round(c["fs"], 3), y=y, no=c["asked"] is False or c["clash"]))
                if len(X) < 4: continue
                # What the first stage likes best, then some of the rest.
                keep = P[:3] + X[:4] + rnd.sample(X[4:], min(4, len(X) - 4))
                src = "none" if w is None else w.rstrip("0123456789") if w.startswith(("wikisql", "simple")) else "person" if w in G.KIN or w in G.FIRST or w == "user" else "project"
                stat[src, bool(P)] += 1
                out.write(json.dumps(dict(src=src, q=r["q"], docs=[c["d"] for c in keep], labels=[c["y"] for c in keep], fs=[c["fs"] for c in keep], no=[c["no"] for c in keep]), ensure_ascii=False) + "\n")
        print(start, dict(stat), flush=True)


if __name__ == "__main__": main()
