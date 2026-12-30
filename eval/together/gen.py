"""Writes the blind material of PLAN.md: conversations in which something is decided, and what somebody asks later.   gen.py WORK [second]

One call writes three conversations of a project and names what was decided in each and its parts. Another sees of that only what each decision is about,
and writes the later tasks. Resumes from WORK/calls.jsonl; writes WORK/blind.json; prints counts only.
"""
import importlib.util
import json
import pathlib
import sys
from concurrent.futures import ThreadPoolExecutor

sys.dont_write_bytecode = True
E = pathlib.Path(__file__).resolve().parent.parent
spec = importlib.util.spec_from_file_location("hops_gen", E / "hops" / "gen.py")
h = importlib.util.module_from_spec(spec)
spec.loader.exec_module(h)
SYS = "You write realistic working material about invented software projects. Everything is invented; no real company or person. Reply with JSON only."
WORLDS = {
    "larkspur": "a phone app (Kotlin and Swift) for people who share a car: bookings, keys over Bluetooth, fuel receipts, disputes about damage",
    "tinderbox": "the firmware (C) of a wood stove's controller: sensors, a fan, an air flap, a small display, updates over the air, a safety shutdown",
    "millrace": "a data pipeline (Python, SQL, Airflow) of a grocery wholesaler: deliveries from suppliers, stock counts, a daily forecast, reports to buyers",
    "foxglove": "a cooperative card game (Unity, C#) with online play: matchmaking, a shop for cosmetics, saved decks, reconnecting, a tutorial",
    "ledgerwood": "an internal office system (PHP, MariaDB) of a housing association: tenants, repairs, letters, rents, a door-entry export, an archive"}
# For the second run, written after its rule.
SECOND = {
    "hopyard": "a brewery's control room software (Rust, a touch screen, Modbus): kettles, fermenters, cleaning runs, recipes, alarms, batch records",
    "wayfarer": "a travel agency's booking desk (Ruby on Rails): group tours, flights from a partner's feed, deposits, visas, changes and refunds",
    "tallow": "a hospital laundry's tracking system (Java, RFID gates, a small Android app): carts, linen pools, wards' orders, losses, invoices"}
TALKS = """Project: {what}.

Write {n} working chats between its developer and their coding assistant. They are three different days and three different areas of the project{far}. In {many} of them exactly ONE thing is decided; {rest}

A decision is a rule for how the software has to behave from now on, settled in the chat, with 3 to 5 separate parts (values, exceptions, an order, what must not happen and why) that a later developer could not guess and that differ from the usual way. The parts come up at different points of the chat, some in passing, some only after a wrong first try. The reasons are practical.

Style: terse chat. The developer writes in lower case, short, sometimes with a typo, sometimes pastes a line of a log or of code. The assistant answers in one to five sentences. 12 to 18 messages where one thing is decided, 20 to 30 where there are several; about a third of the messages are about other small things (a failing build, a question about a tool, a name). Nobody sums up at the end, and nobody says "decision".

JSON: {{"chats": [{{"messages": [{{"role": "user"|"assistant", "text": "..."}}], "decisions": [{{"about": "what it is about, 6 to 14 words, WITHOUT giving any of the parts", "parts": ["each part as one full sentence", ...]}}]}}]}}"""
ASKS = """Project: {what}.

A developer works on it months later, in new sessions with a coding assistant. The areas below were settled at some time before; the developer has forgotten that and does not mention it.

{areas}

Write:
1. "tasks": for EACH numbered area one first message of a session, in which the developer reports a fault or asks for a change that touches this area, so that the assistant would have to know what was settled. Never say or hint what was settled, and do not say that anything was. For odd numbers a full bug report or request of 350 to 700 characters; for even numbers one or two sentences, under 200 characters.
2. "open": 6 first messages about parts of the project that are in none of these areas. Three of 350 to 700 characters, three under 200.
3. "small": 8 ordinary messages in the middle of work (run something, explain, rename, commit, a short yes with a condition), 20 to 200 characters.

JSON: {{"tasks": [{{"n": 1, "text": "..."}}], "open": ["..."], "small": ["..."]}}"""


def talks(c, w, i):
    many, rest, far = [("two", "in the last of them THREE different things are decided, one after the other, in different areas.", ""),
                       ("one", "in the two others TWO and FOUR different things are decided, one after the other, in different areas.", "; not the parts one would think of first, but the edges")][i]
    p = TALKS.format(what=WORLDS[w], n=3, many=many, rest=rest, far=far)
    want = [[1, 1, 3], [1, 2, 4]][i]

    def good(d):
        d = d["chats"] if isinstance(d, dict) else d
        return len(d) == 3 and sorted(len(x["decisions"]) for x in d) == want and all(
            len(x["messages"]) >= 10 and all(m["role"] in ("user", "assistant") and m["text"].strip() for m in x["messages"]) and all(len(y["parts"]) >= 2 and y["about"] for y in x["decisions"]) for x in d)
    d = h.asked(c, h.SONNET, p, good, system=SYS)
    return d["chats"] if isinstance(d, dict) else d


def world(c, w):
    chats = [{"id": f"{w}-{i}-{j}", **x} for i in (0, 1) for j, x in enumerate(talks(c, w, i))]
    ds = [(x["id"], k, y) for x in chats for k, y in enumerate(x["decisions"])]
    areas = "\n".join(f"{n}. {y['about']}" for n, (_, _, y) in enumerate(ds, 1))
    a = h.asked(c, h.SONNET, ASKS.format(what=WORLDS[w], areas=areas), lambda d: [t["n"] for t in d["tasks"]] == list(range(1, len(ds) + 1)) and len(d["open"]) >= 5 and len(d["small"]) >= 6, system=SYS)
    qs = [{"id": f"{x}-d{k}", "is": "task", "chat": x, "decision": k, "q": t["text"]} for (x, k, _), t in zip(ds, a["tasks"])]
    qs += [{"id": f"{w}-{kind}{n}", "is": kind, "q": t} for kind in ("open", "small") for n, t in enumerate(a[kind])]
    return chats, qs


if __name__ == "__main__":
    work = sys.argv[1]
    if sys.argv[2:] == ["second"]:
        WORLDS = SECOND
    c = h.Few(work, 15)
    with ThreadPoolExecutor(2) as ex:
        got = list(ex.map(lambda w: world(c, w), WORLDS))
    d = {"chats": [x for g in got for x in g[0]], "queries": [q for g in got for q in g[1]]}
    json.dump(d, open(work + "/blind.json", "w", encoding="utf-8"), indent=1, ensure_ascii=False)
    print(len(d["chats"]), "chats", sum(len(x["decisions"]) for x in d["chats"]), "decisions", len(d["queries"]), "messages", len(c.cache), "calls", f"${c.spent():.2f}")
