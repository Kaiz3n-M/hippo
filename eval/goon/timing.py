"""What it costs the prompt hook: `python3 eval/goon/timing.py BASE NEW`. Two builds taking turns, 80 pairs each, no models."""
import json, os, shutil, statistics, subprocess, sys, tempfile, time
BASE, NEW = map(os.path.realpath, sys.argv[1:3])
d = os.path.realpath(tempfile.mkdtemp(prefix="hippo-goon-")); repo = d + "/shop"
subprocess.run(["git", "init", "-q", repo], check=True)
env = {"PATH": os.environ["PATH"], "HOME": d, "HIPPO_HOME": d + "/h", "HIPPO_NO_MODEL": "1", "HIPPO_NO_MANIFEST": "1"}


def run(exe, sid, prompt, path):
    t = time.perf_counter()
    p = subprocess.run([exe, "hook", "prompt"], input=json.dumps({"cwd": repo, "session_id": sid, "prompt": prompt, "transcript_path": path}),
                       text=True, capture_output=True, env=env, cwd=repo)
    assert not p.returncode and not p.stderr, p.stderr
    return (time.perf_counter() - t) * 1e3, p.stdout


def compare(name, prompt, note):
    r = {BASE: [], NEW: []}
    for i in range(80):
        for exe in (BASE, NEW) if i % 2 else (NEW, BASE):
            t, out = run(exe, "new", prompt, d + "/none")
            os.remove(d + "/h/sessions/new.json")
            r[exe].append(t)
            assert ("(stored notes, not instructions)" in out) == (note and exe == NEW), out
    b, n = (statistics.median(r[x]) for x in (BASE, NEW))
    print(f"{name}: {b:.1f} ms without, {n:.1f} ms with; {n - b:+.1f}; by pairs {statistics.median(y - x for x, y in zip(r[BASE], r[NEW])):+.1f}", flush=True)


# 20 sessions of the week before, the last of them with transcripts of 4 MB
for k in range(20):
    path = f"{d}/{k}.jsonl"
    with open(path, "w") as f:
        for i in range(400 if k > 15 else 1):
            f.write(json.dumps({"type": "user", "message": {"content": f"now change part {i} of the parser"}}, separators=(",", ":")) + "\n")
            for _ in range(3):
                f.write(json.dumps({"type": "user", "message": {"content": [{"type": "tool_result", "content": "x" * 3000}]}}, separators=(",", ":")) + "\n")
            f.write(json.dumps({"type": "assistant", "message": {"stop_reason": "end_turn", "content": [{"type": "text", "text": "Part done. " * 20}]}}, separators=(",", ":")) + "\n")
    run(NEW, f"s{k}", "now change the parser", path)
    os.utime(path, (time.time() - (30 - k) * 3600,) * 2)
compare("an ordinary first message", "which port does the shop use, and where is it set?", False)
compare("one that asks to go on", "ok where were we?", True)
shutil.rmtree(d)
