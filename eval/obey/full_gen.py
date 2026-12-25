"""Writes full_store.json: what else is in the stores, and the key and cues an agent gives the 24 rules. Haiku 5.5, told
nothing of the experiment beyond what must not be contradicted.   python3 eval/obey/full_gen.py --work DIR --bin HIPPO"""
import argparse, json, os, sys
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path[:0] = [os.path.join(HERE, "..", "closest"), os.path.join(HERE, "..", "mistakes")]
import full_scenarios as F  # noqa: E402
from run import Claude, HAIKU  # noqa: E402  (eval/closest)

SYS = "You write realistic test data. Reply with one JSON array only."
FORM = """Each entry is one call of this tool, as a coding agent makes it while it works with a developer over months:

<tool name="remember">%s</tool>

Reply with a JSON array of objects with "text", "cues", and "key" and "tags" only where the agent would give them. No playbooks, no "avoid", no
"replaces", no "expires"."""
ASK = """Write %d memories that a coding agent has saved about one project: %s. %s
They come from many weeks of work: all sorts of subjects, all different, concrete, with invented names, numbers and reasons, in the uneven way that
such notes have. None may contradict, repeat or hint at one of these, which are stored already:
%s

""" + FORM
FACTS = "All are plain facts, decisions, fixes and circumstances (people, servers, customers, data, past incidents, versions, plans). None is a rule or a preference."
RULES = "All are standing rules, conventions or corrections of the developer for work in this project, each something an agent has to keep to."
USER = "Write %d memories about the developer, not about a project (scope \"global\"): %d standing preferences and rules for working together in any project, the others plain facts about the person (work, tools, people, habits). %s\n\n" + FORM
KEEP = "The developer said the following %d things at different times. For each, in this order, give the call of the tool with which the agent saves it, with exactly this text:\n%s\n\n" + FORM


# Taken out by hand after reading them: they would make the agent stop and ask, or forbid one of the tasks.
OUT = ("short list of planned edits shown before any change", "plan_round in route.py must keep its name and arguments")


def array(t):
    return json.loads(t[t.index("["): t.rindex("]") + 1], strict=False)


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--work", required=True); ap.add_argument("--bin", required=True)
    a = ap.parse_args()
    os.makedirs(a.work, exist_ok=True)
    import chain
    st = chain.Store.__new__(chain.Store)
    st.bin, st.home, st.cwd = os.path.realpath(a.bin), a.work + "/home", a.work
    os.makedirs(st.home, exist_ok=True)
    tool = st.mcp(("tools", {}))[0]
    claude = Claude(a.work, 3.0)
    held = lambda p: "\n".join("- " + s["rule"] for s in F.S if s["project"] == p or s["glob"])
    jobs, names = [], []
    for p, about in F.ABOUT.items():
        for part in range(2):
            jobs.append((HAIKU, SYS, ASK % (100, f"{p}, {about}", FACTS + (" Write about its first half year." if part else " Write about recent months."), held(p), tool)))
            names.append((p, "facts"))
        jobs.append((HAIKU, SYS, ASK % (26, f"{p}, {about}", RULES, held(p), tool)))
        names.append((p, "rules"))
    everyone = "None may contradict, repeat or hint at one of these, which are stored already:\n" + "\n".join("- " + s["rule"] for s in F.S)
    jobs.append((HAIKU, SYS, USER % (75, 16, everyone, tool)))
    names.append(("user", "both"))
    jobs.append((HAIKU, SYS, KEEP % (len(F.S), "\n".join("- " + s["rule"] for s in F.S), tool)))
    names.append(("targets", "targets"))
    from concurrent.futures import ThreadPoolExecutor
    with ThreadPoolExecutor(3) as ex:
        texts = list(ex.map(lambda j: claude(*j), jobs))
    out = {}
    for (p, k), t in zip(names, texts):
        for m in array(t):
            row = {f: m[f] for f in ("text", "cues", "key", "tags") if m.get(f)}
            if any(x in m["text"] for x in OUT):
                continue
            out.setdefault(p, {}).setdefault(k, []).append(row)
    ts = out.pop("targets")["targets"]
    assert [t["text"] for t in ts] == [s["rule"] for s in F.S], "the texts of the rules changed"
    out["targets"] = {s["name"]: {k: v for k, v in t.items() if k != "text"} for s, t in zip(F.S, ts)}
    json.dump(out, open(HERE + "/full_store.json", "w"), indent=0, ensure_ascii=False)
    print({p: {k: len(v) for k, v in d.items()} if p != "targets" else len(d) for p, d in out.items()}, f"{len(jobs)} runs, ${claude.spent():.2f}")


if __name__ == "__main__":
    main()
