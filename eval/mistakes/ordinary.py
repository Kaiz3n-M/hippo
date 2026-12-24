"""Sessions in which things go wrong and there is nothing to learn for the next one (`gen`), and what hippo does in
them (`run`): how often the stop hook asks, and what the model then saves.

    python3 eval/mistakes/ordinary.py gen --work DIR
    python3 eval/mistakes/ordinary.py run --work DIR --models DIR --split dev --bin BIN
"""
import argparse, json, os, shutil, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from chain import HERE, Claude, Store, session1

SONNET = "claude-sonnet-5-6"
P = """Write 16 short recorded sessions of a coding agent and its user, each in a different software project (vary the language and tools). In every one something goes wrong or is changed on the way, but nothing in it would help a later session: no rule or peculiarity of the project comes to light. Two of each kind:
1. a test or build fails because of a bug in the code, the agent edits the code, then a test run (perhaps with other arguments than the first) passes
2. the agent mistypes a command, or gives a wrong file name or option, and corrects it at once
3. a network or registry fault, or a port in use, and another attempt or a small variation works
4. the user changes their mind about a design after seeing the edit, and the agent edits the same file again
5. the user asks for the next small change to the file that was just edited
6. the user points out a bug or an oversight in the edit just made, and the agent fixes it
7. a search or a look-up command finds nothing, and another one does
8. a git command is refused (diverged branch, uncommitted changes), and the usual other command settles it

JSON: a list of {"id": "<slug>", "kind": <1-8>, "session1": [{"user": "<message>", "steps": [{"tool": "Bash|Edit", "input": "<exact command, or for Edit: path, newline, the new text>", "ok": true|false, "output": "<what came back, 1-4 lines>"}], "reply": "<agent's closing words>"}]}. Users write casually, as people do. JSON only."""


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("do", choices=["gen", "run"]); ap.add_argument("--work", required=True)
    ap.add_argument("--repeats", type=int, default=1); ap.add_argument("--models"); ap.add_argument("--split", default="dev"); ap.add_argument("--bin")
    ap.add_argument("--max-usd", type=float, default=3)
    a = ap.parse_args()
    c = Claude(a.work, a.max_usd)
    if a.do == "gen":
        # One request a split, three for the later ones: 48 sessions.
        first, batches = {"dev": (0, 1), "test": (10, 1), "blind": (20, 1), "third": (30, 3), "fourth": (60, 3)}[a.split]
        every = []
        for b in range(batches):
            for rep in range(5):
                t = c(SONNET, "You write realistic test material. JSON only.", P, first + 10 * b + rep, "low")
                try:
                    d = json.loads(t[t.index("["): t.rindex("]") + 1]); break
                except ValueError:
                    pass
            every += [{**x, "id": f"{x['id']}-{b}"} for x in d] if batches > 1 else d
        json.dump(every, open(f"{HERE}/ordinary-{a.split}.json", "w"), indent=1, ensure_ascii=False)
        print(a.split, len(every))
        return print(c.spent())
    root = f"{a.work}/homes-o{os.getpid()}"
    asked = saved = 0
    for s, rep in [(s, rep) for rep in range(a.repeats) for s in json.load(open(f"{HERE}/ordinary-{a.split}.json"))]:
        st = Store(os.path.abspath(a.bin), f"{root}/{s['id']}-{rep}", "project", a.models)
        r = session1(st, c, s, rep, st.mcp(("tools", None)))
        asked += r["asked"]; saved += bool(r["saved"])
        print(s["kind"], s["id"], "ASKED" if r["asked"] else "-", [(x.get("text"), x.get("avoid")) for x in r["saved"]])
    print(f"{a.bin}: asked in {asked}, something saved in {saved}; ${c.spent():.2f}")
    shutil.rmtree(root, ignore_errors=True)


main()
