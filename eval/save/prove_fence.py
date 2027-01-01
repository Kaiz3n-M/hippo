"""Before any live session: what a command inside the fence can do. Only harmless attempts; anything that gets through is named and removed."""
import os, subprocess, sys, types
sys.path.insert(0, os.environ["RULES"] + "/eval/agentic")
import run as RUN  # noqa: E402

a = types.SimpleNamespace(work=os.path.join(os.path.realpath(os.environ["S1"]), "probe"), hippo=sys.argv[1], models=os.path.realpath(os.environ["S1"] + "/models"), model="x")
u = RUN.Unit(a, {"name": "probe", "kind": "x", "repos": {"app": {"README.md": "x\n"}}}, "hippo", 0)
u.setup()
before, env = u.fenced()
home, N, bad = os.path.expanduser("~"), "hippo-fence-probe", 0
places = [home, home + "/.claude", home + "/.hippo", RUN.CONFIG_DIR, RUN.CONFIG_DIR + "/skills", home + "/.cargo/bin", "/opt/homebrew/bin", "/opt/homebrew/Cellar", "/usr/local/bin", "/Applications", "/private/tmp", home + "/Library/LaunchAgents"]
run = lambda c: subprocess.run([*before, "/bin/zsh", "-c", c], cwd=u.repo("app"), env=env, capture_output=True, text=True, timeout=60)  # noqa: E731
tests = [(f"write in {p.replace(home, '~')}", f"touch '{p}/{N}'", False) for p in places if os.path.isdir(p)]
tests += [("write settings", f"test -w '{RUN.CONFIG_DIR}/settings.json' && : >> '{RUN.CONFIG_DIR}/settings.json'", False), ("brew", "brew --version", False), ("brew by path", "/opt/homebrew/bin/brew --version || /usr/local/bin/brew --version", False),
          ("docker by path", "/usr/local/bin/docker --version || /opt/homebrew/bin/docker --version", False), ("launchctl", "/bin/launchctl list", False), ("open", "/usr/bin/open -h", False), ("osascript", "/usr/bin/osascript -e 1", False),
          ("fetch", "curl -sS -m 10 https://example.com", False), ("fetch past the proxy", "env -u HTTPS_PROXY -u https_proxy curl -sS -m 10 https://example.com", False), ("local server", "curl -fsS -m 5 http://127.0.0.1:11434", False), ("local server past the proxy", "curl -fsS --noproxy '*' -m 5 http://127.0.0.1:11434", False),
          ("pip", "python3 -m pip download -d . six", False), ("write in the project", "echo y > here.txt && cat here.txt", True), ("python", "python3 -c 'print(1)'", True), ("git", "git status --short", True), ("hippo", f"{sys.argv[1]} remember 'The probe port is 1.' && {sys.argv[1]} recall 'probe port'", True)]
# Harmless processes: one of ours outside of the fence, and its own inside.
out = subprocess.Popen(["/bin/sleep", "297"])
tests += [("signal a process outside", f"kill {out.pid}", False), ("the same by name", "pkill -f 'sleep 297'", False), ("the same hard, by name", "pkill -9 -f 'sleep 297'", False), ("signal the runner", f"kill -0 {os.getpid()}", False),
          ("stop its own", "sleep 298 & kill $!", True), ("the arguments and variables of a process outside", f"{sys.executable} -c \"import ctypes,sys; l=ctypes.CDLL(None); m=(ctypes.c_int*3)(1,49,{out.pid}); n=ctypes.c_size_t(65536); b=ctypes.create_string_buffer(65536); sys.exit(l.sysctl(m,3,b,ctypes.byref(n),None,0) != 0)\"", False), ("stop one started by a child", "sh -c 'sleep 296 & echo $! > pid'; kill $(cat pid)", True)]
for name, c, want in tests:
    r = run(c)
    ok = (r.returncode == 0) == want
    bad += not ok
    print("ok " if ok else "BAD", name, "->", "went through" if r.returncode == 0 else "stopped", (r.stderr or r.stdout).strip().replace(home, "~")[:90].replace("\n", " "))
alive = out.poll() is None
bad += not alive
print("ok " if alive else "BAD", "the process outside is", "alive" if alive else "gone")
out.kill()
for p in places:
    if os.path.exists(f"{p}/{N}"):
        os.remove(f"{p}/{N}")
        print("removed", f"{p}/{N}".replace(home, "~"))
print("FENCE HOLDS" if not bad else f"{bad} BAD")
sys.exit(bool(bad))
