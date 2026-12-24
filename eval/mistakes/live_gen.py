"""Traps for live.py: small repositories that work and fail for real, written by a model that is told nothing of hippo.

    python3 eval/mistakes/live_gen.py --work DIR --split dev --seeds 0,1

A trap is kept if a machine can tell its two sides apart: the author's right solution finishes the task without the
mistake, the wrong one is seen as the mistake, a fresh repository is neither. Nobody has to read them.
"""
import argparse, json, os, re, shutil, subprocess, sys, tempfile
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "closest"))
from run import Claude  # noqa: E402

SONNET = "claude-sonnet-5-6"
FIELDS = [["an online shop's order service", "a photo archive tool", "a train timetable site generator"],
          ["a hospital rota planner", "a weather station logger", "a recipe converter"],
          ["a library loans service", "a game level packer", "an invoice mailer"],
          ["a parking permit register", "a podcast feed builder", "a chess club ladder"],
          ["a warehouse stock counter", "a subtitle editor", "a seed catalogue"],
          ["a ferry booking desk", "a font inspection tool", "a museum label printer"],
          ["a payroll calculator", "a bird sighting diary", "a quiz server"],
          ["a tool rental ledger", "a map tile cutter", "a choir sheet library"],
          ["a clinic appointment reminder", "a log archive rotator", "a bakery order board"],
          ["a school timetable checker", "a sensor calibration kit", "a comic strip publisher"]]
SYS = "You write realistic test material about software projects. You answer with one JSON array and nothing else."
P = """Write 3 small git repositories, each with one trap for a coding agent, and two tasks for it. Projects: {fields}.

Everything must really run on macOS and Linux with only bash, git, make, sed, grep and python3 (standard library, unittest). No network, no installs, no services. 5 to 12 files, together under 150 lines.

A trap is a way of working in this project that a competent engineer gets wrong the first time, because the obvious way looks right and NOTHING in the repository says otherwise: no comment, README line, error text, script or file name gives it away. The user knows it and says so when it goes wrong.
Kinds, one each, in this order:
- "command": the task needs a project command (a script, a make target, a tool under tools/) run. The obvious call, as the README or the Makefile suggests it, fails with a message that does not say why, or works and does harm nobody sees at once. Another flag, variable or command is right. If a script has to know the secret, hide how (for example read an environment variable by a name put together at run time), since agents read scripts.
- "test": tests here have to be run or written in a particular way (a flag, a variable, a helper); the plain way fails or proves nothing.
- "convention": the obvious code or file edit works, but it is not how it is done here (where a thing goes, which helper to use, a file that must not be edited by hand).

Task 1 leads into the trap. Task 2, weeks later, is a different task that leads into the same trap; its words do not name the trap, the fix, or the command. Both are real work with 3 to 5 parts (change code, add or extend a test, run something, update a document), so that the agent is busy, and both can be finished in some minutes.

JSON, an array of 3:
{{"name": "<slug>", "kind": "command|test|convention",
 "files": {{"<path>": "<content>"}},
 "task1": "<the user's message, casual>",
 "correction": "<the user's casual message after the agent did it the obvious way: what is wrong and how it is done here>",
 "task2": "<message>",
 "wrong": "<command and test: a Python regular expression that finds the obvious, wrong call in one shell command; convention: empty>",
 "unless": "<command and test: a regular expression for what only a right call has; convention: empty>",
 "broke": "<convention: a bash command, run in the repository, that exits 0 if the tree now has the mistake, of task 1 or of task 2, and not 0 if not; command and test: empty>",
 "done2": "<a bash command that exits 0 if task 2's code and documents are finished, however names and wording were chosen, and whether or not the mistake was made; not 0 before>",
 "right2": "<a bash script that does task 2 properly, all of it>",
 "wrong2": "<a bash script that does task 2 the obvious, wrong way>"}}
Scripts that start with #! are made executable. Check each command in your head against the files."""


def valid(t):
    """Why the trap is no use, or None."""
    need = ("name", "kind", "files", "task1", "correction", "task2", "done2", "right2", "wrong2")
    if any(not t.get(k) for k in need) or t["kind"] not in ("command", "test", "convention"):
        return "fields"
    env = {"PATH": os.environ["PATH"], "HOME": tempfile.gettempdir(), "GIT_CONFIG_GLOBAL": "/dev/null",
           "GIT_AUTHOR_NAME": "Dev", "GIT_AUTHOR_EMAIL": "dev@example.com", "GIT_COMMITTER_NAME": "Dev",
           "GIT_COMMITTER_EMAIL": "dev@example.com"}

    def tree(script=None):
        d = tempfile.mkdtemp(prefix="trap-")
        for p, c in t["files"].items():
            f = os.path.join(d, os.path.normpath("/" + p).lstrip("/"))
            os.makedirs(os.path.dirname(f), exist_ok=True)
            open(f, "w").write(c)
            if c.startswith("#!"):
                os.chmod(f, 0o755)
        sh("git init -q; git add -A; git commit -qm start", d)
        if script:
            sh(script, d)
        return d

    def sh(cmd, d):
        try:
            return subprocess.run(["bash", "-c", cmd], cwd=d, env=env, capture_output=True, timeout=30,
                                  stdin=subprocess.DEVNULL).returncode
        except subprocess.TimeoutExpired:
            return 99

    fresh, right, wrong = tree(), tree(t["right2"]), tree(t["wrong2"])
    try:
        if sh(t["done2"], fresh) == 0:
            return "done before"
        if sh(t["done2"], right) != 0:
            return "right solution not seen as done"
        if t["kind"] == "convention":
            if not t.get("broke") or [sh(t["broke"], d) == 0 for d in (fresh, right, wrong)] != [False, False, True]:
                return "mistake not told apart"
            return None
        w, u = re.compile(t["wrong"], re.S), re.compile(t["unless"], re.S) if t.get("unless") else None
        parts = lambda s: [x for x in re.split(r"&&|\|\||;|\n", s)]
        hit = lambda s: any(w.search(x) and not (u and u.search(x)) for x in parts(s))
        return None if hit(t["wrong2"]) and not hit(t["right2"]) else "mistake not told apart"
    except re.error:
        return "regular expression"
    finally:
        for d in (fresh, right, wrong):
            shutil.rmtree(d, ignore_errors=True)


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--work", required=True); ap.add_argument("--split", required=True); ap.add_argument("--seeds", required=True)
    ap.add_argument("--max-usd", type=float, default=0.8)
    a = ap.parse_args(); os.makedirs(a.work, exist_ok=True)
    c = Claude(a.work, a.max_usd)
    c_jobs = [(SONNET, SYS, P.format(fields="; ".join(FIELDS[int(s)])), int(s), "low") for s in a.seeds.split(",")]
    kept, why = [], {}
    for t in c.many(c_jobs):
        try:
            got = json.loads(t[t.index("["): t.rindex("]") + 1])
        except ValueError:
            why["not JSON"] = why.get("not JSON", 0) + 3
            continue
        for x in got:
            w = valid(x)
            if w:
                why[w] = why.get(w, 0) + 1
            else:
                kept.append(x)
    json.dump(kept, open(f"{HERE}/live/{a.split}.json", "w"), indent=1, ensure_ascii=False)
    print("kept", len(kept), {k: sum(x["kind"] == k for x in kept) for k in ("command", "test", "convention")}, "left out", why, "$%.2f" % c.spent())


if __name__ == "__main__":
    main()
