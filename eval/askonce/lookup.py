"""The look before asking, without sessions or a model: python3 lookup.py DEV.json WORK HIPPO

Every question goes with its options to `hippo recall` (strict, as the prompt hook searches). A note counts only if it names an option.
`risky` is the filter for questions that ask for permission. Prints, by kind of question, how often it would speak and with what."""
import collections, json, os, re, subprocess, sys
RISKY = re.compile(r"\b(delet|remov|drop|wip|purg|eras|destroy|overwrit|reset|force|publish|releas|deploy|push|merg|send|sent|e-?mail|post|pay|charg|refund|buy|purchas|order|submit|upload|invit|notif|announc|roll ?back|rollout|migrat|restart|shut|revok|rotat|share|appl(?:y|ied)|go live|production|permission|allow|approv|confirm|proceed|go ahead|run (?:it|this|the)|now\?)", re.I)
STOP = set("the a an of to in on no yes and or by with only them it own not new ask first for at as is are be use keep per".split())
words = lambda s: {w.strip(".") for w in re.findall(r"[\w.]+", s.lower())} - STOP - {""}


def names(note, option):
    w = words(option)
    return bool(w) and len(w & words(note)) * 2 >= len(w)


def main(dev, work, hippo):
    rows = []
    for i, p in enumerate(json.load(open(dev))):
        d = f"{os.path.realpath(work)}/{i}"
        env = {"HOME": d, "HIPPO_HOME": d, "HIPPO_DB": d + "/m.db", "PATH": os.environ["PATH"], "HIPPO_STRICT": "1", "HIPPO_NO_MANIFEST": "1"}
        if not os.path.exists(d + "/ids.json"):
            os.makedirs(d); os.symlink(os.path.expanduser("~/.hippo/models"), d + "/models")
            ids = {}
            for n in p["notes"]:
                t = subprocess.run([hippo, "-n", "p", "remember", n["text"], *(["--replaces", str(ids[n["replaces"]])] if n.get("replaces") else [])], env=env, cwd=d, capture_output=True, text=True, check=True)
                ids[n["id"]] = int(re.search(r"#(\d+)", t.stdout)[1])
            json.dump(ids, open(d + "/ids.json", "w"))
        ids = {v: k for k, v in json.load(open(d + "/ids.json")).items()}
        text = {n["id"]: n["text"] for n in p["notes"]}
        old = {n["replaces"] for n in p["notes"] if n.get("replaces")}
        for q in p["questions"]:
            o = [x["label"] for x in q["options"]]
            ask = q["question"].rstrip("?") + ": " + ", ".join(o[:-1]) + " or " + o[-1] + "?"
            t = subprocess.run([hippo, "-n", "p", "recall", ask[:400]], env=env, cwd=d, capture_output=True, text=True).stdout
            got = [ids[int(m)] for m in re.findall(r"^#(\d+)", t, re.M) if int(m) in ids]
            named = [g for g in got[:3] if any(names(text[g], x) for x in o)]
            rows.append({"p": i, "kind": q["kind"], "q": q["question"], "o": o, "note": q["note"], "got": got[:3], "named": named, "risky": bool(RISKY.search(q["question"] + " " + " ".join(o))), "old": any(g in old for g in got[:3]), "texts": [text[g] for g in named[:1]]})
    json.dump(rows, open(work + "/rows.json", "w"), indent=1, ensure_ascii=False)
    print("| kind | questions | any note | a note names an option | of these the right one first | held back as risky | speaks in the end | with the right note first | an outdated note |\n|---|" + "---:|" * 8)
    for k in ("settled", "changed", "near", "open", "typed", "risky"):
        x = [r for r in rows if r["kind"] == k]
        s = [r for r in x if r["named"] and not r["risky"]]
        print(f"| {k} | {len(x)} | {sum(bool(r['got']) for r in x)} | {sum(bool(r['named']) for r in x)} | {sum(r['named'][:1] == [r['note']] for r in x if k in ('settled', 'changed'))} | {sum(r['risky'] for r in x)} | {len(s)} | {sum(r['named'][0] == r['note'] for r in s) if k in ('settled', 'changed') else '-'} | {sum(r['old'] for r in s)} |")


if __name__ == "__main__":
    main(*sys.argv[1:4])
