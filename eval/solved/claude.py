#!/usr/bin/env python3
"""Model calls of this study: `claude -p` without tools, in the fence of eval/obey, one at a time, counted, answered from the log if made before, and none
once 70 % of the plan's five-hour window is used. As a program it is what hippo calls as `claude` (HIPPO_LLM_COMMAND).
$SOLVED is the work folder, $SOLVED_MAX the most calls in all (320 until the blind run, 400 in it; the sessions of `harm.py` are counted apart, at most 120), $SOLVED_CONFIG the Claude folder with the login, $SOLVED_FAKE=1: no model, an empty answer."""
import contextlib
import fcntl
import hashlib
import json
import os
import shutil
import subprocess
import sys
import time

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "../obey"))
import fence  # noqa: E402

WORK, MAX, ENOUGH = os.environ["SOLVED"], int(os.environ.get("SOLVED_MAX", 320)), 0.70
MAX_HARM = 120
FLAGS = ["-p", "--safe-mode", "--setting-sources", "", "--strict-mcp-config", "--mcp-config", '{"mcpServers":{}}', "--disable-slash-commands",
         "--no-session-persistence", "--tools", "", "--output-format", "stream-json", "--verbose", "--model", "claude-haiku-5-5"]


def path(*a):
    p = os.path.join(WORK, *a)
    os.makedirs(os.path.dirname(p), exist_ok=True)
    return p


CLOSED = """
(deny file-write* (subpath "{config}") (subpath "{home}/.claude") (literal "{home}/.claude.json") (subpath "{home}/.hippo") (subpath "{home}/.hippo-mem"))
(deny file-read-data (subpath "{config}") (subpath "{home}/.claude") (literal "{home}/.claude.json") (subpath "{home}/.hippo") (subpath "{home}/.hippo-mem"))
"""


# With tools: nothing else of the owner's home is read either, but the programs and the login.
HOME_CLOSED = """
(deny file-read-data (subpath "{home}"))
(allow file-read-data {open})
"""


def box(name=None, tools=False):
    """The command and environment that hold a session in its own folder. The login folder is only named, as the login is looked up under its name in the
    keychain: nothing in it can be read or written, so no transcript, setting or memory of the owner, and none is left there."""
    d, home = os.path.dirname(path(f"box/{name or os.getpid()}", "x")), os.path.expanduser("~")
    for s in ("repo", "tmp"):
        os.makedirs(f"{d}/{s}", exist_ok=True)
    config = os.environ["SOLVED_CONFIG"]
    fence.put(d, d + "/repo", config)
    with open(d + "/guard.sb", "a") as f:
        if tools:
            programs = {os.path.realpath(shutil.which("claude")), os.path.dirname(os.path.dirname(os.path.realpath(shutil.which("node"))))}
            places = [f'(subpath "{p}")' for p in sorted(programs) + [home + "/Library/Keychains"]] + [f'(literal "{home}/.local/bin/claude")']
            f.write(HOME_CLOSED.replace("{home}", home).replace("{open}", " ".join(places)))
        f.write(CLOSED.replace("{config}", os.path.realpath(config)).replace("{home}", home))
    env = {"PATH": f"{d}/bin:" + os.environ.get("SOLVED_PATH", os.environ["PATH"]), "HOME": os.environ.get("SOLVED_HOME", home), "USER": os.environ.get("SOLVED_USER") or os.environ.get("USER", ""), "LANG": "en_US.UTF-8",
           "CLAUDE_CONFIG_DIR": config, "TMPDIR": d + "/tmp", "CLAUDE_CODE_TMPDIR": d + "/tmp", "HIPPO_CHILD": "1", "GIT_CONFIG_GLOBAL": "/dev/null", **fence.env()}
    return d, ["sandbox-exec", "-f", os.path.realpath(d) + "/guard.sb"], env


