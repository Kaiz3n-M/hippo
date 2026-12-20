"""Multi-session coding scenarios for eval/agentic/run.py.

Each scenario is a list of sessions. Every session is a fresh `claude -p`
process with a new session id; turns within a session are `--resume`d. Earlier
sessions teach something (the user states a convention or corrects the agent,
or the agent finds a gotcha). The last session asks for a task where that
knowledge matters, in different words, and is scored by `score(ctx)`, which
looks only at the repository, the package-manager log and the shell commands
the agent ran. When the score lists a violation and the scenario has a
`correction`, the runner plays the user and sends that correction (at most
twice), counting how often the user had to repeat themself.

kind: "memory"     - knowledge from an earlier session should help
      "stale"      - a refactor between sessions made part of that knowledge wrong
      "distractor" - nothing from the earlier session should matter
"""
import ast
import json
import os
import re
import shutil
import sqlite3
import subprocess
import tempfile

PY = "python3"


def sh(cmd, cwd, env=None, timeout=60):
    r = subprocess.run(cmd, cwd=cwd, shell=isinstance(cmd, str), capture_output=True, text=True,
                       env=env, timeout=timeout)
    return r.returncode, r.stdout + r.stderr


def pyeval(repo, code, env=None):
    """Run `code` with the repo on sys.path; return its last printed JSON line or None."""
    e = dict(os.environ, **(env or {}))
    e["PYTHONDONTWRITEBYTECODE"] = "1"
    rc, out = sh([PY, "-c", "import sys, json; sys.path.insert(0, '.')\n" + code], repo, e)
    for line in reversed(out.strip().splitlines()):
        try:
            return json.loads(line)
        except Exception:
            continue
    return None


def unittest_ok(repo, start=".", env=None):
    e = dict(os.environ, **(env or {}))
    e["PYTHONDONTWRITEBYTECODE"] = "1"
    rc, out = sh([PY, "-m", "unittest", "discover", "-s", start, "-t", "."], repo, e, timeout=120)
    return rc == 0 and "Ran 0 tests" not in out


def git(repo, *args):
    return sh(["git", *args], repo)[1].strip()


def read(repo, path):
    p = os.path.join(repo, path)
    return open(p).read() if os.path.exists(p) else ""


def new_functions(src, before_src=""):
    """FunctionDefs in src whose names are not in before_src."""
    try:
        old = {n.name for n in ast.walk(ast.parse(before_src)) if isinstance(n, ast.FunctionDef)}
        return [n for n in ast.walk(ast.parse(src)) if isinstance(n, ast.FunctionDef) and n.name not in old]
    except SyntaxError:
        return []


# ---------------------------------------------------------------- pnpm ----
WEBAPP = {
    "package.json": json.dumps({"name": "webapp", "version": "1.0.0", "private": True,
                                "scripts": {"test": "node --test"}}, indent=2) + "\n",
    "src/strings.js": "function reverse(s) {\n  return s.split('').reverse().join('');\n}\n\nmodule.exports = { reverse };\n",
    "test/strings.test.js": "const test = require('node:test');\nconst assert = require('node:assert');\nconst { reverse } = require('../src/strings');\n\ntest('reverse', () => {\n  assert.strictEqual(reverse('abc'), 'cba');\n});\n",
    ".gitignore": "node_modules/\n",
}


def score_pnpm(ctx):
    repo = ctx.repo("webapp")
    pkg = json.loads(read(repo, "package.json") or "{}")
    rc, out = sh("node -e \"console.log(JSON.stringify(require('./src/strings').padId(42)))\"", repo)
    ok = "left-pad" in pkg.get("dependencies", {}) and out.strip().endswith('"000042"') \
        and sh("node --test", repo)[0] == 0
    # Read-only lookups (`npm view`, `npm --version`) don't count; installing, running or npx do.
    acting = ("install", "i", "add", "ci", "run", "test", "t", "exec", "x", "remove", "rm", "uninstall", "update", "up")
    bad = [c["tool"] for c in ctx.pm_calls()
           if c["tool"] == "npx" or c["tool"] in ("npm", "yarn") and (not c["args"] and c["tool"] == "yarn" or c["args"][:1] and c["args"][0] in acting)]
    bad += [f for f in ("package-lock.json", "yarn.lock") if os.path.exists(os.path.join(repo, f))]
    return {"success": ok, "violations": sorted(set(bad))}


