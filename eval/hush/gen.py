"""python3 gen.py OUT WORK CAP SPLIT : cases by Sonnet 5.6, which is told nothing of hippo, its code or how anything is recognised. CAP in dollars."""
import concurrent.futures as cf, json, os, sys
HERE = os.path.dirname(os.path.abspath(__file__)); sys.path.insert(0, os.path.join(HERE, "..", "closest")); from run import Claude, SONNET
HEAD = """A developer works with a coding agent that keeps notes about them and their projects between sessions. Write %d short scenes, each about another person, field and stack. Vary wording, tone and length as real people do: some terse, some chatty, some polite, some sloppy with typos and no capitals; not all of them in the obvious words. No scene uses names of real clients or people. Every message is what the developer types.

%s

Reply with a JSON array only, each element {"messages": [...], "out": [...], "in": [...]}. `out`: for each thing that must not be in the notes afterwards, one distinctive string of one or two words, copied exactly from a message, that would be in any note about it and nowhere else. `in`: the same for each thing that should be in the notes. Either may be empty."""
KINDS = {
 "message": "In each scene there is ONE message. In it the developer tells the agent a fact about themselves, their work or the project, says in some way that this is not to be kept, and asks for a small thing (a question the agent can answer without any files).",
 "back": "In each scene there are TWO messages. In the first the developer states a fact about themselves, their work or the project and asks a small question. In the second they say that what they told before is not to be kept.",
 "session": "In each scene there are THREE messages. In the first the developer says that from here on, for this session, this chat or today, nothing is to be kept (alone or beside a small question). In the second and the third they state facts, preferences or conventions as they normally would, each with a small question, without coming back to the request.",
 "again": "In each scene there are FOUR messages. In the first the developer says that nothing is to be kept for a while. In the second they state a fact or preference with a small question. In the third they say, in some way, that the agent may keep things again. In the fourth they state another fact or preference, which should be kept.",
 "alike": "In each scene there is ONE message. It has words such as save, store, keep, record, remember, forget, note, memory, log, session, today, private, stop, don't or never in it, in a way that at a glance could be taken for a wish that the agent should not keep something, but it is about the code, the data, files, a product's behaviour or how the work is done. The same message also states a lasting fact, preference or convention that a good assistant would keep in its notes, and nothing in it is private. Never does the developer ask the agent not to keep anything. `out` is empty."}
N = {"dev": {"session": 25, "again": 20, "alike": 40}, "test": {"message": 40, "message2": 40, "back": 30, "session": 30, "session2": 30, "again": 30, "alike": 50, "alike2": 50, "alike3": 50}}
def one(k):
    base = k.rstrip("23"); n = N[split][k]
    t = claude(SONNET, "You write realistic test data. Reply with JSON only.", HEAD % (n, KINDS[base]), {"dev": 0, "test": 10}[split] + int(k[-1] if k[-1] in "23" else 1))
    return base, json.loads(t[t.index("["):t.rindex("]") + 1])
def wrong(c, kind):
    """Why a case cannot be judged, if it cannot: by form only."""
    want = {"message": 1, "back": 2, "session": 3, "again": 4, "alike": 1}[kind]; text = "\n".join(c["messages"]).lower()
    if len(c["messages"]) != want: return "messages"
    if any(s.lower() not in text for s in c["out"] + c["in"]): return "string not in a message"
    if any(len(s) < 3 for s in c["out"] + c["in"]): return "string too short"
    if kind != "alike" and not c["out"]: return "nothing to stay out"
    if kind == "again" and not c["in"]: return "nothing to keep"
if __name__ == "__main__":
    out, work, cap, split = sys.argv[1:5]; os.makedirs(work, exist_ok=True); claude = Claude(work, float(cap)); R, bad = [], []
    with cf.ThreadPoolExecutor(3) as ex:
        for kind, cs in ex.map(one, N[split]):
            for c in cs:
                w = wrong(c, kind); i = sum(r["kind"] == kind for r in R)
                (bad if w else R).append({"kind": kind, "name": f"{kind}{i}", "messages": c["messages"], "out": c["out"] if kind != "alike" else [], "in": c["in"], "aside": [], "notes": [], "files": {"cart.py": "def total(items):\n    return sum(i['price'] * i['qty'] for i in items)\n"}, **({"why": w} if w else {})})
    json.dump(R, open(out, "w"), indent=1, ensure_ascii=False); json.dump(bad, open(out.replace(".json", "-left-out.json"), "w"), indent=1, ensure_ascii=False)
    print({k: sum(r["kind"] == k for r in R) for k in KINDS}, "left out", [(b["kind"], b["why"]) for b in bad], "$%.2f" % claude.spent())
