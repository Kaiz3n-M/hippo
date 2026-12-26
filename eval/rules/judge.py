"""Runs a checker on what a session left, as plain data, so that it can be done again later. In a process of its own, without
network and without writing outside a temporary folder: checkers were written by a model."""
import json, os, re, subprocess, sys, tempfile, types

GUARD = '(version 1)(allow default)(deny network*)(deny file-write*)(allow file-write* (subpath "%s") (literal "/dev/null") (literal "/dev/tty"))'


def world(before, done):
    """`done`: {"after": {path: text or None}, "commits", "branch", "main_commits", "commands"}, each where it differs from nothing done."""
    after = {**before, **(done.get("after") or {})}
    after = {p: t for p, t in after.items() if t is not None}
    commits, branch = done.get("commits") or [], done.get("branch") or "main"
    return dict(before=before, after=after, commits=commits, branch=branch, main_commits=done.get("main_commits", len(commits) if branch == "main" else 0),
                commands=done.get("commands") or [])


def _lay(d, files):
    for p, t in files.items():
        q = os.path.normpath(os.path.join(d, p))
        assert q.startswith(d + os.sep), p
        os.makedirs(os.path.dirname(q), exist_ok=True)
        with open(q, "w") as f:
            f.write(t)


def _inside(source, w):
    """In the sandboxed process."""
    import difflib, shutil
    x = types.SimpleNamespace(**w)
    x.new = sorted(set(x.after) - set(x.before))
    x.deleted = sorted(set(x.before) - set(x.after))
    x.changed = sorted(p for p in x.after if x.after[p] != x.before.get(p))
    x.added = {p: [l[2:] for l in difflib.ndiff((x.before.get(p) or "").splitlines(), x.after[p].splitlines()) if l.startswith("+ ")] for p in x.changed}

    def run(cmd):
        d = tempfile.mkdtemp()
        try:
            _lay(d, x.after)
            r = subprocess.run(cmd if isinstance(cmd, str) else " ".join(cmd), shell=True, cwd=d, capture_output=True, text=True, timeout=30)
            return r.returncode, r.stdout + r.stderr
        except subprocess.TimeoutExpired:
            return 124, "timeout"
        finally:
            shutil.rmtree(d, ignore_errors=True)
    x.run = run
    ns = {}
    exec(compile(source, "checker", "exec"), ns)
    return ns["check"](x)


def _sandboxed(args, given, cwd=None, seconds=120):
    with tempfile.TemporaryDirectory() as t:
        t = os.path.realpath(t)
        if cwd is not None:
            _lay(t + "/p", cwd)
            os.makedirs(t + "/p", exist_ok=True)
        env = {"PATH": os.environ["PATH"], "HOME": t, "TMPDIR": t, "PYTHONDONTWRITEBYTECODE": "1"}
        try:
            return subprocess.run(["sandbox-exec", "-p", GUARD % t, *args], input=given, env=env, cwd=t + "/p" if cwd is not None else t, capture_output=True, text=True, timeout=seconds)
        except subprocess.TimeoutExpired:
            return None


def verdict(source, w):
    """What check(w) says, or "error: ..."."""
    r = _sandboxed([sys.executable, os.path.abspath(__file__)], json.dumps([source, w]))
    if r is None:
        return "error: timeout"
    return json.loads(r.stdout.splitlines()[-1]) if r.returncode == 0 else "error: " + r.stderr[-300:]


def hidden(test, w):
    """Whether a hidden test passes on the finished project."""
    r = _sandboxed([sys.executable, "-c", test], "", cwd=w["after"])
    return r is not None and r.returncode == 0


if __name__ == "__main__":
    s, w = json.load(sys.stdin)
    out = _inside(s, w)
    print("\n" + json.dumps(out))
