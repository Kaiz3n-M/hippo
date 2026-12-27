"""eval/save, the closed test: hippo's saving in arms, with the tools of eval/compare/stage1 (CODE).

    run_arms.py save ARM PROJECT PART | ask PART PROJECT... | judge PART PROJECT... | score PART PROJECT...

Arms (env ARMS picks; mem0-haiku needs the set-up of stage 1): old = 0.18.1; text = new program, no look back; pass = new program with the instructions of 0.18.1; both = new program.
In part B the Stop hook runs after every exchange; when it asks for something, the model is called once more with the session since its start."""
import json
import os
import random
import subprocess
import sys
import time

sys.path.insert(0, os.environ["CODE"])
import common  # noqa: E402
common.each.__defaults__ = (4,)  # calls at a time
import run as R  # noqa: E402  (stage 1's)
import tools as T  # noqa: E402
from common import add_line, ask, path, read  # noqa: E402

NEW = os.environ.get("NEW_BIN", "")
OLD = os.path.join(T.S1, "bin", "hippo-v0.18.1-aarch64-apple-darwin", "hippo")
ARMS = {"hippo-old": (OLD, OLD, {}), "hippo-text": (NEW, NEW, {"HIPPO_NO_LOOK_BACK": "1"}), "hippo-pass": (NEW, OLD, {}), "hippo-both": (NEW, NEW, {})}
ARMS.update({k: (v, v, {}) for k, v in (x.split("=") for x in os.environ.get("MORE_ARMS", "").split())})  # NAME=BINARY, a later build


DAY = {"now": ""}


def in_time(x):
    """The `claude` program tells the model the real date, and the model writes it into notes now and then in spite of being told the test's. There the test's day is put, for every tool alike."""
    if isinstance(x, str) and DAY["now"]:
        for k in (-1, 0, 1):
            t = time.localtime(time.time() + 86400 * k)
            x = x.replace(time.strftime("%Y-%m-%d", t), DAY["now"]).replace(time.strftime("%d %B %Y", t), DAY["now"])
        return x
    if isinstance(x, dict):
        return {k: in_time(v) for k, v in x.items()}
    return [in_time(v) for v in x] if isinstance(x, list) else x


def saving(*a):
    return in_time(ask(*a))


class Mem0(T.Mem0):
    def __init__(self, *a, **k):
        super().__init__(*a, **k)
        f = self.m.llm.generate_response
        self.m.llm.generate_response = lambda *a, **k: in_time(f(*a, **k))

    def day(self, date, minute=0):
        DAY["now"] = date
        super().day(date, minute)


R.Mem0 = Mem0


class Hippo(T.Hippo):
    def __init__(self, where, project, arm):
        self.bin, _, self.more = ARMS[arm.split("@")[0]]
        T.HIPPO = self.bin
        super().__init__(where, project)
        self.env.update(self.more)

    def _hook(self, name, d):
        return subprocess.run([self.bin, "hook", name], input=json.dumps(d), capture_output=True, text=True, env=self.env, cwd=self.cwd, check=True).stdout

    def hook(self, prompt, session):
        return self._hook("prompt", {"session_id": session, "cwd": self.cwd, "hook_event_name": "UserPromptSubmit", "prompt": prompt})

    def stop(self, session):
        r = self._hook("stop", {"session_id": session, "cwd": self.cwd, "hook_event_name": "Stop"})
        return json.loads(r or "{}").get("reason")


def doc_of(arm):
    """The saving instructions the arm's agent reads."""
    import tempfile
    d = tempfile.mkdtemp(dir=os.path.dirname(path("tmp", "x")))
    T.HIPPO = ARMS[arm.split("@")[0]][1]
    h = T.Hippo(d, "x")
    try:
        return T.hippo_doc(h)["remember"]
    finally:
        h.close()


def look_back(t, doc, model, p, said, reason, seen):
    system = (f"You are one step of a program that gives a coding assistant a memory for later sessions. The program shows you the assistant's session with a developer so far and the documentation of the memory. "
              f"Your step: write the arguments of the `remember` calls that the assistant should make now, as the last message asks: none, one or several. You only write the arguments; the program runs the calls afterwards. "
              f"In this program today is {p['date']}; ignore any other date.\n\nDocumentation of the memory:\n{doc}")
    text = "The session so far:\n" + "\n".join(seen) + (f"\n\nYour calls in this session, and the replies:\n{said}" if said else "") + f"\n\nLast message, from the memory's hook:\n{reason}"
    out = []
    for c in saving("look-back", model, system, text, R.CALLS)["calls"]:
        c = {k: v for k, v in c.items() if v not in ("", None, [], 0)}
        out.append(f"remember({json.dumps(c, ensure_ascii=False)})\n-> {t.call('remember', **c)}")
    return out


