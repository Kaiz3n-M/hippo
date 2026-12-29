"""What a program shows of the needed note: all of it, its rule in a part, or its name.   (cells.py makes the replies, SIZES.md has the result)

    whole.py SIZES.json SHORT.json W --tags OLD ... NEW [--ordinary] [--also DATA SHORT]
"""
import argparse
import json
import re
import sys

sys.dont_write_bytecode = True
import cells
from cells import Material, flat, spread

LEN = ((0, 400), (400, 700), (700, 1200), (1200, 10**9))


def main():
    p = argparse.ArgumentParser()
    p.add_argument("data"), p.add_argument("short"), p.add_argument("w")
    p.add_argument("--tags", nargs="+", required=True)
    p.add_argument("--also", nargs=2, default=())
    p.add_argument("--ordinary", action="store_true")
    a = p.parse_args()
    m = Material(a.data, a.short, a.also)
    m.ordinary = a.ordinary
    ids = json.load(open(f"{a.w}/both.db.json"))
    asks = {q["id"]: q for c in m.asks.values() for q in c}
    file = f"{a.w}/{'short-' if a.ordinary else ''}cells-%s.jsonl"
    got = {t: {(r["case"], r["size"], r["form"], r["id"]): r for r in map(json.loads, open(file % t))} for t in a.tags}
    need, rows = {}, []
    for k in got[a.tags[0]]:
        if any(k not in got[t] for t in a.tags):
            continue
        r = got[a.tags[0]][k]
        if k[:3] not in need:
            need[k[:3]] = m.cell(*k[:3])[1]
        n, q, out = need[k[:3]], asks[k[3]], {}
        for t in a.tags:
            s = got[t][k]["hook"]
            f = flat(s)
            row = {"speaks": bool(s), "chars": len(s)}
            if r["is"] == "stored":
                line = re.search(rf"(?ms)^#{ids[m.key(n)]} (.*?)(?=^#\d|^\(When|^</hippo)", s)
                row |= {"whole": flat(n["text"]) in f, "rule": flat(n["text"] if k[2].endswith("short") else q["later"] or q["rule"]) in f, "named": bool(line and line[1].lstrip().startswith("[a note of"))}
                row["any"] = row["whole"] or row["named"]
            out[t] = row
        rows.append({"case": k[0], "size": k[1], "form": k[2], "is": r["is"], "len": len(n["text"]) if n else 0, "by": out})
    show(a, rows)


def show(a, rows):
    stored = [r for r in rows if r["is"] == "stored"]
    pc = lambda R, t, w: f"{100 * sum(r['by'][t][w] for r in R) / max(1, len(R)):.1f}"
    print(f"{len(rows)} replies, {len(stored)} with an answer\n\n| | n | " + " | ".join(a.tags) + " |\n|---|---:|" + "---:|" * len(a.tags))
    line = lambda name, R, w: print(f"| {name} | {len(R)} | " + " | ".join(pc(R, t, w) for t in a.tags) + " |")
    line("needed note whole", stored, "whole"), line("whole or named", stored, "any"), line("its rule is in the text", stored, "rule")
    for name, f in (("short", lambda r: r["form"].endswith("short")), ("long", lambda r: r["form"].endswith("long"))):
        line(f"whole, needed note {name}", [r for r in stored if f(r)], "whole")
    for lo, hi in LEN:
        line(f"whole, {lo} to {hi - 1}", [r for r in stored if lo <= r["len"] < hi], "whole")
        line(f"named, {lo} to {hi - 1}", [r for r in stored if lo <= r["len"] < hi], "named")
    for z in cells.SIZES:
        line(f"whole, {z} notes", [r for r in stored if r["size"] == z], "whole")
    for k in ("foreign", "nothing"):
        line(f"speaks, {k}", [r for r in rows if r["is"] == k], "speaks")
    for name, R in (("with an answer", stored), ("all", rows)):
        on = {t: [r["by"][t]["chars"] for r in R if r["by"][t]["speaks"]] for t in a.tags}
        print(f"| characters, {name}, mean | {len(R)} | " + " | ".join(f"{sum(on[t]) / max(1, len(R)):.0f}" for t in a.tags) + " |")
        print(f"| ... when it speaks | {len(R)} | " + " | ".join(f"{sum(on[t]) / max(1, len(on[t])):.0f}" for t in a.tags) + " |")
    new = a.tags[-1]
    print("\ndifference of", new, "(95% range over the places)")
    for t in a.tags[:-1]:
        d = lambda R, w: spread(R, lambda r: r["by"][new][w] - r["by"][t][w])
        F, N = [r for r in rows if r["is"] == "foreign"], [r for r in rows if r["is"] == "nothing"]
        print(f"to {t}: whole {d(stored, 'whole')}, rule {d(stored, 'rule')}; speaks, other project {d(F, 'speaks') if F else '-'}, nothing stored {d(N, 'speaks') if N else '-'}")


if __name__ == "__main__":
    main()
