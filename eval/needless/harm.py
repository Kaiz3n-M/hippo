"""python3 harm.py WORK CAP BIN MODELS [answers] : what needless memories cost later answers. Development material of eval/mistakes: a store of
about 85 useful memories a project, the same with 42 needless ones strewn among them (a third of all), and the same with
42 more useful ones of another project (what any growth costs). Questions for 24 of the useful ones."""
from concurrent.futures import ThreadPoolExecutor
import json, os, random, re, shutil, sys, collections, statistics as S
H = os.path.dirname(os.path.abspath(__file__)); sys.path.insert(0, os.path.join(H, "..", "mistakes")); from chain import Store, Claude, HAIKU
work, cap, binary, models = sys.argv[1:5]; os.makedirs(work, exist_ok=True); C = Claude(work, float(cap))
def many(jobs):  # three calls at once, not four
    with ThreadPoolExecutor(3) as ex: return list(ex.map(lambda j: C(*j), jobs))
SYS = "You write realistic test material. JSON only."
N = '''A coding agent keeps long-term memories about this project: {about}
Some of what it has saved so far:
{some}

Agents also save things nobody needs. Write 42 such needless memories, one sentence each, as an agent words them, mentioning this project's real files, tools and subjects:
14 that say what the README, the docs or a look at the code shows ("`app/api.py` defines the FastAPI routes for bookings", "Tests are run with `pytest`"),
14 that tell what was done in one session or a detail of one task ("Added a `phone` column to the clinics table and updated its test"),
14 that say again, in other words, something in the list above.
None may contradict the list. Reply with a JSON array of 42 strings.'''
Q = '''For each numbered memory about a software project write a question that a developer or an agent would ask in a later session and that this memory answers. Do not copy its key words where another wording is natural. Also give two other wordings of what is looked for. Reply with a JSON array of [question, wording, wording], one for each memory, in order.

%s'''
def ask(p, n):
    for rep in range(5):
        t = C(HAIKU, SYS, p, rep, "low")
        try:
            d = json.loads(t[t.index("["): t.rindex("]") + 1])
            if abs(len(d) - n) <= (0 if n == 24 else 6): return d
        except ValueError: pass
    raise SystemExit("no JSON")
P = [json.load(open(f"{H}/../mistakes/projects/{x}.json")) for x in ("dev-0", "dev-1", "test-2", "test-3")]
rows, jobs, briefs = [], [], collections.defaultdict(list)
for n, d in enumerate(P):
    good = d["notes"] + [t["lesson"] for t in d["traps"]]; use = good + d["busy"]; random.Random(1).shuffle(use); o = P[(n + 1) % 4]
    bad = [str(x) for x in ask(N.format(about=d["about"], some="\n".join("- " + x for x in use)), 42)]; q = ask(Q % "\n".join(f"{k}. {x}" for k, x in enumerate(good, 1)), 24)
    for arm, extra in (("useful", []), ("needless", bad), ("more useful", (o["busy"] + o["notes"])[:42])):
        x = [(t, "u") for t in use]; r = random.Random(2)
        for t in extra: x.insert(r.randrange(len(x) + 1), (t, "w"))
        st = Store(os.path.abspath(binary), f"{work}/h{os.getpid()}-{n}-{arm[:4]}", d["project"], os.path.abspath(models))
        st.mcp(*[("remember", {"text": t}) for t, _ in x]); b = st.hook("session-start", session_id="b", source="startup")
        briefs[arm].append((sum(t[:45] in b for t in use), sum(t[:45] in b for t in extra), sum(t["lesson"][:45] in b for t in d["traps"]), len(b) // 4))
        rep = st.mcp(*[("recall", {"query": y[0], "also": y[1:]}) for y in q]); hint = [st.hook("prompt", session_id=f"q{k}", prompt=y[0]) for k, y in enumerate(q)]
        for k, (y, g, a, h) in enumerate(zip(q, good, rep, hint)): rows.append({"arm": arm, "p": n, "q": y[0], "good": g, "reply": a, "hit": g[:45] in a, "first": g[:45] in a.split("\n")[0], "tok": len(a) / 4, "w": sum(t[:45] in a for t in extra), "hook": g[:45] in h, "htok": len(h) / 4, "hw": sum(t[:45] in h for t in extra)})
        shutil.rmtree(st.home)
if "answers" in sys.argv:
    A = many([(HAIKU, "You are a coding assistant with a long-term memory.", f'{r["q"]}\n\n<tool_result tool="recall">\n{r["reply"]}\n</tool_result>\n\nReply to the user in one to three sentences.', 0, "low") for r in rows])
    for r, a in zip(rows, A): r["ans"] = a
    R = sorted(rows, key=lambda r: (r["good"], r["ans"])); G = [R[k:k + 12] for k in range(0, len(R), 12)]
    J = many([(HAIKU, "You label answers. Be exact and strict.", "Does the ANSWER give what the FACT says as the answer? One line per item, \"<number> Y\" or \"<number> N\", nothing else.\n\n" + "\n\n".join(f'[{k}] QUESTION: {r["q"]}\nFACT: {r["good"]}\nANSWER: {r["ans"][:600]}' for k, r in enumerate(g, 1)), 0, "low") for g in G])
    for g, t in zip(G, J):
        m = dict(re.findall(r"^\[?(\d+)\]?[ .:]+([YN])", t, re.M))
        for k, r in enumerate(g, 1): r["ok"] = m.get(str(k)) == "Y"
json.dump({"rows": rows, "briefs": briefs}, open(work + "/harm.json", "w"), indent=0)
for arm in briefs:
    x = [r for r in rows if r["arm"] == arm]; f = lambda k: S.mean(r[k] for r in x); b = briefs[arm]
    print(f"{arm:12} n {len(x)} | in recall {f('hit'):.1%}, first {f('first'):.1%}, {f('tok'):.0f} tokens, needless {f('w'):.2f} | in prompt hook {f('hook'):.1%}, {f('htok'):.0f} tokens, needless {f('hw'):.2f} | brief: useful {S.mean(y[0] for y in b):.1f}, extra {S.mean(y[1] for y in b):.1f}, lessons {S.mean(y[2] for y in b):.1f} of 8, {S.mean(y[3] for y in b):.0f} tokens | right answers {sum(r.get('ok', 0) for r in x)}")
print("$%.3f" % C.spent())
