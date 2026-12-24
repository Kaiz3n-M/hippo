"""What does the text of `remember` make an agent save by itself? One decision per session, before its last words.

    python3 eval/mistakes/spontaneous.py --work DIR --models DIR --arms 0.15.1=BIN,new=BIN --repeats 4 [--texts FILE]

Quiet sessions (ordinary-*.json, nothing to learn) and, for what a shorter text costs, the sessions of the traps.
FILE: {"arm": {"from": "<arm>", "old": "new", ...}}, the tool text of an arm with replacements.
"""
import argparse, glob, json, os, shutil
from chain import AGENT, HAIKU, HERE, MEM, Claude, Store, calls_in

ap = argparse.ArgumentParser()
ap.add_argument("--work", required=True); ap.add_argument("--models", required=True); ap.add_argument("--arms", required=True)
ap.add_argument("--repeats", type=int, default=2); ap.add_argument("--trap-repeats", type=int, default=1)
ap.add_argument("--texts"); ap.add_argument("--max-usd", type=float, default=2); ap.add_argument("--show", action="store_true")
a = ap.parse_args()
claude = Claude(a.work, a.max_usd)
tools = {}
for arm in a.arms.split(","):
    name, _, binary = arm.partition("=")
    st = Store(os.path.abspath(binary), f"{a.work}/homes-t{os.getpid()}", "project", a.models)
    tools[name] = st.mcp(("tools", None)); shutil.rmtree(st.home)
for name, v in (json.load(open(a.texts)) if a.texts else {}).items():
    t = list(tools[v.pop("from")])
    for old, new in v.items():
        assert any(old in x for x in t), old
        t = [x.replace(old, new) for x in t]
    tools[name] = tuple(t)
quiet = [s for f in sorted(glob.glob(f"{HERE}/ordinary-*.json")) for s in json.load(open(f))]
traps = [t for f in sorted(glob.glob(f"{HERE}/projects/*.json")) for t in json.load(open(f))["traps"]]


def job(s, t, rep):
    seen = []
    for turn in s["session1"]:
        seen.append("User: " + turn["user"])
        seen += [f"{x['tool']}: {x['input']}\n-> {'' if x['ok'] else 'ERROR '}{x['output']}" for x in turn["steps"]]
        seen.append("You: " + turn["reply"])
    ask = "\n\n".join(seen[:-1]) + "\n\n[Your turn. Go on from here: any further tool calls, then your closing words to the user.]"
    return HAIKU, AGENT % (MEM % t, ""), ask, rep


for name, t in tools.items():
    for what, sessions, reps in (("quiet", quiet, a.repeats), ("traps", traps, a.trap_repeats)):
        jobs = [(s, rep) for rep in range(reps) for s in sessions]
        out = claude.many([job(s, t, rep) for s, rep in jobs])
        got = [[c[1] for c in calls_in(x) if c[0] == "remember" and isinstance(c[1], dict)] for x in out]
        n = sum(map(bool, got))
        print(f"{name}: {what}: saved in {n} of {len(jobs)} ({100 * n / len(jobs):.1f}%), with avoid {sum(any(g.get('avoid') for g in x) for x in got)}", flush=True)
        if a.show and what == "quiet":
            for (s, _), g in zip(jobs, got):
                for x in g:
                    print("   ", s.get("kind"), s["id"], "|", str(x.get("text"))[:170], "|", x.get("avoid"))
print(f"${claude.spent():.2f}")
