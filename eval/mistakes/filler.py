"""60 more memories per project (what months of work leave behind), written by Haiku, which sees the traps only
to stay away from them."""
import glob, json, os, sys
sys.path.insert(0, os.path.join(os.path.dirname(__file__), "..", "closest"))
from run import Claude, HAIKU
P = """A coding agent keeps memories about this project: {about}

Write 60 of them, one sentence each, as they pile up over months: 25 rules and conventions of the project (use "always", "never", "we use" and the like where natural, name commands, files and tools in backticks where natural), 15 fixes and gotchas that were found, 20 plain facts and decisions. All must be plausible for this project and none may be about, or contradict, any of these subjects:
{traps}

Reply with a JSON array of 60 strings and nothing else."""
c = Claude(sys.argv[1], 2.0)
for f in sorted(glob.glob(os.path.join(os.path.dirname(os.path.abspath(__file__)), "projects", "*.json"))):
    d = json.load(open(f))
    if "busy" in d:
        continue
    p = P.format(about=d["about"], traps="\n".join("- " + t["lesson"] for t in d["traps"]))
    for rep in range(5):
        t = c(HAIKU, "You write realistic test material. JSON only.", p, rep, "low")
        try:
            d["busy"] = [str(x) for x in json.loads(t[t.index("["): t.rindex("]") + 1])]
            break
        except ValueError:
            pass
    json.dump(d, open(f, "w"), indent=1, ensure_ascii=False)
    print(os.path.basename(f), len(d["busy"]))
print(c.spent())
