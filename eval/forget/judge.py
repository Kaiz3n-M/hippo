"""python3 judge.py CASES LIVE.json WORK CAP : for each "lost half" of score.py, whether another memory still says it, by Sonnet 5.6 on the whole texts. It can correct nothing else."""
import json, os, sys
HERE = os.path.dirname(os.path.abspath(__file__)); sys.path.insert(0, os.path.join(HERE, "..", "closest")); from run import Claude, SONNET
cases, live_, work, cap = sys.argv[1:5]; sys.argv[1:] = [cases, live_]; import score as S
os.makedirs(work, exist_ok=True); claude = Claude(work, float(cap))
for r in S.R:
    for b in S.score(r):
        if not b.startswith("lost half: "): continue
        old = {m["id"] for m in r["before"]}; own = {n["text"] for n in S.cases[r["name"]]["notes"]}
        texts = [m["text"] for m in r["after"] if m["superseded_by"] is None and (m["id"] not in old or m["text"] in own)]
        a = claude(SONNET, "You compare statements. Begin with YES or NO, then quote the note, if any.", f"Notes:\n" + "\n".join("- " + t for t in texts) + f"\n\nDoes one of the notes still say this, in whatever words: \"{b[11:]}\"?")
        print(r["arm"], r["name"], "|", b[11:], "|", a.replace("\n", " ")[:300])