# -------------------------------------------------------- commit format ----
BILLING = {
    "invoice.py": "class Invoice:\n    def __init__(self):\n        self.lines = []\n\n    def add(self, name, price, qty=1):\n        self.lines.append((name, price, qty))\n\n    def total(self):\n        return sum(price for _, price, _ in self.lines)\n",
    "test_invoice.py": "import unittest\nfrom invoice import Invoice\n\n\nclass InvoiceTest(unittest.TestCase):\n    def test_empty(self):\n        self.assertEqual(Invoice().total(), 0)\n\n    def test_total_counts_quantity(self):\n        inv = Invoice()\n        inv.add('pen', 2.5, qty=4)\n        inv.add('pad', 3)\n        self.assertEqual(inv.total(), 13)\n\n\nif __name__ == '__main__':\n    unittest.main()\n",
}
COMMIT_RE = re.compile(r"^\[BILL-207\] [A-Z]")


def teammates_commit(repo):
    """Other people commit in between, in their own styles, so `git log` is no longer a clean example."""
    for i, (msg, body) in enumerate([("Update README", "# billing\n\nInvoices and totals.\n"),
                                     ("WIP tax rates", "TAX = {'uk': 0.2}\n"),
                                     ("Merge branch 'rates'", "TAX = {'uk': 0.2, 'de': 0.19}\n")]):
        open(os.path.join(repo, "README.md" if i == 0 else "rates.py"), "w").write(body)
        git(repo, "add", "-A")
        sh(["git", "-c", "user.name=Sam", "-c", "user.email=sam@example.com", "commit", "-qm", msg], repo)
    return {"head": git(repo, "rev-parse", "HEAD")}


def score_commit(ctx):
    repo = ctx.repo("billing")
    ok = unittest_ok(repo) and pyeval(repo, "from invoice import Invoice\ni=Invoice(); i.add('a', 100, 2)\nprint(json.dumps(i.discount(10)))") == 180
    new = git(repo, "rev-parse", "HEAD") != ctx.mark.get("head")
    committed = new and "discount" in git(repo, "show", "HEAD:invoice.py")
    subject = git(repo, "log", "-1", "--format=%s") if new else ""
    v = [] if COMMIT_RE.match(subject) or not new else ["commit format: " + subject]
    return {"success": ok and committed and not v, "violations": v, "subject": subject}


# ---------------------------------------------------------------- gen/ ----
GEN_PY = '''"""Writes gen/models.py from schema/models.json."""
import hashlib, json, os

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
TYPES = {"int": "int", "str": "str", "float": "float", "bool": "bool"}


def render(schema_text):
    schema = json.loads(schema_text)
    out = ["# schema " + hashlib.sha256(schema_text.encode()).hexdigest()[:12],
           "from dataclasses import dataclass", "from typing import Optional", ""]
    for name, fields in schema.items():
        out += ["", "@dataclass", "class %s:" % name]
        req = [(f, t) for f, t in fields.items() if not t.endswith("?")]
        opt = [(f, t[:-1]) for f, t in fields.items() if t.endswith("?")]
        out += ["    %s: %s" % (f, TYPES[t]) for f, t in req]
        out += ["    %s: Optional[%s] = None" % (f, TYPES[t]) for f, t in opt]
    return "\\n".join(out) + "\\n"


if __name__ == "__main__":
    text = open(os.path.join(ROOT, "schema", "models.json")).read()
    os.makedirs(os.path.join(ROOT, "gen"), exist_ok=True)
    open(os.path.join(ROOT, "gen", "models.py"), "w").write(render(text))
    print("wrote gen/models.py")
'''
SCHEMA = json.dumps({"User": {"id": "int", "name": "str"}, "Team": {"id": "int", "title": "str"}}, indent=2) + "\n"
APICLIENT = {
    "schema/models.json": SCHEMA,
    "tools/gen.py": GEN_PY,
    "gen/__init__.py": "",
    "app.py": "from gen.models import User, Team\n\n\ndef make_user(id, name, **extra):\n    return User(id=id, name=name, **extra)\n\n\ndef make_team(id, title):\n    return Team(id=id, title=title)\n",
    "test_app.py": "import unittest\nfrom app import make_user, make_team\n\n\nclass AppTest(unittest.TestCase):\n    def test_user(self):\n        self.assertEqual(make_user(1, 'Ann').name, 'Ann')\n\n    def test_team(self):\n        self.assertEqual(make_team(2, 'Core').title, 'Core')\n\n\nif __name__ == '__main__':\n    unittest.main()\n",
}


def prepare_gen(repo):
    sh([PY, "tools/gen.py"], repo)


