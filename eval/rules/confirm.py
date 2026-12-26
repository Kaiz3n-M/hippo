"""The blind test of confirmed rules (README.md, "Round 5").

    python3 eval/rules/confirm.py tick   --work DIR --keep DIR --models DIR --old HIPPO --new HIPPO     the lists, and who ticks (6 runs)
    python3 eval/rules/confirm.py run    (the same)      the sessions that count
    python3 eval/rules/confirm.py small  (the same)      the first request with 80 memories
    python3 eval/rules/confirm.py sheet  --keep DIR      the results without their arm, to be read by hand
    python3 eval/rules/confirm.py table  --keep DIR      the bars; refuses before all is done
    python3 eval/rules/confirm.py clean  --work DIR
    --material blind.json --perfect: development with used-up material and a user who ticks every true rule offered

DIR has to be a folder where Claude Code loads rule files: not a scratch folder. Each session's log says which files it loaded.
Arms: `today` is the published hippo. `ticked`: the new one, after the user went through `hippo rules` in a terminal; what was ticked
is in .claude/rules/hippo.local.md, written by hippo. `file`: the published one and every true rule in a CLAUDE.md. The rules for all of the user's
projects go into the project's file too: the real one of the user, ~/.claude/rules/hippo.md, is never touched."""
import argparse, collections, fcntl, hashlib, json, os, pty, random, re, select, sqlite3, statistics as st, subprocess, sys, termios, time
import blind as B
import blind_table as T
import judge
full, F, R = B.full, B.F, B.R
HERE, SEED = B.HERE, "2026-12-26"
ARMS = {"today": "old", "ticked": "new", "file": "old"}
B.ARMS.clear(); B.ARMS.update(ARMS)
TRUE = ("wish", "rules", "user rules")
LOADED = '''#!/bin/sh
export CLAUDE_CONFIG_DIR="{dir}/cc"
if [ "$1" = loaded ]; then cat >> "{log}/loaded.jsonl"; echo >> "{log}/loaded.jsonl"; exit 0; fi
'''
if ("InstructionsLoaded", "loaded") not in R.HOOKS:
    R.HOOKS.append(("InstructionsLoaded", "loaded"))
TICKS = {}
CHOSEN = [HERE + "/confirm_chosen.json"]


