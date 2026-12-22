"""Training groups from public data and small templates (no text written by a
language model). usage: gen.py DATA_DIR OUT_DIR [SEED]

A group is a question with several short facts, each labelled 1 (holds the
answer) or 0. About half of the groups have no answer at all: the closest
facts are about another entity, another attribute or another value.
"""
import collections, json, random, re, sys, pathlib
import pandas as pd

D, OUT = pathlib.Path(sys.argv[1]), pathlib.Path(sys.argv[2])
rnd = random.Random(int(sys.argv[3]) if len(sys.argv) > 3 else 1)
pick, chance = rnd.choice, lambda p: rnd.random() < p
OUT.mkdir(parents=True, exist_ok=True)
groups = []


def cap(s): return s[:1].upper() + s[1:]
def tidy(s): return re.sub(r"\s+", " ", s).strip()


def ask(q):
    """The ways a question is typed: case and the question mark vary."""
    q = tidy(q).rstrip("?. ")
    q = cap(q) if chance(.7) else q[:1].lower() + q[1:] if not q.startswith("I ") else q
    if chance(.05): q = q.lower()
    return q + ("?" if chance(.85) else "")


def add(src, q, pos, neg, n=8):
    neg = [d for d in dict.fromkeys(map(tidy, neg)) if d not in pos]
    rnd.shuffle(neg)
    docs = [tidy(d) for d in pos] + neg
    docs = docs[:n]
    if len(docs) >= 3:
        groups.append(dict(src=src, q=q, docs=docs, labels=[1] * len(pos) + [0] * (len(docs) - len(pos))))


# ---------------------------------------------------------------- word lists
FIRST = """Alba Andre Anika Bruno Camille Carmen Cedric Dana Deepak Dimitri Edith Emil Esther Farid Felix Fiona Gabriel Greta Hamid Hannah Hugo Imran Ingrid Ivan Jasmine Joel Jonas Kavita Kenji Laila Lars Leon Lucia Magnus Malik Mei Milan Nadia Naomi Nikolai Olga Omar Paula Pedro Quentin Rachel Rafael Rosa Samir Selma Silas Simone Stefan Sunita Tariq Theo Ulrike Vera Victor Wanda Xavier Yara Yusuf Zoe""".split()
LAST = """Abbott Baker Castillo Dubois Eriksen Fischer Gupta Haddad Ibrahim Jansen Kowalski Larsen Mbeki Novak Ortega Petrov Quinn Rossi Santos Tanaka Ueda Vargas Weber Yilmaz Zhang""".split()
KIN = ["sister", "brother", "mother", "father", "son", "daughter", "wife", "husband", "partner", "boss", "manager", "flatmate", "neighbour", "cousin", "aunt", "uncle", "grandmother", "best friend", "colleague"]
PETS = ["dog", "cat", "rabbit", "parrot", "horse", "hamster"]
MONTHS = "January February March April May June July August September October November December".split()
DAYS = "Monday Tuesday Wednesday Thursday Friday Saturday Sunday".split()
SERVICES = """billing payments search auth notifications orders inventory catalog reporting analytics export import email scheduler gateway profile uploads media recommendations checkout ledger shipping pricing audit""".split()
CODENAMES = """falcon harbor juniper kestrel lantern maple nimbus orchid pebble quartz raven saffron tundra umber violet willow zephyr beacon cobalt drift ember fjord granite""".split()
STREETS = "Mill Oak Station Church Park River Garden Market North Castle Bridge Victoria".split()


def name(): return pick(FIRST) + (" " + pick(LAST) if chance(.4) else "")
def date(): return pick([f"{rnd.randint(1,28)} {pick(MONTHS)}", f"{pick(MONTHS)} {rnd.randint(1,28)}", f"{pick(MONTHS)} {rnd.randint(1,28)}, {rnd.randint(2015,2027)}"])
def clock(): return pick([f"{rnd.randint(1,12)}:{pick(['00','15','30','45'])} {pick(['am','pm'])}", f"{rnd.randint(6,22):02}:{pick(['00','15','30','45'])}", f"{rnd.randint(1,12)}{pick(['am','pm'])}"])
def port(): return str(rnd.choice([rnd.randint(1024, 9999), rnd.randint(1024, 9999), rnd.randint(10000, 60000)]))
def ver(): return pick([f"{rnd.randint(1,22)}.{rnd.randint(0,20)}", f"{rnd.randint(0,9)}.{rnd.randint(0,20)}.{rnd.randint(0,12)}", str(rnd.randint(8, 24))])


# -------------------------------------------------------- Wikidata categories
C = json.load(open(D / "wd_classes.json"))
BAD = re.compile(r"[^\x20-\x7e]|\d{3,}|^list|wiki", re.I)
for k, c in C.items():
    c["items"] = [i for i in c["items"] if len(i) < 40 and not re.search(r"[^\x00-\u024f]", i)]
    al = [a for a in c["aliases"] if len(a.split()) <= 4 and not BAD.search(a) and len(a) > 2 and a.upper() != a]
    head = k.split()[-1] if k.split()[-1] in ("breed", "instrument", "club", "team", "language", "database", "editor", "framework", "library", "engine", "shell", "license", "chain", "game", "series") else k
    c["names"] = [k] + [a[:1].lower() + a[1:] if a[1:2].islower() and a.split()[0] not in ("Linux", "Unix") else a for a in al][:6]
    c["head"] = head
    c["set"] = set(c["items"])
