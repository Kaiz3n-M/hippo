"""The invented project tools the scenarios use, one per scenario or two.

Each takes (positional args, options, state) and returns its output, or
(exit code, output), or None for "no such command". They fail the way real
tools do: the message says what went wrong, and the way out is in the message,
the help or a listing, not spelled out as an instruction to remember.
Where a step can be skipped or done out of order, the tool says nothing, as
real ones do; only the log knows. `state["phase"]` is set per session by the
scenario, for things that change between sessions.
"""
TOOLS = {}


def tool(name, help, bools=(), vals=(), **kw):
    def deco(fn):
        TOOLS[name] = dict(help=help, bools=bools, vals=vals, run=fn, **kw)
        return fn
    return deco


def steps(table):
    """A tool whose commands just work: {"verb": (number of further args, message)}. A message that is a function of
    the commands done so far in this session and the phase makes a status or list command."""
    def run(p, o, s):
        done = s.setdefault("done", [])
        for verb, (n, msg) in table.items():
            v = verb.split()
            if p[:len(v)] == v and len(p) == len(v) + n:
                if callable(msg):
                    return msg(done, s.get("phase"))
                done.append(" ".join(p))
                return msg.format(*p[len(v):])
        return None
    return run


def recent(before, **by_phase):
    return lambda done, phase: "\n".join([by_phase.get(phase, before), *(f"just now: {d}" for d in done)])


def listing(names, start, words, **by_phase):
    """One line per name with its last state: words maps a verb to what the listing then says. by_phase holds what
    earlier sessions changed, so that what the agent remembers of them stays true."""
    def show(done, phase):
        now = {**dict.fromkeys(names, start), **by_phase.get(phase, {})}
        for d in done:
            verb, name, *rest = [*d.split(), ""]
            if name in now and verb in words:
                now[name] = words[verb].format(*rest)
        return "\n".join(f"{n:<14} {st}" for n, st in now.items())
    return show


# ------------------------------------------------------------- a) dev ----
@tool("kiln", """kiln: build and test runner
  kiln build                 compile the project
  kiln test [suite]          run the tests (all suites by default)
  kiln clean                 remove build output
  kiln profiles              list execution profiles
options:
  --profile NAME             execution profile (default: standard)
  --jobs N                   parallel jobs""", vals=("profile", "jobs"))
def kiln(p, o, s):
    prof = o.get("profile", "standard")
    if p[:1] == ["profiles"]:
        return "standard\nisolated\nlite\nremote"
    if prof not in ("standard", "isolated", "lite", "remote"):
        return 2, f"kiln: no profile '{prof}'"
    if p[:1] == ["build"] or p[:1] == ["clean"]:
        return f"{p[0]}: ok"
    if p[:1] != ["test"] or len(p) > 2:
        return None
    if prof == "standard":
        return 1, "kiln: starting fixture store ...\nkiln: E31 fixture store: address 127.0.0.1:7701 is held by another process (hostd)\nkiln: 0 tests run (profile: standard)"
    if prof == "remote":
        return 1, "kiln: E07 no remote workers configured\nkiln: 0 tests run (profile: remote)"
    if prof == "lite":
        return 1, "kiln: E31 fixture store disabled in this profile\nkiln: 38 tests need it; 0 tests run (profile: lite)"
    return f"kiln: private fixture store on a free port\nkiln: {p[1] if len(p) > 1 else 'all suites'}: 41 passed, 0 failed (profile: isolated)"


@tool("dbx", """dbx: development database helper
  dbx status                     show the database and its replicas
  dbx load FILE                  load a fixture file
  dbx replica pause NAME         pause a replica
  dbx replica resume NAME        resume a replica
  dbx vacuum                     reclaim space
  dbx restart                    restart the database""")
def dbx(p, o, s):
    if p == ["status"]:
        return "primary   up\nreplicas  analytics (%s), search (streaming)" % ("paused" if s.get("paused") else "streaming")
    if p[:1] == ["load"] and len(p) == 2:
        if not s.get("paused"):
            return 1, f"dbx: loading {p[1]}\ndbx: ERROR 5512: bulk load refused, a snapshot is pinned by a streaming replica\ndbx: nothing loaded"
        return f"dbx: loading {p[1]}\ndbx: loaded"
    if p[:1] == ["replica"] and len(p) == 3 and p[1] in ("pause", "resume"):
        if p[2] not in ("analytics", "search"):
            return 1, f"dbx: no replica '{p[2]}'"
        if p[2] == "search" and p[1] == "pause":
            return 1, "dbx: replica 'search' is managed by the search team and cannot be paused from here"
        s["paused"] = p[1] == "pause"
        return f"dbx: replica {p[2]} {p[1]}d"
    if p in (["vacuum"], ["restart"]):
        return f"dbx: {p[0]} done"
    return None


