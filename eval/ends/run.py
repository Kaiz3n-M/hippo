#!/usr/bin/env python3
"""run.py PAIRS OUT [MODEL]: asks the question of src/model/backfill.rs about each pair, 40 a call, and counts.
Goes on where OUT ends. HIPPO_ENDS_CMD names the command in place of `claude`."""
import json, os, pathlib, random, re, subprocess, sys, tempfile
ROOT = pathlib.Path(__file__).resolve().parents[2]
SIZE = 40

def const(name, path):
    """A string constant of the Rust source, as the compiler reads it."""
    s = re.search(r'const %s: &str = "((?:[^"\\]|\\.)*)"' % name, (ROOT / path).read_text(), re.S).group(1)
    return json.loads('"' + re.sub(r"\\\n\s*", "", s).replace("\n", "\\n") + '"')

def flags():
    s = (ROOT / "src/model/provider.rs").read_text()
    body = re.search(r"const CLAUDE_FLAGS: [^=]*= &?\[(.*?)\];", s, re.S).group(1)
    body = re.sub(r"^\s*//.*$", "", body, flags=re.M)
    return [json.loads('"' + x + '"') for x in re.findall(r'"((?:[^"\\]|\\.)*)"', body)]

def ask(batch, model):
    day = ('date="2026-11-02"', 'date="2026-12-14"')
    p = "".join(f'<earlier n="{i}" {day[0]}>{x["old"]}</earlier>\n<later n="{i}" {day[1]}>{x["new"]}</later>\n\n' for i, x in enumerate(batch, 1))
    cmd = [os.environ.get("HIPPO_ENDS_CMD", "claude"), "-p", *flags(), "--model", model, "--system-prompt", const("OVERTAKEN", "src/model/backfill.rs")]
    with tempfile.TemporaryDirectory(dir="/private/var/tmp" if os.path.isdir("/private/var/tmp") else None) as d:
        r = subprocess.run(cmd, input=p, capture_output=True, text=True, cwd=d, timeout=300, env={**os.environ, "HIPPO_CHILD": "1"})
    d = json.loads(r.stdout.strip().splitlines()[-1])
    if d.get("is_error") or not d.get("result"): sys.exit("stopped: " + str(d.get("result"))[:200])
    said = {}
    try:
        for x in json.loads(re.search(r"\{.*\}", d["result"], re.S).group(0))["pairs"]: said[int(x["n"])] = x["overtaken"]
    except (AttributeError, KeyError, TypeError, ValueError): pass
    return [said.get(i) for i in range(1, len(batch) + 1)], d.get("total_cost_usd", 0)

def main():
    P = [json.loads(l) for l in open(sys.argv[1])]; out = pathlib.Path(sys.argv[2]); model = sys.argv[3] if len(sys.argv) > 3 else "haiku"
    order = list(range(len(P))); random.Random(7).shuffle(order)
    done = {r["i"]: r for r in map(json.loads, out.read_text().splitlines())} if out.exists() else {}
    for a in range(0, len(order), SIZE):
        part = order[a:a + SIZE]
        if all(i in done for i in part): continue
        said, usd = ask([P[i] for i in part], model)
        with out.open("a") as f:
            for i, s in zip(part, said):
                done[i] = dict(i=i, said=s, usd=usd / len(part)); f.write(json.dumps(done[i]) + "\n")
    for want in (True, False):
        of = [done[i]["said"] for i in order if P[i]["want"] == want]
        n = lambda s: sum(x == s for x in of)
        print(f"{'true' if want else 'false'}: {len(of)}, yes {n('yes')}, no {n('no')}, unclear {n('unclear')}, no answer {sum(x not in ('yes', 'no', 'unclear') for x in of)}")
    print("list price $%.3f" % sum(r["usd"] for r in done.values()))

if __name__ == "__main__": main()
