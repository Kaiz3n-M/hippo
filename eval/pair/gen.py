"""The new set for the hook's second note: two projects that no rule has seen, made as eval/hops makes its own.   gen.py WORK [--max-usd N]

WORK/pair.json has the notes and questions, and `messages`: ordinary messages of working sessions, for the length of what the hook adds.
Everything resumes: calls are kept in WORK/calls.jsonl. It prints counts only.
"""
import argparse
import collections
import json
import pathlib
import sys
from concurrent.futures import ThreadPoolExecutor

sys.dont_write_bytecode = True
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent.parent / "hops"))
import gen  # noqa: E402

WORLDS = {
    "brackwater": "software of a 13-person company for river ferries and their piers: tickets, a passenger counter, crew rosters, engine hours. Colleagues: Ottilie, Fergus, Amara, Jonas, Pernille, Cosmo, Wanda. Customers: Lindholm Ferries, the Strand line, Corrie Sound",
    "hazelgate": "the software team of 10 at a seed bank: a catalogue of samples, cold-store loggers, germination trials, requests from researchers, labels. Colleagues: Ludmila, Ewan, Safiya, Bruno, Tindra, Osric. Partners: the Marrow Hill garden, the Ferrand institute, a courier called Swift & Dray"}
COUNT = {"linked-a": 18, "linked-b": 18, "single": 12, "near": 4}


def messages(c, name, what, mem):
    """Forty messages as people type them to a coding assistant; the notes are shown so that the people and parts are the same."""
    some = "\n".join("- " + m["text"] for m in mem[::4])
    d = gen.asked(c, gen.SONNET, f"The project: {what}.\n\nSome of the team's notes:\n{some}\n\nWrite 40 messages that a developer of this team types to a coding assistant during ordinary work, as they come in real sessions: asking for a change, "
                  "describing a bug, asking to run or explain something, answering the assistant's question, short go-aheads with a few words of direction. 5 to 60 words each, about the code and its everyday work. "
                  "Most have nothing to do with the notes above; none asks for something that was written down.\nReply with a JSON list of 40 strings.", lambda d: len(d) >= 40 and all(isinstance(x, str) for x in d))
    return [{"world": name, "q": x} for x in d[:40]]


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("work")
    ap.add_argument("--max-usd", type=float, default=20)
    a = ap.parse_args()
    gen.COUNT = COUNT
    c = gen.Few(a.work, a.max_usd)
    with ThreadPoolExecutor(2) as ex:
        got = list(ex.map(lambda x: gen.world(c, *x), WORLDS.items()))
    talk = [m for (name, what), g in zip(WORLDS.items(), got) for m in messages(c, name, what, g[0])]
    d = {"memories": [m for g in got for m in g[0]], "queries": [q for g in got for q in g[1]], "messages": talk}
    json.dump(d, open(f"{a.work}/pair.json", "w", encoding="utf-8"), indent=1, ensure_ascii=False)
    print(len(d["memories"]), "notes", collections.Counter(q["kind"] for q in d["queries"]), len(talk), "messages", len(c.cache), "calls")


if __name__ == "__main__":
    main()
