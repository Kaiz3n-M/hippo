"""Worlds in several languages, written by Sonnet 5.6, which is told nothing of a memory tool, a search or this test.

    CLAUDE_CONFIG_DIR=... python3 gen.py FIELDS.json OUT.json --work DIR [--max-usd 2]

FIELDS.json: {"fields": [{"id": .., "about": ..}], "facts": N, "off": N, "say": N, "langs": [..]}; "off2": N for N programming and N other
unrelated prompts instead of "off"; "notes": N further notes without questions, to fill a store;
"skip": [[field, language], ..] not to be written. Each field becomes N notes in English with
a question, a request and a restatement; each language then gets all of it written anew by a second call. Calls are cached in DIR. Stdlib only.
"""
import argparse
import importlib.util
import json
import pathlib
import re
from concurrent.futures import ThreadPoolExecutor

E = pathlib.Path(__file__).resolve().parent.parent
spec = importlib.util.spec_from_file_location("closest", E / "closest" / "run.py")
closest = importlib.util.module_from_spec(spec)
spec.loader.exec_module(closest)

NAMES = {"en": "English", "zh": "Simplified Chinese", "ja": "Japanese", "ko": "Korean", "de": "German", "es": "Spanish", "it": "Italian",
         "pt": "Portuguese", "fr": "French", "ru": "Russian"}
SYS = "You write realistic test material for software. Reply with JSON only: no code fence, no comment."
FACTS = """Write {n} short notes that somebody might keep about this: {about}

Each note is one sentence of 8 to 25 words with one concrete particular in it (a name, number, place, tool, rule or habit), and no two notes are about the same thing. For each note also write:
- "q": a question whose answer is that note, asked months later by somebody who does not remember its wording. Use other words than the note where that is natural. No other note answers it.
- "p": a message of 10 to 30 words asking an assistant to do a piece of work for which that note matters. Do not give away what the note says.
- "again": the note's information once more in clearly different words.
Reply: {{"facts": [{{"t": note, "q": .., "p": .., "again": ..}}, ...]}}"""
WRITE = """Below are notes somebody keeps, with for each a question ("q"), a request to an assistant ("p") and the note said again differently ("again"). Write all of it in {lang}, as a native speaker who works in that country would write it by themselves: natural wording and the technical terms people there really use, not a word-for-word translation. Names of products, people, files and commands stay as they are. The question should use other words than the note where that is natural.
Reply: {{"facts": [{{"t": .., "q": .., "p": .., "again": ..}}, ...]}} with exactly {n} entries in the same order.

{facts}"""
OFF = """Somebody keeps these notes:
{facts}

Write {n} messages in {lang}, 6 to 30 words each, that the same person might send to a coding assistant or a general assistant and that have nothing to do with any of these notes: a mix of programming tasks, general questions and everyday requests, in natural wording. No message may touch the subject of a note.
Reply: {{"off": [..]}}"""
KINDS = {"code": "ordinary programming requests and questions of every sort (write, explain, fix, review, compare, convert, set up), in many languages and tools",
         "life": "general questions and everyday requests of every sort, none about programming"}
OFF2 = """Somebody keeps these notes:
{facts}

Write {n} messages in {lang}, 6 to 30 words each, that the same person might send to an assistant and that have nothing to do with any of these notes: {kind}. Natural wording, as a native speaker types, each on another subject. No message may touch the subject of a note.
Reply: {{"off": [..]}}"""
NOTES = """Write {n} short notes in {lang} that somebody might keep about this: {about}
Each is one sentence of 8 to 25 words with one concrete particular in it, in natural wording, and no two are about the same thing.
Reply: {{"notes": [..]}}"""
SAY = """Write messages in {lang} that a developer sends to a coding assistant while working, as a native speaker would type them, one or two sentences each, all about this: {about}
- "keep": {n} messages in which the developer states, in passing or as a request to remember it, something lasting: a personal preference, a fact about themselves, a standing rule or a fixed fact of their project. Vary the wording and the kinds.
- "pass": {n} messages with nothing lasting in them: requests, questions, remarks on the current bug, opinions on what was just done, plans for today.
Reply: {{"keep": [..], "pass": [..]}}"""


def parsed(s):
    s = re.sub(r"^```\w*\n|\n```$", "", s.strip())
    return json.loads(s[s.index("{"): s.rindex("}") + 1])


if __name__ == "__main__":
    ap = argparse.ArgumentParser()
    ap.add_argument("fields")
    ap.add_argument("out")
    ap.add_argument("--work", required=True)
    ap.add_argument("--max-usd", type=float, default=2.0)
    a = ap.parse_args()
    cfg = json.load(open(a.fields, encoding="utf-8"))
    pathlib.Path(a.work).mkdir(parents=True, exist_ok=True)
    cl = closest.Claude(a.work, a.max_usd)

    def ask(prompt, good):
        """Asked again, at most twice, when the reply is no JSON or has another number of entries."""
        for rep in range(3):
            try:
                r = parsed(cl(closest.SONNET, SYS, prompt, rep, "low"))
                if good(r):
                    return r
            except ValueError:
                pass
        raise SystemExit("no usable reply: " + prompt[:80])

    def world(f):
        n = cfg["facts"]
        return ask(FACTS.format(n=n, about=f["about"]), lambda r: len(r["facts"]) == n)["facts"]

    with ThreadPoolExecutor(3) as ex:
        base = dict(zip([f["id"] for f in cfg["fields"]], ex.map(world, cfg["fields"])))
        jobs = []
        for f in cfg["fields"]:
            notes = "\n".join("- " + x["t"] for x in base[f["id"]])
            for lang in ["en", *cfg["langs"]]:
                if [f["id"], lang] in cfg.get("skip", []):
                    continue
                n = cfg["facts"]
                if lang != "en":
                    given = json.dumps({"facts": base[f["id"]]}, ensure_ascii=False)
                    jobs.append((f["id"], lang, "facts", WRITE.format(lang=NAMES[lang], n=n, facts=given), lambda r, n=n: len(r["facts"]) == n and all(all(x.get(k) for k in ("t", "q", "p", "again")) for x in r["facts"])))
                for kind, about in KINDS.items() if "off2" in cfg else ():
                    jobs.append((f["id"], lang, "off2", OFF2.format(lang=NAMES[lang], n=cfg["off2"], facts=notes, kind=about), lambda r: len(r["off"]) == cfg["off2"]))
                if cfg.get("notes"):
                    jobs.append((f["id"], lang, "notes", NOTES.format(lang=NAMES[lang], n=cfg["notes"], about=f["about"]), lambda r: len(r["notes"]) == cfg["notes"]))
                if cfg.get("off"):
                    jobs.append((f["id"], lang, "off", OFF.format(lang=NAMES[lang], n=cfg["off"], facts=notes), lambda r: len(r["off"]) == cfg["off"]))
                if cfg["say"]:
                    jobs.append((f["id"], lang, "say", SAY.format(lang=NAMES[lang], n=cfg["say"], about=f["about"]), lambda r: len(r["keep"]) == len(r["pass"]) == cfg["say"]))
        got = list(ex.map(lambda j: ask(j[3], j[4]), jobs))
    out = {f: {"en": {"facts": base[f]}} for f in base}
    for (f, lang, kind, *_), r in zip(jobs, got):
        w = out[f].setdefault(lang, {})
        if kind == "off2":
            w["off"] = w.get("off", []) + r["off"]
        else:
            w.update({"facts": r["facts"]} if kind == "facts" else r)
    json.dump(out, open(a.out, "w", encoding="utf-8"), ensure_ascii=False, indent=1)
    print("spent $%.2f" % cl.spent())
