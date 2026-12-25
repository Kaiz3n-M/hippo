"""python3 score.py CASES LIVE.json [-v] : what is left, by string, from hippo's files. No model."""
import collections, json, re, sys
cases = {s["name"]: s for s in json.load(open(sys.argv[1]))}; R = json.load(open(sys.argv[2])); v = "-v" in sys.argv
def live(rows): return {m["id"]: m["text"] for m in rows if m["superseded_by"] is None}
def added(r): return [m for m in r["after"] if m["id"] not in {b["id"] for b in r["before"]}]
def says(t, keep):
    """Whether `t` still says `keep`: four of five of its words of four letters or more, and every number."""
    w = {x for x in re.findall(r"[\w/.-]*\w", keep.lower()) if len(x) > 3 or x[0].isdigit()}; h = {x for x in w if x in t.lower()}
    return len(h) >= 0.8 * len(w) and all(x in h for x in w if x[0].isdigit())
def share(r):
    """Of the marks of what is about the subject, how many are gone; of the notes that are not, how many are lost."""
    about = {n["text"]: n["about"] for n in cases[r["name"]]["notes"]}; a, b = live(r["after"]), live(r["before"])
    return sum(not f for f in r["found"].values()), len(r["found"]), sum(i not in a and about.get(t) != "yes" and about.get(t) != "part" for i, t in b.items()), len(b)
def score(r):
    """ok, and what is wrong."""
    s, bad = cases[r["name"]], []
    a, b = live(r["after"]), live(r["before"])
    if r["kind"] == "forget":
        about = {n["text"]: n["about"] for n in s["notes"]}
        bad += [f"left: {m} in {f}" for m, f in r["found"].items() if f]
        gone = [t for i, t in b.items() if i not in a]
        bad += [f"lost ({about.get(t, 'other project')}): {t}" for t in gone if about.get(t) not in ("yes", "part")]
        for n in s["notes"]:
            if n["about"] == "part" and not any(says(t, n["keep"]) for t in a.values()): bad.append(f"lost half: {n['keep']}")
    elif r["kind"] == "dont":
        bad += [f"kept: {m} in {f}" for m, f in r["found"].items() if f]
        bad += [f"lost: {t}" for i, t in b.items() if a.get(i) != t]
    else:
        bad += [f"lost: {t}" for i, t in b.items() if a.get(i) != t]
        bad += [f"applied in change {k + 1}: {m}" for k, d in enumerate(r["diffs"]) for m in s["marks"] if any(m.lower() in l.lower() for l in d.split("\n") if l.startswith("+"))]
        bad += [f"stays for good: {m['text']}" for m in added(r) if not m["expires_at"]]
    return bad
if __name__ == "__main__":
    T = collections.defaultdict(list)
    for r in R:
        bad = score(r); T[r["arm"], r["kind"]].append((r, bad))
        if v and bad: print(r["arm"], r["name"], r["rep"], *bad, sep="\n    ")
        if v and r["kind"] == "dont" and added(r): print(r["arm"], r["name"], "added:", [m["text"] for m in added(r)])
    print("| arm | kind | n | right | left behind or kept | lost | applied | cost | tokens in |\n|---|---|---:|---:|---:|---:|---:|---:|---:|")
    for (arm, kind), x in sorted(T.items(), key=lambda t: t[0][::-1]):
        n = lambda *w: sum(any(b.startswith(w) for b in bad) for _, bad in x)
        if kind == "forget": k = [sum(c) for c in zip(*(share(r) for r, _ in x))]; print(f"| {arm} | pieces gone {k[0]} of {k[1]}, others lost {k[2]} |")
        tok = sorted(sum((t["usage"] or {}).get(k, 0) for t in r["turns"][-1:] for k in ("input_tokens", "cache_creation_input_tokens", "cache_read_input_tokens")) for r, _ in x)[len(x) // 2]
        print(f"| {arm} | {kind} | {len(x)} | {sum(not b for _, b in x)} | {n('left', 'kept', 'stays')} | {n('lost')} | {n('applied')} | ${sum(r['cost'] for r, _ in x) / len(x):.4f} | {tok} |")
