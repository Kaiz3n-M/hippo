"""What the prompt hook of each program keeps of the messages in FILE.
    python3 -I eval/steer/run.py FILE PROGRAM [PROGRAM...]"""
import json, os, shutil, subprocess, sys, tempfile
rows = [json.loads(l) for l in open(sys.argv[1])]
for b in sys.argv[2:]:
    kept = {True: 0, False: 0}
    good = {True: 0, False: 0}
    wrong = []
    for i, r in enumerate(rows):
        d = tempfile.mkdtemp()
        env = {k: v for k, v in os.environ.items() if not k.startswith(("CLAUDE", "HIPPO"))}
        env.update(HOME=d, USERPROFILE=d, HIPPO_HOME=d + "/h", XDG_CONFIG_HOME=d + "/c", CLAUDE_CONFIG_DIR=d + "/cl", HIPPO_NO_MODEL="1", HIPPO_NAMESPACE="p")
        out = subprocess.run([b, "hook", "prompt"], cwd=d, env=env, text=True, capture_output=True, input=json.dumps({"session_id": "s", "cwd": d, "prompt": r["prompt"]})).stdout
        shutil.rmtree(d)
        want = r["session"]
        kept[want] += "keeps for a while" in out
        good[want] += "saved from this message" in out
        if ("keeps for a while" in out) != want:
            wrong.append((want, r["prompt"]))
    n = sum(kept.values())
    print(f"{os.path.basename(b)}: kept {kept[True]} of {sum(r['session'] for r in rows)} standing, {kept[False]} of {sum(not r['session'] for r in rows)} for once ({kept[False]}/{n} wrong); saved for good {good[True]}, {good[False]}")
    json.dump(wrong, open(os.path.basename(b) + ".wrong.json", "w"), indent=1) if "--wrong" in os.environ.get("STEER", "") else None
