#!/usr/bin/env python3
"""usual.json: which parts the `usual` solution of a task keeps, that of a developer who was never
told. Runs the checks of eval/small/test on copies in a temporary folder. No model is called.

    python3 eval/wording/usual.py
"""
import json, os, shutil, subprocess, sys, tempfile

HERE = os.path.dirname(os.path.abspath(__file__))
M = os.path.join(HERE, "..", "small", "test", "material")
out = {}
with tempfile.TemporaryDirectory() as tmp:
    for p in sorted(os.listdir(M)):
        d = os.path.join(M, p)
        if not os.path.isdir(d):
            continue
        for c in sorted(os.listdir(os.path.join(d, "checks"))):
            if c in ("near", "none"):
                continue
            w = os.path.join(tmp, f"{p}-{c}")
            shutil.copytree(os.path.join(d, "files"), w)
            shutil.copytree(os.path.join(d, "checks", c, "usual"), w, dirs_exist_ok=True)
            r = subprocess.run(
                [sys.executable, "-B", os.path.abspath(os.path.join(d, "checks", c, "check.py"))],
                cwd=w, capture_output=True, text=True, timeout=60,
                env={"PATH": os.environ["PATH"], "HOME": w, "PYTHONPATH": w},
            )
            lines = dict(x.split()[:2] for x in r.stdout.splitlines() if x)
            out[f"{p}/{c}"] = {k: v == "ok" for k, v in lines.items() if k != "works"}
with open(os.path.join(HERE, "usual.json"), "w") as f:
    f.write("{\n" + ",\n".join(f" {json.dumps(k)}: {json.dumps(v)}" for k, v in out.items()) + "\n}\n")