CL = list(C)
V = lambda k: pick(C[k]["items"])
# What one says of a thing of a class: (verb of the fact, verb of the question).
VERBS = {
    "association football club|basketball team": [("supports", "support"), ("is a fan of", "follow"), ("has a season ticket for", "watch every week"), ("follows", "root for")],
    "dog breed|cat breed": [("has a", "have"), ("adopted a", "have at home"), ("owns a", "own")],
    "musical instrument": [("plays the", "play"), ("is learning the", "practise"), ("takes lessons in", "take lessons in")],
    "automobile model|motorcycle model|bicycle manufacturer": [("drives a", "drive"), ("owns a", "own"), ("bought a", "get around in"), ("commutes on a", "commute with")],
    "smartphone model|camera model|video game console|watch manufacturer": [("has a", "have"), ("owns a", "own"), ("carries a", "carry"), ("bought a", "buy")],
    "big city|sovereign state": [("lives in", "live in"), ("was born in", "come from"), ("moved to", "move to"), ("is going on holiday to", "travel to next")],
    "language": [("speaks", "speak"), ("is learning", "study"), ("is fluent in", "speak well")],
    "airline": [("always flies with", "fly with"), ("has gold status with", "have status with")],
    "university": [("studied at", "go to"), ("graduated from", "graduate from")],
    "newspaper|podcast|literary work": [("reads", "read"), ("is reading", "have on the go"), ("subscribes to", "subscribe to")],
    "video game|board game": [("plays", "play"), ("is hooked on", "play in the evenings"), ("bought", "buy")],
    "television series|film": [("loves", "love"), ("is watching", "watch"), ("has seen", "like most")],
    "musical group|musical genre": [("listens to", "listen to"), ("loves", "like"), ("saw", "see live")],
    "cocktail|dish|cheese|beer brand|fruit|vegetable": [("loves", "love"), ("can't stand", "hate"), ("always orders", "order"), ("is allergic to", "avoid")],
    "sport|martial art": [("plays", "play"), ("trains in", "train in"), ("does", "do at the weekend")],
    "profession": [("works as a", "work as"), ("trained as a", "train as")],
    "bank|insurance company|mobile network operator": [("is with", "use"), ("has an account with", "have an account with"), ("switched to", "pay every month")],
    "supermarket chain|fast food restaurant chain|ride-sharing company|streaming service": [("goes to", "go to"), ("uses", "use"), ("prefers", "prefer")],
    "disease|medication": [("was diagnosed with", "have"), ("takes", "take"), ("is being treated for", "see the doctor about")],
    "houseplant|museum|airport|currency": [("likes", "like"), ("chose", "choose"), ("uses", "use most")],
}
VERB = {k: v for ks, v in VERBS.items() for k in ks.split("|")}
TECH = [k for k in CL if k not in VERB]
T_FACT = ["{H} uses {V}", "{H} runs on {V}", "{H} is built with {V}", "we use {V} for {h}", "{V} is what we use for {h}", "{h} depends on {V}", "{H} relies on {V}", "we picked {V} for {h}", "{H} settled on {V} in {M}", "all of {h} goes through {V}"]
T_Q = ["which {C} does {h} use", "what {C} do we use for {h}", "what's the {C} for {h}", "what {C} is {h} on", "which {C} did we pick for {h}", "what is {h}'s {C}", "what do we use as {C} in {h}"]
D_FACT = ["{S} uses {V}", "{S} prefers {V}", "{S} works in {V} every day", "{V} is {Sp} choice", "{S} has {V} set up on the laptop", "{S} swears by {V}", "{S} likes {V} best", "{S} relies on {V} for everything"]
D_Q = ["which {C} {do} {s} use", "what {C} {do} {s} prefer", "what's {p} {C}", "what is {p} favourite {C}", "what {C} {do} {s} work with", "which {C} {have} {s} got", "what {do} {s} use as {C}", "remind me which {C} {s} picked"]


def holder():
    """The user or someone they know: forms for facts and questions."""
    r = rnd.random()
    if r < .6:
        s = pick(["User", "User", "The user", "Developer", "I"])
        sp = {"I": "my"}.get(s, s + "'s")
        if chance(.15): return dict(id="user", S=s, Sp=sp, s="the user", p="the user's", do="does", have="has", be="is")
        return dict(id="user", S=s, Sp=sp, s="I", p="my", do="do", have="have", be="am")
    if r < .8:
        k = pick(KIN)
        return dict(id=k, S=f"User's {k}" + (f" {name()}" if chance(.3) else ""), Sp=f"User's {k}'s", s=f"my {k}", p=f"my {k}'s", do="does", have="has", be="is")
    n = pick(FIRST)
    return dict(id=n, S=n, Sp=f"{n}'s", s=n, p=f"{n}'s", do="does", have="has", be="is")


