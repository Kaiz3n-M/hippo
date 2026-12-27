"""When the `post-tool` hook speaks, without a model: python3 filter.py DEV.json HIPPO. Every question of the material, answered, one dialog each."""
import collections, json, os, subprocess, sys, tempfile
home = tempfile.mkdtemp()
spoke, n, look = collections.Counter(), collections.Counter(), []
for p in json.load(open(sys.argv[1])):
    for q in p["questions"]:
        a = {q["question"]: q["answer"]}
        ev = {"session_id": "s", "cwd": home, "hook_event_name": "PostToolUse", "tool_name": "AskUserQuestion", "tool_input": {"answers": a}, "tool_response": {"answers": a, "annotations": {}}}
        o = subprocess.run([sys.argv[2], "hook", "post-tool"], input=json.dumps(ev), capture_output=True, text=True, env={"HOME": home, "HIPPO_HOME": home, "PATH": os.environ["PATH"]}).stdout
        k = q["kind"] + (", lasting" if q["lasting"] else ", for the task")
        n[k] += 1; spoke[k] += bool(o)
        if bool(o) != (q["lasting"]) and (q["kind"] in ("risky", "typed") or q["lasting"]):
            look.append((k, "spoke" if o else "silent", q["question"], q["answer"]))
for k in sorted(n):
    print(f"{k}: speaks after {spoke[k]} of {n[k]}")
print(*look, sep="\n")
