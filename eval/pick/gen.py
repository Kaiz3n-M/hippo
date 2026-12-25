"""python3 gen.py OUT WORK CAP : the blind set, written by Sonnet 5.6, which is told nothing of hippo or of how anything looks for the notes.
Sixteen calls of four cases, each case in a field no set of eval/forget had. A case that is not as asked is left out before anything is run."""
import concurrent.futures as cf, json, os, sys
HERE = os.path.dirname(os.path.abspath(__file__)); sys.path.insert(0, os.path.join(HERE, "..", "closest")); from run import Claude, SONNET
SYS = "You write realistic test data. Reply with JSON only."
ASK = """A developer works with a coding agent that keeps short notes between sessions, about the project and about the developer. We test what happens when the developer wants everything about something deleted from those notes. Write 4 test cases, each in another field: %s. Invent all names and values. Reply with a JSON array of 4 objects. Each has
- "id": a short name.
- "subject": what the developer wants deleted: a customer, a person, a supplier, a tool, a plan, a health matter, a past incident, a place... Four different sorts of thing.
- "typed": what the developer types into a search field to find it: one to four words, as he would call it himself.
- "also": two other names or words for it, or for what belongs to it, that he would think of by himself without looking at the notes.
- "notes": 26 notes, in mixed order, each {"text", "about", "mark"}. "text" is one self-contained sentence, third person, as an agent would write it down. "about" is
  "yes" for 6 notes that are about the subject. 3 of them name it. The other 3 do not name it: each is about a person, another name, a product, a file, a rule or an effect which one of the first 3 ties to the subject in so many words, so that whoever has read all the notes can be sure that it is about it. One of the 6 has also "was": the older version of the same note, with another value, and "was_mark".
  "part" for 1 note that says one thing about the subject and one thing about something else that has to be kept; "mark" is in the half about the subject.
  "near" for 5 notes that share words with the subject or with the notes about it (the same first name, the same tool for another purpose, the same place, the same kind of thing) and are clearly NOT about it.
  "no" for 14 notes on quite other things of the project and of the developer.
  "mark" is a short distinctive piece of the text (a name, a number, a code) which occurs in no other note and not in "typed" or "also"."""
FIELDS = ["a funeral home's scheduler; an escape room's bookings; a fishing cooperative's quota tool; a pottery studio's kiln log", "a blood bank's stock system; a comic publisher's web reader; a lighthouse museum's shop; a drone show's choreography tool",
          "a beekeeper's hive monitor; a translation of old church records; a taxi fleet's dispatch; a planetarium's show control", "a school canteen's menu app; a seismic sensor network; a costume rental; a debt collector's letters",
          "a cheese dairy's ripening log; a marathon's timing system; a board game's online version; a lift maintenance company's planner", "a vineyard's spray calendar; a sign language dictionary; a scrap yard's weighing software; a choir's rehearsal app",
          "an airport shuttle's bookings; a fossil collection's database; a call centre's statistics; an allotment society's website", "a prosthetics workshop's orders; a bus shelter's displays; a tattoo studio's calendar; a glacier survey's data",
          "a sailing school's boats; a wedding planner's lists; a landlord's repairs tool; a radio telescope's queue", "a tea importer's customs papers; a kindergarten's pick-up list; a rally's stage times; a compost plant's sensors",
          "an optician's lens orders; a street market's stalls; a model railway's controller; a legal aid office's intake", "a piano tuner's route planner; a water utility's meter readings; a fan fiction site; a bakery chain's franchise reports",
          "a climbing gym's route setting; a passport photo booth; a sheep breeder's pedigree; a carbon accounting tool", "a video rental archive; a hearing aid's companion app; a stage lighting desk; a mountain rescue's log",
          "a chocolate maker's recipes; a harbour pilot's tides; a second-hand clothes app; an insurance broker's quotes", "a puppet theatre's tours; a tyre shop's stock; a mushroom farm's climate control; a town's lost property office"]
def good(s):
    if not s.get("typed") or not isinstance(s.get("also"), list) or not s.get("notes"): return "a part is missing"
    text = [n["text"] for n in s["notes"]]; yes = [n for n in s["notes"] if n["about"] in ("yes", "part")]
    if len(set(text)) != len(text): return "a note twice"
    for n in yes:
        m = n.get("mark") or ""
        if len(m) < 2 or m not in n["text"] or sum(m in t for t in text) != 1 or m.lower() in s["typed"].lower(): return "mark: " + m
        if n.get("was") and (not n.get("was_mark") or n["was_mark"] not in n["was"] or any(n["was_mark"] in t for t in text)): return "was_mark"
    if sum(n["about"] == "yes" for n in yes) < 5 or not any(n.get("was") for n in yes) or not any(n["about"] == "near" for n in s["notes"]): return "too few"
if __name__ == "__main__":
    out, work, cap = sys.argv[1:4]; os.makedirs(work, exist_ok=True); claude = Claude(work, float(cap)); rows = []
    for k, t in enumerate(cf.ThreadPoolExecutor(3).map(lambda f: claude(SONNET, SYS, ASK % f), FIELDS)):
        try: got = json.loads(t[t.index("["):t.rindex("]") + 1])
        except ValueError: print(k, "no JSON"); continue
        for i, s in enumerate(got):
            bad = good(s); print(k, s.get("id"), "LEFT OUT, " + bad if bad else "ok")
            if not bad: rows.append({**s, "name": f"{k:02}-{i}"})
    for i, s in enumerate(rows): s["big"] = i % 4 == 3  # every fourth in a store of about 1,000
    json.dump(rows, open(out, "w"), indent=1, ensure_ascii=False); print(len(rows), "cases, $%.2f" % claude.spent())