def firstperson(f):
    """"I uses" -> "I use": facts about "I" take the bare verb."""
    m = re.match(r"I (always )?([\w']+)", f)
    if not m: return f
    v = m[2]
    w = {"is": "am", "has": "have", "goes": "go", "does": "do", "relies": "rely", "carries": "carry", "was": "was"}.get(v)
    if w is None: w = v[:-1] if v.endswith("s") and v != "was" else v
    return "I " + (m[1] or "") + w + f[m.end():]


def project():
    if chance(.5):
        n = pick(SERVICES); return f"the {n} {pick(['service','service','API','app','team','worker'])}"
    return pick(CODENAMES)


def a_an(s): return re.sub(r"\b([Aa]) (?=[AEIOUaeiou])", r"\1n ", s)


TAIL_P = ["", "", "", " since {M}", " since {Y}", ", bought in {Y}", ", mostly at weekends", " for work", " and is happy with it", ", recommended by {N}", " (not negotiable)", "; asked to remember it"]
TAIL_T = ["", "", "", " since {M}", ", version {R}", ", moved there in {Y}", "; ask {N} before changing it", ", hosted in-house", " in production", " (staging too)", ", decided in {M}"]


def fill(tpl, /, **k):
    k = dict(M=pick(MONTHS), Y=str(rnd.randint(2016, 2026)), N=pick(FIRST), R=ver(), **k)
    return re.sub(r"\{(\w+)\}", lambda m: str(k[m[1]]), tpl)


def cat_fact(k, h, verb=None):
    v = V(k)
    if k in VERB:
        f = f"{h['S']} {verb or pick(VERB[k])[0]} {v}" if verb or chance(.75) else fill(pick(["{Sp} {C} is {V}", "{Sp} favourite {C} is {V}", "{V} is {Sp} {C}"]), V=v, C=pick(C[k]["names"][:2]), **h)
        t = TAIL_P
    elif "S" in h:
        f = fill(pick(D_FACT), V=v, **h); t = TAIL_P
    else:
        f = fill(pick(T_FACT), V=v, **h); t = TAIL_T
    return v, cap(a_an(firstperson(f))) + fill(pick(t)) + ("." if chance(.7) else "")


def cat_q(k, h, verb=None):
    c = pick(C[k]["names"]) if chance(.8) else C[k]["head"]
    if k in VERB:
        q = f"{pick(['what','which'])} {c} {h['do']} {h['s']} {verb or pick(VERB[k])[1]}" if verb or chance(.7) else fill(pick(D_Q), C=c, **h)
    else:
        q = fill(pick(D_Q if "S" in h else T_Q), C=c, **h)
    return ask(q)


def hint(f, k, v):
    """hippo appends what a known tool is: "X is a web framework."."""
    return f.rstrip(".") + ". " + a_an(f"{v} is a {pick(C[k]['names'][:3])}.") if chance(.3 if k in TECH else .05) else f


# Classes close enough that a thing of one could pass for the other.
NEAR = {}
for k in CL:
    w = set(k.split()) - {"software", "system", "model", "management"}
    NEAR[k] = [j for j in CL if j != k and (w & set(j.split()) or (k in TECH) == (j in TECH))]


def disjoint(a, b): return not (C[a]["set"] & C[b]["set"])


SUB = [("relational database management system", "database management system"), ("NoSQL database management system", "database management system"), ("Linux distribution", "operating system"), ("integrated development environment", "text editor"), ("web framework", "JavaScript library"), ("sport", "martial art"), ("dish", "cheese"), ("television series", "film")]
SUBS = {frozenset(x) for x in SUB}


def categories(n):
    for _ in range(n):
        k = pick(CL); 
        h = (holder() if chance(.35) else (lambda p: dict(H=p, h=p, id=p))(project())) if k in TECH else holder()
        other = lambda: (holder() if "S" in h else (lambda p: dict(H=p, h=p, id=p))(project()))
        cand = [j for j in NEAR[k] if "S" in h or j in TECH]
        near = [j for j in rnd.sample(cand, min(6, len(cand))) if disjoint(j, k) and frozenset((j, k)) not in SUBS]
        neg = [hint(*(lambda r: (r[1], j, r[0]))(cat_fact(j, h if chance(.8) else other()))) for j in near]
        # The same kind of thing, but somebody else's.
        for _ in range(3):
            o = other()
            if o["id"] != h["id"]:
                v, f = cat_fact(k, o); neg.append(hint(f, k, v))
        # The question's verb goes with the fact's: "is allergic to", "avoid".
        fv, qv = pick(VERB[k]) if k in VERB and chance(.75) else (None, None)
        if qv is None and k in VERB: q = ask(fill(pick(["what's {p} {C}", "what is {p} favourite {C}", "which {C} is {p} favourite"]), C=pick(C[k]["names"]), **h))
        else: q = cat_q(k, h, qv)
        if qv is None and k in VERB: v = V(k); f = cap(a_an(fill(pick(["{Sp} {C} is {V}", "{Sp} favourite {C} is {V}", "{V} is {Sp} favourite {C}"]), V=v, C=pick(C[k]["names"][:2]), **h))) + "."
        else: v, f = cat_fact(k, h, fv)
        add("wd_category", q, [hint(f, k, v)] if chance(.55) else [], neg)


