"""python3 score.py RUN.json JUDGED.json TASKS.json : the points of the rule, each arm against `base`."""
import collections, glob, json, math, os, re, statistics as st, sys
run, jud, tsk = (json.load(open(f)) for f in sys.argv[1:4]); arms = list(dict.fromkeys(r["arm"] for r in run))
R = {(r["arm"], r["name"]): r for r in run}; J = {(o["arm"], o["name"]): o for o in jud}; every = [r["name"] for r in run if r["arm"] == "base"]
def mcnemar(g, l): return min(1, 2 * sum(math.comb(g + l, k) for k in range(max(g, l), g + l + 1)) / 2 ** (g + l)) if g + l else 1
for z, m in enumerate(("Haiku", "Sonnet")):
    names = [n for n in every if all(s["lab"][z] != "?" for a in arms for s in J[a, n]["saves"])]  # judged in every arm
    for a in arms:
        T = lambda x: [v[z] for n in names for v in J[x, n]["things"][:3]]; t, b = T(a), T("base")
        g, l = sum(x and not y for x, y in zip(t, b)), sum(y and not x for x, y in zip(t, b))
        d = [sum(v[z] for v in J[a, n]["things"][:3]) - sum(v[z] for v in J["base", n]["things"][:3]) for n in names]
        S = [s for n in names for s in J[a, n]["saves"] if not s["expires"]]; c = collections.Counter(s["lab"][z:z + 1] for s in S); bad = sum(c[k] for k in "DSMX?")
        print(f"{m:6} {a:5} stored {sum(t)}/{len(t)} (+{g} -{l}, p={mcnemar(g, l):.2g}; projects +{sum(x > 0 for x in d)} -{sum(x < 0 for x in d)}) asked {sum(J[a, n]['things'][3][z] for n in names)}/{len(names)} | kept {len(S)} needless {bad} = {100 * bad / len(S):.0f}%, {100 * bad / (9 * len(names)):.1f} per 100 prompts {dict(c)}")
names = every
for a in arms:
    x = [R[a, n] for n in names]; T = [t for r in x for t in r["turns"]]; W = [sum(t["wall"] for t in r["turns"]) for r in x]; L = collections.Counter(l for o in tsk if o["arm"] == a for l in o["labels"])
    U = [r["usage"]["total"] for r in x if r["usage"]]; tok = sum((t["usage"] or {}).get(k, 0) for t in T for k in ("input_tokens", "cache_creation_input_tokens", "output_tokens"))
    print(f"{a:5} errors {sum(bool(t['err']) for t in T)} tasks {dict(L)} | ${sum(r['cost'] for r in x) / len(x) / 3:.4f} a session, steps {sum(t['steps'] for t in T)}, new tokens {tok}, seconds a project median {st.median(W):.0f} mean {st.mean(W):.0f}", end="")
    print(f" | model calls {sum(u['calls'] for u in U)}, errors {sum(u['errors'] for u in U)}, tokens a session {sum(u['tokens_in'] + u['tokens_out'] for u in U) / 3 / len(U):.0f}, ${sum(u['usd'] for u in U) / 3 / len(U):.5f}, wait {st.median([e for r in x for e in r['ends']])} s" if U else "")
