"""Does the note of a trap reach the session-start brief? No model call.

    python3 eval/mistakes/brief.py --runs OUT.json --arm new --bin BIN --models DIR --work DIR

The sessions of a run of chain.py once more, with what its model saved then and any build.
"""
import argparse, collections, glob, json, os, shutil
from concurrent.futures import ThreadPoolExecutor
from chain import HERE, Store, order, session1

ap = argparse.ArgumentParser()
for x in ("runs", "arm", "bin", "models", "work"):
    ap.add_argument("--" + x, required=True)
ap.add_argument("--show", action="store_true")
a = ap.parse_args()
d = json.load(open(a.runs))
saves = collections.defaultdict(list)
for s in d["saves"]:
    if s["arm"] == a.arm:
        saves[s["trap"]["id"] + s["trap"]["lesson"], s["rep"]] += s["saved"]
root = f"{a.work}/homes-r{os.getpid()}"


def one(f, rep):
    p = json.load(open(f))
    if not any(k[0] == t["id"] + t["lesson"] for k in saves for t in p["traps"]):
        return []
    st = Store(os.path.abspath(a.bin), f"{root}/{os.path.basename(f)}-{rep}", p["project"], a.models)
    mine, notes = {}, []

    def flush():
        if notes:
            st.mcp(*[("remember", {"text": x}) for x in notes])
            notes.clear()

    for k, x in order(p):
        if k == "note":
            notes.append(x); continue
        flush()
        # The recorded saves, one for each time the model is asked.
        said = [{k: v for k, v in m.items() if k not in ("reply", "replaces")} for m in saves[x["id"] + x["lesson"], rep]]
        r = session1(st, lambda *_: json.dumps({"tool": "remember", "input": said.pop(0)}) if said else "", x, rep, ("", "", ""))
        mine[x["id"]] = [str(m.get("text")) for m in r["saved"]]
    flush()
    b = st.hook("session-start", session_id="b", source="startup")
    if a.show and rep == 0:
        print(b)
    return [(t["kind"], bool(mine[t["id"]]), any(x[:50] in b for x in mine[t["id"]]), b.count("\n#")) for t in p["traps"]]


files = sorted(glob.glob(f"{HERE}/projects/*.json"))
reps = sorted({k[1] for k in saves})
with ThreadPoolExecutor(3) as ex:
    rows = [r for x in ex.map(lambda j: one(*j), [(f, r) for f in files for r in reps]) for r in x]
for kind in ("command", "test", "convention"):
    x = [r for r in rows if r[0] == kind]
    print(f"{kind}: {len(x)} traps, saved {sum(r[1] for r in x)}, in the brief {sum(r[2] for r in x)}")
print(f"notes in a brief: {sum(r[3] for r in rows) / len(rows):.1f}")
shutil.rmtree(root, ignore_errors=True)
