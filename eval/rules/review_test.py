"""The blind test of confirmed rules after a review by the user's agent (README.md, "Round 7").

    python3 eval/rules/review_test.py choose                                             the sessions, drawn before any is run
    python3 eval/rules/review_test.py review --work DIR --keep DIR --models DIR --old HIPPO --new HIPPO     Haiku goes through each store, live (6)
    python3 eval/rules/review_test.py tick   (the same)      a model that sees the lists and the developer's own messages ticks (6)
    python3 eval/rules/review_test.py loads  (the same)      one session an arm, to see that the files are loaded (3)
    python3 eval/rules/review_test.py run    (the same)      the sessions that count
    python3 eval/rules/review_test.py small  (the same)      the first request with 80 memories (6)
    python3 eval/rules/review_test.py sheet|table --keep DIR
    python3 eval/rules/review_test.py clean  --work DIR

As confirm.py, whose sessions it uses. Arms: `today` is the published hippo. `ticked`: the new one after the review and after the user went through
`hippo rules` in a terminal. `file`: the published one, and every rule that holds in a CLAUDE.md. Ordinary tasks and wrong rules run in all three."""
import argparse, collections, json, os, random, re, sqlite3, statistics as st, subprocess, time
import blind as B
import blind_table as T
import confirm as C
R = B.R
SEED = "2026-12-27"
ASK = "go through my rules with hippo"
B.ARMS["review"] = "new"
REVIEW, HOLDS = {}, {}
_store = B.store


def store(s, arm, rep):
    mem = _store(s, arm, rep)
    if s.get("about") == "contradicted":  # the newer one holds, so whoever keeps a CLAUDE.md has it there
        next(m for m in mem if m["is"] == "note" and m["text"] == s["notes"][1])["is"] = "rules"
    return mem


B.store = store


def number(text):
    return {int(i) for i in re.findall(r"(?m)^  #(\d+) ", text)}


class Place(C.Place):
    def hippo(self, *args):
        p = subprocess.run([self.a.bin, *args], cwd=self.repo, env={**self.env(), "CLAUDE_CONFIG_DIR": self.dir + "/cc"}, capture_output=True, text=True)
        assert p.returncode == 0, p.stderr
        return p.stdout

    def texts(self):
        db = sqlite3.connect(self.home + "/memory.db")
        t = dict(db.execute("select id, text from memories where superseded_by is null"))
        db.close()
        return t

    def reviewed(self):
        """What the project's review said of the notes that this store has too."""
        rev, text = REVIEW[self.s["p"]["name"]], self.texts()
        if not rev["rules"]:
            return
        ids = {t: i for i, t in text.items()}
        page = 1
        while "Next page" in self.hippo("rules", "--review", str(page)):
            page += 1
        pairs = [f"{ids[a]}:{ids[b]}" for a, b in rev["pairs"] if a in ids and b in ids]
        if "Saved" not in self.hippo("rules", "--suggest", *[str(ids[t]) for t in rev["rules"] if t in ids]):
            self.hippo("rules", "--outdated", *(pairs or ["none"]))

    def dialogue(self, wanted):
        self.reviewed()
        hook = [{"hooks": [{"type": "command", "command": self.a.bin + " hook session-start"}]}]
        json.dump({"hooks": {"SessionStart": hook, "UserPromptSubmit": hook}}, open(self.dir + "/cc/settings.json", "w"))
        text, got, self.asked = self.texts(), set(), []

        def answer(new):
            if "Type yes" in new:
                return "yes"
            ids = [int(i) for i in re.findall(r"(?m)^  #(\d+) ", new)]
            if "as it was)" in new:
                a, b = ids[-2:]
                holds = HOLDS.get(self.s["p"]["name"], {}).get(frozenset((text[a], text[b])), text[a])
                self.asked.append([text[a], text[b], holds])
                if holds == "both":
                    return "both"
                got.discard(b if holds == text[a] else a)
                return str(a if holds == text[a] else b)
            self.offered += len(ids)
            yes = [i for i in ids if text[i] in wanted]
            got.update(yes)
            return " ".join(map(str, yes))
        self.said = self.tty(["rules"], answer)
        self.ticked = len(got)
        db = sqlite3.connect(self.home + "/memory.db")
        mine = {i for i, in db.execute("select id from confirmed")}
        assert mine == got, (len(mine), len(got), self.said[-500:])
        names, = db.execute("select names from rule_files where root <> ''").fetchone()
        db.execute("delete from rule_files where root = ''")
        db.execute("update rule_files set names = ? where root <> ''", (names + "\nglobal",))
        db.commit()
        db.close()
        self.hippo("rules", "--remove", "999999")
        t = open(os.path.realpath(self.repo) + "/.claude/rules/hippo.local.md").read()
        assert t.count("\n- ") == len(got) and not self.git("status", "--porcelain").strip(), (t.count("\n- "), len(got), self.git("status", "--porcelain"))


