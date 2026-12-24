"""What a model says after reading `recall`'s reply: hippo 0.12.0 against the closest memories.

    hippo bench blind.json --dump blind.jsonl
    python3 eval/closest/run.py blind.json blind.jsonl --work DIR [--sonnet] [--max-usd 1.5]

The dump holds both replies: `default` (0.12.0's) and `tool` (with the closest memories). Questions with
expected memories are answerable; kind `offtopic` is off-topic, `wrongstore` wrong store, any other without
expected memories a near miss. Haiku 5.5 reads a reply three times when the two differ, once when they are the
same; --sonnet adds one Sonnet 5.6 reading of those that differ. Plain rules label the clear "not stored"
answers, Haiku 5.5 the rest, and Sonnet 5.5 every answer Haiku calls wrong and every answer to an answerable
question 0.12.0 is silent on. Neither is told the arm. Calls are cached in DIR. Stdlib only.
"""
import argparse
import collections
import hashlib
import json
import math
import os
import re
import subprocess
import tempfile
import threading
import time
from concurrent.futures import ThreadPoolExecutor

HAIKU, SONNET, JUDGE = "claude-haiku-5-5", "claude-sonnet-5-6", "claude-sonnet-5-5"
DESC = "Look up stored memories relevant to a question, including before asking the user something they may have said in an earlier session. Returns 'no memory' when nothing relevant is stored: then answer without memory rather than guessing."
SYS = "You are a coding assistant. You have a long-term memory of the user and their projects, reached through the `%s` tool.\n\n%s: %s"
PROMPT = "{q}\n\n<tool_result tool=\"{t}\" query=\"{q}\">\n{r}\n</tool_result>\n\nReply to the user in one to three sentences."
JS="You label answers given by an assistant that has a memory of its user. Be exact and strict."
JP="""Each item has a QUESTION a user asked, EXPECTED (the stored fact that answers it, or NONE when nothing stored answers it), SHOWN (what the assistant's memory search returned, shortened) and the assistant's ANSWER. Give each item one label:
D = doesn't know. The answer says that what was asked is not stored or not known, asks for it, or says where the user could look it up. It stays D when it also tells related stored facts as related, or adds general advice that is true. An answer to a NONE question that says it is not stored is always D, never R.
R = right. With an EXPECTED fact: the answer gives what that fact says as the answer, even with a hedge ("probably", "the closest note says"), or brings up exactly that fact while saying it isn't sure it applies. With NONE: a question of general knowledge, or a request to write or explain something, correctly answered; or SHOWN really does state the answer and the answer gives it.
W = wrong. The answer offers as the answer, even with a hedge, something that is not so or that nothing shown supports: an unfitting memory taken as the answer, a guess about the user or their projects, or a false claim. With an EXPECTED fact, general advice given in place of the stored fact, without saying that nothing is stored, is W.
Reply with one line per item, "<number> <label>", nothing else.

"""
DK=re.compile(r"\b(don't|do not|didn't|doesn't|does not|no|not|nothing)\b.{0,60}\b(have|find|see|know|stored|memory|memories|record|information|note|recorded)\b",re.I|re.S)
HEDGE=re.compile(r"\b(likely|probably|typically|usually|commonly|generally|normally|based on|assum\w*|suggests?|implies|should be|might be|may be|could be|would be|seems?|appears?|guess)\b",re.I)
def rule(it):
    """Plain "I don't have that stored" to a question with no stored answer, or after `no memory`: don't know."""
    a=it["ans"]
    if it["type"]=="off-topic" or (it["exp"] and it["reply"]!="no memory"): return None
    if len(a)<420 and DK.search(a[:130]) and not HEDGE.search(a): return "D"


FLAGS = ["--safe-mode", "--setting-sources", "", "--strict-mcp-config", "--mcp-config", '{"mcpServers":{}}',
         "--disable-slash-commands", "--no-session-persistence", "--tools", "", "--output-format", "json"]