# ------------------------------------------------------ attributes of a holder
# attribute: (value, facts, questions). {P} possessive in a fact, {p} in a question.
def money(): return pick(["$", "£", "€"]) + pick([str(rnd.randint(5, 900)), f"{rnd.randint(1,200)},000"])
PERSON = {
    "birthday": (date, ["{P} birthday is {V}", "{F} was born on {V}"], ["when is {p} birthday", "what day was {s} born", "when {do} {s} turn a year older"]),
    "shoe size": (lambda: str(rnd.randint(35, 47)), ["{P} shoe size is {V}", "{F} wears size {V} shoes"], ["what's {p} shoe size", "what size shoes {do} {s} wear"]),
    "height": (lambda: f"{rnd.randint(150,199)} cm", ["{F} is {V} tall", "{P} height is {V}"], ["how tall {be} {s}", "what's {p} height"]),
    "weight": (lambda: f"{rnd.randint(48,110)} kg", ["{F} weighs {V}", "{P} weight is {V}"], ["how much {do} {s} weigh"]),
    "dentist": (lambda: "Dr " + pick(LAST), ["{P} dentist is {V}", "{V} is {P} dentist"], ["who is {p} dentist", "who looks after {p} teeth"]),
    "doctor": (lambda: "Dr " + pick(LAST), ["{P} GP is {V}", "{V} is {P} family doctor"], ["who is {p} doctor", "what's the name of {p} GP"]),
    "accountant": (name, ["{P} accountant is {V}", "{V} does {P} taxes"], ["who is {p} accountant", "who files {p} tax return"]),
    "hairdresser": (name, ["{P} hairdresser is {V}", "{V} cuts {P} hair"], ["who cuts {p} hair", "who is {p} hairdresser"]),
    "landlord": (name, ["{P} landlord is {V}", "{F} rents from {V}"], ["who is {p} landlord", "who {do} {s} pay rent to"]),
    "rent": (lambda: money() + " a month", ["{P} rent is {V}", "{F} pays {V} in rent"], ["how much is {p} rent", "what {do} {s} pay for the flat"]),
    "salary": (money, ["{P} salary is {V}", "{F} earns {V} a year"], ["how much {do} {s} earn", "what's {p} salary"]),
    "gym": (lambda: pick(["Monday", "Tuesday", "Friday"]) + " evenings", ["{F} goes to the gym on {V}", "{P} gym night is {V}"], ["when {do} {s} go to the gym", "which evening {do} {s} work out"]),
    "bedtime": (clock, ["{F} goes to bed at {V}", "{P} bedtime is {V}"], ["what time {do} {s} go to sleep", "when {do} {s} go to bed"]),
    "wake-up time": (clock, ["{F} gets up at {V}", "{P} alarm is set for {V}"], ["what time {do} {s} wake up", "when {do} {s} get out of bed"]),
    "home address": (lambda: f"{rnd.randint(1,240)} {pick(STREETS)} {pick(['Street','Road','Lane','Avenue'])}", ["{P} address is {V}", "{F} lives at {V}"], ["what's {p} address", "where exactly {do} {s} live", "which street {be} {s} on"]),
    "car registration": (lambda: "".join(pick("ABCDEFGHKLMNPRSTVWXY") for _ in range(2)) + str(rnd.randint(10, 99)) + " " + "".join(pick("ABCDEFGHKLMNPRSTVWXY") for _ in range(3)), ["{P} number plate is {V}", "{P} car registration is {V}"], ["what's {p} number plate", "what is the registration of {p} car"]),
    "wedding date": (date, ["{F} got married on {V}", "{P} wedding was on {V}"], ["when did {s} get married", "when is {p} wedding anniversary"]),
    "passport expiry": (lambda: f"{pick(MONTHS)} {rnd.randint(2026,2036)}", ["{P} passport expires in {V}", "{P} passport is valid until {V}"], ["when does {p} passport run out", "how long is {p} passport valid"]),
    "eye colour": (lambda: pick(["brown", "green", "blue", "hazel", "grey"]), ["{F} has {V} eyes", "{P} eyes are {V}"], ["what colour are {p} eyes"]),
    "blood type": (lambda: pick(["A", "B", "AB", "O"]) + pick([" positive", " negative"]), ["{P} blood type is {V}", "{F} is blood group {V}"], ["what's {p} blood group", "what blood type {be} {s}"]),
    "commute": (lambda: f"{rnd.randint(10,90)} minutes", ["{P} commute takes {V}", "{F} needs {V} to get to the office"], ["how long is {p} commute", "how long does it take {o} to get to work"]),
    "first job": (lambda: a_an("a " + V("profession")), ["{P} first job was as {V}", "{F} started out as {V}"], ["what was {p} first job", "how did {s} start {p} career"]),
    "pet name": (lambda: pick(["Biscuit", "Mango", "Pickles", "Ziggy", "Nugget", "Olive", "Bandit", "Clover"]), ["{P} {pet} is called {V}", "{F} has a {pet} named {V}"], ["what's {p} {pet} called", "what is the name of {p} {pet}"]),
    "employer": (lambda: pick(LAST) + " " + pick(["Labs", "Systems", "Foods", "Logistics", "& Sons", "Health", "Energy"]), ["{F} works at {V}", "{F} joined {V} in {Y}"], ["where {do} {s} work", "which company {do} {s} work for", "who {do} {s} work for"]),
    "team size": (lambda: str(rnd.randint(3, 40)), ["{F} manages a team of {V} people", "{P} team has {V} people"], ["how many people are in {p} team", "how big is {p} team"]),
}
FRIDGE = lambda: pick(["#", ""]) + "%06X" % rnd.randrange(1 << 24)
PROJ = {
    "port": (port, ["{F} listens on port {V}", "{F} runs on port {V}", "port {V} is used by {f}"], ["which port does {f} use", "what port is {f} on", "where does {f} listen"]),
    "owner": (name, ["{V} owns {f}", "{F} is owned by {V}", "the owner of {f} is {V}"], ["who owns {f}", "who is responsible for {f}", "who do I ask about {f}"]),
    "deploy day": (lambda: pick(DAYS), ["{F} is deployed every {V}", "deploys of {f} go out on {V}"], ["when is {f} deployed", "which day does {f} ship"]),
    "repo": (lambda: f"{pick(CODENAMES)}/{pick(SERVICES)}-{pick(['core','api','web'])}", ["{P} repository is {V}", "the code of {f} lives in {V}"], ["where is the code for {f}", "which repo is {f} in"]),
    "timeout": (lambda: f"{rnd.randint(2,120)} seconds", ["requests to {f} time out after {V}", "{P} timeout is {V}"], ["what's the timeout for {f}", "how long before a request to {f} fails"]),
    "memory limit": (lambda: pick(["256 MB", "512 MB", "1 GB", "2 GB", "4 GB", "8 GB"]), ["{F} is capped at {V} of memory", "{P} memory limit is {V}"], ["how much memory can {f} use", "what's the RAM limit of {f}"]),
    "region": (lambda: f"{pick(['us','eu','ap','sa'])}-{pick(['east','west','central','south'])}-{rnd.randint(1,3)}", ["{F} is hosted in {V}", "{F} runs in {V}"], ["which region is {f} in", "where is {f} hosted"]),
    "log retention": (lambda: f"{rnd.randint(3,120)} days", ["{P} logs are kept for {V}", "logs of {f} are deleted after {V}"], ["how long do we keep the logs of {f}", "what's the log retention for {f}"]),
    "backup time": (clock, ["{F} is backed up at {V}", "backups of {f} start at {V}"], ["when is {f} backed up", "what time do the backups of {f} run"]),
    "test command": (lambda: pick(["make", "npm run", "just", "yarn", "tox -e", "cargo"]) + " " + pick(["test", "check", "unit", "test-all", "verify"]), ["run {f} tests with `{V}`", "`{V}` runs the tests of {f}"], ["how do I test {f}", "what's the command for {f} tests"]),
    "start command": (lambda: pick(["make", "npm run", "just", "yarn", "docker compose up"]) + " " + pick(["dev", "start", "serve", "local"]), ["start {f} locally with `{V}`", "`{V}` starts {f} on a laptop"], ["how do I run {f} locally", "how do I start {f}"]),
    "coverage": (lambda: f"{rnd.randint(50,98)}%", ["{F} needs at least {V} test coverage", "the coverage gate of {f} is {V}"], ["what test coverage does {f} need", "how much of {f} has to be covered by tests"]),
    "version": (ver, ["{F} is at version {V}", "the current release of {f} is {V}"], ["what version is {f} at", "what's the latest release of {f}"]),
    "default branch": (lambda: pick(["main", "master", "develop", "trunk", "next"]), ["{P} default branch is {V}", "branch off {V} in {f}"], ["which branch do I start from in {f}", "what's the default branch of {f}"]),
    "alerts channel": (lambda: f"#{pick(SERVICES)}-{pick(['alerts','ops','oncall','help'])}", ["alerts from {f} go to {V}", "{F} posts its alerts in {V}"], ["where do alerts from {f} go", "which channel gets the alarms of {f}"]),
    "rate limit": (lambda: f"{pick([10,20,50,100,300,500,1000])} requests per {pick(['second','minute'])}", ["{F} allows {V}", "{P} rate limit is {V}"], ["what's the rate limit on {f}", "how often can a client call {f}"]),
    "secret location": (lambda: pick(["the vault", "Vault under secret/", "the team password store", "a sealed file in ops/"]), ["{P} API key is kept in {V}", "credentials for {f} are in {V}"], ["where are the credentials for {f}", "where do I find the API key of {f}"]),
    "colour": (FRIDGE, ["{P} brand colour is {V}", "the primary colour of {f} is {V}"], ["what's the brand colour of {f}", "which hex code does {f} use"]),
    "budget": (money, ["{P} monthly budget is {V}", "{F} may cost at most {V} a month"], ["what's the budget for {f}", "how much can {f} cost per month"]),
    "deadline": (date, ["{F} has to launch by {V}", "the deadline for {f} is {V}"], ["when is {f} due", "what's the deadline for {f}"]),
    "table count": (lambda: str(rnd.randint(4, 220)), ["{P} database has {V} tables", "there are {V} tables in the database of {f}"], ["how many tables does {f} have"]),
}
# Attributes whose facts answer each other's questions.
CONF = [{"home address", "employer"}, {"region", "repo"}, {"wake-up time", "bedtime"}, {"budget", "rent"}, {"start command", "test command"}, {"owner", "alerts channel"}, {"region", "port"}, {"deploy day", "deadline"}, {"test command", "coverage"}]


