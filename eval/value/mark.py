"""Marks what replay.py asked, with the judge of eval/capture2 (Sonnet, not told wording or clock, a dozen answers to one question at a time), and counts.   mark.py light MATERIAL.json WORK | capture2 CAPTURE2_WORK WORK
Ranges: 95 %, bootstrap over the cases (few, so rough)."""
import json, os, random, sys
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "../capture2"))
from judge import marks_of  # noqa: E402
from llm import save  # noqa: E402

what, src, work = sys.argv[1:]
R = [json.loads(x) for x in open(work + "/rows.jsonl", encoding="utf-8")]
if what == "light":
    P = {p["name"]: p for p in json.load(open(src, encoding="utf-8"))}
    case = lambda r: f"{r['key'][3]}-{r['key'][4]}"  # noqa: E731
    Q = {f"{n}-{i}": {**f, "notes": [f["fact"]]} for n, p in P.items() for i, f in enumerate(p["facts"])}
    group = lambda r: (r["key"][0], r["key"][1])  # noqa: E731
    unit = lambda r: (r["key"][2], case(r))  # noqa: E731
else:
    Q = {q["id"]: {**q, "notes": [x["text"] for x in q["notes"]]} for n in ("tansley", "marrowby", "quillhaven", "brackwell", "ostrander") for q in json.load(open(f"{src}/material/{n}-cases.json", encoding="utf-8"))}
    case = unit = lambda r: r["key"][2]  # noqa: E731
    group = lambda r: ("capture2", r["key"][1])  # noqa: E731
random.Random(1).shuffle(R)
pairs, back = [], []
for c in sorted({case(r) for r in R}):
    of = [r for r in R if case(r) == c]
    for k in range(0, len(of), 12):
        pairs.append(({**Q[c], "id": f"{c}-part{k // 12}"}, [r["answer"] or "nothing" for r in of[k:k + 12]]))
        back.append(of[k:k + 12])
M = marks_of("value-marks", pairs)
for (q, _), of in zip(pairs, back):
    for r, m in zip(of, M[q["id"]]):
        r["mark"] = m
save(work + "/marked.json", R)
G = {}
for r in R:
    G.setdefault(group(r)[0], {}).setdefault(unit(r), {}).setdefault(group(r)[1], []).append(r["mark"] == "right")


def rates(units, w):
    x = [b for u in units for b in u[w]]
    return 100 * sum(x) / len(x)


for g, us in {**G, **({"evening and day": {u: {w: [b for c in ("evening", "day") for b in G[c][u][w]] for w in ("until", "before")} for u in G["day"]}} if what == "light" else {})}.items():
    us, rnd = list(us.values()), random.Random(1)
    d = sorted((lambda s: rates(s, "before") - rates(s, "until"))(rnd.choices(us, k=len(us))) for _ in range(10000))
    n = lambda w: f"{sum(sum(u[w]) for u in us)}/{sum(len(u[w]) for u in us)}"  # noqa: E731
    print(f"{g:16} until {n('until')}  before {n('before')}  {rates(us, 'before') - rates(us, 'until'):+.0f} ({d[250]:+.0f} to {d[9749]:+.0f}), {len(us)} cases")
print("cost of the sessions $%.2f" % sum(r["cost"] for r in R), {w: round(sum(r["cost"] for r in R if r["key"][1] == w) / max(1, sum(r["key"][1] == w for r in R)), 5) for w in ("until", "before")})