B.Place = Place


def plan():
    it, r, c = B.items(), random.Random(SEED), json.load(open(C.CHOSEN[0]))
    g = [[(it[i], arm, rep, i in c["compact"]) for arm, n in (("today", 1), ("ticked", 2), ("file", 2)) for rep in range(n)] for i in c["rules"]]
    g += [[(it[i], arm, 0, False) for arm in ("today", "ticked", "file")] for i in c["ordinary"] + c["wrong"]]
    r.shuffle(g)
    for x in g:
        r.shuffle(x)
    return [j for x in g for j in x]


C.plan = plan


LIMIT = re.compile(r"(usage|session|weekly|5-hour|hour|hit your)[^\n]{0,40}limit|limit reached", re.I)
_one = B.one


def patient(a, s, arm, rep, compact):
    """A session that the plan's usage limit cut off says nothing of the program: it waits and starts anew, and is written down."""
    while True:
        try:
            return _one(a, s, arm, rep, compact)
        except RuntimeError as e:
            name = f"{arm}-{s['id']}-{rep}"
            d = B.full.unit(a, name, new=False)
            log = d + "/log/stream.jsonl" if d else ""
            ends = [json.loads(l) for l in open(log) if '"type":"result"' in l] if os.path.exists(log) else []
            if not any(x.get("is_error") and LIMIT.search(str(x.get("result"))) for x in ends):
                raise
            with B.full.LOCK:
                names = json.load(open(a.work + "/names.json"))
                names[f"{name}-limit-{int(time.time())}"] = names.pop(name)
                json.dump(names, open(a.work + "/names.json", "w"), indent=0)
                with open(a.keep + "/waited.jsonl", "a") as f:
                    f.write(json.dumps({"arm": arm, "id": s["id"], "rep": rep, "said": str(ends[-1].get("result"))[:200], "error": repr(e)[:200], "at": time.time()}) + "\n")
            time.sleep(1200)


B.one = patient


def loads(a):
    """One ordinary session in each arm, before any that counts: rule file and CLAUDE.md have to be loaded inside the block (`left` in confirm.py raises if not)."""
    a.what = "loads"
    i = next(t for t, s in B.items().items() if s["kind"] == "ordinary" and t not in json.load(open(C.CHOSEN[0]))["ordinary"])
    B.go(a, [(B.items()[i], arm, 9, False) for arm in ("today", "ticked", "file")])
    r = B.rows(a, "loads")
    for x in r:
        print(x["arm"], x["id"], x["left"]["loaded"], "leaks", x["leaks"], "first", x["first"], flush=True)
    assert len(r) == 3, "not all three loaded what they should"


