"""Labels for SimpleQuestions-Wikidata and lists of well-known instances of
everyday and developer classes, from Wikidata (CC0).
usage: fetch_wikidata.py DATA_DIR"""
import json, re, sys, time, urllib.parse, urllib.request, pathlib

D = pathlib.Path(sys.argv[1])
UA = {"User-Agent": "wikidata-label-fetch/1.0 (batch script)", "Accept": "application/sparql-results+json"}


def get(url, data=None, tries=6):
    for i in range(tries):
        try:
            r = urllib.request.Request(url, data=data, headers=UA)
            return json.load(urllib.request.urlopen(r, timeout=90))
        except Exception as e:
            print("retry", i, str(e)[:100], flush=True)
            time.sleep(4 * (i + 1))
    return None


def sparql(q):
    r = get("https://query.wikidata.org/sparql", urllib.parse.urlencode({"query": q}).encode())
    return r["results"]["bindings"] if r else []


# Classes, by English label; the item is looked up, never typed from memory.
CLASSES = """association football club|basketball team|dog breed|cat breed|musical instrument|automobile model|motorcycle model|smartphone model|big city|sovereign state|language|airline|university|newspaper|video game|board game|television series|film|musical group|literary work|cocktail|dish|cheese|beer brand|sport|profession|bank|supermarket chain|fast food restaurant chain|museum|camera model|martial art|disease|medication|podcast|musical genre|houseplant|fruit|vegetable|bicycle manufacturer|watch manufacturer|video game console|programming language|web framework|text editor|integrated development environment|web browser|Linux distribution|operating system|database management system|relational database management system|message-oriented middleware|version control system|continuous integration software|cloud computing platform|package manager|build automation software|password manager|note-taking software|instant messaging client|email client|project management software|issue tracking system|static site generator|unit testing framework|Unix shell|terminal emulator|free software license|videoconferencing software|virtual private network service|online payment system|content management system|JavaScript library|game engine|web server|search engine|streaming service|keyboard layout|typeface|compiler|file format|ride-sharing company|insurance company|mobile network operator|airport|currency|hashing algorithm|NoSQL database management system|web hosting service|machine learning framework|monitoring software|configuration management software|virtualization software""".split("|")


def classes():
    out = {}
    for name in CLASSES:
        u = "https://www.wikidata.org/w/api.php?" + urllib.parse.urlencode(
            dict(action="wbsearchentities", search=name, language="en", uselang="en", type="item", limit=4, format="json"))
        hits = (get(u) or {}).get("search", [])
        best = None
        for h in hits:
            q = f"""SELECT ?i ?l ?n WHERE {{ {{SELECT ?i ?n WHERE {{ ?i wdt:P31 wd:{h['id']}; wikibase:sitelinks ?n . FILTER(?n > 8) }} ORDER BY DESC(?n) LIMIT 80}}
              ?i rdfs:label ?l . FILTER(LANG(?l)="en") }}"""
            rows = [(b["l"]["value"], int(b["n"]["value"])) for b in sparql(q)]
            if best is None or len(rows) > len(best[1]):
                best = (h, rows)
            time.sleep(0.3)
            if len(rows) >= 40:
                break
        if not best or len(best[1]) < 5:
            print("few", name, best and (best[0]["id"], len(best[1])), flush=True)
            if not best: continue
        e = get("https://www.wikidata.org/w/api.php?" + urllib.parse.urlencode(
            dict(action="wbgetentities", ids=best[0]["id"], props="aliases|labels", languages="en", format="json")))
        x = e["entities"][best[0]["id"]]
        out[name] = dict(qid=best[0]["id"], label=x["labels"]["en"]["value"],
                         aliases=[a["value"] for a in x.get("aliases", {}).get("en", [])],
                         items=[r[0] for r in sorted(best[1], key=lambda r: -r[1])])
        print(name, best[0]["id"], len(best[1]), out[name]["aliases"][:4], out[name]["items"][:4], flush=True)
    json.dump(out, open(D / "wd_classes.json", "w"), indent=1, ensure_ascii=False)


def labels():
    ids = set()
    for f in ["train", "valid"]:
        for l in open(D / f"sq/annotated_wd_data_{f}_answerable.txt"):
            s, p, o, q = l.rstrip("\n").split("\t")
            ids |= {s, o}
    ids = sorted(i for i in ids if re.fullmatch(r"Q\d+", i))
    out = {}
    for i in range(0, len(ids), 350):
        v = " ".join("wd:" + x for x in ids[i:i + 350])
        for b in sparql(f'SELECT ?i ?l WHERE {{ VALUES ?i {{ {v} }} ?i rdfs:label ?l . FILTER(LANG(?l)="en") }}'):
            out[b["i"]["value"].rsplit("/", 1)[1]] = b["l"]["value"]
        if i % 3500 == 0: print("labels", i, len(ids), len(out), flush=True)
        time.sleep(0.5)
    json.dump(out, open(D / "wd_labels.json", "w"), ensure_ascii=False)
    print("labels done", len(out), "of", len(ids))


labels()
classes()
