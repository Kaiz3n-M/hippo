#!/usr/bin/env python3
"""The current fact saved beside the old one, with no key and no `replaces`: what do replies show? No model calls.

    HIPPO_MODELS=DIR python3 eval/correct/keyless.py path/to/hippo

For every scenario of set.json with a new fact, its sentence "now" is saved with `remember` (once as it is, once with
a key nobody used before), and the question of a week later goes to `recall` and to the prompt hook. "Named" counts
replies to `remember` that name the old note.
"""
import json
import os
import re
import shutil
import subprocess
import sys
import tempfile
import time

import importlib.util
HERE = os.path.dirname(os.path.abspath(__file__))
spec = importlib.util.spec_from_file_location("correct_run", os.path.join(HERE, "run.py"))
R = importlib.util.module_from_spec(spec)
spec.loader.exec_module(R)


def one(hippo, models, s, key):
    tmp = tempfile.mkdtemp(prefix="hippo-keyless-")
    try:
        home, cwd = os.path.join(tmp, "home"), os.path.join(tmp, s["project"])
        os.makedirs(home)
        os.makedirs(cwd)
        os.symlink(os.path.abspath(models), os.path.join(home, "models"))
        env = {k: v for k, v in os.environ.items() if not k.startswith(("HIPPO_", "CLAUDE"))}
        env.update(HOME=tmp, HIPPO_HOME=home)
        subprocess.run(["git", "init", "-q"], cwd=cwd, env=env, check=True)
        now = int(time.time())
        rows = [{"namespace": "global" if re.match(r"(the )?user\b", t, re.I) else s["project"], "text": t,
                 "created_at": now - 86400 * (60 - 5 * i)} for i, t in enumerate(s["notes"])]
        subprocess.run([hippo, "import", "-"], input="\n".join(map(json.dumps, rows)), env=env, cwd=cwd, text=True,
                       capture_output=True, check=True)
        srv = R.Server(hippo, env, cwd)
        listed = srv.call("list", {"limit": 50}) + "\n" + srv.call("list", {"limit": 50, "namespace": "global"})
        old = next(int(m[1]) for m in re.finditer(r"^#(\d+) (.*)$", listed, re.M) if s["notes"][s["target"]] in m[2])
        args = {"text": s["now"]}
        if re.match(r"(the )?user\b", s["now"], re.I):
            args["scope"] = "global"
        if key:
            args["key"] = "topic.current"
        t = time.time()
        said = srv.call("remember", args)
        ms = 1000 * (time.time() - t)
        new = int(re.search(r"saved #(\d+)", said)[1])
        out = {"named": f"similar #{old}" in said, "ms": ms, "extra": len(said) // 4}
        p = json.dumps({"cwd": cwd, "session_id": "s2", "prompt": s["later"]})
        hook = subprocess.run([hippo, "hook", "prompt"], input=p, env=env, cwd=cwd, text=True, capture_output=True)
        for name, reply in (("recall", srv.call("recall", {"query": s["later"]})), ("hook", hook.stdout)):
            at = {int(m[1]): (i, m[0]) for i, m in enumerate(re.finditer(r"^#(\d+) .*$", reply, re.M))}
            shown = old in at and "superseded by" not in at[old][1]
            out[name] = "alone" if shown and new not in at else "above" if shown and at[old][0] < at[new][0] else \
                "below" if shown else "marked or gone"
        srv.close()
        return out
    finally:
        shutil.rmtree(tmp, ignore_errors=True)


def main():
    hippo, models = os.path.abspath(sys.argv[1]), os.environ["HIPPO_MODELS"]
    data = json.load(open(os.path.join(HERE, "set.json"), encoding="utf-8"))
    for name, kinds in (("a change", ("corrected", "passing", "partly")), ("only wrong", ("onlywrong",)),
                        ("both hold", ("also",))):
        part = [s for s in data if s["kind"] in kinds]
        for key in (False, True):
            rows = [one(hippo, models, s, key) for s in part]
            line = f"{name}, {'new key' if key else 'no key'}: {len(rows)} saved, old one named {sum(r['named'] for r in rows)}"
            for w in ("recall", "hook"):
                line += f"; {w}: " + ", ".join(f"{k} {n}" for k in ("alone", "above", "below", "marked or gone")
                                               if (n := sum(r[w] == k for r in rows)))
            ms = sorted(r["ms"] for r in rows)
            print(line + f"; save {ms[len(ms) // 2]:.0f} ms, reply {sum(r['extra'] for r in rows) / len(rows):.0f} tokens")


if __name__ == "__main__":
    main()
