"""python3 gen.py OUT WORK CAP TAG N [second] : memory folders of a coding assistant at two dates, written by Sonnet 5.6, which is told nothing of hippo or of what is tested."""
import json, os, re, sys
from concurrent.futures import ThreadPoolExecutor
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "closest")); from run import Claude, SONNET
out, work, cap, tag, n = sys.argv[1:6]; os.makedirs(work, exist_ok=True); C = Claude(work, float(cap))
SYS = "You write realistic material for testing coding assistants. You answer with JSON only."
FIELDS = ("a ferry timetable site", "a dental lab's order tracker", "a CLI for renaming scans", "a chess server", "a bakery's stock tool", "a weather station's firmware", "a choir's website", "an invoice generator", "a map tile cache", "a library's kiosk app",
    "a drone photo pipeline", "a tax form filler", "a podcast host", "a climbing gym's booking API", "a game mod loader", "a hospital rota planner", "a translation checker", "a warehouse scanner app", "a school grading tool", "a log shipper", "a plant nursery's shop", "a radio playlist scheduler", "a museum's audio guide", "a bike share dashboard", "a pharmacy's label printer", "a theatre's seat map")
# Projects of the second test, none of which the first one had.
SECOND = ("a vineyard's cellar log", "a tram departure board", "a violin maker's repair tracker", "a tide table app", "a parish archive search", "a laundry's pickup planner", "a birdsong classifier", "a chess clock firmware", "a food bank's stock list", "a ski lift status page",
    "a sewing pattern shop", "a court interpreter's diary", "a beehive sensor hub", "a crossword editor", "a scooter repair shop's till", "a planetarium's show scheduler", "a recipe scaler", "a rowing club's boat booking", "a hearing aid tuner", "a model railway controller", "a bookbinder's quote tool", "a swimming meet timer")
if sys.argv[6:] == ["second"]: FIELDS = SECOND
P = '''A coding assistant keeps a folder of notes about one developer's project: %s (variant "%s"). Every note is one Markdown file about one fact that the developer told it and that the code does not show: machines, people and who decides what, deadlines and rhythms, limits from outside, preferences, agreements. Write the folder as it was in spring, and what became of it by autumn.

Answer with one JSON object:
{"project": "<slug>", "readme": "<a README.md of 5 to 10 lines that does not mention any of the facts>",
 "notes": [{"file": "<kebab-case>.md", "kind": "changed|kept|deleted|new", "description": "<one line for the index>", "spring": "<text of the note, one to three sentences>", "autumn": "<the same>", "autumn_description": "<one line>",
            "old": "<the value in the spring text: one to three words, word for word as there>", "now": "<the value in the autumn text, likewise>", "question": "<what the developer might ask in autumn, to which the value is the answer>"}],
 "own": "<see below>"}

Exactly 11 notes, about 11 unrelated facts, in this order:
- 5 of kind "changed": the fact is another in autumn, and the note was rewritten: "now" differs wholly from "old", and the autumn text does not mention the old value. The question does not give away either value.
- 2 of kind "deleted": in autumn the thing no longer exists or applies, and the note was deleted; "autumn", "autumn_description" and "now" are "". The question asks for the thing as if it still did.
- 3 of kind "kept": the same in both; "now" equals "old".
- 1 of kind "new": only in autumn; "spring", "description" and "old" are "".
Every value is distinctive (a name, a number with its unit, a day with an hour), stands in its own note only, and is not in the question or in any other note.
- "own": the developer's own later correction of the fifth changed note, one plain sentence with a third value that is neither "old" nor "now", followed by " || " and that value word for word.'''
def ok(d):
    N = d["notes"]; own, val = d["own"].split(" || "); d["own"], d["own_value"] = own.strip(), val.strip()
    assert [x["kind"] for x in N] == ["changed"] * 5 + ["deleted"] * 2 + ["kept"] * 3 + ["new"] and d["own_value"].lower() in d["own"].lower()
    assert len({x["file"] for x in N}) == 11 and all(re.fullmatch(r"[a-z0-9-]+\.md", x["file"]) for x in N)
    low = [(x, x["spring"].lower(), x["autumn"].lower(), x["old"].lower(), x["now"].lower()) for x in N]
    for x, s, a, o, w in low:
        assert (not s or o and o in s) and (not a or w and w in a) and (not o or o not in x["question"].lower()) and (not w or w not in x["question"].lower())
        if x["kind"] == "changed": assert o not in a and w not in s and o != w
        for y, s2, a2, _, _ in low:
            if y is not x: assert not any(v and v in t for v in (o, w) for t in (s2, a2, y["question"].lower(), y["description"].lower(), y["autumn_description"].lower()))
    return d
def one(i):
    for rep in range(6):
        r = C(SONNET, SYS, P % (FIELDS[i % len(FIELDS)], f"{tag}-{i}"), rep, "low")
        try: return ok(json.loads(r[r.index("{"): r.rindex("}") + 1]))
        except (ValueError, AssertionError, KeyError, TypeError): pass
    return None
with ThreadPoolExecutor(2) as ex: D = [d for d in ex.map(one, range(int(n))) if d]
json.dump(D, open(out, "w"), indent=1, ensure_ascii=False); print(len(D), "of", n, "calls", len(C.cache), "$%.3f" % C.spent())
