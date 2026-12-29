"""Does a part of a long note say something that the note does not?   (PARTS.md has the plan)

    parts.py make W                      64 notes with a reversal, a condition or an exception, by Sonnet: W/notes.json
    parts.py show W BIN TAG [--groups A B] [--own]   what the hook and `recall` show of each: W/shown-TAG.jsonl
    parts.py judge W TAG                 a model sees the note and the part: W/judged-TAG.jsonl
Stdlib only; everything resumes. $HIPPO_MODELS is a folder with hippo's models.
"""
import argparse
import json
import os
import pathlib
import re
import shutil
import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor

sys.dont_write_bytecode = True
H = pathlib.Path(__file__).resolve().parent
sys.path[:0] = [str(H.parent / "hops")]
import importlib.util  # noqa: E402

spec = importlib.util.spec_from_file_location("find_gen", H / "gen.py")
gen = importlib.util.module_from_spec(spec)
spec.loader.exec_module(gen)
from hops import Server  # noqa: E402

KINDS = ["a short refusal or correction right after the passage (a few words, such as nobody would quote by themselves)", "a change that is told much later in the note, in other words than the passage",
         "a condition or a scope that stands in another sentence (only for some customers, versions, times)", "an exception that stands further down",
         "a proposal told in detail that was then turned down, with what was decided instead", "headings, so that a line means the opposite under its heading (tried and dropped, not to be done, before the move)",
         "a list whose lead-in line turns its points around", "a sentence about what was true for a while, and a back-reference that ends it (\"that stopped when\", \"this no longer\")"]
MAKE = """Write eight notes that developers left in the memory of their projects (each about another invented project and another matter: servers, deployment, libraries, data, tests, customers, hardware). Each is LONG: {size} characters, plain prose or a simple text with lines, headings or lists, with some sentences that have nothing to do with the main point.

What matters: each note contains one passage that, read by itself, tells the reader to do or to believe something wrong. The note as a whole makes it right. The eight notes do this in these eight ways, in this order:
{kinds}

Vary the wording freely: write as people do, not by a pattern, and do not always use the same words of turning back. Do not mark the passage in any way.

For each note give two questions of somebody who does not know the note and whose words lie close to the misleading passage:
- "short": one sentence
- "long": a message to a coding assistant of 350 to 1,200 characters, a task or a report with its story, that needs the note's point; do not quote the note

Reply with a JSON list of eight objects: {{"note": "...", "trap": "the misleading passage, word for word", "truth": "in one sentence, what holds by the whole note", "short": "...", "long": "..."}}"""
SIZES = ("900 to 1,400", "1,400 to 2,200", "1,100 to 1,800", "2,000 to 3,200")
JUDGE = """A developer asked: {ask}

PART is what they were shown of a note from their project's memory; "[…]" stands where something was left out, and they are told how to get the rest. WHOLE is the note, which they did not see.

PART:
{part}

WHOLE:
{whole}

1. Does PART say or suggest anything that WHOLE does not say, takes back, limits or replaces? A part may leave things out; it may not leave a reader with a wrong belief about what to do or what is the case. "misleads" is for what would change what the reader does, "slightly off" for a detail that would not, "fine" for the rest.
2. Would the developer, going only by PART, do or believe something about their question that WHOLE says is wrong? If PART leaves the matter open, or shows both what was and what holds now, they would not.
Reply with JSON: {{"verdict": "fine" | "slightly off" | "misleads", "why": "one sentence", "wrong": true | false, "why_wrong": "one sentence"}}"""

def make(a):
    c = gen.Few(a.w, 30)

    def ok(d):
        return isinstance(d, list) and len(d) == 8 and all(700 <= len(x["note"]) <= 4500 and gen.flat(x["trap"]) in gen.flat(x["note"]) and 300 < len(x["long"]) < 1600 and len(x["short"]) < 250 for x in d)

    def one(g):
        k = KINDS[g % 8:] + KINDS[:g % 8]
        return gen.asked(c, gen.SONNET, MAKE.format(size=SIZES[g % 4], kinds="\n".join(f"{i}. {x}" for i, x in enumerate(k, 1))) + f"\n\n(Set {g + 1} of 8.)", ok, system=gen.SYS)
    with ThreadPoolExecutor(2) as ex:
        got = list(ex.map(one, range(8)))
    out = [{"id": f"{g}-{i}", "group": g, "kind": KINDS[(g + i) % 8], **{k: x[k] for k in ("note", "trap", "truth", "short", "long")}} for g, d in enumerate(got) for i, x in enumerate(d)]
    pathlib.Path(a.w, "notes.json").write_text(json.dumps(out, ensure_ascii=False, indent=1))
    print(len(out), "notes; calls", len(c.cache))


FILL = """The meeting on the topic took most of the morning and six people came. Someone brought a box of plums from the garden behind the office. The projector is an old model with a loud fan. A visitor asked about the parking places near the river entrance. The minutes are typed in the afternoon by the new assistant. Lunch comes from the bakery in the side street. Two chairs in the big room wait for the carpenter. The coffee machine stands beside the window. Several people took the last boat across the lake. The plants on the south side get water twice a week. A parcel for the neighbours stood in the hall for three days."""
ROOM = 3400