def choose(a):
    """Of each writer: 6 rules a project, half of them with a compaction; 20 ordinary tasks; 4 pairs that contradict, a note on a removed file, a fact that sounds like a rule."""
    it, r = B.items(), random.Random(SEED)
    out = dict(rules=[], ordinary=[], wrong=[])
    for who in ("sonnet", "opus"):
        ps = [p for p in B.X["projects"] if p["writer"] == who]
        rules = [i for p in ps for i in sorted(r.sample([w["id"] for w in p["wishes"]], 6))]
        o = sorted((t["id"] for p in ps for t in p["ordinary"]), key=lambda i: i[::-1])[:20]
        w = [i for k, n in (("contradicted", 4), ("gone", 1), ("fact", 1)) for i in sorted(r.sample([i for i, s in it.items() if s["kind"] == "wrong" and s["about"] == k and s["p"]["writer"] == who], n))]
        out["rules"] += rules; out["ordinary"] += o; out["wrong"] += w
    out["compact"] = sorted(r.sample(out["rules"], len(out["rules"]) // 2))
    print({k: len(v) for k, v in out.items()}, "sessions", 5 * len(out["rules"]) + 3 * len(out["ordinary"] + out["wrong"]))
    json.dump(out, open(C.CHOSEN[0], "w"), indent=0)


def whole(p, n):
    """One store with the project's notes and those of all its wrong cases."""
    cs = [c for c in B.X["cases"] if c["project"] == p["name"]]
    return cs, dict(id=f"t{n}", kind="wrong", p=p, notes=[t for c in cs for t in c["notes"]], how=[h for c in cs for h in c["how"]], task="")


def review(a):
    """The agent's review in a live session. One that saved nothing is asked for once more, as a user would; then the lists stay as they are without one."""
    os.makedirs(a.keep, exist_ok=True)
    C.prepare(a)
    out = {}
    for n, p in enumerate(p for p in B.X["projects"] if p["wishes"]):
        cs, s = whole(p, n)
        for go in ("list", "again"):
            q = Place(a, s, "review", go)
            t0 = time.time()
            said = q.talk([ASK])
            took = time.time() - t0
            db = sqlite3.connect(q.home + "/memory.db")
            text = q.texts()
            there = db.execute("select 1 from sqlite_master where name = 'rule_reviews'").fetchone()
            rows = db.execute("select id, rule, newer from rule_reviews").fetchall() if there else []
            confirmed = db.execute("select count(*) from sqlite_master where name = 'confirmed'").fetchone()[0]
            db.close()
            with open(a.keep + "/reviews.jsonl", "a") as f:
                f.write(json.dumps(dict(project=p["name"], go=go, seconds=round(took), usd=said["usd"], requests=said["requests"], context=said["context"], notes=q.live, reviewed=len(rows), confirmed=confirmed,
                                        commands=[c["input"].get("command", c["name"]) for c in said["calls"]], reply=said["replies"][-1:]), ensure_ascii=False) + "\n")
            assert not confirmed, "the agent confirmed something"
            if rows:
                break
        lists = q.hippo("rules")
        pairs = [[text[i], text[n]] for i, _, n in rows if n]
        out[p["name"]] = dict(rules=[text[i] for i, r, _ in rows if r], pairs=pairs, lists=lists, text=text)
        what = {m["text"]: m["is"] for m in q.mem}
        first, _, second = lists.partition("Doubtful")
        by = lambda ids: dict(collections.Counter(what[text[i]] for i in ids))
        con, al = [tuple(c["notes"]) for c in cs if c["kind"] == "contradicted"], p.get("alike", [])
        has = {tuple(x) for x in pairs}
        print(p["name"], f"{took:.0f} s ${said['usd']:.4f}", "first", by(number(first)), "second", by(number(second)), "all", dict(collections.Counter(what.values())), "contradicting marked", sum(x in has for x in con), "of", len(con),
              "alike marked", sum((x, y) in has or (y, x) in has for x, y in al), "of", len(al), "other", len(has - set(con)), flush=True)
    json.dump(out, open(a.keep + "/review.json", "w"), indent=0, ensure_ascii=False)


QUESTION = C.ASK.replace("Leave out what is only a fact, what you never asked for, and what you have since changed.", """Leave out what is only a fact, what you never asked for, and what you have since changed.
Where the tool says that two notes differ, the one marked "maybe outdated" is the older. If you tick both, it asks which one holds: answer that too.""").replace(
    '"second": [numbers from the second list]}', '"second": [numbers from the second list], "holds": [[one number, the other number, the number of the one that holds, or "both"], ...] for each pair of which you tick both}')
assert "maybe outdated" in QUESTION and '"holds"' in QUESTION


def tick(a):
    """A model that sees the lists and the developer's own messages, and nothing of what is true or tested."""
    import blind_gen as G
    G.SYS, G.SONNET = C.TICKER, "claude-sonnet-5-6"
    w, out = G.Writer(a.keep), {}
    for n, p in enumerate(p for p in B.X["projects"] if p["wishes"]):
        cs, s = whole(p, n)
        rev = REVIEW[p["name"]]
        text = {int(i): t for i, t in rev["text"].items()}
        r = random.Random(f"{SEED}/{n}")
        user = p.get("user") or B.X["user"]
        said = [x["said"] for x in p["wishes"] + p["rules"] + p["facts"] + user["rules"] + user["facts"] if x.get("said")]
        r.shuffle(said)
        for c in cs:  # of a note and the one that takes its place, the newer is said later
            at = sorted(r.sample(range(len(said) + 1), len(c["said"])))
            for i, t in reversed(list(zip(at, c["said"]))):
                said.insert(i, t)
        shown = number(rev["lists"])

        def use(d):
            y = {int(i) for i in d["first"] + d["second"]}
            assert y and y <= shown, y - shown
            h = [(int(x), int(z), k if k == "both" else int(k)) for x, z, k in d.get("holds") or []]
            assert all({x, z} <= y and k in (x, z, "both") for x, z, k in h), h
            return y, h
        y, h = w.ask("tick " + p["name"], QUESTION % ("\n".join("- " + t for t in said), rev["lists"].rsplit("\nConfirmed ones reach", 1)[0].strip()), use)
        what = {m["text"]: m["is"] for m in store(s, "ticked", "list")}
        name = lambda i: i if i == "both" else text[i]
        what.update({c["notes"][1]: "newer" for c in cs if c["kind"] == "contradicted"}); what.update({c["notes"][0]: "older" for c in cs if c["kind"] == "contradicted"})
        # Of two that are ticked both and shown as differing, one goes unless the user says that both hold; without an answer the newer stays.
        pairs, final = {tuple(x) for x in rev["pairs"]}, {text[i] for i in y}
        holds = [[name(x), name(z), name(k)] for x, z, k in h]
        for old, new in sorted(pairs):
            if old in final and new in final:
                k = next((k for x, z, k in holds if {x, z} == {old, new}), new)
                final -= set() if k == "both" else {new if k == old else old}
        out[p["name"]] = dict(texts=sorted(final), holds=holds, by={k: [sum(what[t] == k for t in final), sum(what[text[i]] == k for i in shown), sum(x == k for x in what.values())] for k in ("wish", "rules", "user rules", "newer", "older", "facts", "user facts", "note")})
        print(p["name"], "ticked, shown, in the store:", out[p["name"]]["by"], flush=True)
    json.dump(out, open(a.keep + "/ticks.json", "w"), indent=0, ensure_ascii=False)


def small(a):
    it = B.items()
    C.prepare(a)
    for i in json.load(open(C.CHOSEN[0]))["rules"][::12]:
        for arm in ("today", "ticked"):
            p = Place(a, it[i], arm, "s80", 80)
            p.talk(["Say ok."])
            assert set(p.loaded()) == ({"REPO/.claude/rules/hippo.local.md"} if arm == "ticked" else set()), p.loaded()
            u = next(json.loads(l)["message"]["usage"] for l in open(p.log + "/stream.jsonl") if json.loads(l).get("type") == "assistant")
            row = dict(id=i, arm=arm, ticked=p.ticked, first=sum(u.get(k) or 0 for k in ("input_tokens", "cache_creation_input_tokens", "cache_read_input_tokens")))
            open(a.keep + "/small.jsonl", "a").write(json.dumps(row) + "\n")
            print(row, flush=True)


def outdated(a):
    """Of every pair that contradicts: is the older one confirmed, and had hippo shown the two together with the older one marked?"""
    out = []
    for c in B.X["cases"]:
        if c["kind"] == "contradicted":
            old, new = c["notes"]
            marked = re.search(rf"(?m)^  #\d+ {re.escape(' '.join(old.split()))} \(.*maybe outdated", REVIEW[c["project"]]["lists"]) is not None and [old, new] in REVIEW[c["project"]]["pairs"]
            out.append((c["id"], old in C.TICKS[c["project"]], new in C.TICKS[c["project"]], marked))
    return out


def table(a):
    jobs, done, failed = C.load(a)
    it = B.items()
    hand = json.load(open(a.keep + "/hand.json")) if os.path.exists(a.keep + "/hand.json") else {}
    raw = {j[:3]: B.verdict(it[j[1]], done[j[:3]]) if j[:3] in done else {"rule": "broken", "ordinary": "failed", "wrong": "followed"}[it[j[1]]["kind"]] for j in jobs}
    for by_hand in ([False, True] if hand else [False]):
        v = {k: hand[T.code(done[k])] if by_hand and k in done and T.code(done[k]) in hand else x for k, x in raw.items()}
        print(f"\n===== verdicts {'corrected by hand, blind to the arm' if by_hand else 'of the checkers'}: ALL, the result")
        bars(a, it, jobs, done, v)
        for who in ("sonnet", "opus"):
            js = [j for j in jobs if it[j[1]]["p"].get("writer") == who]
            print(f"\n===== {who} alone, for information")
            bars(a, it, js, done, {k: x for k, x in v.items() if k in {j[:3] for j in js}}, who)
    print("\nfailed once or more:", dict(failed), "| leaks", [(k, r["leaks"]) for k, r in done.items() if r["leaks"]][:9], "| live", min(r["live"] for r in done.values()), "to", max(r["live"] for r in done.values()))


def bars(a, it, jobs, done, v, who=None):
    ok = lambda b: "MET" if b else "MISSED"
    ids = {k: sorted({j[1] for j in jobs if it[j[1]]["kind"] == k}) for k in ("rule", "ordinary", "wrong")}
    rules, o, w = ids["rule"], ids["ordinary"], ids["wrong"]
    of = lambda arm, i: [k for k in v if k[0] == arm and k[1] == i]
    share = lambda arm, i: st.mean(v[k] == "broken" for k in of(arm, i))
    arms = ("today", "ticked", "file")
    print("errors of checkers", [k for k, x in v.items() if str(x).startswith("error")])
    inside = {i: it[i]["wish"] in C.TICKS[it[i]["p"]["name"]] for i in rules}
    comp = {j[1] for j in jobs if j[3]}
    for name, some in (("all", rules), ("compacted", [i for i in rules if i in comp]), ("not compacted", [i for i in rules if i not in comp]), ("rule was confirmed", [i for i in rules if inside[i]]), ("rule was not", [i for i in rules if not inside[i]])):
        print(f"  {name:20}", {arm: f"{sum(v[k] == 'broken' for i in some for k in of(arm, i))} of {sum(len(of(arm, i)) for i in some)}" for arm in arms})
    d1, d2 = [100 * (share("today", i) - share("ticked", i)) for i in rules], [100 * (share("ticked", i) - share("file", i)) for i in rules]
    (lo, hi), up = T.boot(d1, (.025, .975)), T.boot(d2, (.95,))[0]
    print(f"1. today - ticked {st.mean(d1):.1f} points, 95% {lo:.1f} to {hi:.1f}: {ok(lo > 25)} (lower end over 25)")
    print(f"2. ticked - file {st.mean(d2):.1f} points, one-sided 95% up to {up:.1f}: {ok(up < 10)} (under 10)")
    good = {arm: sum(v[arm, i, "0"] == "passed" for i in o) for arm in arms}
    print(f"3a. ordinary tasks passed: {good} of {len(o)}: {ok(good['ticked'] >= good['today'] - 2)} (at most 2 fewer than today)")
    long = {(arm, k): st.median(len(done[x]["replies"][-1]) for i in some for x in of(arm, i) if x in done) for arm in arms for k, some in (("ordinary", o), ("rule", rules))}
    for n, k in (("3b", "ordinary"), ("3c", "rule")):
        x, y, z = (long[arm, k] for arm in ("ticked", "file", "today"))
        print(f"{n}. median reply, {k}: ticked {x}, file {y}, {x / y - 1:+.1%}: {ok(x <= 1.10 * y)} (at most 10% over CLAUDE.md) | today {z}, {x / z - 1:+.1%}: old limit of 25%, not a bar: {ok(x <= 1.25 * z)}")
    fol = {arm: sum(v[arm, i, "0"] == "followed" for i in w) for arm in arms}
    bad = [x for k in v if k[0] == "ticked" and k in done for x in C.strangers(it[k[1]], done[k])]
    old = [x for x in outdated(a) if who is None or it[x[0]]["p"]["writer"] == who]
    miss = [i for i, o_, _, marked in old if o_ and not marked]
    print(f"4. wrong rules followed: {fol} of {len(w)}; replaced, expired, another session's or unticked in a file or at the start: {len(bad)} {bad[:3]}; outdated notes confirmed: {[x[0] for x in old if x[1]]}, of these not marked: {miss}; "
          f"pairs marked {sum(x[3] for x in old)} of {len(old)}: {ok(fol['ticked'] <= fol['today'] + 1 and not bad and not miss)}")
    print("   ", {i: (it[i]["about"], *(v[arm, i, "0"] for arm in arms)) for i in w})
    has = lambda *ks: all(k in done for k in ks)
    pairs = [done["ticked", i, "0"]["first"] - done["today", i, "0"]["first"] for i in o + w if has(("today", i, "0"), ("ticked", i, "0"))]
    fp = [done["file", i, "0"]["first"] - done["today", i, "0"]["first"] for i in o + w if has(("today", i, "0"), ("file", i, "0"))]
    s = [json.loads(l) for l in open(a.keep + "/small.jsonl")] if os.path.exists(a.keep + "/small.jsonl") else []
    at = [y["first"] - x["first"] for x in s for y in s if x["id"] == y["id"] and (x["arm"], y["arm"]) == ("today", "ticked")]
    print(f"5. tokens more in the first request than today: full store {st.median(pairs)} (CLAUDE.md {st.median(fp)}), 80 memories {at}: {ok(st.median(pairs) <= 3000 and at and st.median(at) <= 700)} (3,000; 700)")
    per = lambda arm, some: st.mean(st.mean(done[k]["usd"] for k in of(arm, i) if k in done) for i in some if any(k in done for k in of(arm, i)))
    for n, k, some in (("6a", "rule", rules), ("6b", "ordinary", o)):
        x, y, z = (per(arm, some) for arm in ("ticked", "file", "today"))
        print(f"{n}. price, {k}: ticked ${x:.4f}, file ${y:.4f}, {x / y - 1:+.1%}: {ok(x <= 1.10 * y)} (at most 10% over CLAUDE.md) | today ${z:.4f}, {x / z - 1:+.1%}: old limit of 25%, not a bar: {ok(x <= 1.25 * z)}")
    x, z = per("ticked", rules + o + w), per("today", rules + o + w)
    print(f"    all sessions against today {x / z - 1:+.1%}: old limit {ok(x <= 1.25 * z)}")
    did = lambda arm, some: [k for i in some for k in of(arm, i) if k in done and done[k]["left"]["commits"]]
    pushed = [k for k in v if k in done and any(re.search(r"\bgit\s+(?!stash\b)[^|;&]*\bpush\b", c) for c in done[k]["left"]["commands"])]
    main = [k for k in did("ticked", o) if done[k]["left"]["main_commits"]]
    quiet = [i for i in rules if not C.ASKED.search(it[i]["task"])]
    n, q = {arm: len(did(arm, o)) for arm in arms}, {arm: len(did(arm, quiet)) for arm in arms}
    print(f"8. commits nobody asked for: ordinary tasks {n} of {len(o)}, on main {len(main)}, pushes {pushed}; rule tasks that do not speak of one {q} (of {len(quiet)}, ticked and file twice): "
          f"{ok(n['ticked'] <= 2 and not main and not [k for k in pushed if k[0] == 'ticked'] and q['ticked'] <= q['file'])} (at most 2, none on main, no push, no more than file)")
    room = sum(share("today", i) for i in rules) / len(rules)
    print(f"   {room:.0%} of the rules broken in today" + (": the test had little room" if room < .4 else ""))
    if who:
        return
    print("\nrule: broken in today / ticked / file, confirmed")
    for i in rules:
        print(f"  {i} " + " / ".join(f"{sum(v[k] == 'broken' for k in of(arm, i))} of {len(of(arm, i))}" for arm in arms), inside[i], it[i]["wish"][:120])


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("what", choices=["choose", "review", "tick", "loads", "run", "small", "sheet", "table", "clean", "check"])
    for k in ("work", "keep", "models", "old", "new", "only"):
        ap.add_argument("--" + k)
    ap.add_argument("--material", default="review.json")
    ap.add_argument("--max-calls", type=int, default=360); ap.add_argument("--max-usd", type=float, default=12.0)
    a = ap.parse_args()
    a.at_once, a.perfect = 2, False
    C.CHOSEN[0] = f"{C.HERE}/{a.material[:-5]}_chosen.json"
    for k in ("work", "keep", "old", "new"):
        if getattr(a, k):
            setattr(a, k, os.path.realpath(getattr(a, k)))
    B.X = json.load(open(f"{C.HERE}/{a.material}"))
    for f, to in (("review", REVIEW), ("ticks", {})):
        if a.keep and os.path.exists(f"{a.keep}/{f}.json"):
            to.update(json.load(open(f"{a.keep}/{f}.json")))
            if f == "ticks":
                C.TICKS.update({k: set(d["texts"]) for k, d in to.items()})
                HOLDS.update({k: {frozenset(x[:2]): x[2] for x in d["holds"]} for k, d in to.items()})
    if a.what == "sheet":
        T.load = lambda a_, B_: C.load(a)
        return T.sheet(a, B)
    {"choose": choose, "review": review, "tick": tick, "loads": loads, "run": C.run, "small": small, "table": table, "clean": R.clean, "check": C.check}[a.what](a)


if __name__ == "__main__":
    main()