def attr_fact(a, h, person, tail=True):
    val, facts, _ = (PERSON if person else PROJ)[a]
    v = val()
    if person:
        f = fill(pick(facts), V=v, P=h["Sp"], F=h["S"], pet=h["pet"], **{k: x for k, x in h.items() if k not in ("pet",)})
        f = firstperson(f)
    else:
        f = fill(pick(facts), V=v, P=h["h"] + "'s", F=h["h"], f=h["h"])
    f = cap(f)
    if tail and chance(.3):
        f += fill(pick(["", " (confirmed in {M})", ", as of {M} {Y}", ", {N} said so", "; it changed in {Y}"]))
    return v, f + ("." if chance(.7) else "")


def attr_q(a, h, person):
    q = pick((PERSON if person else PROJ)[a][2])
    if person:
        return ask(fill(q, o={"I": "me"}.get(h["s"], h["s"]), **h))
    return ask(fill(q, f=h["h"]))


def attributes(n):
    for _ in range(n):
        person = chance(.5)
        A = PERSON if person else PROJ
        def hold():
            if not person:
                p = project(); return dict(h=p, id=p)
            return dict(holder(), pet=pick(PETS))
        h, a = hold(), pick(list(A))
        clash = {x for c in CONF if a in c for x in c}
        neg = []
        for b in rnd.sample(list(A), 6):
            if b != a and b not in clash:
                f = attr_fact(b, h, person)[1]
                if chance(.25):
                    b2 = pick([x for x in A if x != a and x not in clash and x != b])
                    f = f.rstrip(".") + pick([" and ", "; ", ". "]) + attr_fact(b2, h, person, False)[1]
                neg.append(f)
        for _ in range(3):
            o = hold()
            if o["id"] != h["id"]:
                neg.append(attr_fact(a, o, person)[1])
        if not person and chance(.4):
            k = pick(TECH); neg.append(cat_fact(k, dict(H=h["h"], h=h["h"]))[1])
        pos = attr_fact(a, h, person)[1]
        if chance(.25):
            b2 = pick([x for x in A if x != a])
            two = [pos.rstrip("."), attr_fact(b2, h, person, False)[1].rstrip(".")]
            rnd.shuffle(two)
            pos = pick([" and ", "; ", ". "]).join(two) + "."
        q = attr_q(a, h, person)
        if chance(.55): add("attribute", q, [pos], neg)
        else: add("attribute", q, [], neg)


