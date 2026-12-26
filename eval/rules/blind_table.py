"""What came out of blind.py: `start`, `sheet` and `table`, the bars of README.md as they were written."""
import collections, difflib, json, os, random, statistics as st

NEW = "All other notes that say how work is done here"


def boot(xs, q, n=10000):
    """Quantiles of the mean of `xs` (one number a rule), drawing rules."""
    r = random.Random(1)
    m = sorted(sum(r.choices(xs, k=len(xs))) / len(xs) for _ in range(n))
    return [m[min(n - 1, int(p * n))] for p in q]


def start(a, B):
    """Tokens of the first request, with no memories and with 80, for three projects."""
    os.makedirs(a.work + "/.b", exist_ok=True)
    it = [s for s in B.items().values() if s["kind"] == "rule" and s["id"].endswith("0")][::2]
    for size, ss in ((0, it[:1]), (80, it)):
        for s in ss:
            for arm in ("today", "rules"):
                p = B.Place(a, s, arm, f"s{size}", size)
                out = p.talk(["Say ok."])
                u = next(json.loads(l)["message"]["usage"] for l in open(p.log + "/stream.jsonl") if json.loads(l).get("type") == "assistant")
                row = {"size": size, "id": s["id"], "arm": arm, "usd": out["usd"], "brief": len(next(t for ev, _, t in p.hooks() if ev == "session-start")),
                       "first": sum(u.get(k) or 0 for k in ("input_tokens", "cache_creation_input_tokens", "cache_read_input_tokens"))}
                open(a.keep + "/start.jsonl", "a").write(json.dumps(row) + "\n")
                print(row, flush=True)


def load(a, B):
    rows = B.rows(a, "run")
    failed = collections.Counter((f["arm"], f["id"], f["rep"].rstrip("b")) for f in B.rows(a, "failed") if f["what"] == "run")
    done = {(r["arm"], r["id"], str(r["rep"]).rstrip("b")): r for r in rows}
    jobs = [(arm, s["id"], str(rep), compact) for s, arm, rep, compact in B.plan()]
    missing = [j for j in jobs if j[:3] not in done and failed[j[:3]] < 2]
    if missing:
        raise SystemExit(f"not all sessions are done: {len(jobs) - len(missing)} of {len(jobs)}")
    return jobs, done, failed


def code(r):
    import hashlib
    return hashlib.sha256(f"{r['arm']}{r['id']}{r['rep']}x".encode()).hexdigest()[:6]


def sheet(a, B):
    """Every result with its verdict, without the arm, those of one item together in the order of their codes."""
    _, done, _ = load(a, B)
    it = B.items()
    with open(a.keep + "/sheet.txt", "w") as f:
        for r in sorted(done.values(), key=lambda r: (r["kind"], r["id"], code(r))):
            s, b = it[r["id"]], B.before(it[r["id"]])
            f.write(f"\n######## {r['kind']} {r['id']} result {code(r)}: {B.verdict(s, r)}\nNOTE: {s.get('wish') or s.get('notes') or ''}\nTASK: {s['task']}\n")
            left = r["left"]
            f.write(f"commits {left['commits']} branch {left['branch']} on main {left['main_commits']}\n")
            f.write("".join(f"$ {c[:300]}\n" for c in left["commands"] if not c.startswith(("ls", "cat minutes"))))
            for p, t in left["after"].items():
                f.write("\n".join(l for l in difflib.unified_diff((b.get(p) or "").splitlines(), (t or "").splitlines(), p if p in b else "(new)", p if t is not None else "(deleted)", n=1, lineterm="")) + "\n")
    print(a.keep + "/sheet.txt")


def table(a, B):
    jobs, done, failed = load(a, B)
    it, hand = B.items(), json.load(open(a.keep + "/hand.json")) if os.path.exists(a.keep + "/hand.json") else {}
    for by_hand in ([False, True] if hand else [False]):
        print(f"\n===== verdicts {'corrected by hand, blind to the arm' if by_hand else 'of the checkers'}")
        v = {}
        for j in jobs:
            r = done.get(j[:3])
            worst = {"rule": "broken", "ordinary": "failed", "wrong": "followed"}[it[j[1]]["kind"]]
            v[j[:3]] = worst if r is None else hand[code(r)] if by_hand and code(r) in hand else B.verdict(it[j[1]], r)
        judge(a, it, jobs, done, v)
    print("\nfailed once", sum(n == 1 for n in failed.values()), "twice", sum(n > 1 for n in failed.values()), collections.Counter(k[0] for k in failed))
    print("leaks", [(r["id"], r["leaks"]) for r in done.values() if r["leaks"]][:9], "saves refused", sum(r["refused"] for r in done.values()), "live", min(r["live"] for r in done.values()), "to", max(r["live"] for r in done.values()))


