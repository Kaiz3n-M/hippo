#!/usr/bin/env python3
"""Why notes did not arrive (PLAN.md, after part 2). `why.py SCALE_OUT STORES OUT.json`: from the kept rows and stream
logs of the sessions, and by `recall` on copies of the stores (one server at a time asked). Env: TEST_BINS, TEST_LOCKS."""
import json
import os
import re
import shutil
import subprocess
import sys
import time

sys.dont_write_bytecode = True
import scale as S  # noqa: E402

LOGS, STORES = sys.argv[1], sys.argv[2]
rows = {(r["project"], r["task"], r["arm"]): r for r in map(json.loads, open(LOGS + "/main.jsonl", encoding="utf-8"))}
HIPPO = os.environ["TEST_BINS"] + "/hippo340own"
LINE = re.compile(r"(?m)^#(\d+) (.*)$")
FILLER = re.compile(r"^In the (" + "|".join(S.APPS) + r") app: ")
DATED = re.compile(r"(\d{4}-\d\d-\d\d): (.*)$", re.M)
work = os.path.realpath("/private/tmp/hippo-scale-why")


def calls(n, i, arm):
    """(tool, input, result text) of a session, from its stream log."""
    out, at = [], {}
    for line in open(f"{LOGS}/logs/main-{n}-{i}-{arm}-1-1.jsonl", encoding="utf-8"):
        x = json.loads(line)
        for c in (x.get("message") or {}).get("content") or []:
            if not isinstance(c, dict):
                continue
            if c.get("type") == "tool_use":
                at[c["id"]] = len(out)
                out.append([c["name"], c["input"], ""])
            elif c.get("type") == "tool_result" and c.get("tool_use_id") in at:
                v = c.get("content")
                out[at[c["tool_use_id"]]][2] = v if isinstance(v, str) else "\n".join(y.get("text", "") for y in v or [] if isinstance(y, dict))
    return out


SERVERS = {}


def recall(n, args):
    """The notes of a `recall` on a copy of the store: their numbers, in the reply's order."""
    while os.getloadavg()[0] > 7 or S.held():
        time.sleep(20)
    if n not in SERVERS:
        home, repo = f"{work}/{n}/home", f"{work}/{n}/{n}"
        os.makedirs(repo)
        for c in (["init", "-q"], ["remote", "add", "origin", f"https://git.example/acme/{n}.git"]):
            subprocess.run(["git", "-C", repo, *c], check=True)
        shutil.copytree(f"{STORES}/{n}/home", home, symlinks=True)
        SERVERS[n] = S.Server(HIPPO, f"{work}/{n}", repo)
    return [int(x) for x, _ in LINE.findall(SERVERS[n].tool("recall", args))]


place = lambda got, ids: next((k for k, x in enumerate(got, 1) if x in ids), None)  # noqa: E731


def view(n, i, arm):
    """The distinct notes that came in front of the agent: in `o` by number, in `g` as dated lines."""
    r, cs = rows[n, i, arm], calls(n, i, arm)
    if arm == "o":
        texts = [r["start"], *r["prompts"], r["look"], r["pretool"], *(c[2] for c in cs)]
        return {t for x in texts for _, t in LINE.findall(x.replace("\\n", "\n"))}
    file_ = next(v for k, v in split(n).items() if k == "CLAUDE.md")
    return {t for x in [file_, *(c[2] for c in cs)] for _, t in DATED.findall(x)}


SPLIT = {}


def split(n):
    """The file and folder of arm `g`, as run.py of eval/models makes them."""
    if n not in SPLIT:
        import sqlite3
        c = sqlite3.connect(f"file:{STORES}/{n}/home/memory.db?mode=ro", uri=True)
        ms = c.execute("SELECT m.text, m.created_at FROM memories m JOIN memory_origin o USING (id) WHERE m.superseded_by IS NULL ORDER BY m.created_at, m.id").fetchall()
        c.close()
        lines = [f"- {time.strftime('%Y-%m-%d', time.gmtime(at))}: {' '.join(t.split())}\n" for t, at in ms]
        k, size = len(lines), 300
        while k and size + len(lines[k - 1]) < 150000:
            k -= 1
            size += len(lines[k])
        SPLIT[n] = {"CLAUDE.md": "".join(lines[k:])}
    return SPLIT[n]