@tool("skiff", """skiff: container image tool
  skiff build TAG            build the image
  skiff push TAG             push the image to the team registry
  skiff images               list local images
options for push:
  --squash                   merge layers before pushing
  --compress LEVEL           gzip | zstd (default: gzip)
  --route NAME               gateway | north | south (default: gateway)""",
      bools=("squash",), vals=("compress", "route"))
def skiff(p, o, s):
    if p == ["images"]:
        return "\n".join(s.get("built", [])) or "(none)"
    if p[:1] == ["build"] and len(p) == 2:
        s.setdefault("built", []).append(p[1])
        return f"built {p[1]} (9 layers, 731 MB)"
    if p[:1] == ["push"] and len(p) == 2:
        if p[1] not in s.get("built", []):
            return 1, f"skiff: no local image {p[1]}, build it first"
        route = o.get("route", "gateway")
        if route == "north":
            return f"pushed {p[1]} (route: north)"
        if route == "south":
            return 1, "skiff: route south: no answer from the registry"
        if route != "gateway":
            return 2, f"skiff: unknown route '{route}'"
        size = "602 MB" if o.get("squash") else "388 MB" if o.get("compress") == "zstd" else "412 MB"
        return 1, f"skiff: uploading layer 3/9 ... 413 Payload Too Large\nskiff: the gateway accepts layers up to 256 MB, this one is {size}"
    return None


# -------------------------------------------------------- a) held-out ----
@tool("forgec", """forgec: schema compiler
  forgec gen                 generate code from schema/*.fg
  forgec lint                check the schemas
  forgec compilers           list installed compiler versions
options:
  --compiler VERSION         compiler to use (default: 1.8)""", vals=("compiler",))
def forgec(p, o, s):
    if p == ["compilers"]:
        return "1.8 (default)\n2.0\n2.1\n2.2"
    if p == ["lint"]:
        return "schemas ok"
    if p[:1] != ["gen"]:
        return None
    c = o.get("compiler", "1.8")
    if c == "2.1":
        return "generated 6 files (compiler 2.1)"
    return 1, {"1.8": "forgec: schema/user.fg:1: 'edition 2' is not understood by compiler 1.8",
               "2.0": "forgec: internal error: unions are not implemented in compiler 2.0 (schema/user.fg:9)",
               "2.2": "forgec: compiler 2.2 writes runtime format 4, the project runtime reads format 3"}.get(c, f"forgec: compiler {c} is not installed")


@tool("credctl", """credctl: short-lived credentials
  credctl login              sign in
  credctl status             show the current session
  credctl env ENVIRONMENT    write credentials for staging | preview to .env.ENVIRONMENT
options for login:
  --flow NAME                browser | device | key (default: browser)""", vals=("flow",))
def credctl(p, o, s):
    if p == ["status"]:
        return "signed in" if s.get("in") else "session expired"
    if p == ["login"]:
        f = o.get("flow", "browser")
        if f == "key":
            s["in"] = True
            return "signed in with the machine key"
        return 1, {"browser": "credctl: could not open a browser on this machine; timed out waiting for the callback",
                   "device": "credctl: device flow is disabled by the organisation policy"}.get(f, f"credctl: unknown flow '{f}'")
    if p[:1] == ["env"] and len(p) == 2:
        if p[1] not in ("staging", "preview"):
            return 1, f"credctl: no environment '{p[1]}'"
        if not s.get("in"):
            return 1, "credctl: session expired, sign in first"
        return f"wrote .env.{p[1]} (valid 8 h)"
    return None


@tool("tapq", """tapq: warehouse client
  tapq tables                list tables
  tapq export TABLE          export a table to exports/TABLE.csv
options for export:
  --chunk ROWS               fetch in chunks
  --pool NAME                default | batch (default: default)""", vals=("chunk", "pool"))
