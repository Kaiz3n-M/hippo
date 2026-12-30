"""What each further question would have told, from ways.json and rows.json (see ways.py, count.py).   reach.py WORK

Needed: the points a session broke whose note it never saw. Told: the best notes it had not seen, over a line of the gate (none: the best whatever they
score). Own: of the bug's own conversation. Texts are counted with 60 characters of number and date each."""
import collections
import json
import sys

W = sys.argv[1]
S = json.load(open(W + "/ways.json"))
rows = collections.defaultdict(list)
for r in json.load(open(W + "/rows.json")):
    if r["why"] == "never shown":
        rows[(r["run"], r["task"], str(r["rep"]))].append(r)
for s in S:
    m = {int(k): v for k, v in s["map"].items()}
    s["need"] = [{m[i] for i in r["notes"]} for r in rows[(s["run"], s["task"], str(s["rep"]))]]


def tell(s, got, most, least):
    return [i for i, score, _ in sorted(got, key=lambda x: -x[1]) if score > least and i not in s["shown"]][:most]


def beside(s, got, most, least, apart=99):
    """Those of the conversation that two or more shown notes came from, the best first."""
    if len(set(s["own"]) & set(s["shown"])) < 2:
        return []
    near = [i for i in s["own"] if any(abs(i - j) <= apart for j in s["own"] if j in s["shown"])]
    return tell(s, [x for x in got if x[0] in near], most, least)


WAYS = {
    "module read": lambda s, k, t: tell(s, s["base"]["module"], k, t),
    "report and module": lambda s, k, t: tell(s, s["base"]["both"], k, t),
    "first failing test": lambda s, k, t: tell(s, s["error"], k, t),
    "second look, each change": lambda s, k, t: list(dict.fromkeys(i for e in s["each"] for i in tell(s, e, 1, t)))[:k],
    "at the finish, what was written": lambda s, k, t: tell(s, s["final"], k, t),
    "at the finish, same conversation": lambda s, k, t: beside(s, s["final"], k, t),
    "module read, same conversation": lambda s, k, t: beside(s, s["base"]["module"], k, t),
    "report and module, same conv.": lambda s, k, t: beside(s, s["base"]["both"], k, t),
    "the same, saved within 3 places": lambda s, k, t: beside(s, s["base"]["both"], k, t, 3),
    "all of the conversation": lambda s, k, t: [i for i in s["own"] if i not in s["shown"]][:k] if len(set(s["own"]) & set(s["shown"])) > 1 else [],
}
for who, sel in (("all 261", lambda s: True), ("parts-b, the build nearest to today's", lambda s: s["run"] == "parts-b")):
    x = [s for s in S if sel(s)]
    n = sum(len(s["need"]) for s in x)
    print(f"\n{who}: {len(x)} sessions, {n} needed points never shown, in {sum(bool(s['need']) for s in x)}")
    for name, f in WAYS.items():
        for k, t in ((3, -99), (3, -2), (3, 0), (5, -99), (99, -99)) if "all of" not in name else ((99, 0),):
            told = [f(s, k, t) for s in x]
            hit = sum(bool(p & set(g)) for s, g in zip(x, told) for p in s["need"])
            whole = sum(bool(s["need"]) and all(p & set(g) for p in s["need"]) for s, g in zip(x, told))
            own = sum(i in s["own"] for s, g in zip(x, told) for i in g)
            print(f"  {name:34} most {k:2} over {t:4}: needed {hit:3} of {n} ({hit / n:4.0%}), all of a session's {whole:3} | told in {sum(map(bool, told)):3} sessions, {sum(map(len, told)):4} notes, own {own / max(1, sum(map(len, told))):4.0%} | told in {sum(bool(g) and s['solved'] for s, g in zip(x, told)):3} of {sum(s['solved'] for s in x)} solved")
