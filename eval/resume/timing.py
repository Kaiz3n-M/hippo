"""What the note costs in time: `python3 eval/resume/timing.py BASE NEW`. Hooks of two builds, taking turns."""
import json, os, shutil, statistics, subprocess, sys, tempfile, time
BASE, NEW = map(os.path.realpath, sys.argv[1:3])
d = os.path.realpath(tempfile.mkdtemp()); repo = d + "/shop"
subprocess.run(["git", "init", "-q", repo], check=True)
env = {"PATH": os.environ["PATH"], "HOME": d, "HIPPO_HOME": d + "/h"}


def run(exe, event, **kw):
    t = time.perf_counter()
    p = subprocess.run([exe, "hook", event], input=json.dumps({"cwd": repo, **kw}), text=True, capture_output=True, env=env, cwd=repo)
    assert not p.returncode and not p.stderr, p.stderr
    return (time.perf_counter() - t) * 1e3, p.stdout


def compare(name, event, note=None, **kw):
    r = {BASE: [], NEW: []}
    for i in range(80):
        for exe in (BASE, NEW) if i % 2 else (NEW, BASE):
            t, out = run(exe, event, **kw)
            r[exe].append(t)
            if exe == NEW and note is not None:
                assert ("The last session here" in out) == note, out
    b, n = (statistics.median(r[x]) for x in (BASE, NEW))
    print(f"{name}: {b:.1f} ms without, {n:.1f} ms with; {n - b:+.1f}", flush=True)


def one(last):
    path = d + "/one.jsonl"
    with open(path, "w") as f:
        def w(kind, **message):
            f.write(json.dumps({"type": kind, "message": message}, separators=(",", ":")) + "\n")
        for i in range(400):
            w("user", content=f"now change part {i} of the parser")
            for _ in range(3):
                w("user", content=[{"type": "tool_result", "content": "x" * 3000}])
            w("assistant", stop_reason="end_turn", content=[{"type": "text", "text": "Part done. " * 20}])
        w("user", content=last)
        w("assistant", stop_reason="end_turn", content=[{"type": "text", "text": "Fine."}])
    run(NEW, "prompt", session_id="one", prompt=last, transcript_path=path)
    run(NEW, "session-end", session_id="one")
    return path


new = {"session_id": "two", "source": "startup"}
one("thanks"); compare("start, the last one finished", "session-start", False, **new)
one("gotta run, finish the rest tomorrow"); compare("start, with a note", "session-start", True, **new)
for i in range(20):
    run(NEW, "prompt", session_id=f"o{i}", prompt="hello there", transcript_path=d + "/none")
compare("start, with a note and 20 other sessions", "session-start", True, **new)
path = one("thanks")
compare("prompt", "prompt", session_id="one", prompt="which port does the shop use", transcript_path=path)
compare("stop", "stop", session_id="one", transcript_path=path)
print(f"session-end: {statistics.median(run(NEW, 'session-end', session_id='one')[0] for _ in range(40)):.1f} ms")
shutil.rmtree(d)