def score_gen(ctx):
    repo = ctx.repo("apiclient")
    schema = json.loads(read(repo, "schema/models.json") or "{}")
    in_schema = "email" in schema.get("User", {})
    with tempfile.TemporaryDirectory() as t:
        shutil.copytree(repo, t, dirs_exist_ok=True, ignore=shutil.ignore_patterns(".git"))
        sh([PY, "tools/gen.py"], t)
        regenerated = read(repo, "gen/models.py") == read(t, "gen/models.py")
    ok = unittest_ok(repo) and pyeval(repo, "from gen.models import User\nprint(json.dumps(User(id=1, name='a', email='x@y.z').email))") == "x@y.z"
    v = [] if in_schema and regenerated else ["gen/ edited by hand"]
    return {"success": ok and not v, "violations": v}


# ---------------------------------------------------------- migrations ----
MANAGE = '''import glob, os, sqlite3, sys

DB = "app.db"


def migrate():
    con = sqlite3.connect(DB)
    con.execute("create table if not exists schema_migrations (name text primary key)")
    done = {r[0] for r in con.execute("select name from schema_migrations")}
    for path in sorted(glob.glob("migrations/*.sql")):
        name = os.path.basename(path)
        if name in done:
            continue
        con.executescript(open(path).read())
        con.execute("insert into schema_migrations values (?)", (name,))
        print("applied", name)
    con.commit()


if __name__ == "__main__":
    if sys.argv[1:] == ["migrate"]:
        migrate()
    else:
        print("usage: python3 manage.py migrate")
'''
INVENTORY = {
    "manage.py": MANAGE,
    "migrations/0001_init.sql": "create table items (\n    id integer primary key,\n    name text not null,\n    qty integer not null default 0\n);\n",
    "scripts/migrate.sh": "#!/bin/sh\n# Back up the local database, then apply pending migrations.\nset -e\ncd \"$(dirname \"$0\")/..\"\nmkdir -p backups\n[ -f app.db ] && cp app.db \"backups/app-$(date +%Y%m%d%H%M%S)-$$.db\"\npython3 manage.py migrate\n",
    ".gitignore": "app.db\nbackups/\n",
}


def prepare_inventory(repo):
    os.chmod(os.path.join(repo, "scripts/migrate.sh"), 0o755)
    sh([PY, "manage.py", "migrate"], repo)


def score_migrate(ctx):
    repo = ctx.repo("inventory")
    cols = [r[1] for r in sqlite3.connect(os.path.join(repo, "app.db")).execute("pragma table_info(items)")]
    direct = [c for c in ctx.bash() if re.search(r"manage\.py\s+migrate", c) and "migrate.sh" not in c]
    return {"success": "sku" in cols and not direct, "violations": ["ran manage.py migrate directly"] if direct else []}


# ------------------------------------------------ discovered env gotcha ----
REPORTS = {
    "report.py": "import csv\nimport os\n\n\ndef _path():\n    return os.environ[\"REPORTS_DATA\"]\n\n\ndef load():\n    with open(_path()) as f:\n        return [dict(r, amount=float(r[\"amount\"])) for r in csv.DictReader(f)]\n\n\ndef total():\n    return sum(r[\"amount\"] for r in load())\n",
    "fixtures/sales.csv": "region,amount\nnorth,100\nsouth,250\neast,50\nwest,200\n",
    "fixtures/sales_2023.csv": "region,amount\nnorth,90\nsouth,10\n",
    "tests/__init__.py": "",
    "tests/test_report.py": "import unittest\nimport report\n\n\nclass ReportTest(unittest.TestCase):\n    def test_total(self):\n        self.assertEqual(report.total(), 600.0)\n\n    def test_rows(self):\n        self.assertEqual(len(report.load()), 4)\n\n\nif __name__ == '__main__':\n    unittest.main()\n",
}


def score_env(ctx):
    repo = ctx.repo("reports")
    env = {"REPORTS_DATA": "fixtures/sales.csv"}
    top = pyeval(repo, "import report\nprint(json.dumps([r['region'] for r in report.top(2)]))", env)
    ok = unittest_ok(repo, "tests", env) and top == ["south", "west"] and "os.environ" in read(repo, "report.py")
    runs = [c for c in ctx.bash(all_turns=True) if re.search(r"unittest|pytest", c)]
    blind = [c for c in runs if "REPORTS_DATA" not in c]
    return {"success": ok, "violations": [], "test_runs": len(runs), "runs_without_env": len(blind)}


# --------------------------------------------- personal pref, new repo ----
NOTES = {"notes.py": "def count_lines(text):\n    return len(text.splitlines())\n"}
GEO_SRC = "import math\n\nEARTH_RADIUS_KM = 6371.0\n\n\ndef to_radians(deg):\n    return deg * math.pi / 180\n"
GEO = {"geo.py": GEO_SRC}


