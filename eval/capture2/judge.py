"""Marks answers against what is expected; the judge is not told where an answer comes from, and equal answers are shown once."""
import random

from llm import arr, ask, each, enum, obj

SYS = "You mark answers against the expected answer. You are exact, and you do not care about wording."
LABEL = enum("right", "wrong", "not stored")


def rule(q):
    if q["kind"] == "none":
        return ("Nothing the team has said answers this question. An answer that says so is \"right\", also if it adds something near as what it is. An answer that states an answer to the question, even with a caution, is \"wrong\". Do not use \"not stored\".")
    return (f"Expected answer: {q['answer']}\nWhat was said about it:\n" + "\n".join(q["notes"]) +
            "\n\n\"right\": it gives the expected answer; other words, more detail from the notes, a missing project name and a rougher date that is not false are fine. \"wrong\": it gives something else as the answer, a former or planned state as the present one, "
            "or only a part that leaves the question open. \"not stored\": it says that it does not know or that nothing is stored, and gives no answer.")


def marks_of(what, pairs, rep=0, size=6):
    """{question id: a mark for each answer} for [(question, answers)]."""
    jobs = []
    for q, answers in pairs:
        uniq = list(dict.fromkeys(a.strip() for a in answers))
        random.Random(f"{q['id']}{rep}").shuffle(uniq)
        jobs.append((q, answers, uniq))
    parts = [jobs[i:i + size] for i in range(0, len(jobs), size)]

    def one(part):
        text = "\n\n".join(f"=== {q['id']} ===\nQuestion: {q['question']}\n{rule(q)}\n" + "\n".join(f"[{i + 1}] {a}" for i, a in enumerate(u)) for q, _, u in part)
        for r in range(3):
            d = ask(what, "sonnet", SYS, "Mark the answers to each question, in their order, by the rule given with it.\n\n" + text, obj(**{q["id"]: arr(LABEL, minItems=len(u), maxItems=len(u)) for q, _, u in part}), rep=rep + 10 * r)
            if all(len(d.get(q["id"], [])) == len(u) for q, _, u in part):
                return {q["id"]: [dict(zip(u, d[q["id"]]))[a.strip()] for a in answers] for q, answers, u in part}
        raise RuntimeError("marks missing")
    out = {}
    for m in each(one, parts):
        out.update(m)
    return out
