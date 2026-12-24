"""A blind set's questions as an agent asks them: a model reads each tool's own definition and writes the whole call, and the tool's
own server answers that call. The counterpart of eval/ask2/ours.py and theirs.py, which send the user's words; the same OUT.json.

    calls.py SET.json OUT.json --work DIR --tool hippo --bin BIN --home DIR [--model haiku|sonnet] [--only answerable] [--max-usd N]
    calls.py SET.json OUT.json --work DIR --tool theirs --home DIR

The writer is told the folder of the project (its namespace) and the question, nothing of what is stored. A call that cannot be read, that
the server refuses, or that the model declines to write is sent with the question alone; the output counts them.
"""
import argparse
import importlib.util
import json
import os
import pathlib
import re
import shutil
import statistics
import sys
import time
from concurrent.futures import ThreadPoolExecutor

E = pathlib.Path(__file__).resolve().parent.parent
sys.path[:0] = [str(E / "ask2"), str(E / "closest")]
from run import HAIKU, SONNET, Claude  # noqa: E402

SYS = ("You are a coding assistant working in a project folder. You have one tool:\n\n%s\n\n"
       "Call it for what the user asks. Reply with the JSON object of the call's arguments and nothing else.")
PROMPT = "Project folder: {ns}\n\nUser: {q}"


def module(path):
    s = importlib.util.spec_from_file_location(path.parent.name + "_" + path.stem, path)
    m = importlib.util.module_from_spec(s)
    s.loader.exec_module(m)
    return m


def write(claude, model, tool, q):
    d = json.dumps({k: tool[k] for k in ("name", "description", "inputSchema")})
    try:
        t = claude(model, SYS % d, PROMPT.format(ns=q["namespace"], q=q["q"]))
    except RuntimeError as e:
        if "'refusal'" not in str(e):
            raise
        return {"query": q["q"]}, "declined"
    try:
        c = json.loads(re.search(r"\{.*\}", t, re.S).group(0))
        c = c.get("arguments", c)
        assert isinstance(c["query"], str) and c["query"].strip()
        return {k: v for k, v in c.items() if v is not None}, None
    except (AttributeError, ValueError, KeyError, AssertionError, TypeError):
        return {"query": q["q"]}, "unread"


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("data")
    ap.add_argument("out")
    ap.add_argument("--work", required=True)
    ap.add_argument("--tool", choices=["hippo", "theirs"], required=True)
    ap.add_argument("--bin")
    ap.add_argument("--home", required=True, type=os.path.abspath)
    ap.add_argument("--model", choices=["haiku", "sonnet"], default="haiku")
    ap.add_argument("--only", choices=["answerable"])
    ap.add_argument("--max-usd", type=float, default=5)
    a = ap.parse_args()
    data = json.load(open(a.data, encoding="utf-8"))
    qs, stores = data["queries"], os.path.abspath(a.out) + ".stores"
    shutil.rmtree(stores, ignore_errors=True)
    os.makedirs(stores)
    os.makedirs(a.work, exist_ok=True)
    claude, model = Claude(a.work, a.max_usd), HAIKU if a.model == "haiku" else SONNET
    fill = [m for m in data["memories"] if m["id"].startswith("fill")]
    if a.tool == "hippo":
        wide = module(E / "recall3" / "ours.py")
        wide.LACKING = wide.LACKING.replace("enc IS NULL", "(enc IS NULL OR enc2 IS NULL)")
        import ours
        name = "recall"
        arg = argparse.Namespace(hippo=a.bin, home=a.home, fill="own")

        def server(ns):
            ours.fill_store(arg, data, ns, f"{stores}/{ns}.db")
            s = ours.Server(a.bin, a.home, f"{stores}/{ns}.db", ns)
            s.call("recall", query="warm up")
            return s
    else:
        t = module(E / "recall3" / "theirs.py")
        import theirs
        name = "memory_search"
        base = f"{stores}/base"
        os.makedirs(base)
        s = theirs.Server(a.home, base)
        t.save(s, fill, "fill", "tag")
        s.close()

        def server(ns):
            shutil.copytree(base, f"{stores}/{ns}")
            s = theirs.Server(a.home, f"{stores}/{ns}")
            t.save(s, [m for m in data["memories"] if not m["id"].startswith("fill") and m["namespace"] in (ns, "global")], ns, "tag")
            return s
    replies, calls, ms, odd = [""] * len(qs), [None] * len(qs), [], {}
    for ns in sorted({q["namespace"] for q in qs}):
        s = server(ns)
        info, tool = s.info, s.tools[name]
        todo = [n for n, q in enumerate(qs) if q["namespace"] == ns and (not a.only or q["expected"])]
        with ThreadPoolExecutor(8) as ex:
            wrote = list(ex.map(lambda n: write(claude, model, tool, qs[n]), todo))
        for n, (c, why) in zip(todo, wrote):
            t0 = time.perf_counter()
            r = raw(s, name, c)
            if r is None:
                why, c = "refused", {"query": qs[n]["q"]}
                r = raw(s, name, c)
            ms.append(1e3 * (time.perf_counter() - t0))
            replies[n], calls[n] = r, c
            if why:
                odd[why] = odd.get(why, 0) + 1
        s.close()
    shutil.rmtree(stores)
    json.dump({"server": info, "tool": tool["description"], "replies": replies, "calls": calls, "ms": ms}, open(a.out, "w", encoding="utf-8"), indent=0)
    used = {}
    for c in calls:
        for k in c or ():
            used[k] = used.get(k, 0) + 1
    print(f"{info}; {len(ms)} calls by {a.model}, arguments {used}, sent with the question alone {odd}; "
          f"{statistics.mean(len(r) / 4 for r in replies if r):.0f} tokens a reply, median {statistics.median(ms):.0f} ms; ${claude.spent():.2f}", flush=True)


def raw(s, name, args):
    """The reply's text, or None when the server refuses the call."""
    s.n += 1
    s.p.stdin.write(json.dumps({"jsonrpc": "2.0", "id": s.n, "method": "tools/call", "params": {"name": name, "arguments": args}}) + "\n")
    s.p.stdin.flush()
    while line := s.p.stdout.readline():
        try:
            r = json.loads(line)
        except ValueError:
            continue
        if r.get("id") == s.n:
            if "error" in r or r["result"].get("isError"):
                return None
            return "\n".join(c["text"] for c in r["result"]["content"] if c["type"] == "text")
    sys.exit("the server stopped")


if __name__ == "__main__":
    main()
