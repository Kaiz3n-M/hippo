"""What stores.py and run.py share: where things are, and eval/models/run.py (the fence, `setup`, the plan's windows) set to this test.

Settings: BLIND_SET `main` (the 19 projects) or `trial` (the two thrown-away ones); BLIND_KEEP the folder that holds the material and takes all that
is made (outside of the repository); BLIND_WORK a short folder outside of the home folder; BLIND_UF2 the second blind test's folder, for the fillers;
TEST_MODELS hippo-mem's models; TEST_BINS the folder of the builds; TEST_LOCKS the folder of the build locks; CLAUDE_CONFIG_DIR the login's."""
import json
import os
import sys

sys.dont_write_bytecode = True
H = os.path.dirname(os.path.abspath(__file__))
E = os.environ
SET = E.get("BLIND_SET", "main")
assert SET in ("main", "trial")
KEEP = os.path.realpath(E["BLIND_KEEP"])
MAT = KEEP + ("/material" if SET == "main" else "/diag")
DATA = f"{KEEP}/data/{SET}"
NAMES = ["ballast", "copperplate"] if SET == "trial" else sorted(n for n in os.listdir(MAT) if os.path.isdir(f"{MAT}/{n}"))
ARMS = json.load(open(H + "/arms.json"))
os.makedirs(DATA, exist_ok=True)
E.update(TEST_WORK=E.get("BLIND_WORK", "/private/tmp/arrive-run") + "-" + SET, TEST_OUT=DATA + "/out", TEST_MATERIAL=MAT, TEST_ARMS=H + "/arms.json")
os.makedirs(E["TEST_OUT"], exist_ok=True)
os.makedirs(E["TEST_WORK"], exist_ok=True)
sys.path.insert(0, H + "/../../models")
import importlib.util  # noqa: E402

_s = importlib.util.spec_from_file_location("models_run", H + "/../../models/run.py")
R = importlib.util.module_from_spec(_s)
_s.loader.exec_module(R)
sys.path.insert(0, H)
import form  # noqa: E402

R.FIVE, R.WEEK = 0.70, 0.80
load = lambda *p: json.load(open(os.path.join(*p), encoding="utf-8"))  # noqa: E731
decisions = lambda n: {d["id"]: d for c in load(MAT, n, "conversations.json") for d in c["decisions"]}  # noqa: E731
tested = lambda n: [i for i, d in decisions(n).items() if d["tested"]]  # noqa: E731
