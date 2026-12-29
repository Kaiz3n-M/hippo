"""The same places as short notes, as an agent saves them: gen.py's questions stay as they are.   pair.py DATA.json WORK [--max-usd N]

One call for each group of three places. The model sees the sources and is told of no tool and of no question. Writes WORK/short.json: for each note of DATA
one of 80 to 280 characters. Everything resumes from WORK/calls.jsonl.
"""
import argparse
import collections
import json
import pathlib
import random
import sys
from concurrent.futures import ThreadPoolExecutor

sys.dont_write_bytecode = True
sys.path[:0] = [str(pathlib.Path(__file__).resolve().parent)]
import gen  # noqa: E402

TELL = """Below are messages from the history of a code base: for each of three places the source in which something was decided, and other messages.
Write for each numbered item the note that a coding assistant would save for later sessions: what is worth knowing from this message, for somebody who has never seen it.
- one or two sentences, {a} to {b} characters, plain, no heading, no list
- items marked DECIDED: the note has to hold the rule that was decided there completely, so that somebody could act by it. {how}
- the other items: whatever fact, finding or state the message holds. Do not mention the decided rule there
- vary the wording and what a note begins with; do not add anything that is not in the message

{items}

Reply with a JSON object: the number of the item as a string, and the note."""
HOW = ("Name the file or the function in it.", "Say in it what goes wrong otherwise.", "Give the rule and its reason; leave file names out.", "Give the rule alone, in plain words.")


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("data")
    ap.add_argument("work")
    ap.add_argument("--max-usd", type=float, default=30)
    a = ap.parse_args()
    pathlib.Path(a.work).mkdir(parents=True, exist_ok=True)
    d = json.load(open(a.data, encoding="utf-8"))
    c = gen.Few(a.work, a.max_usd)
    groups = collections.defaultdict(list)
    for n in d["notes"]:
        groups[n["case"].rsplit("-", 1)[0]].append(n)
    rules = {q["case"]: q for q in d["asks"]}

    def one(g):
        # Of a chat only the message with the rule; the others lead to it.
        notes = sorted((n for n in groups[g] if n["rule"] or n.get("later") or "-n" in n["id"][len(g):]), key=lambda n: n["id"])
        r = random.Random("short " + g)
        lo, hi = r.choice(((80, 160), (120, 220), (160, 280)))
        items = []
        for i, n in enumerate(notes, 1):
            q = rules[n["case"]]
            must = q["rule"] if n["rule"] else q["later"] if n.get("later") else None
            items.append(f"{i}. " + (f"DECIDED (the rule: {must})\n" if must else "\n") + n["text"])
        p = TELL.format(a=lo, b=hi, how=r.choice(HOW), items="\n\n".join(items))
        ok = lambda x: isinstance(x, dict) and all(isinstance(x.get(str(i)), str) and 50 <= len(x[str(i)]) <= 300 for i in range(1, len(notes) + 1))  # noqa: E731
        try:
            x = gen.asked(c, gen.SONNET, p, ok, system=gen.SYS)
        except RuntimeError:
            return None
        return [{**{k: n[k] for k in ("id", "case", "world", "date", "stored", "rule")}, "later": bool(n.get("later")), "text": x[str(i)].strip()} for i, n in enumerate(notes, 1)]
    with ThreadPoolExecutor(2) as ex:
        got = list(ex.map(one, sorted(groups)))
    out = [n for g in got if g for n in g]
    (pathlib.Path(a.work) / "short.json").write_text(json.dumps(out, ensure_ascii=False, indent=0))
    print(len(out), "short notes;", sum(g is None for g in got), "groups lost; calls", len(c.cache), "usd", round(c.spent(), 2))


if __name__ == "__main__":
    main()