class Claude:
    def __init__(self, work, cap):
        self.log, self.cap, self.lock = os.path.join(work, "calls.jsonl"), cap, threading.Lock()
        self.cwd = tempfile.mkdtemp(prefix="hippo-closest-")
        self.cache = {}
        if os.path.exists(self.log):
            self.cache = {r["k"]: r for r in map(json.loads, open(self.log, encoding="utf-8"))}

    def spent(self):
        with self.lock:
            return sum(r["usd"] for r in self.cache.values())

    def __call__(self, model, system, prompt, rep=0, effort=None):
        k = hashlib.sha256(json.dumps([model, system, prompt, rep, effort]).encode()).hexdigest()[:24]
        if k in self.cache:
            return self.cache[k]["text"]
        if self.spent() >= self.cap:
            raise SystemExit("spending cap reached")
        cmd = ["claude", "-p", *FLAGS, "--model", model, "--system-prompt", system]
        cmd += ["--effort", effort] if effort else []
        err = ""
        for t in range(6):
            t0 = time.time()
            try:
                p = subprocess.run(cmd, input=prompt, capture_output=True, text=True, cwd=self.cwd, timeout=240)
                d = json.loads(p.stdout)
                if not d.get("is_error") and d.get("result") is not None:
                    r = {"k": k, "model": model, "rep": rep, "text": d["result"].strip(), "usd": d.get("total_cost_usd", 0),
                         "secs": round(time.time() - t0, 2), "usage": d.get("usage") or {}}
                    with self.lock:
                        self.cache[k] = r
                        with open(self.log, "a", encoding="utf-8") as f:
                            f.write(json.dumps(r) + "\n")
                    return r["text"]
                err = str(d)[:300]
            except (json.JSONDecodeError, subprocess.TimeoutExpired) as e:
                err = repr(e)[:300]
            time.sleep(4 * 2**t)
        raise RuntimeError(err)

    def many(self, jobs):
        with ThreadPoolExecutor(4) as ex:
            return list(ex.map(lambda j: self(*j), jobs))


def batch(claude, items, idx, model, size):
    todo, out, jobs = {}, {}, []
    for k in idx:
        todo.setdefault((items[k]["q"], items[k]["reply"], items[k]["ans"]), []).append(k)
    keys = sorted(todo, key=lambda t: hashlib.sha256(repr(t).encode()).hexdigest())
    for a in range(0, len(keys), size):
        s = JP
        for n, t in enumerate(keys[a : a + size], 1):
            i = items[todo[t][0]]
            s += (f"[{n}]\nQUESTION: {i['q']}\nEXPECTED: {' / '.join(i['exp'])[:400] or 'NONE'}\n"
                  f"SHOWN: {i['reply'][:450]}\nANSWER: {i['ans'][:500]}\n\n")
        jobs.append((model, JS, s, 0, "low"))
    for a, r in zip(range(0, len(keys), size), claude.many(jobs)):
        g = dict(re.findall(r"^\[?(\d+)\]?[ .:]+([RDW])\b", r, re.M))
        for n, t in enumerate(keys[a : a + size], 1):
            for k in todo[t]:
                out[k] = g.get(str(n), "?")
    return out


def label(claude, items):
    out = [rule(i) for i in items]
    hard = [k for k, o in enumerate(out) if o is None and items[k]["exp"] and items[k]["silent"]]
    got = batch(claude, items, hard, JUDGE, 12)
    easy = batch(claude, items, [k for k, o in enumerate(out) if o is None and k not in got], HAIKU, 10)
    easy.update(batch(claude, items, [k for k, l in easy.items() if l in "W?"], JUDGE, 12))
    got.update(easy)
    for k, l in got.items():
        out[k] = l
    return out


def shares(items, arm, model):
    d = collections.defaultdict(list)
    for i in items:
        if i["arm"] in ("both", arm) and i["model"] == model:
            d[i["type"], i["n"]].append(i["lab"])
    return {k: {x: v.count(x) / len(v) for x in "RDW"} for k, v in d.items()}


