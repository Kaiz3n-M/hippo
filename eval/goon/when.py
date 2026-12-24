"""When does the note come? Parts 3 and 4a of README.md, through the real prompt hook.

    python3 eval/goon/when.py write --split dev --work DIR
    python3 eval/goon/when.py label --real FILE.jsonl --work DIR
    python3 eval/goon/when.py run --split dev --work DIR --exe BIN [--lang en] [--real FILE.jsonl]
"""
import argparse, json, os, shutil, subprocess, sys, tempfile, time
from concurrent.futures import ThreadPoolExecutor
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path[:0] = [os.path.join(HERE, "..", "closest"), os.path.join(HERE, "..", "resume")]
from run import Claude, HAIKU, SONNET  # noqa: E402
from agent import array  # noqa: E402

LANGS = {"en": "English", "it": "Italian", "de": "German", "fr": "French", "es": "Spanish"}
WHO = {"dev": ["terse senior developers", "chatty beginners"], "dev2": ["night owls who type on the go", "a mixed crowd of ordinary developers"],
       "dev3": ["remote workers in a chatty team", "people who write as briefly as they can"],
       "test": ["backend developers in a hurry", "data scientists and researchers", "people who build things as a hobby and type sloppily", "polite and careful engineers"]}
PROJECTS = {"dev": ["a bookings web app", "a Rust command line tool"], "dev2": ["a chat bot", "a Kotlin Android app"],
            "dev3": ["a warehouse stock system"],
            "test": ["an online shop's backend in Django", "a React Native fitness app", "a Python machine learning pipeline", "a Go service for payments", "a Unity game",
                     "a Terraform and Kubernetes set-up", "a personal blog with a static site generator", "a C++ image library", "a Rails app for a clinic", "a data warehouse in dbt", "a TypeScript monorepo of UI components"]}
GO_ON = """Yesterday a developer worked with a coding agent, and the work was left part way. Today they open a new session with the agent and their first message wants it to go on with that work, but does not say what the work is.
Write %d such first messages in %s, by %s. As real people type them: different from each other in wording and length (1 to 20 words), some with small talk, some with typing mistakes, some as a question. Do not repeat a phrase more than you must.
Reply with a JSON array of strings only."""
ORDINARY = """The project: %s. A developer works on it with a coding agent, in a new session every day. Write in %s.
Give a JSON object with
- "yesterday": the first message of yesterday's session, which sets out a piece of work (20 to 50 words),
- "report": the agent's last reply of yesterday (30 to 60 words),
- "messages": %d first messages of other sessions, by different developers. Each is ordinary work that says itself what is wanted: features, fixes, questions about the code, reviews, tests, set-up, git, documents, errors pasted in, refactoring, half-done things to finish or continue that are named. As real people type them: 2 to 50 words, some sloppy, different from each other.
Reply with the JSON object only."""


def write(a):
    claude = Claude(a.work, a.max_usd)
    sys_ = "You write realistic test data. Reply with JSON only."
    many = {"dev": (20, 30), "dev2": (24, 40), "dev3": (30, 60), "test": (30, 50)}[a.split]
    jobs, whose = [], []
    for lang, name in LANGS.items():
        who = WHO[a.split] if lang == "en" else WHO[a.split][-2:]
        for w in who:
            jobs.append((SONNET, sys_, GO_ON % (many[0] + (4 if lang != "en" else 0), name, w), 0, "low")); whose.append((lang, "go"))
        for p in PROJECTS[a.split] if lang == "en" else PROJECTS[a.split][-3:]:
            jobs.append((SONNET, sys_, ORDINARY % (p, name, many[1] + (4 if lang != "en" else 0)), 0, "low")); whose.append((lang, "ordinary"))
    out = {k: {"go": [], "ordinary": []} for k in LANGS}
    for (lang, kind), t in zip(whose, claude.many(jobs)):
        if kind == "go":
            out[lang]["go"] += array(t)
        else:
            out[lang]["ordinary"].append(json.loads(t[t.index("{"): t.rindex("}") + 1], strict=False))
    json.dump(out, open(f"{HERE}/when-{a.split}.json", "w"), indent=1, ensure_ascii=False)
    for k, v in out.items():
        print(k, len(v["go"]), sum(len(o["messages"]) for o in v["ordinary"]))
    print(f"${claude.spent():.2f}")


LABEL = """Each numbered item is the first message of a session that a developer opened with a coding agent. Say which ones ask the agent to go on with earlier work without saying in the message what that work is ("carry on", "where were we?").
Reply with a JSON array of their numbers only, [] if none."""


