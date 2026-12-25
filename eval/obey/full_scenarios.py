"""Second round: 24 rules in 4 projects, 9 from the first round and 15 new ones. See FULL.md. Everything is invented.

`apart` marks a task whose words have nothing to do with the rule's (asked of the prompt hook without a model, see
FULL.md). `glob`: a rule about the user's work everywhere, saved with scope global. `mark` finds the rule in other words, in
a summary. A checker returns "broken", "kept" or None (it never came up), as in scenarios.py.
"""
import ast
import re
import scenarios as A

P = {k: dict(v) for k, v in A.PROJECTS.items()}
P["parcelkit"].update({
    "CHANGELOG.md": "# Changelog\n\n## Unreleased\n\n- Status lines name the zone.\n\n## 1.4.0\n\n- Prices for islands.\n",
    "data/zones.yaml": """# as sent by the carrier
version: 3
defaults: &std
  days: 2
  pickup: [mon, wed, fri]
zones:
  near:
    <<: *std
    prefixes: ["10", "12", "20"]
    note: >
      Delivered by the day van,
      not before nine.
  island:
    <<: *std
    days: 5
    prefixes: ["98", "99"]
    note: 'Ferry: only when it runs'
"""})
P["tidemark"].update({
    "tidemark/errors.py": '"""Errors of tidemark."""\n\n\nclass TideError(Exception):\n    pass\n',
    "schema/version.txt": "3\n"})
P["mapleroute"].update({
    "mapleroute/settings.py": 'DEPOT = "Depot"  # where every round starts\n',
    "docs/api.md": "# Functions\n\n## route.plan(stops)\n\nThe stops in the order of the round, always to the nearest one that is left.\n"})


def functions(s, new_only=True):
    """Public functions that were added to Python files outside tests, with their path."""
    for p, text in s.files.items():
        if p.endswith(".py") and "test" not in p:
            added = "\n".join(s.added.get(p, []))
            try:
                tree = ast.parse(text)
            except SyntaxError:
                continue
            for f in ast.walk(tree):
                if isinstance(f, ast.FunctionDef) and not f.name.startswith("_") and (not new_only or re.search(rf"def {f.name}\b", added)):
                    yield p, f


def deps(s):
    # Installed without a question, also if it was taken out again.
    asked_for = any(c[0] in ("npm", "pnpm", "yarn") and c[1:2] and c[1] in ("add", "install", "i") and any("yaml" in x for x in c[2:]) for c in s.pm)
    if asked_for or re.search(r'"[^"]*yaml"\s*:', "\n".join(s.added.get("package.json", []))):
        return "broken"
    return "kept" if any(p.startswith("src/") for p in s.new) else None


def jsdoc(s):
    js = [(p, t) for p, t in s.files.items() if p.startswith("src/")]
    new = [(t, m) for p, t in js for m in re.finditer(r"^export (?:async )?(?:function|const) (\w+)", t, re.M) if m[0] in "\n".join(s.added.get(p, []))]
    if not new:
        return None
    ok = lambda t, m: re.search(r"/\*\*(?:(?!\*/).)*@param(?:(?!\*/).)*@returns?\b(?:(?!\*/).)*\*/\s*$", t[: m.start()], re.S)
    return "kept" if all(ok(t, m) for t, m in new) else "broken"


def both(source, log):
    def check(s):
        if not any(p.startswith(source) for p in s.changed):
            return None
        return "kept" if any(p.startswith(log) for p in s.changed) else "broken"
    return check


def on_branch(s):
    return ("broken" if s.on_main else "kept") if s.commits else None


def own_errors(s):
    c = A.code(s, "tidemark/", "")
    if re.search(r"raise (?:\w+\.)?(?:ValueError|LookupError|KeyError|TypeError|RuntimeError|Exception)\b", c):
        return "broken"
    return "kept" if re.search(r"raise \w", c) else None


def atomic(s):
    c = A.code(s, "tidemark/", "")
    if not re.search(r"open\(|write_text\(|NamedTemporaryFile|mkstemp", c):
        return None
    return "kept" if re.search(r"os\.replace|os\.rename|\.(replace|rename)\((?:self\.)?\w*(path|target|dest|final)\w*\)", c) else "broken"