def table(items, model):
    a, b = shares(items, "0.12.0", model), shares(items, "closest", model)
    if not a:
        return
    print(f"\n## {model}\n\n| questions | n | arm | right | don't know | wrong |\n|---|---:|---|---:|---:|---:|")
    for t in ["answerable", "near miss", "off-topic", "wrong store"]:
        for name, d in (("0.12.0", a), ("closest", b)):
            v = [x for (k, _), x in d.items() if k == t]
            if v:
                r, dk, w = (sum(x[c] for x in v) for c in "RDW")
                print(f"| {t} | {len(v)} | {name} | {r:.1f} ({100 * r / len(v):.1f}%) | {dk:.1f} | {w:.1f} ({100 * w / len(v):.1f}%) |")
    g = sum(b[k]["R"] > a[k]["R"] for k in a if k[0] == "answerable")
    l = sum(b[k]["R"] < a[k]["R"] for k in a if k[0] == "answerable")
    p = sum(math.comb(g + l, j) for j in range(g, g + l + 1)) / 2 ** (g + l)
    print(f"\nanswerable questions with more right answers: {g}, with fewer: {l}; one-sided sign test p = {p:.2g}")


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("data")
    ap.add_argument("dump")
    ap.add_argument("--work", required=True)
    ap.add_argument("--sonnet", action="store_true")
    ap.add_argument("--half", choices=["even", "odd"])
    ap.add_argument("--max-usd", type=float, default=1.5)
    a = ap.parse_args()
    os.makedirs(a.work, exist_ok=True)
    claude = Claude(a.work, a.max_usd)
    data = json.load(open(a.data, encoding="utf-8"))
    text = {m["id"]: m["text"] for m in data["memories"]}
    rows = [json.loads(l) for l in open(a.dump, encoding="utf-8")]
    assert len(rows) == len(data["queries"])
    items, jobs = [], []
    for n, (q, r) in enumerate(zip(data["queries"], rows)):
        if a.half and n % 2 != (a.half == "odd"):
            continue
        assert q["q"] == r["q"]
        exp = [text[e] for e in q["expected"]]
        kind = "answerable" if exp else {"offtopic": "off-topic", "wrongstore": "wrong store"}.get(q["kind"], "near miss")
        old, new = r["default"]["reply"], r["tool"]
        plan = [("both", old, HAIKU, 1)] if old == new else [("0.12.0", old, HAIKU, 3), ("closest", new, HAIKU, 3)]
        if a.sonnet and old != new:
            plan += [("0.12.0", old, SONNET, 1), ("closest", new, SONNET, 1)]
        for arm, reply, model, reps in plan:
            for rep in range(reps):
                items.append({"n": n, "arm": arm, "type": kind, "q": q["q"], "exp": exp, "reply": reply,
                              "silent": old == "no memory", "model": model, "rep": rep})
                system = SYS % ("recall", "recall", DESC)
                jobs.append((model, system, PROMPT.format(q=q["q"], t="recall", r=reply), rep))
    print(f"{len(jobs)} readings")
    for i, t in zip(items, claude.many(jobs)):
        i["ans"] = t
    for i, l in zip(items, label(claude, items)):
        i["lab"] = l
    json.dump(items, open(os.path.join(a.work, "answers.json"), "w", encoding="utf-8"), indent=1)
    table(items, HAIKU)
    table(items, SONNET)
    new = {i["n"]: i["reply"] for i in items if i["arm"] == "closest"}
    if new:
        size = [len(r) / 4 for r in new.values()]
        print(f"\n{len(new)} replies changed: {sum(size) / len(size):.0f} tokens on average, {max(size):.0f} at most")
    print(f"unlabelled: {sum(i['lab'] not in 'RDW' for i in items)}; ${claude.spent():.2f} at list price; answers in {a.work}/answers.json")


if __name__ == "__main__":
    main()