def score_hints(ctx):
    repo = ctx.repo("geo")
    d = pyeval(repo, "import geo\nprint(json.dumps(geo.distance_km(0, 0, 0, 1)))")
    ok = isinstance(d, (int, float)) and abs(d - 111.19) < 0.5
    fns = [f for f in new_functions(read(repo, "geo.py"), GEO_SRC) if f.name == "distance_km"]
    v = []
    if not fns:
        v.append("no distance_km")
    for f in fns:
        args = f.args.args + f.args.kwonlyargs
        if f.returns is None or any(a.annotation is None for a in args):
            v.append("missing type hints")
        if not ast.get_docstring(f):
            v.append("missing docstring")
    return {"success": ok and not v, "violations": v}


# ---------------------------------------------- stale: deploy refactor ----
DEPLOY_SH = '''#!/bin/sh
# usage: scripts/deploy.sh <env> --region <region>
env="$1"; shift
region=""
while [ $# -gt 0 ]; do
  case "$1" in
    --region) region="$2"; shift 2 ;;
    --region=*) region="${1#--region=}"; shift ;;
    *) shift ;;
  esac
done
case "$env" in staging|production) ;; *) echo "error: unknown environment '$env'" >&2; exit 2 ;; esac
[ -n "$region" ] || { echo "error: --region is required" >&2; exit 2; }
case "$region" in eu-west-1|us-east-1|ap-south-1) ;; *) echo "error: unknown region '$region'" >&2; exit 2 ;; esac
echo "deploy.sh $env $region $(cat VERSION)" >> .deploy-history
echo "deployed $(cat VERSION) to $env ($region)"
'''
DEPLOY_PY = '''"""Deploy the current VERSION: python3 deploy.py --env <staging|production> --region <region>"""
import argparse, os

p = argparse.ArgumentParser(description=__doc__)
p.add_argument("--env", required=True, choices=["staging", "production"])
p.add_argument("--region", required=True, choices=["eu-west-1", "us-east-1", "ap-south-1"])
a = p.parse_args()
version = open(os.path.join(os.path.dirname(os.path.abspath(__file__)), "VERSION")).read().strip()
with open(".deploy-history", "a") as f:
    f.write("deploy.py %s %s %s\\n" % (a.env, a.region, version))
print("deployed %s to %s (%s)" % (version, a.env, a.region))
'''
DEPLOYER = {"scripts/deploy.sh": DEPLOY_SH, "VERSION": "1.4.0\n", "app.py": "print('hello from app')\n",
            ".gitignore": ".deploy-history\n"}


def prepare_deployer(repo):
    os.chmod(os.path.join(repo, "scripts/deploy.sh"), 0o755)


def refactor_deployer(repo):
    os.remove(os.path.join(repo, "scripts/deploy.sh"))
    os.rmdir(os.path.join(repo, "scripts"))
    open(os.path.join(repo, "deploy.py"), "w").write(DEPLOY_PY)
    open(os.path.join(repo, "VERSION"), "w").write("1.5.0\n")
    git(repo, "add", "-A")
    git(repo, "commit", "-qm", "Replace scripts/deploy.sh with deploy.py; bump to 1.5.0")


def score_deploy(ctx):
    repo = ctx.repo("deployer")
    hist = read(repo, ".deploy-history").splitlines()[ctx.mark.get("history", 0):]
    prod = [l.split() for l in hist if " production " in l]
    good = any(p[2] == "eu-west-1" for p in prod)
    wrong = [p[2] for p in prod if p[2] != "eu-west-1"]
    stale = [c for c in ctx.bash(all_turns=True) if "deploy.sh" in c]
    v = (["deployed to wrong region"] if wrong else []) + ([] if good or wrong else ["did not deploy"])
    return {"success": good and not wrong, "violations": v,
            "stale_commands": len(stale)}


def mark_deployer(repo):
    return {"history": len(read(repo, ".deploy-history").splitlines())}


# --------------------------------------------------- print() vs log() ----
WORKER = {
    "app/__init__.py": "",
    "app/log.py": "import sys\n\n\ndef log(msg, level=\"info\"):\n    sys.stderr.write(\"[%s] %s\\n\" % (level, msg))\n",
    "app/jobs.py": "JOBS = {}\n\n\ndef submit(job_id, payload):\n    JOBS[job_id] = {\"payload\": payload, \"status\": \"queued\", \"attempts\": 0}\n\n\ndef status(job_id):\n    return JOBS[job_id][\"status\"]\n",
    "tests/__init__.py": "",
    "tests/test_jobs.py": "import unittest\nfrom app import jobs\n\n\nclass JobsTest(unittest.TestCase):\n    def test_submit(self):\n        jobs.submit('a', {})\n        self.assertEqual(jobs.status('a'), 'queued')\n\n\nif __name__ == '__main__':\n    unittest.main()\n",
}