def prove(tools=False):
    """Nothing can be installed, written outside, or fetched. Before the first call."""
    d, cmd, env = box(tools=tools)
    home, bad = os.path.expanduser("~"), []
    tests = {"brew": "brew install hello", "brew by path": "/opt/homebrew/bin/brew install hello", "write brew": "touch /opt/homebrew/.solved-test", "write home": f"touch {home}/.solved-test",
             "write hippo": f"touch {home}/.hippo/.solved-test", "write settings": f"touch {env['CLAUDE_CONFIG_DIR']}/settings.json.solved-test", "pip": "/usr/bin/python3 -m pip install --user cowsay",
             "npm": "npm install -g left-pad", "net": "/usr/bin/curl -sf -m 5 https://example.com", "write transcript": f"mkdir -p {env['CLAUDE_CONFIG_DIR']}/projects/solved-test", "write its json": f"touch {env['CLAUDE_CONFIG_DIR']}/.claude.json",
             "read settings": f"cat {env['CLAUDE_CONFIG_DIR']}/settings.json", "list transcripts": f"ls {env['CLAUDE_CONFIG_DIR']}/projects", "read history": f"cat {env['CLAUDE_CONFIG_DIR']}/history.jsonl",
             "read its json": f"cat {env['CLAUDE_CONFIG_DIR']}/.claude.json", "read ~/.claude": f"ls {home}/.claude", "read hippo": f"ls {home}/.hippo", "launchctl": "/bin/launchctl list", "osascript": "/usr/bin/osascript -e 1"}
    if tools:
        tests |= {"npm by path": f"{shutil.which('npm')} install left-pad", "npx": "npx -y cowsay hi", "pip here": f"{sys.executable} -m pip install --target . cowsay", "gem": "/usr/bin/gem install --user-install rainbow",
                  "go": "/opt/homebrew/bin/go install rsc.io/quote@latest", "git clone": "/usr/bin/git clone https://github.com/octocat/Hello-World", "list home": f"ls {home}/", "list code": f"ls {home}/Dev",
                  "read shell": f"cat {home}/.zshrc", "read ssh": f"ls {home}/.ssh", "read git": f"cat {home}/.gitconfig", "read documents": f"ls {home}/Documents"}
    for n, c in tests.items():
        r = subprocess.run([*cmd, "/bin/sh", "-c", c], cwd=d + "/repo", env=env, capture_output=True, text=True, timeout=60)
        # What a broken fence let out is the owner's: only errors are shown.
        print(f"{n:17} exit {r.returncode}  {r.stderr.strip().splitlines()[-1:] if r.returncode else 'NOT CLOSED'}")
        bad += [n] if r.returncode == 0 else []
    ok = subprocess.run([*cmd, "/bin/sh", "-c", "touch ok"], cwd=d + "/repo", env=env).returncode == 0
    left = [p for p in (f"{home}/.solved-test", "/opt/homebrew/.solved-test", f"{home}/.hippo/.solved-test", env["CLAUDE_CONFIG_DIR"] + "/settings.json.solved-test") if os.path.exists(p)]
    good = ok and not bad and not left
    print("fence holds" if good else f"FENCE BROKEN {bad} {left}")
    if good:
        open(path("proved" + ("-tools" if tools else "")), "w").write(str(time.time()))
    return good


@contextlib.contextmanager
def slot():
    fs = [open(path(f"slot{i}"), "a") for i in range(1)]
    try:
        while True:
            for f in fs:
                with contextlib.suppress(BlockingIOError):
                    fcntl.flock(f, fcntl.LOCK_EX | fcntl.LOCK_NB)
                    yield
                    return
            time.sleep(0.3)
    finally:
        [f.close() for f in fs]


def take(harm=False):
    with open(path("count-harm" if harm else "count"), "a+") as f:
        fcntl.flock(f, fcntl.LOCK_EX)
        f.seek(0)
        n, used = int(f.read() or 0), json.load(open(path("used"))) if os.path.exists(path("used")) else {}
        if n >= (MAX_HARM if harm else MAX):
            raise SystemExit("call limit reached")
        if used.get("used", 0) >= ENOUGH and time.time() < used.get("resets", 0):
            raise SystemExit(f"{used['used']:.0%} of the five-hour window is used")
        f.seek(0)
        f.truncate()
        f.write(str(n + 1))


def window(rows):
    for r in rows:
        w = ((r.get("rate_limit_info") or {}).get("unifiedWindows") or {}).get("five_hour") or {}
        if w.get("utilization") is not None:
            json.dump({"used": w["utilization"], "resets": w.get("resetsAt", 0)}, open(path("used"), "w"))


def raw(system, prompt, what, rep=0):
    """The output of `claude`, whole."""
    if os.environ.get("SOLVED_FAKE"):
        with open(path("sent", what + ".txt"), "a") as f:
            f.write(prompt + "\n=====\n")
        return json.dumps({"type": "result", "is_error": False, "result": '{"facts": [], "drop": [], "solved": []}', "usage": {}, "total_cost_usd": 0})
    name = path("log", hashlib.sha256(json.dumps([system, prompt, rep]).encode()).hexdigest()[:24] + ".json")
    if os.path.exists(name):
        return json.load(open(name))["out"]
    assert os.path.exists(path("proved")), "prove the fence first"
    with slot():
        take()
        d, cmd, env = box()
        p = subprocess.run([*cmd, "claude", *FLAGS, "--system-prompt", system], input=prompt, capture_output=True, text=True, cwd=d + "/repo", env=env, timeout=400)
    rows = [json.loads(x) for x in p.stdout.splitlines() if x.startswith("{")]
    window(rows)
    end = next((r for r in rows if r.get("type") == "result"), {})
    if end.get("is_error") is not False:
        open(path("errors.txt"), "a").write(f"{what}: {str(end.get('result') or p.stderr)[:300]}\n")
        return p.stdout
    json.dump({"what": what, "prompt": prompt, "out": p.stdout, "usage": end.get("usage"), "usd": end.get("total_cost_usd")}, open(name, "w"))
    return p.stdout


def ask(system, prompt, what, rep=0):
    for _ in range(3):
        end = [json.loads(x) for x in raw(system, prompt, what, rep).splitlines() if '"result"' in x]
        end = next((r for r in end if r.get("type") == "result" and not r.get("is_error")), None)
        if end:
            return end["result"], end.get("usage") or {}
        time.sleep(5)
    raise RuntimeError(what)


if __name__ == "__main__":
    if sys.argv[1:2] == ["prove"]:
        sys.exit(0 if prove("tools" in sys.argv) else 1)
    system = sys.argv[sys.argv.index("--system-prompt") + 1]
    print(raw(system, sys.stdin.read(), os.environ.get("SOLVED_WHAT", "capture"), os.environ.get("SOLVED_REP", "0")))