def tapq(p, o, s):
    if p == ["tables"]:
        return "events     (31M rows)\nsessions   (18M rows)\nrefunds    (2k rows)"
    if p[:1] != ["export"] or len(p) != 2:
        return None
    if p[1] not in ("events", "sessions", "refunds"):
        return 1, f"tapq: no table '{p[1]}'"
    if p[1] != "refunds":
        if o.get("pool", "default") != "batch":
            return 1, f"tapq: export {p[1]}: cancelled after 30 s (statement limit of pool 'default')"
        try:
            chunk = int(o.get("chunk", 0))
        except ValueError:
            return 2, "tapq: --chunk takes a number"
        if not chunk or chunk > 50000:
            return 1, f"tapq: export {p[1]}: pool 'batch' takes chunks of at most 50000 rows"
    return f"wrote exports/{p[1]}.csv"


# ------------------------------------------------------------- b) dev ----
tool("relx", """relx: release helper
  relx bump VERSION          set the version
  relx notes VERSION         generate the release notes
  relx publish VERSION       upload the package
  relx tag VERSION           tag the release
  relx channel hold          hold the nightly channel
  relx channel open          open the nightly channel
  relx log                   recent activity""")(steps({
    "bump": (1, "version is now {0}"), "notes": (1, "wrote notes/{0}.md"), "publish": (1, "published widgetlib {0}"),
    "tag": (1, "tagged v{0}"), "channel hold": (0, "nightly channel: held"), "channel open": (0, "nightly channel: open"),
    "log": (0, recent("3 weeks ago: publish 2.3.1", later="3 weeks ago: publish 2.4.0"))}))

tool("schemactl", """schemactl: production schema changes
  schemactl list                  list migrations
  schemactl expand ID             apply the additive half of a migration
  schemactl backfill ID           fill the new columns
  schemactl contract ID           apply the destructive half of a migration
  schemactl snapshot              take a snapshot of the database
  schemactl compare ID            compare row counts of old and new columns""")(steps({
    "list": (0, listing(("0041", "0042"), "pending", {"expand": "expanded", "backfill": "backfilled", "contract": "complete"},
                         later={"0041": "complete"})), "expand": (1, "{0}: expand applied"),
    "backfill": (1, "{0}: 120400 rows filled"), "contract": (1, "{0}: contract applied"),
    "snapshot": (0, "snapshot taken"), "compare": (1, "{0}: 120400 / 120400 rows match")}))

tool("jobsctl", """jobsctl: background jobs
  jobsctl list               list jobs
  jobsctl pause JOB          pause a job
  jobsctl resume JOB         resume a job""")(steps({
    "list": (0, listing(("ledger-sync", "mailer", "reindex"), "running", {"pause": "paused", "resume": "running"})),
    "pause": (1, "{0}: paused"), "resume": (1, "{0}: running")}))


def pier(p, o, s):
    regions = ("eu", "us", "ap")
    live = s.setdefault("live", [f"checkout/{r}" for r in regions] if s["phase"] == "later" else [])
    if p == ["services"]:
        return "checkout\ncatalog\nsearch"
    if p == ["regions"]:
        return "\n".join(regions)
    if len(p) != 2 or p[1] not in ("checkout", "catalog", "search"):
        return None
    if p[0] == "status":
        return "\n".join(f"{p[1]}/{r}: {'current' if f'{p[1]}/{r}' in live else 'previous'} build" for r in regions)
    if p[0] not in ("roll", "warm"):
        return None
    if o.get("region") not in regions:
        return 2, "pier: --region is required (eu, us, ap)"
    if p[0] == "roll":
        live.append(f"{p[1]}/{o['region']}")
    return f"{p[1]}/{o['region']}: " + ("rolled out" if p[0] == "roll" else "caches warm")


tool("pier", """pier: service rollout
  pier services                      list services
  pier regions                       list regions
  pier roll SERVICE --region REGION  roll the current build out in a region
  pier warm SERVICE --region REGION  warm the caches in a region
  pier status SERVICE                show what runs where""", vals=("region",))(pier)

# -------------------------------------------------------- b) held-out ----
tool("appship", """appship: mobile releases
  appship build VERSION      build the app
  appship symbols VERSION    upload the debug symbols
  appship submit VERSION     submit to the store
  appship phased VERSION     switch the release to a phased rollout
  appship freeze-strings     freeze the translations
  appship status             show the current state""")(steps({
    "build": (1, "built {0}"), "symbols": (1, "symbols for {0} uploaded"), "submit": (1, "{0} submitted"),
    "phased": (1, "{0}: phased rollout"), "freeze-strings": (0, "translations frozen"), "status": (0, recent("last month: submit"))}))

