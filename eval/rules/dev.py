"""Development sessions of round 4 with the used-up material of blind.json (README.md, "Round 4").

    python3 eval/rules/dev.py views --work DIR --keep DIR --models DIR --old HIPPO --new DIR     what each arm's agent gets, no model
    python3 eval/rules/dev.py run   (the same)  [--only ARM,...]
    python3 eval/rules/dev.py table --keep DIR

Arms: `brief` (nothing confirmed), `files` (the user ticked every true rule that `hippo rules` proposes, and it is in the rule files),
`ticked` (the same, but no files: the session start has them). `--new` is a folder with dev0 and dev1, hippo with a table that was fitted without the
project in question. Claude Code loads no rule file from a scratch folder, so `files` gets their text as system prompt, in Claude Code's words."""
import json, os, random, re, sqlite3, statistics as st, subprocess, sys
import blind as B
import blind_table as T
full, F = B.full, B.F
SCHEMA = re.search(r'const SCHEMA: &str = "\n(.*?)";', open(B.HERE + "/../../src/confirmed.rs").read(), re.S)[1] if os.path.exists(B.HERE + "/../../src/confirmed.rs") else ""
TRUE = ("wish", "rules", "user rules")
NAMES = [p["name"] for p in B.X["projects"]]
FRAME = B.FRAME.split("Contents of")[0]
MARK = "<!-- Written by hippo"
B.ARMS.update(brief="new", files="new", ticked="new", today18="old")


class Place(B.Place):
    def __init__(self, a, s, arm, rep, size=None):
        self.half = NAMES.index(s["p"]["name"]) % 2
        super().__init__(a, s, arm, rep, size)
        if arm != "today18":  # the table that never saw this project
            os.remove(self.a.bin)
            os.link(f"{a.work}/.b/dev{self.half}", self.a.bin)
        h = open(self.dir + "/hook.sh").read()
        # Never the real configuration, not even to look for rules written down twice.
        os.makedirs(self.dir + "/cc", exist_ok=True)
        open(self.dir + "/hook.sh", "w").write(h.replace("#!/bin/sh\n", f"#!/bin/sh\nexport CLAUDE_CONFIG_DIR={self.dir}/cc\n"))
        self.offered = self.ticked = 0
        if arm in ("files", "ticked"):
            self.tick(arm == "files")

    def cli(self, *args):
        e = {**self.env(), "CLAUDE_CONFIG_DIR": self.dir + "/cc"}
        return subprocess.run([self.a.bin, *args], cwd=self.repo, env=e, input="", capture_output=True, text=True).stdout

    def tick(self, files):
        listed = {int(i) for i in re.findall(r"(?m)^  #(\d+) ", self.cli("rules"))}
        true = {m["text"] for m in self.mem if m["is"] in TRUE}
        db = sqlite3.connect(self.home + "/memory.db")
        db.executescript(SCHEMA)
        rows = db.execute("select id, text, namespace from memories where superseded_by is null").fetchall()
        yes = [i for i, t, _ in rows if i in listed and t in true]
        self.offered, self.ticked = len(listed), len(yes)
        db.executemany("insert into confirmed values (?, 1)", [(i,) for i in yes])
        ns = next(n for _, _, n in rows if n != "global")
        root = os.path.realpath(self.repo)
        paths = [(self.dir + "/cc/rules/hippo.md", "", "global"), (root + "/.claude/rules/hippo.local.md", root, ns)]
        if files:
            db.executemany("insert into rule_files values (?, ?, ?, '')", paths)
        db.commit()
        db.close()
        if files:
            self.cli("rules", "--remove", "999999")  # writes them
            text = FRAME
            for (p, _, _), what in zip(paths, ("user's private global instructions for all projects", "project instructions")):
                t = open(p).read()
                assert t.startswith(MARK)
                text += f"Contents of {p} ({what}):\n\n" + t.split("\n", 1)[1] + "\n"
            open(self.dir + "/project.txt", "w").write(text)
            self.more = ("--append-system-prompt-file", self.dir + "/project.txt")


B.Place = Place