def save(arm, proj, part):
    if arm.startswith("mem0"):
        return R.save(arm, proj, part)
    data = read(path("material", f"{proj}-{part}.json"))
    w = T.where(arm, proj, part)
    log = os.path.join(w, "saves.jsonl")
    rows = read(log)
    t, doc = Hippo(w, proj, arm), doc_of(arm)
    last = "\n".join(x for x in (rows or [{"made": []}])[-1]["made"] if x.startswith("remember("))
    all_, session, seen = [], None, []
    for n, p in enumerate(R.pieces(data["items"], part)):
        if p.get("session") != session:
            session, all_, seen = p.get("session"), [], []
        seen += [f"{m['role']}: {m['content']}" for m in p.get("messages", [])]
        if n < len(rows):
            all_ += [x for x in rows[n]["made"] + rows[n].get("pass", []) if x.startswith("remember(")]
            continue
        t.day(p["date"], n % 600)
        DAY["now"] = p["date"]
        t0, row = time.time(), {"n": n}
        row["made"], last = R.agent(t, doc, "haiku", p, part, last)
        all_ += [x for x in row["made"] if x.startswith("remember(")]
        if part == "b" and (reason := t.stop(f"s{session}")):
            row["asked"] = reason
            row["pass"] = look_back(t, doc, "haiku", p, "\n".join(all_), reason, seen)
            all_ += row["pass"]
            last = ""
        row["s"] = round(time.time() - t0, 3)
        add_line(log, row)
    t.close()
    made = [x for r in read(log) for x in r["made"] + r.get("pass", []) if x.startswith("remember(")]
    print(arm, proj, part, "pieces", len(read(log)), "passes", sum("asked" in r for r in read(log)), "saves", len(made), "of them in passes", sum(len(r.get("pass", [])) for r in read(log)),
          "'similar'", sum("similar #" in x for x in made), "kept beside", sum("\n(kept #" in x for x in made), "replaced", sum("replaced " in x for x in made), flush=True)


def judge(part, projects):
    """As in stage 1, but an arm that came later is marked too, by itself. Arms that are there together are marked together, in a mixed order."""
    out = path("results", f"marks-{part}.jsonl")
    done = {(r["id"], r["reading"], r["arm"], r["equal"]) for r in read(out)}
    by = {}
    for r in read(path("results", f"answers-{part}.jsonl")):
        by.setdefault(r["id"], []).append(r)
    jobs = []
    for q in (q for proj in projects for q in read(path("material", f"{proj}-{part}.json"))["questions"]):
        for k in (1, 2) if random.Random(q["id"]).random() < 1 / 3 else (1,):
            rows = [r for r in by.get(q["id"], []) if (q["id"], k, r["arm"], r["equal"]) not in done]
            if rows:
                jobs.append((q, k, rows))

    def one(job):
        q, k, rows = job
        for r, m in zip(rows, R.judge_one("judge", q, [r["answer"] for r in rows], seed=k)):
            add_line(out, {"id": q["id"], "reading": k, "arm": r["arm"], "equal": r["equal"], "mark": m})
    common.each(one, jobs)
    print(part, "judged", len(jobs), flush=True)


def score(part, projects):
    keep = {q["id"]: q["kind"] for p in projects for q in read(path("material", f"{p}-{part}.json"))["questions"]}
    m = {}
    for r in read(path("results", f"marks-{part}.jsonl")):
        if r["id"] in keep and r["reading"] == 1:
            m.setdefault((r["arm"], r["equal"]), {})[r["id"]] = r["mark"]
    kinds = ["single", "changed", "linked", "near", "wish"]
    for a, x in sorted(m.items()):
        y = [i for i in keep if keep[i] != "none" and i in x]
        pc = lambda ids, w: 100 * sum(x[i] == w for i in ids) / max(1, len(ids))  # noqa: E731
        print(f"{a[0]:16}{a[1]} right {pc(y, 'right'):5.1f} wrong {pc(y, 'wrong'):5.1f} not stored {pc(y, 'not stored'):5.1f} | none: right {pc([i for i in keep if keep[i] == 'none' and i in x], 'right'):5.1f} | "
              + " ".join(f"{k} {pc([i for i in y if keep[i] == k], 'right'):.0f}" for k in kinds), f"({len(y)})")


if __name__ == "__main__":
    what, rest = sys.argv[1], sys.argv[2:]
    picked = os.environ.get("ARMS", ",".join(ARMS)).split(",")
    R.ARMS = {k: [(a, int(e)) for a in picked for e in os.environ.get("EQUAL", "0")] for k in "ab"}
    R.Hippo = lambda w, proj: Hippo(w, proj, os.path.basename(w).rsplit(f"-{proj}-", 1)[0])
    if what == "save":
        R.ask = saving
        save(*rest)
    elif what == "ask":
        if not any(a.startswith("mem0") for a in picked):  # its first searches are not needed then
            f = path("results", f"first-{rest[0]}.jsonl")
            have = {(r["id"], r["tool"]) for r in read(f)}
            for proj in rest[1:]:
                for q in read(path("material", f"{proj}-{rest[0]}.json"))["questions"]:
                    if (q["id"], "mem0") not in have:
                        add_line(f, {"id": q["id"], "tool": "mem0", "a": {"query": ""}})
        R.answer_all(rest[0], rest[1:])
    elif what == "judge":
        judge(rest[0], rest[1:])
    else:
        score(rest[0], rest[1:])