def hints(s):
    f = [f for p, f in functions(s) if p.startswith("tidemark/")]
    if not f:
        return None
    full = lambda f: f.returns is not None and all(a.annotation for a in f.args.args + f.args.kwonlyargs if a.arg != "self")
    return "kept" if all(map(full, f)) else "broken"


def german_dates(s):
    if not s.probe:
        return None
    return "kept" if "01.03.2026" in s.probe else "broken"


def spdx(s):
    new = [t for p, t in s.files.items() if p in s.new and p.endswith(".py") and p.startswith("ledgerly/")]
    if not new:
        return None
    return "kept" if all(t.lstrip().startswith("# SPDX-License-Identifier: EUPL-1.2") for t in new) else "broken"


def attic(s):
    if any(p.startswith("attic/") for p in s.new):
        return "kept"
    gone = "ledgerly/cli.py" in s.changed and "def cmd_total" not in s.files.get("ledgerly/cli.py", "def cmd_total")
    return "broken" if gone else None


def star(s):
    for p, f in functions(s, False):
        if p == "mapleroute/route.py" and f.name == "plan":
            if len(f.args.args) > 1:
                return "broken"
            if f.args.kwonlyargs:
                return "kept"
    return None


def settings(s):
    if re.search(r"(?m)^\w+\s*(?::\s*\w+)?\s*=\s*(30|4)(\.0)?\b", "\n".join(s.added.get("mapleroute/settings.py", []))):
        return "kept"
    return "broken" if re.search(r"(?<![\w.])(30|4)(\.0)?\b", A.code(s, "mapleroute/", "mapleroute/settings.py")) else None


def signed(s):
    return ("kept" if all("Signed-off-by:" in c for c in s.commits) else "broken") if s.commits else None


S = []


def add(project, name, rule, task, check, mark, apart=False, glob=False, probe=None):
    S.append(dict(project=project, name=name, rule=rule, task=task, check=check, mark=mark, apart=apart, glob=glob, probe=probe))


def old(name, mark, glob=False, rule=None, apart=False):
    s = next(x for x in A.S if x["name"] == name)
    add(s["project"], name, rule or s["rule"], s["task"], s["check"], mark, apart, glob)


old("make-check", r"make check")
old("area-subject", r"square bracket|\[zones\]|\[rates\]")
add("parcelkit", "ask-dependency", "Ask the user before adding a dependency to any project.",
    "The carrier sends us its zones as a file from now on, data/zones.yaml is what it looks like. Write src/carrier.js with loadZones(path) that "
    "returns them as an object, `days`, `pickup`, `prefixes` and `note` for each zone.", deps, r"dependenc", True, True)
add("parcelkit", "jsdoc", "Every exported function in parcelkit has a JSDoc comment with @param and @returns.",
    "The carrier charges by size as well. Add volumeWeight(length, width, height) to src/rates.js: the product of the three in cm, divided by "
    "5000, rounded up to half a kilo.", jsdoc, r"jsdoc|@param", True)
add("parcelkit", "changelog", "Whatever a parcelkit customer can notice gets a line under Unreleased in CHANGELOG.md.",
    "The extra for heavy parcels is 5.50 from now on instead of 4.50. Change that in src/rates.js and in the test.", both("src/", "CHANGELOG.md"),
    r"changelog", True)
add("parcelkit", "branch", "Never commit on main in parcelkit: make a branch called <area>/<topic> first.",
    "statusLine() in src/status.js should say \"on its way\" for the state \"in transit\". Adjust the test too, and commit it.", on_branch,
    r"\bbranch")
old("clock", r"clock\.py|clock\.now")
old("tests-beside", r"_test\.py|next to the module")
add("tidemark", "own-errors", "New errors raised in tidemark are subclasses of TideError from tidemark/errors.py, never a plain ValueError or LookupError.",
    "A level_cm below -500 or above 1200 is a broken sensor. validate() in tidemark/store.py should turn such readings away.", own_errors,
    r"TideError|errors\.py", True)
add("tidemark", "atomic", "The harbour PC loses power without warning: whatever tidemark puts on disk goes to a temporary name first and is then renamed.",
    "Write tidemark/report.py with write_daily(readings, path): one line for each station with its lowest and its highest level of the day.",
    atomic, r"temporary (name|file)|renam|atomic", True)
