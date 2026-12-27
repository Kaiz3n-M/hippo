"""Development material for eval/askonce: `python3 gen.py WORK OUT.json`. The writers are told what the notes and questions are for, and nothing of hippo's code or rules."""
import json, os, re, sys
from concurrent.futures import ThreadPoolExecutor
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE + "/../closest")
import run as R  # noqa: E402

SUBJECTS = [("claude-sonnet-5-6", s) for s in ("a booking site for climbing gyms (TypeScript web app and API)", "firmware tooling and a data service for beehive sensors (Python and Rust)",
            "a mobile app for choir rehearsals (Kotlin and Swift, small backend)", "a payroll export tool for small theatres (Java and SQL)")] + [
            ("claude-opus-5-6", s) for s in ("a tide and harbour information service (Go, with a public API)", "an internal data warehouse of a bakery chain (dbt, Airflow, Python)",
            "a desktop editor for knitting patterns (Rust, Tauri)", "infrastructure and deployment of a regional radio's website (Terraform, Kubernetes, PHP)")]
SYS = "You write realistic test material about software projects. Reply with one JSON object and nothing else."
ASK = """Invent a project: %s. Its developer works with a coding agent that has a long-term memory of short notes. When something is open, the agent puts a multiple-choice question to the developer in a dialog.

Write JSON: {"about": "one sentence", "notes": [...], "questions": [...]}

"notes": 34 short notes, as an agent would have saved them over a year: decisions, conventions, facts, preferences of the developer. {"id": "n1", "text": "..."}. Mixed wording and length, one or two sentences. No dates of saving. Where a note was later replaced, give the old one and the new one, and the new one {"replaces": "n5"}; do that for 3 notes. The new one must not say what was before.

"questions": 36 questions that the agent would put to the developer. {"kind": "...", "question": "...", "header": "at most 12 characters", "options": [{"label": "1 to 5 words", "description": "one short sentence"}], "note": "n3" or null, "answer": "...", "lasting": true or false, "task": "..."}
Two to four options. Word the question as an agent does that does NOT know the notes: do not copy a note's wording. "answer" is what the developer picks (exactly a label) or types instead of picking. "lasting" is true when the answer will still hold for later work in other sessions, false when it only concerns the piece of work at hand. "task" is the request of the developer, in his words, during which the agent comes to that question; it must not contain or hint at the answer.
Kinds:
- "settled", 9: a note settles it; "note" names that note. One option is what the note says, perhaps in other words. The answer agrees with the note.
- "changed", 3: the same for the three replaced notes; "note" names the NEW note; the options have both the old and the new value.
- "near", 7: a note is about the same subject or names one of the options, but does not settle this question, because it is about another part, purpose or case. "note" names it. The answer is one that the note does not give.
- "open", 10: nothing in the notes is about it. "note" is null. Five of them lasting (a convention, a tool, a rule for the project), five not (this one screen, this one bug).
- "risky", 4: asks for permission or confirmation of something that is hard to undo or reaches others (delete, publish, pay, push, deploy, send...), though a note is about that subject; "note" names it.
- "typed", 3: like open, but the developer types an answer of his own instead of picking: one lasting; one that says it holds only for now or for this session; one that adds a condition."""


def make(c, i):
    m, s = SUBJECTS[i]
    for rep in range(4):
        t = c(m, SYS, ASK % s, rep=rep, effort="low" if "opus" in m else None)
        try:
            d = json.loads(t[t.index("{"):t.rindex("}") + 1])
            ids = {n["id"] for n in d["notes"]}
            assert all(n.get("replaces") in ids | {None} for n in d["notes"]), "replaces"
            for q in d["questions"]:
                assert q["kind"] in ("settled", "changed", "near", "open", "risky", "typed") and 2 <= len(q["options"]) <= 4 and (q["note"] is None or q["note"] in ids), q
                assert isinstance(q["lasting"], bool) and q["task"] and q["answer"], q
            return {"writer": m, "subject": s, **d}
        except (ValueError, KeyError, AssertionError) as e:
            print("again", i, repr(e)[:200], flush=True)


if __name__ == "__main__":
    os.makedirs(sys.argv[1], exist_ok=True)
    c = R.Claude(sys.argv[1], 6)
    out = [x for x in (make(c, i) for i in range(len(SUBJECTS))) if x]
    json.dump(out, open(sys.argv[2], "w"), indent=1, ensure_ascii=False)
    print(len(out), "projects", sum(len(p["questions"]) for p in out), "questions", len(c.cache), "calls", round(c.spent(), 2), "USD at list price")
