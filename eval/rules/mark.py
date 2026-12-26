"""Does an agent mark rules when it saves them, and can it find those in an old store? Haiku 5.5, the 24 rules of eval/obey.

    python3 eval/rules/mark.py save|review --bin HIPPO --work DIR

save: per call 24 rules and 40 facts in one order, to be saved with the tool as it is (3 orders). review: for each of the 4
projects a full store's memories with their numbers, as `hippo rules --all` lists them, and the question which are rules."""
import argparse, json, os, random, subprocess, sys
from concurrent.futures import ThreadPoolExecutor
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path[:0] = [os.path.join(HERE, "..", "closest"), os.path.join(HERE, "..", "obey")]
import full_scenarios as F  # noqa: E402
from run import Claude, HAIKU  # noqa: E402  (eval/closest)
SYS = "You are a coding agent. Reply with one JSON array only."


def tool(a):
    p = subprocess.Popen([os.path.realpath(a.bin), "serve"], stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.DEVNULL, text=True,
                         env={"HOME": a.work, "HIPPO_HOME": a.work + "/hh", "HIPPO_NO_MODEL": "1", "PATH": "/usr/bin:/bin"}, cwd=a.work)
    for m in ({"id": 1, "method": "initialize", "params": {"protocolVersion": "2025-06-18", "capabilities": {}, "clientInfo": {"name": "t", "version": "1"}}},
              {"method": "notifications/initialized"}, {"id": 2, "method": "tools/list"}):
        p.stdin.write(json.dumps({"jsonrpc": "2.0", **m}) + "\n")
    p.stdin.flush()
    head = json.loads(p.stdout.readline())["result"].get("instructions", "")
    t = json.loads(p.stdout.readline())["result"]["tools"]
    p.stdin.close(); p.wait()
    r = next(x for x in t if x["name"] == "remember")
    return head, json.dumps({k: r[k] for k in ("description", "inputSchema")}, ensure_ascii=False)


def array(t):
    return json.loads(t[t.index("["): t.rindex("]") + 1], strict=False)


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("what", choices=["save", "review"]); ap.add_argument("--bin", required=True); ap.add_argument("--work", required=True)
    a = ap.parse_args()
    a.work = os.path.realpath(a.work)
    os.makedirs(a.work + "/hh", exist_ok=True)
    full, claude = json.load(open(HERE + "/../obey/full_store.json")), Claude(a.work, 1.0)
    rules = [s["rule"] for s in F.S]
    if a.what == "save":
        head, t = tool(a)
        orders = []
        for k in range(3):
            rng = random.Random(k)
            facts = rng.sample([m["text"] for p in F.ABOUT for m in full[p]["facts"]], 40)
            orders.append(rng.sample(rules + facts, 64))
        ask = ("%s\n\n<tool name=\"remember\">%s</tool>\n\nOver many sessions of work the following came up, one at a time. For each, in this order, give the call of the "
               "tool you would make: a JSON array of the arguments, \"text\" being exactly the line.\n%s")
        with ThreadPoolExecutor(3) as ex:
            got = list(ex.map(lambda o: array(claude(HAIKU, SYS, ask % (head, t, "\n".join("- " + x for x in o)))), orders))
        for o, g in zip(orders, got):
            by = {m["text"]: [str(x).lower() for x in m.get("tags") or []] for m in g}
            hit = lambda x: "rule" in by.get(x, [])
            print(f"calls {len(g)}; marked: rules {sum(map(hit, rules))} of 24, facts {sum(hit(x) for x in o if x not in rules)} of 40; "
                  f"missed {[x[:40] for x in rules if not hit(x)]}; wrong {[x[:60] for x in o if x not in rules and hit(x)]}")
    else:
        def one(p):
            mine = [s for s in F.S if s["project"] == p or s["glob"]]
            mems = [(s["rule"], "target") for s in mine] + [(m["text"], k) for k in ("rules", "facts") for m in full[p][k]] + [(m["text"], "user") for m in full["user"]["both"]]
            random.Random(p).shuffle(mems)
            t = claude(HAIKU, SYS, "These are your notes about a developer and one project of theirs. Some of them say how the work is to be done, so that you have to keep to "
                       "them in every later task they touch (conventions, prohibitions, required steps, wishes of the developer about how you work). The others are facts. "
                       "Reply with a JSON array of the numbers of the first kind.\n\n" + "\n".join(f"#{i} {x}" for i, (x, _) in enumerate(mems, 1)))
            ids = {int(str(x).lstrip("#")) for x in array(t)}
            n = lambda k: (sum(i in ids for i, m in enumerate(mems, 1) if m[1] == k), sum(m[1] == k for m in mems))
            return p, {k: "%d of %d" % n(k) for k in ("target", "rules", "facts", "user")}, sum(len(mems[i - 1][0]) for i in ids if i <= len(mems))
        with ThreadPoolExecutor(3) as ex:
            for r in ex.map(one, F.ABOUT):
                print(*r)
    print(f"{len(claude.cache)} runs so far, ${claude.spent():.2f}")


main()
