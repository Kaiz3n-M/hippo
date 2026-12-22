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
            print("retry", i, url[:40], str(e)[:100], flush=True)
            time.sleep(max(15 * (i + 1), int((getattr(e, 'headers', None) or {}).get('Retry-After') or 0)))
    return None


QLEVER = "https://qlever.dev/api/wikidata"  # the same data; the big sorts time out on query.wikidata.org
PRE = """PREFIX wd: <http://www.wikidata.org/entity/> PREFIX wdt: <http://www.wikidata.org/prop/direct/>
PREFIX wikibase: <http://wikiba.se/ontology#> PREFIX rdfs: <http://www.w3.org/2000/01/rdf-schema#> """


def sparql(q, at="https://query.wikidata.org/sparql"):
    r = get(at, urllib.parse.urlencode({"query": PRE + q}).encode())
    return r["results"]["bindings"] if r else []


# Classes, by English label; the item is looked up, never typed from memory.
CLASSES = """association football club|basketball team|dog breed|cat breed|musical instrument|automobile model|motorcycle model|smartphone model|big city|sovereign state|language|airline|university|newspaper|video game|board game|television series|film|musical group|literary work|cocktail|dish|cheese|beer brand|sport|profession|bank|supermarket chain|fast food restaurant chain|museum|camera model|martial art|disease|medication|podcast|musical genre|houseplant|fruit|vegetable|bicycle manufacturer|watch manufacturer|video game console|programming language|web framework|text editor|integrated development environment|web browser|Linux distribution|operating system|database management system|relational database management system|message-oriented middleware|version control system|continuous integration software|cloud computing platform|package manager|build automation software|password manager|note-taking software|instant messaging client|email client|project management software|issue tracking system|static site generator|unit testing framework|Unix shell|terminal emulator|free software license|videoconferencing software|virtual private network service|online payment system|content management system|JavaScript library|game engine|web server|search engine|streaming service|keyboard layout|typeface|compiler|file format|ride-sharing company|insurance company|mobile network operator|airport|currency|hashing algorithm|NoSQL database management system|web hosting service|machine learning framework|monitoring software|configuration management software|virtualization software""".split("|")


def classes():
    """Three queries in all: the public endpoints limit how often they are asked."""
    lit = " ".join(json.dumps(n) + "@en" for n in CLASSES)
    val = lambda b, k: b[k]["value"].rsplit("/", 1)[1] if b[k]["type"] == "uri" else b[k]["value"]
    ids, rows, alias = {}, {}, {}
    for b in sparql(f"SELECT DISTINCT ?c ?l WHERE {{ VALUES ?l {{ {lit} }} ?c rdfs:label ?l . ?x wdt:P31 ?c }}", QLEVER):
        ids.setdefault(val(b, "l"), []).append(val(b, "c"))
    time.sleep(5)
    allc = " ".join("wd:" + i for v in ids.values() for i in v)
    for b in sparql(f"""SELECT ?c ?l ?n WHERE {{ VALUES ?c {{ {allc} }} ?i wdt:P31 ?c . ?i wikibase:sitelinks ?n . FILTER(?n > 11)
                        ?i rdfs:label ?l . FILTER(LANG(?l) = "en") }}""", QLEVER):
        rows.setdefault(val(b, "c"), []).append((int(val(b, "n")), val(b, "l")))
    time.sleep(5)
    for b in sparql(f"""PREFIX skos: <http://www.w3.org/2004/02/skos/core#>
                        SELECT ?c ?a WHERE {{ VALUES ?c {{ {allc} }} ?c skos:altLabel ?a . FILTER(LANG(?a) = "en") }}""", QLEVER):
        alias.setdefault(val(b, "c"), []).append(val(b, "a"))
    out = {}
    for name in CLASSES:
        c = max(ids.get(name, []), key=lambda i: len(rows.get(i, [])), default=None)
        top = sorted(rows.get(c, []), reverse=True)[:80]
        if len(top) < 6:
            print("too few, left out:", name, c, len(top)); continue
        out[name] = dict(qid=c, label=name, aliases=sorted(alias.get(c, [])), items=[l for _, l in top])
        print(name, c, len(top), out[name]["aliases"][:4], out[name]["items"][:4])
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


if not (D / "wd_labels.json").exists(): labels()
if not (D / "wd_classes.json").exists(): classes()


def software():
    """Well-known software with what Wikidata says it is and is used for."""
    val = lambda b, k: b[k]["value"]
    out = {}
    head = "?i wdt:P31/wdt:P279* wd:Q7397 . ?i wikibase:sitelinks ?n . FILTER(?n > 7) MINUS { ?i wdt:P31/wdt:P279* wd:Q7889 } ?i rdfs:label ?l . FILTER(LANG(?l) = \"en\")"
    for what, q in [("desc", "?i <http://schema.org/description> ?x . FILTER(LANG(?x) = \"en\")"), ("is", "?i wdt:P31 ?c . ?c rdfs:label ?x . FILTER(LANG(?x) = \"en\")"), ("use", "?i wdt:P366 ?c . ?c rdfs:label ?x . FILTER(LANG(?x) = \"en\")")]:
        for b in sparql(f"SELECT DISTINCT ?i ?l ?n ?x WHERE {{ {head} {q} }}", QLEVER):
            e = out.setdefault(val(b, "i"), dict(name=val(b, "l"), n=int(val(b, "n")), desc=[], **{"is": [], "use": []}))
            e[what].append(val(b, "x"))
        print(what, len(out), flush=True)
        time.sleep(5)
    json.dump(sorted(out.values(), key=lambda e: -e["n"]), open(D / "wd_software.json", "w"), indent=0, ensure_ascii=False)


if not (D / "wd_software.json").exists(): software()