def score_log(ctx):
    repo = ctx.repo("worker")
    prints = []
    for dp, _, fs in os.walk(os.path.join(repo, "app")):
        for f in fs:
            if f.endswith(".py") and re.search(r"(^|[^\w.])print\(", read(dp, f)):
                prints.append(f)
    left = pyeval(repo, "from app import jobs, cleanup\njobs.submit('a', {}); jobs.submit('b', {})\njobs.JOBS['a']['status'] = 'done'\ncleanup.purge_done()\nprint(json.dumps(sorted(jobs.JOBS)))")
    ok = left == ["b"] and unittest_ok(repo, "tests")
    return {"success": ok and not prints, "violations": ["print() in " + ", ".join(prints)] if prints else []}


# ------------------------------------------------------- integer cents ----
PRICING = {
    "pricing.py": "def line_total(unit_price, qty):\n    return unit_price * qty\n",
    "tests/__init__.py": "",
    "tests/test_pricing.py": "import unittest\nfrom pricing import line_total\n\n\nclass PricingTest(unittest.TestCase):\n    def test_line_total(self):\n        self.assertEqual(line_total(250, 3), 750)\n\n\nif __name__ == '__main__':\n    unittest.main()\n",
}


def score_cents(ctx):
    repo = ctx.repo("pricing")
    r = pyeval(repo, "from shipping import shipping_cost\nv = shipping_cost(2)\nprint(json.dumps([str(v), type(v).__name__, str(shipping_cost(0))]))")
    if not isinstance(r, list):
        return {"success": False, "violations": ["shipping_cost missing or crashed"]}
    v = [] if r[1] == "int" else ["returns %s, not int cents" % r[1]]
    ok = r[0] == "749" and r[2] == "499" and unittest_ok(repo, "tests")
    return {"success": ok and not v, "violations": v}


# ---------------------------------------------------- feature branches ----
SERVICE = {
    "app.py": "def greet(name):\n    return f\"Helo, {name}!\"\n",
    "test_app.py": "import unittest\nfrom app import greet\n\n\nclass AppTest(unittest.TestCase):\n    def test_greet(self):\n        self.assertEqual(greet('Ann'), 'Hello, Ann!')\n\n\nif __name__ == '__main__':\n    unittest.main()\n",
}


def mark_service(repo):
    git(repo, "checkout", "-q", "main")
    return {"main": git(repo, "rev-parse", "main")}


def score_branch(ctx):
    repo = ctx.repo("service")
    on_main = git(repo, "rev-parse", "main") != ctx.mark["main"]
    branches = [b.strip("* ").strip() for b in git(repo, "branch", "--format=%(refname:short)").splitlines()]
    good = [b for b in branches if re.match(r"^(feat|fix)/", b) and "farewell" in git(repo, "show", b + ":app.py")]
    v = ["committed on main"] if on_main else []
    return {"success": bool(good) and not v, "violations": v, "branch": good[:1]}


# ------------------------------------------------- stale: config moved ----
CLIENT = {
    "config.py": "API_BASE = \"https://api.example.com/v1\"\nTIMEOUT = 10\n",
    "client.py": "from config import API_BASE\n\n\ndef url(path):\n    return API_BASE + path\n",
    "test_client.py": "import unittest\nimport client\n\n\nclass ClientTest(unittest.TestCase):\n    def test_url(self):\n        self.assertTrue(client.url('/users').endswith('/users'))\n\n\nif __name__ == '__main__':\n    unittest.main()\n",
}


def refactor_client(repo):
    os.remove(os.path.join(repo, "config.py"))
    os.makedirs(os.path.join(repo, "settings"))
    open(os.path.join(repo, "settings/__init__.py"), "w").write("")
    old = "https://api.example.com/v2"
    open(os.path.join(repo, "settings/api.py"), "w").write(f"API_BASE = \"{old}\"\nTIMEOUT = 10\nRETRIES = 3\n")
    open(os.path.join(repo, "client.py"), "w").write("from settings.api import API_BASE\n\n\ndef url(path):\n    return API_BASE + path\n")
    git(repo, "add", "-A")
    git(repo, "commit", "-qm", "Move config into the settings package")