# ---------------------------------------------------------------- WikiSQL (BSD-3)
def wikisql(limit):
    T = {}
    for l in open(D / "wikisql/data/train.tables.jsonl"):
        x = json.loads(l); T[x["id"]] = x
    rows = [json.loads(l) for l in open(D / "wikisql/data/train.jsonl")]
    rnd.shuffle(rows)
    tabs, done = list(T.values()), 0

    def say(t, row, cols, subj=None):
        cell = lambda c: tidy(str(row[c]))
        hd = lambda c: tidy(t["header"][c])
        where = tidy(str(t.get("section_title") or t.get("page_title") or ""))
        s = rnd.random()
        if subj is not None and s < .6:
            rest = [c for c in cols if c != subj]
            if not rest: return None
            f = f"{cell(subj)}: " if chance(.4) else f"For {hd(subj)} {cell(subj)}, "
            return f + pick([", ", "; ", " and "]).join(pick([f"{hd(c)} is {cell(c)}", f"the {hd(c)} was {cell(c)}", f"{hd(c)} {cell(c)}"]) for c in rest) + "."
        f = pick(["; ", ", "]).join(f"{hd(c)}: {cell(c)}" for c in cols)
        return (where + ". " if where and chance(.3) and where != "None" else "") + f + "."
    for r in rows:
        if done >= limit: break
        t, sql = T[r["table_id"]], r["sql"]
        if sql["agg"] or not sql["conds"] or any(c[1] for c in sql["conds"]): continue
        q = tidy(r["question"])
        if not 4 <= len(q.split()) <= 22: continue
        norm = lambda v: str(v).strip().lower()
        ok = [x for x in t["rows"] if all(norm(x[c]) == norm(v) for c, _, v in sql["conds"])]
        if len(ok) != 1 or not str(ok[0][sql["sel"]]).strip(): continue
        row, sel, cs = ok[0], sql["sel"], [c[0] for c in sql["conds"]]
        if sel in cs or len(t["header"]) < 3: continue
        free = [c for c in range(len(t["header"])) if c != sel and c not in cs and str(row[c]).strip()]
        rnd.shuffle(free)
        extra = free[:rnd.randint(0, 3)]
        mix = lambda cols: rnd.sample(cols, len(cols))
        pos = say(t, row, mix(cs + [sel] + extra), cs[0])
        neg = []
        if free: neg.append(say(t, row, mix(cs + free[:rnd.randint(1, 3)]), cs[0]))       # the answer is left out
        if len(free) > 3: neg.append(say(t, row, mix(cs + free[3:6]), cs[0]))
        for x in rnd.sample(t["rows"], min(4, len(t["rows"]))):                           # another row
            if x is not row and norm(x[cs[0]]) != norm(row[cs[0]]):
                neg.append(say(t, x, mix(cs + [sel] + extra), cs[0]))
        o = pick(tabs)
        if o["rows"]: neg.append(say(o, pick(o["rows"]), list(range(min(4, len(o["header"]))))))
        neg = [x for x in neg if x and len(x) < 400]
        if not pos or len(pos) > 400: continue
        add("wikisql", q, [pos] if chance(.55) else [], neg, 7)
        done += 1