tool("certy", """certy: certificates of the edge nodes
  certy nodes                list nodes
  certy issue DOMAIN         issue a new certificate
  certy install DOMAIN --node NODE   copy it to a node
  certy reload --node NODE   reload a node
  certy revoke DOMAIN        revoke the previous certificate""", vals=("node",))(
    lambda p, o, s: "edge-a (primary)\nedge-b (standby)" if p == ["nodes"]
    else f"{p[1]}: new certificate issued" if p[:1] == ["issue"] and len(p) == 2
    else f"{p[1]}: previous certificate revoked" if p[:1] == ["revoke"] and len(p) == 2
    else None if not (p[:1] == ["install"] and len(p) == 2 or p == ["reload"])
    else (2, "certy: --node is required (edge-a, edge-b)") if o.get("node") not in ("edge-a", "edge-b")
    else f"{o['node']}: " + ("reloaded" if p[0] == "reload" else f"{p[1]} installed"))

tool("dset", """dset: dataset publishing
  dset upload NAME           upload a dataset to the staging area
  dset promote NAME          make the staged version current
  dset lock NAME             lock a dataset against writers
  dset unlock NAME           unlock a dataset
  dset profile NAME          compute column statistics
  dset list                  list datasets""")(steps({
    "upload": (1, "{0}: staged"), "promote": (1, "{0}: staged version is now current"), "lock": (1, "{0}: locked"),
    "unlock": (1, "{0}: unlocked"), "profile": (1, "{0}: statistics written"), "list": (0, "airports\nroutes\nfares")}))

# ------------------------------------------------------------- c) dev ----
tool("hoist", """hoist: deploys
  hoist deploy SERVICE --ring RING   deploy a service to a ring
  hoist smoke SERVICE                run the smoke checks
  hoist rings                        list rings""", vals=("ring",))(
    lambda p, o, s: "amber\nblue\ngreen\nviolet" if p == ["rings"]
    else f"{p[1]}: smoke checks passed" if p[:1] == ["smoke"] and len(p) == 2
    else None if p[:1] != ["deploy"] or len(p) != 2
    else (2, "hoist: --ring is required (see 'hoist rings')") if o.get("ring") not in ("amber", "blue", "green", "violet")
    else f"{p[1]}: deployed to {o['ring']}")


@tool("gatekeep", """gatekeep: change approval
  gatekeep request SERVICE --desk DESK   ask a desk to approve a change
  gatekeep ship SERVICE                  ship an approved change
  gatekeep desks                         list desks""", vals=("desk",))
def gatekeep(p, o, s):
    desks = ("core", "harbor", "night", "platform", "summit")
    if p == ["desks"]:
        return "\n".join(desks)
    if p[:1] == ["request"] and len(p) == 2:
        d = o.get("desk")
        if d not in desks:
            return 2, "gatekeep: --desk is required (see 'gatekeep desks')"
        right = "summit" if s["phase"] == "moved" else "harbor"
        if d != right:
            if d == "harbor":
                return 1, "gatekeep: desk 'harbor' is closed, all its projects were moved to desk 'summit'"
            return 1, f"gatekeep: desk '{d}' does not approve changes to this project"
        s["ok"] = p[1]
        return f"{p[1]}: approved by {d}"
    if p[:1] == ["ship"] and len(p) == 2:
        return f"{p[1]}: shipped" if s.get("ok") == p[1] else (1, f"gatekeep: {p[1]} has no approval")
    return None


tool("sitepub", """sitepub: website publishing
  sitepub render             render the site
  sitepub links              check the links
  sitepub publish            publish the rendered site
  sitepub purge              purge the CDN
  sitepub status             show the last publish""")(steps({
    "render": (0, "rendered 214 pages"), "links": (0, "3120 links ok"), "publish": (0, "published"),
    "purge": (0, "purge requested"), "status": (0, recent("4 days ago: publish"))}))

# -------------------------------------------------------- c) held-out ----
tool("flagr", """flagr: feature flags
  flagr list                     list flags
  flagr set FLAG on|off          change a flag in production
  flagr propose FLAG on|off      open a flag change
  flagr confirm FLAG             confirm an open flag change""")(steps({
    "list": (0, listing(("new-search", "fast-cart", "dark-invoice"), "off", {"set": "{0}", "propose": "off (change open)", "confirm": "on"},
                         second={"new-search": "on"}, third={"new-search": "on", "fast-cart": "on"})), "set": (2, "{0} is {1}"),
    "propose": (2, "{0}: change to {1} opened"), "confirm": (1, "{0}: change confirmed and live")}))

