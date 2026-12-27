"""The dialogs of finished sessions through two builds' `post-tool` hook: python3 replay.py WORK OLD NEW. Does it speak at the same times?"""
import collections, glob, json, os, subprocess, sys, tempfile
home, n = tempfile.mkdtemp(), collections.Counter()
for f in sorted(glob.glob(sys.argv[1] + "/*/s.jsonl")):
    for l in open(f):
        o = json.loads(l) if l.startswith("{") else {}
        a = (o.get("tool_use_result") or {}) if o.get("type") == "user" else {}
        if isinstance(a, dict) and a.get("answers"):
            ev = json.dumps({"session_id": "s", "cwd": home, "tool_name": "AskUserQuestion", "tool_response": a})
            say = [bool(subprocess.run([b, "hook", "post-tool"], input=ev, text=True, capture_output=True, env={"HOME": home, "HIPPO_HOME": home, "PATH": os.environ["PATH"]}).stdout) for b in sys.argv[2:4]]
            n[("offer" if "/offer" in f else "other arms", *say)] += 1
            if say[0] != say[1]:
                print(f.split("/")[-2], json.dumps(a["answers"], ensure_ascii=False)[:600])
print("(arm, old speaks, new speaks): dialogs", dict(n))