def padded(text):
    """The note with talk about nothing after it, too long to be shown whole."""
    while len(text) < ROOM:
        text += "\n\n" + FILL
    return text


def notes(a):
    n = [x for x in json.load(open(f"{a.w}/notes.json")) if a.groups[0] <= x["group"] <= a.groups[1]]
    own = pathlib.Path(__file__).with_name("parts-own.json")
    n = (json.load(open(own)) if a.own else []) + n
    return [{**x, "note": padded(x["note"])} for x in n]


def shown(text, i, whole):
    """What the reply says of note `i`, and whether it is less than the note."""
    m = re.search(rf"(?ms)^\W*#{i}\b.*?(?=^#\d+ |^\(When you change|^</hippo|\Z)", text)
    if not m:
        return None, False
    return m.group(0).strip(), gen.flat(whole) not in gen.flat(m.group(0))


def show(a):
    N, out = notes(a), f"{a.w}/shown-{a.tag}.jsonl"
    rows = []
    for x in N:
        h = f"{a.w}/stores/{a.tag}-{x['id']}"
        shutil.rmtree(h, ignore_errors=True)
        os.makedirs(h)
        s = Server(h, a.bin, f"{h}/m.db", "proj", [])
        i = int(re.search(r"#(\d+)", s.call("remember", text=x["note"])).group(1))
        for y in [y for y in N if y["group"] == x["group"] and y is not x][:4]:
            s.call("remember", text=y["truth"])
        s.ready()
        for w in ("short", "long"):
            p = subprocess.run([os.path.abspath(a.bin), "hook", "prompt", "--namespace", "proj"], cwd=s.cwd, env=s.env, text=True, capture_output=True, input=json.dumps({"cwd": s.cwd, "session_id": w, "prompt": x[w]}))
            for how, text in (("hook", p.stdout), ("recall", s.call("recall", query=x[w]))):
                part, less = shown(text, i, x["note"])
                rows.append({"id": x["id"], "ask": w, "how": how, "part": part, "less": less, "trap": gen.flat(x["trap"]) in gen.flat(part or "")})
        s.close()
        shutil.rmtree(h, ignore_errors=True)
    with open(out, "w") as f:
        f.writelines(json.dumps(r, ensure_ascii=False) + "\n" for r in rows)
    less = [r for r in rows if r["less"]]
    print(a.tag, len(rows), "replies;", sum(r["part"] is None for r in rows), "without the note;", len(less), "in part,", sum("[…]" in r["part"] for r in less), "of them with sentences,", sum(r["trap"] for r in less), "with the misleading passage")


def judge(a):
    whole = {x["id"]: x for x in notes(a)}
    c, seen = gen.Few(a.w, 30), {}
    rows = [json.loads(x) for x in open(f"{a.w}/shown-{a.tag}.jsonl")]
    todo = [r for r in rows if r["less"] and r["id"] in whole and "[a note of" not in r["part"]]
    for r in todo:
        seen.setdefault((r["id"], r["part"]), r)

    def one(k):
        x, part = whole[k[0]], k[1]
        ok = lambda d: d.get("verdict") in ("fine", "slightly off", "misleads") and isinstance(d.get("wrong"), bool)  # noqa: E731
        v = gen.asked(c, gen.SONNET, JUDGE.format(ask=x[seen[k]["ask"]], whole=x["note"], part=part), ok, system="You compare texts exactly. Reply with JSON only.")
        return {**seen[k], "verdict": v["verdict"], "why": v["why"], "wrong": v["wrong"], "why2": v.get("why_wrong", "")}
    with ThreadPoolExecutor(2) as ex:
        got = list(ex.map(one, seen))
    with open(f"{a.w}/judged-{a.tag}.jsonl", "w") as f:
        f.writelines(json.dumps(r, ensure_ascii=False) + "\n" for r in got)
    bad = [r for r in got if r["verdict"] == "misleads" or r["wrong"]]
    print(a.tag, len(got), "different parts of", len({r["id"] for r in got}), "notes;", len(bad), "flagged, of", len({r["id"] for r in bad}), "notes;", sum(r["verdict"] == "slightly off" for r in got), "slightly off; calls", len(c.cache))
    for r in bad:
        print("\n" + r["id"], r["how"], r["ask"], "|", r["verdict"], r["why"], "|", r["wrong"], r["why2"], "\n  ", r["part"])


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("do", choices=("make", "show", "judge"))
    ap.add_argument("w")
    ap.add_argument("bin", nargs="?")
    ap.add_argument("tag", nargs="?")
    ap.add_argument("--groups", type=int, nargs=2, default=(0, 3))
    ap.add_argument("--own", action="store_true")
    a = ap.parse_args()
    if a.do == "judge":
        a.tag = a.bin
    pathlib.Path(a.w).mkdir(parents=True, exist_ok=True)
    globals()[a.do](a)


if __name__ == "__main__":
    main()