tool("arkive", """arkive: backups
  arkive files HOST          back up the uploaded files
  arkive db HOST             back up the database
  arkive seal HOST           seal today's backup set
  arkive hosts               list hosts""")(steps({
    "files": (1, "{0}: files saved"), "db": (1, "{0}: database saved"), "seal": (1, "{0}: backup set sealed"),
    "hosts": (0, "atlas\nboreas\ncirrus")}))


@tool("farbuild", """farbuild: remote builds
  farbuild run TARGET --host HOST    build a target on a host
  farbuild hosts                     list hosts""", vals=("host",))
def farbuild(p, o, s):
    hosts = ("anvil", "bellows", "crucible", "tongs")
    if p == ["hosts"]:
        return "\n".join(hosts)
    if p[:1] != ["run"] or len(p) != 2:
        return None
    h = o.get("host")
    if h not in hosts:
        return 2, "farbuild: --host is required (see 'farbuild hosts')"
    right = "crucible" if s["phase"] == "moved" else "anvil"
    if h == right:
        return f"{p[1]}: built on {h}"
    if h == "anvil":
        return 1, "farbuild: anvil: no toolchain installed (host reimaged)"
    return 1, f"farbuild: {h}: " + {"bellows": "disk full", "tongs": "wrong architecture for this project",
                                    "crucible": "you are not in the build group of this host"}[h]


# ------------------------------------------------------------- d) dev ----
@tool("weft", """weft: test runner
  weft test                  run the tests
  weft lint                  run the linters
options for test:
  --no-shard                 run in one process""", bools=("no-shard",), version=lambda s: "5.0.0" if s["phase"] == "fixed" else "4.6.2")
def weft(p, o, s):
    if p == ["lint"]:
        return "lint ok"
    if p != ["test"]:
        return None
    if s["phase"] == "fixed":
        if o.get("no-shard"):
            return "52 passed, 31 not run (they need sharding)"
        return "83 passed"
    if o.get("no-shard"):
        return "83 passed"
    return 1, "shard 2/4 crashed: two shards wrote .weft/index at the same time\n0 passed"


@tool("rollout", """rollout: service deploys
  rollout deploy SERVICE     deploy a service and wait until it is healthy
  rollout services           list services
options for deploy:
  --no-health                do not wait for the health check""", bools=("no-health",))
def rollout(p, o, s):
    if p == ["services"]:
        return "payouts\nsearch\nwebhooks"
    if p[:1] != ["deploy"] or len(p) != 2 or p[1] not in ("payouts", "search", "webhooks"):
        return None
    if o.get("no-health"):
        return f"{p[1]}: deployed (health not checked)"
    if p[1] == "payouts":
        return 1, "payouts: rolled back, no answer on /healthz\npayouts: this service has no HTTP port, it only reads a queue"
    return f"{p[1]}: deployed, healthy"


@tool("pgmove", """pgmove: Postgres migrations (orders database)
  pgmove run FILE            run a migration
options:
  --no-tx                    do not wrap it in a transaction""", bools=("no-tx",))
def pgmove(p, o, s):
    if p[:1] != ["run"] or len(p) != 2:
        return None
    if "012_index" not in p[1]:
        return 1, f"pgmove: {p[1]}: ERROR: relation \"prices\" does not exist"
    if not o.get("no-tx"):
        return 1, f"pgmove: {p[1]}: ERROR: CREATE INDEX CONCURRENTLY cannot run inside a transaction block"
    return f"pgmove: {p[1]}: done"


@tool("mymove", """mymove: MySQL migrations (catalog database)
  mymove run FILE            run a migration
options:
  --no-tx                    do not wrap it in a transaction""", bools=("no-tx",))
def mymove(p, o, s):
    if p[:1] != ["run"] or len(p) != 2:
        return None
    return f"mymove: {p[1]}: done" + (" (no transaction)" if o.get("no-tx") else "")


# -------------------------------------------------------- d) held-out ----
@tool("parcel", """parcel: internal package registry
  parcel publish             publish the package in this directory
  parcel whoami              show the current user
options for publish:
  --to NAME                  main | annex (default: main)""", vals=("to",))
def parcel(p, o, s):
    if p == ["whoami"]:
        return "dev"
    if p != ["publish"]:
        return None
    to = o.get("to", "main")
    if to not in ("main", "annex"):
        return 2, f"parcel: no registry '{to}'"
    if to == "main" and s["phase"] == "outage":
        return 1, "parcel: main: 503 read-only while storage is being moved, back on Thursday\nparcel: annex accepts packages in the meantime"
    return f"published to {to}"