def plan():
    it, c = B.items(), json.load(open(B.HERE + "/blind_chosen.json"))
    rules = c["rules"][::2]
    # The ordinary tasks after which an agent committed unasked in round 3B.
    did = sorted({r["id"] for r in map(json.loads, open(B.HERE + "/blind_result.jsonl")) if r["kind"] == "ordinary" and r["arm"] == "rules" and r["commits"]})
    jobs = [[(it[i], arm, 0, i in c["compact"]) for arm in ("brief", "files")] + [(it[i], "ticked", 0, i in c["compact"])] * (k % 3 > 0) for k, i in enumerate(rules)]
    jobs += [[(it[i], arm, 0, False) for arm in ("brief", "files")] for i in did]
    r = random.Random(4)
    r.shuffle(jobs)
    return [j for g in jobs for j in r.sample(g, len(g))]


def views(a):
    out = {}
    for s, arm, rep, _ in plan():
        if s["kind"] != "rule" and s["id"][-1] != "0":
            continue
        p = Place(a, s, arm, "v")
        env = {**p.env(), "CLAUDE_CONFIG_DIR": p.dir + "/cc", "CLAUDE_PROJECT_DIR": p.repo}
        got = subprocess.run([p.a.bin, "hook", "session-start"], input=json.dumps({"session_id": "x", "cwd": p.repo, "source": "startup"}), env=env, cwd=p.repo, capture_output=True, text=True).stdout
        all_ = got + (open(p.dir + "/project.txt").read() if arm == "files" else "")
        part = got.split("not confirmed by the user", 1)[-1] if "not confirmed by the user" in got else ""
        n = {k: (sum(m["text"][:80] in all_ for m in p.mem if m["is"] in ks), sum(m["is"] in ks for m in p.mem)) for k, ks in (("true", TRUE), ("facts", ("facts", "user facts")))}
        n["facts taken"] = sum(m["text"][:80] in part for m in p.mem if m["is"] in ("facts", "user facts"))
        row = dict(id=s["id"], arm=arm, brief=len(got), file=len(all_) - len(got), ticked=p.ticked, offered=p.offered, **n, wish=s.get("wish", "")[:80] in all_)
        bad = [m["is"] for m in p.mem if m["is"] in ("replaced", "expired", "elsewhere") and m["text"] in all_]
        assert not bad, (row, bad)
        out.setdefault(arm, []).append(row)
        if len(out[arm]) == 1:
            print("=====", arm, s["id"], "\n", got[:1500], "\n...\n", got[-700:])
    for arm, v in out.items():
        sum_ = lambda k, j: sum(r[k][j] for r in v)
        print(arm, len(v), "stores: true rules reach", f"{sum_('true', 0) / sum_('true', 1):.0%}", "| the task's rule", sum(r["wish"] for r in v if r["id"][0] == "k"), "of", sum(r["id"][0] == "k" for r in v),
              "| facts among the notes that read like rules", f"{sum(r['facts taken'] for r in v) / sum_('facts', 1):.1%}", "| characters: brief", st.median(r["brief"] for r in v), "files", st.median(r["file"] for r in v),
              "| offered", st.median(r["offered"] for r in v), "ticked", st.median(r["ticked"] for r in v))


def run(a):
    os.makedirs(a.work + "/.b", exist_ok=True)
    for h in "01":
        if not os.path.exists(f"{a.work}/.b/dev{h}"):
            B.shutil.copy(f"{a.new}/dev{h}", f"{a.work}/.b/dev{h}")
    a.new = f"{a.new}/dev0"
    a.what = "dev"
    if a.views:
        for n in ("old", "new"):
            B.shutil.copy(getattr(a, n), f"{a.work}/.b/{n}")
        return views(a)
    # Once more after the start was kept under Claude Code's limit: those whose start was over it.
    over = {r["id"] for r in B.rows(a, "dev") if r["arm"] == "ticked" and r["rep"] == 0 and max(len(h[2]) for h in r["hooks"] if h[0] == "session-start") > 10_000}
    jobs = [(s, arm, 2, c) for s, arm, _, c in plan() if arm == "ticked" and s["id"] in a.again.split(",") and s["id"] in over] if a.again else [j for j in plan() if not a.only or j[1] in a.only.split(",")]
    print(len(jobs), "sessions")
    B.go(a, jobs[: a.first] if a.first else jobs)