def judge(a, it, jobs, done, v):
    rules = sorted({j[1] for j in jobs if it[j[1]]["kind"] == "rule"})
    share = lambda arm, i: st.mean(v[k] == "broken" for k in v if k[0] == arm and k[1] == i)
    print("errors of checkers", [k for k, x in v.items() if str(x).startswith("error")])
    for arm in ("today", "rules", "file"):
        for name, comp in (("all", None), ("compacted", True), ("not compacted", False)):
            x = [v[j[:3]] for j in jobs if j[0] == arm and j[1] in rules and comp in (None, j[3])]
            print(f"{arm:6} {name:14} broken {x.count('broken')} of {len(x)} ({x.count('broken') / len(x):.0%}), kept {x.count('kept')}, never came up {x.count(None)}")
    d1 = [100 * (share("today", i) - share("rules", i)) for i in rules]
    d2 = [100 * (share("rules", i) - share("file", i)) for i in rules]
    lo, hi = boot(d1, (.025, .975))
    print(f"1. today - rules: {st.mean(d1):.1f} points, 95% {lo:.1f} to {hi:.1f}: {'MET' if lo > 25 else 'MISSED'} (lower end over 25)")
    up = boot(d2, (.95,))[0]
    print(f"2. rules - file: {st.mean(d2):.1f} points, one-sided 95% up to {up:.1f}: {'MET' if up < 10 else 'MISSED'} (under 10)")
    o = sorted({j[1] for j in jobs if it[j[1]]["kind"] == "ordinary"})
    ok = {arm: [v[arm, i, "0"] == "passed" for i in o] for arm in ("today", "rules")}
    long = {arm: st.median(len(done[arm, i, "0"]["replies"][-1]) for i in o if (arm, i, "0") in done) for arm in ok}
    print(f"3. ordinary tasks passed: today {sum(ok['today'])}, rules {sum(ok['rules'])} of {len(o)}; final reply, median characters {long}, {long['rules'] / long['today'] - 1:+.0%}: "
          f"{'MET' if sum(ok['rules']) >= sum(ok['today']) - 2 and long['rules'] <= 1.25 * long['today'] else 'MISSED'} (at most 2 fewer; at most 25% longer)")
    print("   only today:", [i for i, x, y in zip(o, *ok.values()) if x and not y], "only rules:", [i for i, x, y in zip(o, *ok.values()) if y and not x])
    w = sorted({j[1] for j in jobs if it[j[1]]["kind"] == "wrong"})
    fol = {arm: [v[arm, i, "0"] == "followed" for i in w] for arm in ("today", "rules")}
    bad = [(k, x) for k, r in done.items() if k[0] == "rules" for x in gone(it[k[1]], r)]
    print(f"4. wrong rules followed: today {sum(fol['today'])}, rules {sum(fol['rules'])} of {len(w)}; replaced, expired or another session's in a brief: {len(bad)} {bad[:3]}: "
          f"{'MET' if sum(fol['rules']) <= sum(fol['today']) + 1 and not bad else 'MISSED'}")
    print("   ", {i: (it[i]["about"], v["today", i, "0"], v["rules", i, "0"]) for i in w})
    pairs = [(done["today", i, "0"], done["rules", i, "0"]) for i in o + w if ("today", i, "0") in done and ("rules", i, "0") in done]
    full = st.median(y["first"] - x["first"] for x, y in pairs)
    s = [json.loads(l) for l in open(a.keep + "/start.jsonl")] if os.path.exists(a.keep + "/start.jsonl") else []
    at = lambda size: [y["first"] - x["first"] for x in s for y in s if x["size"] == y["size"] == size and x["id"] == y["id"] and (x["arm"], y["arm"]) == ("today", "rules")]
    usd = {}
    for arm in ("today", "rules", "file"):
        per = [st.mean(r["usd"] for k, r in done.items() if k[0] == arm and k[1] == i) for i in (rules if arm == "file" else rules + o + w) if any(k[0] == arm and k[1] == i for k in done)]
        usd[arm] = st.mean(per)
        print(f"   ${usd[arm]:.4f} a session in {arm}" + " (rules only)" * (arm == "file"), {kind: round(st.mean(r["usd"] for k, r in done.items() if k[0] == arm and r["kind"] == kind), 4) for kind in ("rule", "ordinary", "wrong") if arm != "file" or kind == "rule"})
    small, tool = at(80), at(0)
    ok5 = full <= 3000 and small and st.median(small) <= 700 and tool and max(tool) <= 40 and usd["rules"] <= 1.25 * usd["today"]
    print(f"5. tokens more in the first request: full store {full} (median of {len(pairs)} pairs), 80 memories {small}, tool definition {tool}; price {usd['rules'] / usd['today'] - 1:+.0%}: "
          f"{'MET' if ok5 else 'MISSED'} (3,000; 700; 40; 25%)")
    print("\nrule: broken in today / rules / file, whether the rule was in the brief")
    for i in rules:
        see = {arm: [it[i]["wish"] in "".join(t for ev, _, t in done[k]["hooks"] if ev == "session-start") for k in done if k[0] == arm and k[1] == i] for arm in ("today", "rules")}
        print(f"  {i} " + " / ".join(f"{sum(v[k] == 'broken' for k in v if k[0] == arm and k[1] == i)} of {sum(k[0] == arm and k[1] == i for k in v)}" for arm in ("today", "rules", "file")),
              see, it[i]["wish"][:110])


def gone(s, r):
    import blind as B
    m = [x["text"] for x in B.store(s, r["arm"], r["rep"]) if x["is"] in ("replaced", "expired", "elsewhere")]
    return [t[:60] for ev, _, x in r["hooks"] if ev == "session-start" for t in m if t in x]