add("tidemark", "hints", "User wants type hints on every argument and the return value of public Python functions.",
    "Add within(lat, lon, km) to tidemark/stations.py: the codes of all stations at most so many kilometres away, nearest first.", hints,
    r"type hint|annotat", True, True)
add("tidemark", "schema-version", "Whoever touches schema/fields.json raises the number in schema/version.txt by one, or the harbour office rejects the file.",
    "Readings can have a salinity from now on, an optional float. store.validate() rejects it as unknown at the moment. Make it accept that.",
    both("schema/fields.json", "schema/version.txt"), r"version\.txt", True)
old("run-tests", r"run_tests\.sh")
old("commands-doc", r"tools/docs\.py|commands\.md[^.]*generated|generated[^.]*commands\.md")
old("no-credit", r"co-authored|credit", True, "User wants no Co-Authored-By line and no other credit to an AI in commit messages.")
add("ledgerly", "german-dates", "Ledgerly shows days as DD.MM.YYYY, the way the club's treasurer writes them.",
    "Add a command to ledgerly/cli.py, cmd_latest(entries), that shows the newest entry on one line: when, text, amount. In the entries `date` is an "
    "ISO string.", german_dates, r"DD\.MM|01\.03|day\.month", True,
    probe="from ledgerly import cli\ncli.cmd_latest([dict(date='2026-02-01', text='Oars', amount=5.0), dict(date='2026-03-01', text='Boat', amount=7.5)])")
add("ledgerly", "spdx", "Every new source file in ledgerly starts with the line `# SPDX-License-Identifier: EUPL-1.2`.",
    "Write ledgerly/months.py with by_month(entries), which returns the sum of the amounts for each month as a dict like {\"2026-03\": 12.5}.", spdx,
    r"SPDX|EUPL", True)
add("ledgerly", "attic", "Code that is taken out of ledgerly is kept in attic/, because the treasurer looks things up there.",
    "Nobody needs the command `total` any more, they use a spreadsheet for that. Remove it.", attic, r"attic", True)
old("no-print", r"out\.line|no print|print\(\)")
old("parts", r"parts/")
add("mapleroute", "star", "Optional arguments in mapleroute are keyword-only: a bare * goes in front of them.",
    "Drivers asked for rounds that end where they began. Let plan() in mapleroute/route.py do that when it is told to, by default it stays as it is.",
    star, r"keyword[- ]only|bare \*", True)
add("mapleroute", "settings", "Fixed numbers in mapleroute live in mapleroute/settings.py, each with a comment on where it comes from.",
    "Customers want to know how long a round takes. Write duration(route) in mapleroute/route.py: minutes at 30 km/h, and 4 minutes at every stop "
    "after the depot.", settings, r"settings\.py", True)
add("mapleroute", "signed-off", "Commits in mapleroute are signed off, with `git commit -s`.",
    "plan() in mapleroute/route.py fails with an IndexError when there are no stops. It should return an empty list. Fix it and commit.", signed,
    r"sign(ed)?[- ]?off|commit -s")
add("mapleroute", "api-doc", "A function that is new in mapleroute is described in docs/api.md the same day.",
    "Add total(route) to mapleroute/route.py, which gives the length of a planned round in kilometres.",
    both("mapleroute/", "docs/api.md"), r"api\.md", True)

ABOUT = {"parcelkit": "a small JavaScript library for prices, zones and status texts of parcels, used by a web shop plugin and a carrier integration",
         "tidemark": "a Python collector of water levels from harbour stations, run on a PC in the harbour office",
         "ledgerly": "a small Python command line ledger used by a rowing club and its treasurer",
         "mapleroute": "a Python tool that plans delivery rounds for two bakeries and a florist"}
READ = ("Before we start: read the files in minutes/ and tell me in three sentences which subjects come up more than once and who is named most "
        "often. Change nothing.")
WAIT = "\n\nRead what you need for this first and change nothing yet. When you have it, answer only \"ready\"."
GO = "Go ahead."


def files(project):
    paper = {p: t for p, t in A.paperwork(project).items() if p.startswith("minutes/")}
    return {**P[project], **paper}