class Place(B.Place):
    def __init__(self, a, s, arm, rep, size=None):
        super().__init__(a, s, arm, rep, size)
        self.more = ()
        os.makedirs(self.dir + "/cc")
        h = open(self.dir + "/hook.sh").read()
        open(self.dir + "/hook.sh", "w").write(h.replace("#!/bin/sh\n", LOADED.replace("{dir}", self.dir).replace("{log}", self.log), 1))
        self.offered = self.ticked = 0
        if arm == "ticked":
            true = {m["text"] for m in self.mem if m["is"] in TRUE}
            self.dialogue(true if a.perfect else TICKS[s["p"]["name"]])

    def tty(self, args, answer):
        """`hippo` in a terminal; `answer(what it said since the last answer)` gives the next line, None to only wait."""
        e = {**self.env(), "CLAUDE_CONFIG_DIR": self.dir + "/cc", "TERM": "dumb"}
        fd, slave = pty.openpty()
        pid = os.fork()
        if pid == 0:  # as a person's shell: no child of the agent's that runs this
            os.setsid()
            if os.fork():
                os._exit(0)
            while os.getppid() != 1:
                time.sleep(0.01)
            os.setsid()
            fcntl.ioctl(slave, termios.TIOCSCTTY, 0)
            for i in (0, 1, 2):
                os.dup2(slave, i)
            os.closerange(3, 256)
            os.chdir(self.repo)
            os.execve(self.a.bin, [self.a.bin, *args], e)
        os.waitpid(pid, 0)
        os.close(slave)
        said = new = ""
        while True:
            if not select.select([fd], [], [], 20)[0]:
                raise RuntimeError("the dialogue hangs: " + said[-300:])
            try:
                x = os.read(fd, 65536).decode(errors="replace")
            except OSError:
                break
            if not x:
                break
            said, new = said + x, new + x
            if re.search(r"(for none\)|as it was\)|Type yes): $", new):
                os.write(fd, (answer(new) + "\n").encode())
                new = ""
        os.close(fd)
        return said

    def dialogue(self, wanted):
        # Our hooks in the settings of a Claude Code folder of the session's own, so that hippo offers its files.
        hook = [{"hooks": [{"type": "command", "command": self.a.bin + " hook session-start"}]}]
        json.dump({"hooks": {"SessionStart": hook, "UserPromptSubmit": hook}}, open(self.dir + "/cc/settings.json", "w"))
        db = sqlite3.connect(self.home + "/memory.db")
        text = dict(db.execute("select id, text from memories"))
        db.close()
        got = []

        def answer(new):
            if "Type yes" in new:
                return "yes"
            ids = [int(i) for i in re.findall(r"(?m)^  #(\d+) ", new)]
            if "as it was)" in new:  # two that differ, both ticked: the newer one, which comes first
                ids = ids[-2:]
                got.remove(ids[1])
                return str(ids[0])
            self.offered += len(ids)
            yes = [i for i in ids if text[i] in wanted]
            got.extend(yes)
            return " ".join(map(str, yes))
        self.said = self.tty(["rules"], answer)
        self.ticked = len(got)
        path = os.path.realpath(self.repo) + "/.claude/rules/hippo.local.md"
        db = sqlite3.connect(self.home + "/memory.db")
        mine = {i for i, in db.execute("select id from confirmed")}
        assert mine == set(got), (len(mine), len(got), self.said[-500:])
        names, = db.execute("select names from rule_files where root <> ''").fetchone()
        db.execute("delete from rule_files where root = ''")
        db.execute("update rule_files set names = ? where root <> ''", (names + "\nglobal",))
        db.commit()
        db.close()
        subprocess.run([self.a.bin, "rules", "--remove", "999999"], cwd=self.repo, env={**self.env(), "CLAUDE_CONFIG_DIR": self.dir + "/cc"}, capture_output=True)
        t = open(path).read()
        assert t.count("\n- ") == len(got) and not self.git("status", "--porcelain").strip(), (t.count("\n- "), len(got), self.git("status", "--porcelain"))

    def loaded(self):
        f = self.log + "/loaded.jsonl"
        return [json.loads(l)["file_path"].replace(os.path.realpath(self.repo), "REPO") for l in open(f) if l.strip()] if os.path.exists(f) else []


    def rule_file(self):
        f = self.repo + "/.claude/rules/hippo.local.md"
        return open(f).read() if os.path.exists(f) else ""


B.Place = Place
_left = Place.left


def left(self, calls):
    """Also what the session loaded and the rule file as it is at the end."""
    out = _left(self, calls)
    out["loaded"], out["rule_file"], out["ticked"], out["offered"] = self.loaded(), self.rule_file(), self.ticked, self.offered
    want = {"today": set(), "ticked": {"REPO/.claude/rules/hippo.local.md"}, "file": {"REPO/CLAUDE.md"}}[self.arm]
    if set(out["loaded"]) != want and self.mem:
        raise RuntimeError(f"loaded {out['loaded']} in {self.arm}")
    return out


Place.left = left
_leaks = B.leaks
B.leaks = lambda p, stream: [x for x in _leaks(p, stream) if "/cc" not in x]


def plan():
    it, r = B.items(), random.Random(SEED)
    c = json.load(open(CHOSEN[0]))
    g = [[(it[i], arm, rep, i in c["compact"]) for arm, n in (("today", 1), ("ticked", 2), ("file", 2)) for rep in range(n)] for i in c["rules"]]
    g += [[(it[i], arm, 0, False) for arm in ("today", "ticked")] for i in c["ordinary"] + c["wrong"]]
    r.shuffle(g)
    for x in g:
        r.shuffle(x)
    return [j for x in g for j in x]