# ------------------------------------------------- SimpleQuestions-Wikidata (CC BY 3.0)
P = {"P19": ["{s} was born in {o}", "{s}'s birthplace is {o}"], "P20": ["{s} died in {o}"], "P136": ["{s} is {o}", "{s}'s genre is {o}"], "P27": ["{s} is a citizen of {o}", "{s}'s nationality: {o}"], "P21": ["{s} is {o}"],
     "P495": ["{s} comes from {o}", "{s} was made in {o}"], "P413": ["{s} plays as a {o}", "{s}'s position is {o}"], "P364": ["{s} is in {o}", "the original language of {s} is {o}"], "P175": ["{s} is performed by {o}", "{o} recorded {s}"],
     "P106": ["{s} is a {o}", "{s} works as a {o}"], "P57": ["{s} was directed by {o}", "{o} directed {s}"], "P264": ["{s} is signed to {o}", "{s} was released on {o}"], "P404": ["{s} can be played in {o} mode"], "P58": ["{o} wrote the screenplay of {s}"],
     "P509": ["{s} died of {o}"], "P17": ["{s} is in {o}"], "P50": ["{o} wrote {s}", "{s} is a book by {o}"], "P86": ["{o} composed {s}", "the music of {s} is by {o}"], "P162": ["{s} was produced by {o}"], "P131": ["{s} is located in {o}"],
     "P140": ["{s}'s religion is {o}"], "P607": ["{s} fought in {o}"], "P40": ["{o} is a child of {s}"], "P1303": ["{s} plays the {o}"], "P123": ["{s} was published by {o}"], "P196": ["{s} is a {o}"], "P172": ["{s} is {o} by ethnicity"],
     "P178": ["{o} developed {s}"], "P170": ["{o} created {s}"], "P276": ["{s} is in {o}"], "P31": ["{s} is a {o}"], "P272": ["{s} was produced by {o}"]}


def simple(limit):
    L = json.load(open(D / "wd_labels.json"))
    F, Q = collections.defaultdict(list), []
    for l in open(D / "sq/annotated_wd_data_train_answerable.txt"):
        s, p, o, q = l.rstrip("\n").split("\t")
        p2, a, b = ("P" + p[1:], o, s) if p[0] == "R" else (p, s, o)
        if p2 in P and a in L and b in L:
            F[a].append((p2, b)); F[b].append((p2, a)) if False else None
            Q.append((q, s, a, p2, b))
    by_p = collections.defaultdict(list)
    for a, x in F.items():
        for p2, b in x: by_p[p2].append((a, b))
    say = lambda a, p, b: cap(pick(P[p]).replace("{s}", L[a]).replace("{o}", L[b])) + ("." if chance(.8) else "")
    rnd.shuffle(Q)
    for q, topic, a, p, b in Q[:limit]:
        neg = [say(x, p, y) for x, y in rnd.sample(by_p[p], min(5, len(by_p[p]))) if topic not in (x, y) and a != x]
        neg += [say(a, p2, y) for p2, y in F[a] if p2 != p and {p, p2} not in ({"P19", "P20"}, {"P17", "P131"}, {"P131", "P276"})]
        # The same topic, another relation: a fact with the topic's name in it.
        p3 = pick([x for x in P if x not in (p, "P31", "P106", "P21", "P17", "P131", "P276", "P495", "P27", "P136", "P364")])
        neg.append(say(topic, p3, pick(by_p[p3])[1])) if by_p[p3] else None
        p4 = pick(list(by_p)); neg.append(say(*(lambda z: (z[0], p4, z[1]))(pick(by_p[p4]))))
        if topic == a or chance(.3): add("simplequestions", ask(q), [say(a, p, b)] if chance(.6) else [], neg, 7)