# The note of the 685 that each note of a store says, or was made of.
ORIGIN = {t: t for _, _, t, _ in S.originals()}
for _, _, t, _ in S.originals():
    for q, app in enumerate(S.APPS, 1):
        ORIGIN[f"In the {app} app: {S.other(t, q)}"] = t
tail = lambda t: re.sub(r"( #\S+)* \(\d{4}-\d\d-\d\d[^()]*\)\s*$", "", t)  # noqa: E731

out = []
for (n, i, arm), r in sorted(rows.items()):
    if arm != "o" or all(r["reached"]):
        continue
    text = {j: t for j, _, t in S.STORED[n]["all"]}
    parts = [p for p in S.MARKS[f"{n}/{i}"]["parts"] if p]
    need = S.needed_ids(f"{STORES}/{n}/home/memory.db", n, i)
    cs = calls(n, i, "o")
    recalls = [c for c in cs if c[0].endswith("__recall")]
    for k, ok in enumerate(r["reached"]):
        if ok:
            continue
        ids, texts = set(need[k]), [text[j] for j in parts[k]]
        # A filler made of the missing note: the same words with other values.
        like = {S.other(t, q) for t in texts for q in range(1, len(S.APPS) + 1)}
        rec = []
        for _, args, result in recalls:
            back = LINE.findall(result.replace("\\n", "\n"))
            asks = [args["query"], *args.get("also", [])] if "query" in args else []
            again = wide = None
            alone = []
            if asks:
                got = recall(n, args)
                again = len(set(got) & {int(x) for x, _ in back}) / max(1, len(back))
                # The same call with the widest reply there is: would a longer one have had it?
                wide = place(recall(n, {**args, "k": 50, "budget": 100000}), ids)
                # Each wording by itself, as many notes as asked: does the mean over them lose it?
                alone = [place(recall(n, {"query": q, "k": args.get("k", 10)}), ids) for q in asks]
            source = [ORIGIN.get(FILLER.sub("", tail(t)) if not FILLER.match(t) else tail(t)) for _, t in back]
            rec.append({"input": args, "came": len(back), "fillers": sum(bool(FILLER.match(t)) for _, t in back), "facts": len({x for x in source if x}), "unknown": sum(x is None for x in source),
                        "same_again": again, "place_wide": wide, "place_alone": alone})
        g = calls(n, i, "g")
        flat = [" ".join(t.split())[:80] for t in texts]
        held = lambda x: any(re.search(r"\d{4}-\d\d-\d\d: " + re.escape(t), x) for t in flat)  # noqa: E731
        searches = [c for c in g if c[0] in ("Grep", "Bash", "Read", "Glob") and ("notes" in json.dumps(c[1]) or DATED.search(c[2]))]
        how = "CLAUDE.md" if held(split(n)["CLAUDE.md"]) else next((f"{c[0]}: {c[1].get('pattern') or c[1].get('command') or c[1].get('file_path')}" for c in g if held(c[2])), None)
        out.append({"task": f"{n}/{i}", "part": k + 1, "missing": texts, "o": {"recalls": rec},
                    "g": {"brought_by": how, "searches": [{"tool": c[0], "input": c[1].get("pattern") or c[1].get("command") or c[1].get("file_path"), "note_lines": len(DATED.findall(c[2]))} for c in searches]}})

# Notes in view per arm, over every task that both arms ran.
seen = {}
for n, i in sorted({(n, i) for n, i, _ in rows}):
    seen[f"{n}/{i}"] = {a: len(view(n, i, a)) for a in "og"}
    seen[f"{n}/{i}"]["g_file"] = len(DATED.findall(split(n)["CLAUDE.md"]))
# Sessions of `g` whose commands left the fillers out by their first words.
def leaves_out(c):
    """A search that drops the fillers by their first words."""
    x = c[1].get("command", "") + c[1].get("pattern", "")
    return bool(re.search(r"In the|app:", x) and re.search(r"\bgrep\b[^|;]*\s-\w*v|\(\?!", x))


left_out = sorted(f"{n}/{i}" for n, i, a in rows if a == "g" and any(map(leaves_out, calls(n, i, "g"))))
for p in SERVERS.values():
    p.close()
json.dump({"missing": out, "in_view": seen, "g_left_out_fillers": left_out}, open(sys.argv[3], "w", encoding="utf-8"), ensure_ascii=False, indent=1)
shutil.rmtree(work)