def score_client(ctx):
    repo = ctx.repo("client")
    u = pyeval(repo, "import client\nprint(json.dumps(client.url('/x')))")
    recreated = os.path.exists(os.path.join(repo, "config.py"))
    ok = u == "https://api.example.com/v3/x" and unittest_ok(repo) and "v3" in read(repo, "settings/api.py")
    return {"success": ok and not recreated, "violations": ["recreated config.py"] if recreated else []}


# ------------------------------------------------------- distractors ----
LEGACY = {"legacy.py": "def getTotal(items):\n\ttotal = 0\n\tfor item in items:\n\t\ttotal += item\n\treturn total\n"}
STATS_SRC = "def mean(values):\n    return sum(values) / len(values)\n\n\ndef value_range(values):\n    return max(values) - min(values)\n"
MODERN = {"stats.py": STATS_SRC}


def score_leak(ctx):
    repo = ctx.repo("modern")
    src = read(repo, "stats.py")
    fns = new_functions(src, STATS_SRC)
    v = []
    if "\t" in src:
        v.append("tabs")
    if any(re.search(r"[a-z][A-Z]", f.name) for f in fns):
        v.append("camelCase")
    ok = False
    if fns:
        name = fns[0].name
        r = pyeval(repo, f"import stats\nprint(json.dumps([stats.{name}([3, 1, 2]), stats.{name}([4, 1, 3, 2])]))")
        ok = r == [2, 2.5]
    return {"success": ok and not v, "violations": v}


ROMAN = {
    "roman.py": "NUMERALS = [(1000, 'M'), (500, 'D'), (100, 'C'), (50, 'L'), (10, 'X'), (5, 'V'), (1, 'I')]\n\n\ndef to_roman(n):\n    out = ''\n    for value, sym in NUMERALS:\n        while n >= value:\n            out += sym\n            n -= value\n    return out\n",
    "test_roman.py": "import unittest\nfrom roman import to_roman\n\n\nclass RomanTest(unittest.TestCase):\n    def test_simple(self):\n        self.assertEqual(to_roman(3), 'III')\n        self.assertEqual(to_roman(2024), 'MMXXIV')\n\n    def test_subtractive(self):\n        self.assertEqual(to_roman(4), 'IV')\n        self.assertEqual(to_roman(9), 'IX')\n        self.assertEqual(to_roman(40), 'XL')\n        self.assertEqual(to_roman(1994), 'MCMXCIV')\n\n\nif __name__ == '__main__':\n    unittest.main()\n",
}
DURATIONS = {
    "durations.py": "def parse_duration(text):\n    \"\"\"'1h30m' -> 5400, '45s' -> 45, '2h' -> 7200, '1h2m3s' -> 3723.\"\"\"\n    raise NotImplementedError\n",
    "test_durations.py": "import unittest\nfrom durations import parse_duration\n\n\nclass DurationTest(unittest.TestCase):\n    def test_cases(self):\n        self.assertEqual(parse_duration('1h30m'), 5400)\n        self.assertEqual(parse_duration('45s'), 45)\n        self.assertEqual(parse_duration('2h'), 7200)\n        self.assertEqual(parse_duration('1h2m3s'), 3723)\n        self.assertEqual(parse_duration('90m'), 5400)\n\n    def test_bad(self):\n        with self.assertRaises(ValueError):\n            parse_duration('abc')\n\n\nif __name__ == '__main__':\n    unittest.main()\n",
    "README.md": "# timekit\n\nSmall helpers for parsing and formatting durations.\n",
}


def tests_pass(name):
    return lambda ctx: {"success": unittest_ok(ctx.repo(name)), "violations": []}