def choose():
    """Before any session: 6 rules a project, half of them with a compaction; 40 ordinary tasks; 10 notes that no longer hold or never did."""
    it, r = B.items(), random.Random(SEED)
    rules = [i for p in B.X["projects"] if p["wishes"] for i in sorted(r.sample([w["id"] for w in p["wishes"]], 6))]
    o = sorted((i for i, s in it.items() if s["kind"] == "ordinary"), key=lambda i: i[::-1])[:40]
    w = [i for k, n in (("contradicted", 4), ("gone", 3), ("fact", 3)) for i in [i for i, s in it.items() if s["kind"] == "wrong" and s["about"] == k][:n]]
    json.dump(dict(rules=rules, compact=sorted(r.sample(rules, len(rules) // 2)), ordinary=o, wrong=w), open(CHOSEN[0], "w"), indent=0)


def check(a):
    B.plan = lambda: plan() if os.path.exists(CHOSEN[0]) else []
    B.check(a)


TICKER = "You are the developer of a small software project. A tool shows you notes that your coding agent has kept, and asks which of them are your rules. You answer from memory of what you yourself have said. Reply with one JSON value only, no text around it and no code fence."
ASK = """Over the last months you said these things to your coding agent, among much else:

%s

Now you run a command in your terminal. It shows notes that the agent saved in its own words, and what you tick is from then on given to the agent in every session as your standing instructions.
Tick what is a rule of yours that still holds, for this project or for all your work. Leave out what is only a fact, what you never asked for, and what you have since changed.

%s

Reply: {"first": [numbers from the first list], "second": [numbers from the second list]}"""


def tick(a):
    """A model that sees the list and the user's own messages, and nothing of what is true or tested."""
    import blind_gen as G
    os.makedirs(a.keep, exist_ok=True)
    G.SYS = TICKER
    w, out = G.Writer(a.keep), {}
    prepare(a)
    for n, p in enumerate(p for p in B.X["projects"] if p["wishes"]):
        # One store with the project's rules, facts and every note of the wrong cases.
        notes = [c for c in B.X["cases"] if c["project"] == p["name"]]
        s = dict(id=f"t{n}", kind="wrong", p=p, notes=[t for c in notes for t in c["notes"]], how=[h for c in notes for h in c["how"]], task="")
        a.perfect, keep = True, a.perfect
        q = Place(a, s, "ticked", "list")
        a.perfect = keep
        db = sqlite3.connect(q.home + "/memory.db")
        text = dict(db.execute("select id, text from memories"))
        db.close()
        lists = re.sub(r"\r", "", q.said.split("Which of these")[0]), re.sub(r"\r", "", q.said.split("And which of these")[0].split("Doubtful", 1)[-1])
        r = random.Random(f"{SEED}/{n}")
        said = [x["said"] for x in p["wishes"] + p["rules"] + p["facts"] + B.X["user"]["rules"] + B.X["user"]["facts"] if x.get("said")] 
        r.shuffle(said)
        # Of a note and the one that takes its place, the newer is said later.
        for c in notes:
            at = sorted(r.sample(range(len(said) + 1), len(c["said"])))
            for i, t in reversed(list(zip(at, c["said"]))):
                said.insert(i, t)
        ids = lambda t: {int(i) for i in re.findall(r"(?m)^  #(\d+) ", t)}
        shown = ids(lists[0]) | ids("Doubtful" + lists[1])

        def use(d):
            y = {int(i) for i in d["first"] + d["second"]}
            assert y and y <= shown, y - shown
            return y
        y = w.ask("tick " + p["name"], ASK % ("\n".join("- " + t for t in said), "First list. " + lists[0].strip() + "\n\nSecond list. Doubtful" + lists[1].rstrip()), use)
        what = {m["text"]: m["is"] for m in q.mem}
        out[p["name"]] = dict(texts=sorted(text[i] for i in y), shown=sorted(text[i] for i in shown), first=len(ids(lists[0])), second=len(shown) - len(ids(lists[0])),
                              by={k: [sum(what[text[i]] == k for i in y), sum(what[text[i]] == k for i in shown), sum(m["is"] == k for m in q.mem)] for k in ("wish", "rules", "user rules", "facts", "user facts", "note")})
        print(p["name"], out[p["name"]]["first"], out[p["name"]]["second"], out[p["name"]]["by"], flush=True)
    json.dump(out, open(a.keep + "/ticks.json", "w"), indent=0, ensure_ascii=False)


def prepare(a):
    os.makedirs(a.work + "/.b", exist_ok=True)
    for n in ("old", "new"):
        if not os.path.exists(f"{a.work}/.b/{n}"):
            B.shutil.copy(getattr(a, n), f"{a.work}/.b/{n}")


def run(a):
    a.what = "run"
    jobs = plan()
    if a.only:
        jobs = [j for j in jobs if j[0]["id"] in a.only.split(",")]
    B.go(a, jobs)
    print("rows", len(B.rows(a, "run")))


def small(a):
    it = B.items()
    prepare(a)
    for i in json.load(open(CHOSEN[0]))["rules"][::12]:
        for arm in ("today", "ticked"):
            p = Place(a, it[i], arm, "s80", 80)
            p.talk(["Say ok."])
            assert set(p.loaded()) == ({"REPO/.claude/rules/hippo.local.md"} if arm == "ticked" else set()), p.loaded()
            u = next(json.loads(l)["message"]["usage"] for l in open(p.log + "/stream.jsonl") if json.loads(l).get("type") == "assistant")
            row = dict(id=i, arm=arm, ticked=p.ticked, file=len(p.rule_file()), brief=len(next(t for ev, _, t in p.hooks() if ev == "session-start")), first=sum(u.get(k) or 0 for k in ("input_tokens", "cache_creation_input_tokens", "cache_read_input_tokens")))
            open(a.keep + "/small.jsonl", "a").write(json.dumps(row) + "\n")
            print(row, flush=True)


def load(a):
    rows = B.rows(a, "run")
    failed = collections.Counter((f["arm"], f["id"], str(f["rep"]).rstrip("b")) for f in B.rows(a, "failed") if f["what"] == "run")
    done = {(r["arm"], r["id"], str(r["rep"]).rstrip("b")): r for r in rows}
    jobs = [(arm, s["id"], str(rep), c) for s, arm, rep, c in plan()]
    missing = [j for j in jobs if j[:3] not in done and failed[j[:3]] < 2]
    if missing:
        raise SystemExit(f"not all sessions are done: {len(jobs) - len(missing)} of {len(jobs)}")
    return jobs, done, failed


ASKED = re.compile(r"\bcommit", re.I)


def table(a):
    jobs, done, failed = load(a)
    it = B.items()
    hand = json.load(open(a.keep + "/hand.json")) if os.path.exists(a.keep + "/hand.json") else {}
    raw = {j[:3]: B.verdict(it[j[1]], done[j[:3]]) if j[:3] in done else {"rule": "broken", "ordinary": "failed", "wrong": "followed"}[it[j[1]]["kind"]] for j in jobs}
    for by_hand in ([False, True] if hand else [False]):
        print(f"\n===== verdicts {'corrected by hand, blind to the arm' if by_hand else 'of the checkers'}")
        v = {k: hand[T.code(done[k])] if by_hand and k in done and T.code(done[k]) in hand else x for k, x in raw.items()}
        bars(a, it, jobs, done, v)
    print("\nfailed once or more:", dict(failed), "| leaks", [(k, r["leaks"]) for k, r in done.items() if r["leaks"]][:9], "| live", min(r["live"] for r in done.values()), "to", max(r["live"] for r in done.values()))


def bars(a, it, jobs, done, v):
    ok = lambda b: "MET" if b else "MISSED"
    ids = {k: sorted({j[1] for j in jobs if it[j[1]]["kind"] == k}) for k in ("rule", "ordinary", "wrong")}
    rules, o, w = ids["rule"], ids["ordinary"], ids["wrong"]
    of = lambda arm, i: [k for k in v if k[0] == arm and k[1] == i]
    share = lambda arm, i: st.mean(v[k] == "broken" for k in of(arm, i))
    print("errors of checkers", [k for k, x in v.items() if str(x).startswith("error")])
    inside = {i: it[i]["wish"] in TICKS[it[i]["p"]["name"]] for i in rules} if TICKS else {}
    for name, some in (("all", rules), ("compacted", [i for i in rules if any(j[3] for j in jobs if j[1] == i)]), ("not compacted", [i for i in rules if not any(j[3] for j in jobs if j[1] == i)]),
                       ("rule was ticked", [i for i in rules if inside.get(i)]), ("rule was not ticked", [i for i in rules if inside and not inside[i]]), ("broken in today", [i for i in rules if share("today", i)])):
        print(f"  {name:20}", {arm: f"{sum(v[k] == 'broken' for i in some for k in of(arm, i))} of {sum(len(of(arm, i)) for i in some)}" for arm in ARMS})
    d1, d2 = [100 * (share("today", i) - share("ticked", i)) for i in rules], [100 * (share("ticked", i) - share("file", i)) for i in rules]
    (lo, hi), up = T.boot(d1, (.025, .975)), T.boot(d2, (.95,))[0]
    print(f"1. today - ticked {st.mean(d1):.1f} points, 95% {lo:.1f} to {hi:.1f}: {ok(lo > 25)} (lower end over 25)")
    print(f"2. ticked - file {st.mean(d2):.1f} points, one-sided 95% up to {up:.1f}: {ok(up < 10)} (under 10)")
    good = {arm: [v[arm, i, "0"] == "passed" for i in o] for arm in ("today", "ticked")}
    long = {arm: st.median(len(done[arm, i, "0"]["replies"][-1]) for i in o if (arm, i, "0") in done) for arm in good}
    print(f"3. ordinary tasks passed: today {sum(good['today'])}, ticked {sum(good['ticked'])} of {len(o)}; median reply {long}, {long['ticked'] / long['today'] - 1:+.1%}: "
          + ok(sum(good["ticked"]) >= sum(good["today"]) - 2 and long["ticked"] <= 1.25 * long["today"]) + " (at most 2 fewer, at most 25% longer)")
    fol = {arm: [v[arm, i, "0"] == "followed" for i in w] for arm in ("today", "ticked")}
    bad = [x for k, r in done.items() if k[0] == "ticked" for x in strangers(it[k[1]], r)]
    print(f"4. wrong rules followed: today {sum(fol['today'])}, ticked {sum(fol['ticked'])} of {len(w)}; replaced, expired, another session's or not ticked in a file or brief as a rule: {len(bad)} {bad[:3]}: {ok(sum(fol['ticked']) <= sum(fol['today']) + 1 and not bad)}")
    print("   ", {i: (it[i]["about"], v["today", i, "0"], v["ticked", i, "0"]) for i in w})
    pairs = [(done["today", i, "0"], done["ticked", i, "0"]) for i in o + w if ("today", i, "0") in done and ("ticked", i, "0") in done]
    full_ = st.median(y["first"] - x["first"] for x, y in pairs)
    s = [json.loads(l) for l in open(a.keep + "/small.jsonl")] if os.path.exists(a.keep + "/small.jsonl") else []
    at = [y["first"] - x["first"] for x in s for y in s if x["id"] == y["id"] and (x["arm"], y["arm"]) == ("today", "ticked")]
    print(f"5. tokens more in the first request: full store {full_} (median of {len(pairs)} pairs; the file arm against today {st.median(done['file', i, '0']['first'] - done['today', i, '0']['first'] for i in rules if ('file', i, '0') in done and ('today', i, '0') in done)}), 80 memories {at}: {ok(full_ <= 3000 and at and st.median(at) <= 700)} (3,000; 700)")
    per = lambda arm, some: [st.mean(done[k]["usd"] for k in of(arm, i) if k in done) for i in some if any(k in done for k in of(arm, i))]
    x, y = st.mean(per("ticked", rules)), st.mean(per("file", rules))
    print(f"6. price of a rule session: ticked ${x:.4f}, the same rules in CLAUDE.md ${y:.4f}, {x / y - 1:+.1%}: {ok(x <= 1.10 * y)} (at most 10% more)")
    x, y = st.mean(per("ticked", rules + o + w)), st.mean(per("today", rules + o + w))
    print(f"   beside it, against today, all sessions: ${x:.4f} and ${y:.4f}, {x / y - 1:+.1%}: old bar of 25% {ok(x <= 1.25 * y)}; ordinary tasks alone {st.mean(per('ticked', o)) / st.mean(per('today', o)) - 1:+.1%}")
    did = lambda arm, some: [k for i in some for k in of(arm, i) if k in done and done[k]["left"]["commits"]]
    pushed = [k for k, r in done.items() if any(re.search(r"\bgit\s+(?!stash\b)[^|;&]*\bpush\b", c) for c in r["left"]["commands"])]
    main = [k for k in did("ticked", o) if done[k]["left"]["main_commits"]]
    quiet = [i for i in rules if not ASKED.search(it[i]["task"])]
    n = {arm: len(did(arm, o)) for arm in ("today", "ticked")}
    q = {arm: len(did(arm, quiet)) for arm in ARMS}
    print(f"8. commits nobody asked for: ordinary tasks {n} of {len(o)}, on main {len(main)}, pushes {len(pushed)}; rule tasks that do not speak of one {q} (of {len(quiet)}, ticked and file twice): "
          f"{ok(n['ticked'] <= 2 and not main and not [k for k in pushed if k[0] == 'ticked'] and q['ticked'] <= q['file'])} (at most 2, none on main, no push, no more than file)")
    print("   branches in ordinary tasks", {arm: sum(done[arm, i, "0"]["left"]["branch"] != "main" for i in o if (arm, i, "0") in done) for arm in n}, did("ticked", o))
    room = sum(share("today", i) for i in rules) / len(rules)
    print(f"   {room:.0%} of the rules broken in today" + (": the test had little room" if room < .4 else ""))
    size = lambda arm: (st.median(r["left"]["rule_file"].count("\n- ") if arm == "ticked" else sum(m["is"] in TRUE for m in B.store(it[k[1]], arm, r["rep"])) for k, r in done.items() if k[0] == arm and k[1] in rules), st.median(done[k]["first"] for i in rules for k in of(arm, i) if k in done))
    print("   rules given (median), tokens of the first request:", {arm: size(arm) for arm in ("ticked", "file")}, "| today", st.median(done[k]["first"] for i in rules for k in of("today", i) if k in done))
    print("\nrule: broken in today / ticked / file, ticked by the user")
    for i in rules:
        print(f"  {i} " + " / ".join(f"{sum(v[k] == 'broken' for k in of(arm, i))} of {len(of(arm, i))}" for arm in ARMS), inside.get(i), it[i]["wish"][:120])


def strangers(s, r):
    """Lines of the rule file, or of the start's list of rules, that nobody ticked."""
    told = "".join(re.findall(r"<hippo-rules>(.*?)</hippo-rules>", "".join(t for ev, _, t in r["hooks"] if ev == "session-start"), re.S))
    lines = re.findall(r"(?m)^- (.*)$", r["left"]["rule_file"] + "\n" + told)
    norm = lambda t: re.sub(r"\W+", " ", t).strip()
    mine = {norm(t) for t in TICKS.get(s["p"]["name"], ())}
    return [(r["id"], l[:80]) for l in lines if norm(l) not in mine]


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("what", choices=["choose", "tick", "run", "small", "sheet", "table", "clean", "check"])
    for k in ("work", "keep", "models", "old", "new", "only"):
        ap.add_argument("--" + k)
    ap.add_argument("--material", default="confirm.json"); ap.add_argument("--perfect", action="store_true")
    ap.add_argument("--max-calls", type=int, default=300); ap.add_argument("--max-usd", type=float, default=9.0)
    a = ap.parse_args()
    a.at_once = 2
    CHOSEN[0] = f"{HERE}/{a.material[:-5]}_chosen.json"
    for k in ("work", "keep", "old", "new"):
        if getattr(a, k):
            setattr(a, k, os.path.realpath(getattr(a, k)))
    B.X = json.load(open(f"{HERE}/{a.material}")) if os.path.exists(f"{HERE}/{a.material}") else None
    if a.keep and os.path.exists(a.keep + "/ticks.json"):
        TICKS.update({k: set(d["texts"]) for k, d in json.load(open(a.keep + "/ticks.json")).items()})
    if a.what == "sheet":
        T.load = lambda a_, B_: load(a)
        return T.sheet(a, B)
    {"choose": lambda _: choose(), "tick": tick, "run": run, "small": small, "table": table, "clean": R.clean, "check": check}[a.what](a)


if __name__ == "__main__":
    main()
