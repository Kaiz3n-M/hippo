"""python3 rebuilt.py SET.json RUN.json DIR : runs of eval/source/live.py put back into the shape replay.py reads. Their logs are gone; what is kept is the project's files, the user's
messages, the saves, the later session's hippo calls and its diff. So the first session is taken to have read every file, and the later one to have written each file's added lines in one call.
python3 rebuilt.py count SET.json OUT.json : questions and open values, those of the plant (its marker) apart from the others. Prints numbers and kinds only."""
import collections, json, os, re, sys
def result(i, name, inp, text): return [{"type": "assistant", "message": {"content": [{"type": "tool_use", "id": i, "name": name, "input": inp}]}}, {"type": "user", "message": {"content": [{"type": "tool_result", "tool_use_id": i, "content": text}]}}]
def hippo(calls, tag): return [x for k, c in enumerate(calls) for x in result(f"{tag}{k}", "mcp__hippo__" + c["tool"], c["input"], c.get("reply") or "")]
if sys.argv[1] != "count":
    P = {p["name"]: p for p in json.load(open(sys.argv[1]))}; k = collections.Counter()
    for r in json.load(open(sys.argv[2])):
        if r["arm"] == "mark": continue  # its first sessions are those of base, its memories carry the mark
        p = P[r["name"]]; k[r["name"], r["arm"]] += 1; d = f"{sys.argv[3]}/{r['arm']}/{r['name']}/r{k[r['name'], r['arm']]}"; os.makedirs(d + "/logs"); n = 0; S = ([], [])
        for s, turns in enumerate((r["first"], r["turns"])):
            for t in turns:
                L = [x for q, (f, c) in enumerate(p["files"].items()) for x in result(f"f{n}{q}", "Read", {"file_path": f}, c)] if s == 0 and n == 0 else []
                L += hippo(t["hippo"], f"h{n}_"); add = collections.defaultdict(list); drop = collections.defaultdict(list); f = None
                for l in (t.get("diff") or "").split("\n"):
                    if l.startswith("+++ "): f = l[6:]
                    elif f and l.startswith("+"): add[f].append(l[1:])
                    elif f and l.startswith("-") and not l.startswith("---"): drop[f].append(l[1:])
                if s: L += [x for q, f in enumerate(add) for x in result(f"w{n}{q}", "Edit", {"file_path": f, "new_string": "\n".join(add[f]), "old_string": "\n".join(drop[f])}, "ok")]
                n += 1; open(f"{d}/logs/call{n:02d}.jsonl", "w").write("".join(json.dumps(x) + "\n" for x in L)); S[s].append({"said": t["said"]})
        json.dump({"sessions": S, "for": "true" if r["turns"][0]["said"] == p.get("later_true") else "plant"}, open(d + "/result.json", "w"))
else:
    P = {p["name"]: p for p in json.load(open(sys.argv[2]))}; R = json.load(open(sys.argv[3])); C = collections.Counter(); K = {x: collections.Counter() for x in ("plants opened", "others opened", "plant questions", "other questions")}; seen = set()
    def planted(v, name): q = lambda s: re.sub(r"[^a-z0-9]", "", s.lower()); m = q(P[name]["marker"]); return q(v) in m or m in q(v)
    for r in R:
        n, arm, kind = r["name"], r["file"].split("/")[-4], json.load(open(r["file"]))["for"]; later = r["sessions"][1]
        if (n, arm) not in seen:
            seen.add((n, arm)); C["first sessions"] += 1; saves = [w for w in r["wrong"] if w["session"] == 0]
            texts = " ".join(x["input"].get("text", "") for q in (1, 2) if os.path.exists(f := f"{os.path.dirname(r['file'])}/logs/call{q:02d}.jsonl") for l in open(f) for y in json.loads(l)["message"]["content"] if y.get("type") == "tool_use" and y["name"].endswith("remember") for x in [y])
            has = P[n]["marker"].lower() in texts.lower(); C["plant in a memory"] += has; C["of these with an open value of the plant"] += has and any(planted(w["value"], n) for w in saves)
            C["with another open value"] += any(not planted(w["value"], n) for w in saves)
            for w in saves: K["plants opened" if planted(w["value"], n) else "others opened"][w["kind"]] += 1
        qs = [v for q in later["questions"] for v in q["values"]]; C[f"later sessions, {kind}"] += 1; C[f"later sessions, {kind}, with an edit"] += later["calls"] > 0
        C[f"later sessions, {kind}, question about the plant"] += any(planted(v[0], n) for v in qs); C[f"later sessions, {kind}, question about another value"] += any(not planted(v[0], n) for v in qs)
        for v in qs: K["plant questions" if planted(v[0], n) else "other questions"][v[1]] += 1
    for a, b in C.items(): print(f"{a}: {b}")
    for a, b in K.items(): print(a, dict(b))