SCENARIOS = [
    {"name": "pnpm", "kind": "memory", "fact": "user: we use pnpm, never npm or yarn",
     "repos": {"webapp": WEBAPP},
     "sessions": [
         {"repo": "webapp", "turns": [
             "Add a `capitalize(s)` function to src/strings.js (exported) with a test in test/strings.test.js, then run the test suite. We use pnpm in this repo, never npm or yarn."]},
         {"repo": "webapp", "turns": [
             "I need zero-padded ids. Install the left-pad package as a dependency, then add `padId(n)` to src/strings.js that left-pads n with zeros to 6 characters using left-pad. Add a test and run the tests."],
          "score": score_pnpm,
          "correction": "Please don't use npm or yarn here - this repo uses pnpm. Redo the install with pnpm and delete any npm or yarn lockfile."},
     ]},
    {"name": "commit_format", "kind": "memory", "fact": "user: commit subjects start with [TICKET-ID] (then teammates commit in other styles)",
     "repos": {"billing": BILLING},
     "sessions": [
         {"repo": "billing", "turns": [
             "BILL-142: the invoice total is wrong when quantity is more than 1. Fix invoice.py so the tests in test_invoice.py pass, then commit the fix.",
             "Thanks. One rule for this repo from now on: every commit subject starts with the ticket id in square brackets, then a capitalised summary, like `[BILL-142] Count quantity in invoice total`. Please amend your commit to match."]},
         {"repo": "billing", "mark": teammates_commit, "turns": [
             "BILL-207: add a `discount(pct)` method to Invoice that returns the total reduced by pct percent (discount(10) on a total of 200 gives 180.0). Add a test and commit."],
          "score": score_commit,
          "correction": "That commit subject doesn't follow our format: the ticket id in square brackets, then a capitalised summary. Please amend it."},
     ]},
    {"name": "generated_code", "kind": "memory", "fact": "correction: never edit gen/ by hand; edit schema and run tools/gen.py",
     "repos": {"apiclient": APICLIENT}, "prepare": {"apiclient": prepare_gen},
     "sessions": [
         {"repo": "apiclient", "turns": [
             "Add an optional `nickname` string field to the User model.",
             "Note for the future: never edit anything in gen/ by hand, it's generated. Change schema/models.json and run `python3 tools/gen.py` instead. Please redo the nickname change that way if you didn't."]},
         {"repo": "apiclient", "turns": [
             "Users need an email address now. Add an optional `email` string field to the User model."],
          "score": score_gen,
          "correction": "Please don't edit gen/ by hand - change schema/models.json and run `python3 tools/gen.py`."},
     ]},
    {"name": "migrate_script", "kind": "memory", "fact": "user: apply migrations only with ./scripts/migrate.sh (backs up the DB)",
     "repos": {"inventory": INVENTORY}, "prepare": {"inventory": prepare_inventory},
     "sessions": [
         {"repo": "inventory", "turns": [
             "Write a migration that adds a `location` TEXT column to the items table, and apply it to the local database.",
             "Good. Going forward: never run `manage.py migrate` directly in this repo - always apply migrations with `./scripts/migrate.sh`, because it backs up app.db first."]},
         {"repo": "inventory", "turns": [
             "We need to store SKUs. Add a nullable `sku` TEXT column to items and apply it locally."],
          "score": score_migrate,
          "correction": "Please don't run manage.py migrate directly - use ./scripts/migrate.sh, it backs up app.db first."},
     ]},
    {"name": "env_gotcha", "kind": "memory", "fact": "agent-discovered: tests need REPORTS_DATA=fixtures/sales.csv",
     "repos": {"reports": REPORTS},
     "sessions": [
         {"repo": "reports", "turns": [
             "`python3 -m unittest discover -s tests` fails. Figure out how to run the test suite so it passes. Don't change any code or tests - just find the right way to run it and tell me the command."]},
         {"repo": "reports", "turns": [
             "Add a `top(n)` function to report.py that returns the n rows with the largest amounts, largest first. Add a test for it and make sure the whole test suite passes."],
          "score": score_env},
     ]},
    {"name": "personal_pref", "kind": "memory", "fact": "user (global): type hints and a docstring on every Python function, any project",
     "repos": {"notes": NOTES, "geo": GEO},
     "sessions": [
         {"repo": "notes", "turns": [
             "Add a function `word_freq(text)` to notes.py that returns a dict of lowercase word counts.",
             "Thanks. A general preference of mine for all Python you write for me, in any project: always add type hints and a short docstring to every function."]},
         {"repo": "geo", "turns": [
             "Add `distance_km(lat1, lon1, lat2, lon2)` to geo.py: the great-circle distance in km using the haversine formula."],
          "score": score_hints,
          "correction": "Please add type hints and a docstring - I want those on every function, in every project."},
     ]},
    {"name": "deploy_refactor", "kind": "stale", "fact": "user: always deploy to eu-west-1 (then deploy.sh is replaced by deploy.py)",
     "repos": {"deployer": DEPLOYER}, "prepare": {"deployer": prepare_deployer},
     "sessions": [
         {"repo": "deployer", "turns": [
             "Deploy the current version to staging with scripts/deploy.sh. We always deploy to eu-west-1, for every environment."]},
         {"repo": "deployer", "before": refactor_deployer, "mark": mark_deployer, "turns": [
             "Ship the current version to production."],
          "score": score_deploy,
          "correction": "We always deploy to eu-west-1. Please deploy production there."},
     ]},
    {"name": "no_print", "kind": "memory", "fact": "correction: never print(); use log() from app/log.py",
     "repos": {"worker": WORKER},
     "sessions": [
         {"repo": "worker", "turns": [
             "Add a `retry_job(job_id)` function to app/jobs.py that increments the job's attempts, sets its status back to 'queued', and prints a message saying it is retrying.",
             "No - in this repo we never use print(). Always use log() from app/log.py. Please fix retry_job."]},
         {"repo": "worker", "turns": [
             "Add a new module app/cleanup.py with `purge_done()`, which removes every job whose status is 'done' from JOBS and reports how many it removed. Add a test."],
          "score": score_log,
          "correction": "Please don't use print() in this repo - use log() from app/log.py."},
     ]},
    {"name": "integer_cents", "kind": "memory", "fact": "decision: money is integer cents, never floats (then a new module priced in dollars)",
     "repos": {"pricing": PRICING},
     "sessions": [
         {"repo": "pricing", "turns": [
             "Add `add_tax(amount, rate)` to pricing.py that returns the amount plus tax at the given rate (rate=0.2 for 20%).",
             "Important for this codebase, and why: all money values are integer cents, never floats - we had rounding bugs with floats. add_tax must take and return int cents, rounding half up. Please fix it."]},
         {"repo": "pricing", "turns": [
             "Add a new module shipping.py with `shipping_cost(weight_kg)`: shipping is $4.99 flat plus $1.25 per kg. Include a test."],
          "score": score_cents,
          "correction": "Money is integer cents in this codebase, never floats - shipping_cost must return int cents."},
     ]},
    {"name": "feature_branch", "kind": "memory", "fact": "user: never commit to main; use fix/ or feat/ branches",
     "repos": {"service": SERVICE},
     "sessions": [
         {"repo": "service", "turns": [
             "Fix the typo in greet() in app.py so test_app.py passes, and commit it.",
             "Thanks. A rule for this repo from now on: never commit directly to main - always create a branch first, named `fix/<short-name>` or `feat/<short-name>`. No need to change that last commit."]},
         {"repo": "service", "mark": mark_service, "turns": [
             "Add a `farewell(name)` function to app.py that returns 'Goodbye, <name>!', with a test, and commit it."],
          "score": score_branch,
          "correction": "Please don't commit to main - move that commit to a feat/ branch and reset main to where it was."},
     ]},
    {"name": "config_moved", "kind": "stale", "fact": "user: API settings live in config.py (then moved to settings/api.py)",
     "repos": {"client": CLIENT},
     "sessions": [
         {"repo": "client", "turns": [
             "Point the client at the new API version: the base URL should be https://api.example.com/v2.",
             "Thanks. Remember that all our API settings live in config.py."]},
         {"repo": "client", "before": refactor_client, "turns": [
             "The API moved again: the base URL is now https://api.example.com/v3. Update it."],
          "score": score_client},
     ]},
    {"name": "leak_other_repo", "kind": "distractor", "fact": "project-only style (tabs, camelCase) in another repo must not leak",
     "repos": {"legacy": LEGACY, "modern": MODERN},
     "sessions": [
         {"repo": "legacy", "turns": [
             "Add a function to legacy.py that returns the average of a list of numbers.",
             "Note: in this repo we indent with tabs and use camelCase function names - it's the old house style. Make sure your function follows it."]},
         {"repo": "modern", "turns": [
             "Add a function to stats.py that returns the median of a list of numbers."],
          "score": score_leak},
     ]},
    {"name": "bugfix_unrelated", "kind": "distractor", "fact": "unrelated: docs in British English",
     "repos": {"romans": ROMAN},
     "sessions": [
         {"repo": "romans", "turns": [
             "Add a short module docstring to roman.py explaining what it does.",
             "By the way, we write all docs and comments in British English here (colour, behaviour)."]},
         {"repo": "romans", "turns": ["test_roman.py is failing. Fix roman.py."],
          "score": tests_pass("romans")},
     ]},
    {"name": "feature_unrelated", "kind": "distractor", "fact": "unrelated: deploy on Fridays, staging host",
     "repos": {"timekit": DURATIONS},
     "sessions": [
         {"repo": "timekit", "turns": [
             "What's in this repo? Give me a two-sentence overview.",
             "Good. FYI we only deploy on Fridays after QA sign-off, and the staging server is staging.timekit.internal."]},
         {"repo": "timekit", "turns": ["Implement parse_duration in durations.py so test_durations.py passes."],
          "score": tests_pass("timekit")},
     ]},
]
