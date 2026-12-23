"""Write each development set's questions as questions to the other sets' memories, all expecting silence:

    python3 eval/closest/cross.py OUT_DIR && hippo bench OUT_DIR/cross_dataset.json

A few can be answered by luck (the stores describe similar projects), so compare two versions of hippo, not one with 100%.
"""
import json
import pathlib
import sys

EVAL = pathlib.Path(__file__).resolve().parent.parent
out = pathlib.Path(sys.argv[1])
sets = {n: json.loads((EVAL / f"{n}.json").read_text()) for n in ["dataset", "dev_dataset", "fresh/dev"]}
sets["dataset"]["queries"] = sets["dataset"]["queries"][::2]  # the development half
for a, store in sets.items():
    spaces = sorted({m["namespace"] for m in store["memories"]} - {"global"}) or ["global"]
    qs = []
    for b, other in sets.items():
        seen = set()
        for q in other["queries"] if b != a else []:
            if q["q"] not in seen:
                seen.add(q["q"])
                n = len(qs)
                qs.append({**q, "id": f"x{n}", "namespace": spaces[n % len(spaces)], "kind": "offtopic", "expected": []})
    name = f"cross_{a.replace('/', '_')}"
    (out / f"{name}.json").write_text(json.dumps({**store, "name": name, "queries": qs}))
    print(name, len(qs), "questions")