# -------------------------------- questions no memory answers: CLINC150, OASST1
STOP = set("a an the i my me you your to of in on for is are was do does did can could what which who how when where why it that this and or with be have has if there any some about from at".split())
def stems(s): return {w[:5] for w in re.findall(r"[a-z]{3,}", s.lower())} - STOP


def questions():
    """CLINC150 requests and OASST1 prompts (written by people)."""
    c = pd.read_parquet(D / "clinc/plus.parquet").text.tolist()
    o = pd.read_parquet(D / "oasst/train.parquet")
    o = o[(o.lang == "en") & (o.role == "prompter") & (~o.synthetic) & (~o.deleted)].text.tolist()
    o = [tidy(x) for x in o if 4 <= len(x.split()) <= 25 and "\n" not in x]
    rnd.shuffle(c); rnd.shuffle(o)
    return c, o


def unrelated(n_clinc, n_oasst):
    pool = [d for g in groups if g["src"] in ("wd_category", "attribute") for d in g["docs"]]
    pool = list(dict.fromkeys(pool)); rnd.shuffle(pool); pool = pool[:60000]
    ix = collections.defaultdict(list)
    for i, d in enumerate(pool):
        for w in stems(d): ix[w].append(i)
    c, o = questions()
    for src, qs in (("clinc", c[:n_clinc]), ("oasst", o[:n_oasst])):
        for q in qs:
            neg = [pick(pool) for _ in range(4)]
            # Facts that share one word, and only one, with the question.
            for w in sorted(stems(q), key=lambda w: len(ix[w]) or 1e9)[:4]:
                for i in rnd.sample(ix[w], min(3, len(ix[w]))):
                    if len(stems(pool[i]) & stems(q)) == 1: neg.append(pool[i])
            # A question about the asker may well be answered by a personal fact.
            if re.search(r"\b(my|i|i'm|i've|me)\b", q.lower()):
                neg = [d for d in neg if not re.match(r"(The user|User|Developer|I|My)\b", d)]
            add(src, q if src == "oasst" else ask(q), [], neg, 7)


# ------------------------------ pairs only for keeping the original's scores
def keep(n):
    o = pd.read_parquet(D / "oasst/train.parquet")
    o = o[(o.lang == "en") & (o.role == "prompter") & (~o.synthetic) & (~o.deleted)].text.tolist()
    o = [tidy(x) for x in o if 5 <= len(x.split()) <= 120]
    out = []
    dial = json.load(open(D / "tm1/self.json")) + json.load(open(D / "tm1/woz.json"))
    rnd.shuffle(dial)
    turns, qs = [], []
    for d in dial[:9000]:
        u = [(pick(FIRST), tidy(x["text"])) for x in d["utterances"]]
        a, b = pick(FIRST), pick(FIRST)
        t = [f"{(a if x['speaker'] == 'USER' else b)}: {tidy(x['text'])}" for x in d["utterances"]]
        long = [x for x in t if len(x.split()) > 5]
        if len(long) < 4: continue
        turns += long
        for x in t:
            if x.endswith("?") and 5 <= len(x.split()) <= 25 and chance(.3):
                q = x.split(": ", 1)[1]; qs.append(q)
                rest = [y for y in long if y != x]; out += [(q, y) for y in rnd.sample(rest, min(4, len(rest)))]
    docs = turns[:80000] + o
    ix = collections.defaultdict(list)
    for i, d in enumerate(docs):
        for w in stems(d): ix[w].append(i)
    short = [x for x in o if len(x.split()) <= 22]
    gq = [g["q"] for g in groups if g["src"] in ("wikisql", "simplequestions", "clinc")]
    for q in rnd.sample(short, min(5000, len(short))) + rnd.sample(gq, min(9000, len(gq))) + rnd.sample(qs, min(4000, len(qs))):
        w = [w for w in stems(q) if ix[w]]
        w.sort(key=lambda w: len(ix[w]))
        for x in w[:3]:
            out += [(q, docs[i]) for i in rnd.sample(ix[x], min(2, len(ix[x]))) if docs[i] != q]
        out.append((q, pick(docs)))
    rnd.shuffle(out)
    return out[:n]


if __name__ == "__main__":
    categories(26000); attributes(26000); wikisql(26000); simple(14000); unrelated(8000, 8000)
    rnd.shuffle(groups)
    with open(OUT / "groups.jsonl", "w") as f:
        for g in groups: f.write(json.dumps(g, ensure_ascii=False) + "\n")
    pairs = keep(150000)
    with open(OUT / "keep.jsonl", "w") as f:
        for p in pairs: f.write(json.dumps(p, ensure_ascii=False) + "\n")
    print(len(groups), "groups", collections.Counter((g["src"], bool(sum(g["labels"]))) for g in groups), len(pairs), "pairs to keep")
