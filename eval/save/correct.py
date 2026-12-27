"""eval/correct (its development set) with one build, two calls at a time.   correct.py BINARY WORK ARM [READINGS]
MAX_CALLS stops it: its calls do not go through the shim, so they are counted here."""
import concurrent.futures as cf
import importlib.util as iu
import json
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sp = iu.spec_from_file_location("correct_run", os.path.join(HERE, "..", "correct", "run.py"))
C = iu.module_from_spec(sp)
sp.loader.exec_module(C)
binary, work, arm = sys.argv[1:4]
os.makedirs(work, exist_ok=True)
MODELS = os.environ["S1"] + "/models"


class Counted(C.Claude):
    def __call__(self, *a, **k):
        if len(self.cache) >= int(os.environ.get("MAX_CALLS", 600)):
            raise SystemExit("the limit of calls is reached")
        return super().__call__(*a, **k)


if __name__ == "__main__":
    claude = Counted(work, 1e9)
    data = json.load(open(os.path.join(HERE, "..", "correct", "set.json"), encoding="utf-8"))
    jobs = [(s, rep) for s in data for rep in range(int((sys.argv[4:] or [1])[0]))]
    with cf.ThreadPoolExecutor(2) as ex:
        rows = list(ex.map(lambda j: C.one(claude, os.path.abspath(binary), MODELS, *j), jobs))
    json.dump(rows, open(os.path.join(work, arm + ".json"), "w", encoding="utf-8"), indent=1, ensure_ascii=False)
    print(arm, len(rows), "readings; calls in all", len(claude.cache))
    C.table(rows)
    print("replies that name an older note:", sum("similar #" in c[2] for r in rows for c in r["calls"]))