def label(a):
    """Two judges on the published first messages; where they differ, a message counts as ordinary."""
    claude, rows = Claude(a.work, a.max_usd), [json.loads(line) for line in open(a.real)]
    jobs = [(m, LABEL, "\n\n".join(f"[{i}] {r['text'][:300]}" for i, r in enumerate(rows[k : k + 60], k)), 0, "low") for m in (HAIKU, SONNET) for k in range(0, len(rows), 60)]
    out = claude.many(jobs)
    x, y = ({n for t in out[h : h + len(out) // 2] for n in array(t)} for h in (0, len(out) // 2))
    with open(a.real, "w") as f:
        for i, r in enumerate(rows):
            f.write(json.dumps({**r, "go": i in x & y}) + "\n")
    print(f"{len(rows)} messages, {len(x & y)} ask to go on, the judges differ on {len(x ^ y)}, ${claude.spent():.2f}")


class Desk:
    """A repository where a session ended yesterday."""

    def __init__(self, exe, asked, report):
        self.exe, self.dir = os.path.realpath(exe), os.path.realpath(tempfile.mkdtemp(prefix="hippo-goon-"))
        self.repo = self.dir + "/project"
        subprocess.run(["git", "init", "-q", "-b", "main", self.repo], check=True)
        self.env = {"PATH": os.environ["PATH"], "HOME": self.dir, "HIPPO_HOME": self.dir + "/h", "HIPPO_NO_MODEL": "1", "HIPPO_NO_MANIFEST": "1"}
        t = self.dir + "/one.jsonl"
        with open(t, "w") as f:
            for kind, m in (("user", {"content": asked}), ("assistant", {"stop_reason": "tool_use", "content": [{"type": "tool_use", "name": "Edit", "input": {}}]}),
                            ("assistant", {"stop_reason": "end_turn", "content": [{"type": "text", "text": report}]})):
                f.write(json.dumps({"type": kind, "message": m}, separators=(",", ":")) + "\n")
        self.hook("one", asked, t)
        os.utime(t, (time.time() - 14 * 3600,) * 2)

    def hook(self, sid, prompt, transcript=None):
        p = subprocess.run([self.exe, "hook", "prompt"], cwd=self.repo, env=self.env, text=True, capture_output=True,
                           input=json.dumps({"cwd": self.repo, "session_id": sid, "prompt": prompt, "transcript_path": transcript or self.dir + "/none"}))
        assert not p.returncode, p.stderr
        s = self.dir + f"/h/sessions/{sid}.json"
        if sid != "one" and os.path.exists(s):
            os.remove(s)
        i = p.stdout.find("<hippo-memory>\nThe last session ")
        return "" if i < 0 else p.stdout[i:]


def run(a):
    data = json.load(open(f"{HERE}/when-{a.split}.json"))

    def notes(o, messages):
        d = Desk(a.exe, o["yesterday"], o["report"])
        try:
            return [(m, d.hook(f"s{i}", m)) for i, m in enumerate(messages)]
        finally:
            shutil.rmtree(d.dir)

    longest = 0
    for lang in [a.lang] if a.lang else LANGS:
        o = data[lang]["ordinary"]
        with ThreadPoolExecutor(4) as ex:
            false = [x for r in ex.map(lambda p: notes(p, p["messages"]), o) for x in r]
            go = [x for r in ex.map(lambda k: notes(o[k], data[lang]["go"][k::len(o)]), range(len(o))) for x in r]
        if a.real and lang == "en":
            real = [json.loads(line) for line in open(a.real)]
            r = [n for _, n in notes(o[0], [x["text"] for x in real])]
            for kind in (True, False):
                n = [bool(y) for x, y in zip(real, r) if x["go"] is kind]
                print(f"real, {'asks to go on' if kind else 'ordinary'}: {sum(n)} of {len(n)}")
            if a.show:
                print("  ", [x["text"][:150] for x, y in zip(real, r) if bool(y) != x["go"]])
        hit, bad = sum(bool(n) for _, n in go), [m for m, n in false if n]
        print(f"{lang}: {hit} of {len(go)} requests to go on ({100 * hit / len(go):.1f}%), {len(bad)} of {len(false)} ordinary messages ({100 * len(bad) / len(false):.1f}%)")
        longest = max([longest] + [len(n) for _, n in go + false])
        if a.show:
            print("  missed:", *[m for m, n in go if not n], sep="\n    "); print("  wrong:", *bad, sep="\n    ")
    print(f"longest note: {(longest + 3) // 4} tokens")


if __name__ == "__main__":
    ap = argparse.ArgumentParser()
    ap.add_argument("what", choices=["write", "label", "run"]); ap.add_argument("--split", default="dev"); ap.add_argument("--work"); ap.add_argument("--exe")
    ap.add_argument("--lang"); ap.add_argument("--real"); ap.add_argument("--show", action="store_true"); ap.add_argument("--max-usd", type=float, default=1.5)
    a = ap.parse_args()
    {"write": write, "label": label, "run": run}[a.what](a)
