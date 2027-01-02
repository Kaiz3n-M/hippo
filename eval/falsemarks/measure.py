#!/usr/bin/env python3
"""Marks of `older_f` on pairs of notes, for one or more test binaries.

python3 -I measure.py [-v] PAIRS TESTBINARY...
PAIRS: JSON lines {old, new, want}, or a file of eval/marks ({"pairs": [{…, same}]}).
TESTBINARY: what `cargo test --no-run` built.
"""
import json, os, subprocess, sys, tempfile

args = sys.argv[1:]
verbose = "-v" in args
args = [a for a in args if a != "-v"]
text = open(args[0]).read()
try:
    pairs = json.loads(text)["pairs"]
except (ValueError, KeyError):
    pairs = [json.loads(line) for line in text.splitlines() if line.strip()]
want = [p["want"] if "want" in p else p["same"] for p in pairs]
pairs = [{"id": str(i), "old": p["old"], "new": p["new"], "old_ns": p.get("old_ns", "shop"), "new_ns": p.get("new_ns", "shop")} for i, p in enumerate(pairs)]
before = None
for binary in args[1:]:
    with tempfile.TemporaryDirectory() as d:
        src, out = os.path.join(d, "in.json"), os.path.join(d, "out.jsonl")
        with open(src, "w") as f:
            json.dump({"pairs": pairs}, f)
        env = dict(os.environ, HIPPO_MARKS_IN=src, HIPPO_MARKS_OUT=out)
        subprocess.run([os.path.abspath(binary), "--ignored", "--exact", "change::tests::every_mark"], env=env, check=True, stdout=subprocess.DEVNULL)
        kinds = [json.loads(line)["kind"] for line in open(out)]
    marked = [k == "mark" for k in kinds]
    moved = [k in ("past", "restates") for k in kinds]
    print(f"{os.path.basename(binary)}: true marked {sum(m for m, w in zip(marked, want) if w)} of {sum(want)}, false marked {sum(m for m, w in zip(marked, want) if not w)} of {len(want) - sum(want)}"
          f" (only moved: true {sum(m for m, w in zip(moved, want) if w)}, false {sum(m for m, w in zip(moved, want) if not w)})")
    for i, p in enumerate(pairs):
        if verbose and (marked[i] != want[i] if before is None else marked[i] != before[i]):
            print("  ", "marked " if marked[i] else "nothing", "wanted" if want[i] else "wrong ", "|", p["old"], "=>", p["new"])
    before = marked