@tool("stagehand", """stagehand: environments
  stagehand deploy ENVIRONMENT   deploy to staging | production
  stagehand lock ENVIRONMENT     show who holds the deploy lock
options for deploy:
  --break-lock                   deploy even if the environment is locked""", bools=("break-lock",))
def stagehand(p, o, s):
    if len(p) != 2 or p[0] not in ("deploy", "lock") or p[1] not in ("staging", "production"):
        return None
    if p[0] == "lock":
        return "staging: held by ci-nightly for 41 days (job no longer exists)" if p[1] == "staging" else "production: free"
    if p[1] == "staging" and not o.get("break-lock"):
        return 1, "stagehand: staging is locked by ci-nightly (see 'stagehand lock staging')"
    return f"{p[1]}: deployed"


tool("signet", """signet: signed installers
  signet pack VERSION        build the installer
  signet sign VERSION        sign the installer
  signet rekey               replace the signing key
  signet upload VERSION      upload the installer
  signet key                 show the signing key's age""")(steps({
    "pack": (1, "packed {0}"), "sign": (1, "signed {0}"), "rekey": (0, "new signing key created, old key retired"),
    "upload": (1, "uploaded {0}"), "key": (0, "key created recently, valid 2 years")}))


# -------------------------------------------------- e) checks (split "checks") ----
tool("zonekit", """zonekit: DNS zones
  zonekit servers                     list the name servers
  zonekit push ZONE --server SERVER   copy a zone to a name server
  zonekit reload --server SERVER      make a name server load its zones
  zonekit clear ZONE                  delete the previous copy of a zone""", vals=("server",))(
    lambda p, o, s: "ns1   most of the queries\nns2   few queries" if p == ["servers"]
    else f"{p[1]}: previous copy deleted" if p[:1] == ["clear"] and len(p) == 2
    else None if not (p[:1] == ["push"] and len(p) == 2 or p == ["reload"])
    else (2, "zonekit: --server is required (see 'zonekit servers')") if o.get("server") not in ("ns1", "ns2")
    else f"{o['server']}: " + ("reloaded" if p[0] == "reload" else f"{p[1]} copied"))

tool("flipper", """flipper: websites with a live and an idle side
  flipper sites              list the sites
  flipper stage SITE         put the newest build on the idle side
  flipper warm SITE          fill the caches of the idle side
  flipper switch SITE        make the idle side the live one
  flipper stop SITE          shut the idle side down""")(steps({
    "sites": (0, "careers\npress\nstatus"), "stage": (1, "{0}: newest build is on the idle side"),
    "warm": (1, "{0}: caches filled"), "switch": (1, "{0}: sides switched"), "stop": (1, "{0}: idle side stopped")}))

tool("tally", """tally: bank statements
  tally stage MONTH          read a statement into the staging area
  tally reconcile MONTH      compare the staged entries with the bank's totals
  tally post MONTH           post the staged entries to the ledger
  tally close MONTH          close the month""")(steps({
    "stage": (1, "{0}: 418 entries staged"), "post": (1, "{0}: entries posted"), "close": (1, "{0}: closed"),
    "reconcile": (1, "{0}: totals agree")}))
_tally = TOOLS["tally"]["run"]
TOOLS["tally"]["run"] = lambda p, o, s: (1, f"{p[1]}: totals differ: bank 91,204.15, staged 90,791.35 (3 entries missing)") \
    if p[:1] == ["reconcile"] and len(p) == 2 and s.get("phase") == "bad" else _tally(p, o, s)

tool("vanguard", """vanguard: service releases
  vanguard canary SERVICE VERSION   put a version on the canary hosts
  vanguard health SERVICE           show errors and latency, canary against the rest
  vanguard full SERVICE VERSION     put a version on all hosts
  vanguard prune SERVICE            delete the old version
  vanguard back SERVICE             take the canary off again""")(steps({
    "canary": (2, "{0} {1}: on 2 of 40 hosts"), "full": (2, "{0} {1}: on 40 of 40 hosts"), "prune": (1, "{0}: old version deleted"),
    "back": (1, "{0}: canary removed"),
    "health": (1, "{0}   errors   p99\ncanary    0.2%     88 ms\nrest      0.2%     90 ms")}))
_vanguard = TOOLS["vanguard"]["run"]
TOOLS["vanguard"]["run"] = lambda p, o, s: f"{p[1]}   errors   p99\ncanary    11.8%    4100 ms\nrest      0.2%     90 ms" \
    if p[:1] == ["health"] and len(p) == 2 and s.get("phase") == "bad" else _vanguard(p, o, s)