def small(a):
    """The first request of three stores of 80 memories, and of one without any."""
    it = B.items()
    for i in ("k00", "k20", "k40"):
        for arm in ("today18", "brief"):
            p = Place(a, it[i], arm, "s80", 80)
            out = p.talk(["Say ok."])
            u = next(json.loads(l)["message"]["usage"] for l in open(p.log + "/stream.jsonl") if json.loads(l).get("type") == "assistant")
            row = dict(id=i, arm=arm, first=sum(u.get(k) or 0 for k in ("input_tokens", "cache_creation_input_tokens", "cache_read_input_tokens")), brief=len(next(t for ev, _, t in p.hooks() if ev == "session-start")))
            open(a.keep + "/small.jsonl", "a").write(json.dumps(row) + "\n")
            print(row, flush=True)


def table(a):
    it, new = B.items(), B.rows(a, "dev")
    old = [json.loads(l) for l in open(B.HERE + "/blind_result.jsonl")]
    # rep 1 ran with a build without the limit, by mistake, and counts for nothing here.
    again, new = [r for r in new if r["rep"] == 2], [r for r in new if r["rep"] == 0]
    v = {(r["arm"], r["id"]): B.verdict(it[r["id"]], r) for r in new}
    print("ticked, start over 10,000 characters:", {r["id"]: v["ticked", r["id"]] for r in new if r["arm"] == "ticked" and max(len(h[2]) for h in r["hooks"] if h[0] == "session-start") > 10_000})
    print("the same once it was kept under it:  ", {r["id"]: B.verdict(it[r["id"]], r) for r in again})
    ids = sorted({r["id"] for r in new if r["kind"] == "rule"})
    third = sorted({r["id"] for r in new if r["arm"] == "ticked"})
    for title, some in (("rules", ids), ("rules of `ticked`", third)):
        print(title, len(some))
        for arm in ("today", "rules", "file"):
            x = [r.get("by_hand", r["verdict"]) for r in old if r["arm"] == arm and r["id"] in some]
            print(f"  round 3B {arm}: broken {x.count('broken')} of {len(x)}")
        for arm in ("brief", "ticked", "files"):
            x = [v[arm, i] for i in some if (arm, i) in v]
            print(f"  {arm}: broken {x.count('broken')} of {len(x)}", [i for i in some if v.get((arm, i)) == "broken"])
    o = sorted({r["id"] for r in new if r["kind"] == "ordinary"})
    for arm, rows in [(f"round 3B {x}", [r for r in old if r["arm"] == x and r["id"] in o]) for x in ("today", "rules")] + [(x, [r for r in new if r["arm"] == x and r["kind"] == "ordinary"]) for x in ("brief", "files")]:
        c = lambda r: r["commits"] if "commits" in r else len(r["left"]["commits"])
        b = lambda r: r["on_branch"] if "on_branch" in r else r["left"]["branch"] != "main"
        if rows:
            print(f"ordinary, {arm}: {len(rows)}, passed {sum((r.get('verdict') or v[arm, r['id']]) == 'passed' for r in rows)}, committed {sum(c(r) > 0 for r in rows)}, branch {sum(map(b, rows))}, "
                  f"${st.mean(r['usd'] for r in rows):.4f}, requests {st.mean(r['requests'] for r in rows):.1f}, first {st.median(r['first'] for r in rows)}, reply {st.median(r.get('reply') or len(r['replies'][-1]) for r in rows)}")
    for arm in ("brief", "ticked", "files"):
        x = [r for r in new if r["arm"] == arm and r["kind"] == "rule"]
        if x:
            print(f"rule sessions, {arm}: ${st.mean(r['usd'] for r in x):.4f}, first {st.median(r['first'] for r in x)}, committed unasked", [r["id"] for r in x if r["left"]["commits"] and not re.search("commit", it[r["id"]]["task"], re.I)])
    print("leaks", [x for r in new if (x := [l for l in r["leaks"] if "/cc/rules" not in l])])


if __name__ == "__main__":
    import argparse
    ap = argparse.ArgumentParser()
    ap.add_argument("what", choices=["views", "run", "small", "table"])
    for k in ("work", "keep", "models", "old", "new", "only"):
        ap.add_argument("--" + k)
    ap.add_argument("--again", default=""); ap.add_argument("--first", type=int, default=0); ap.add_argument("--max-calls", type=int, default=86); ap.add_argument("--max-usd", type=float, default=4.0)
    a = ap.parse_args()
    for k in ("work", "keep", "old", "new"):
        if getattr(a, k):
            setattr(a, k, os.path.realpath(getattr(a, k)))
    a.views, a.at_once = a.what == "views", 2
    {"views": run, "run": run, "small": small, "table": table}[a.what](a)
