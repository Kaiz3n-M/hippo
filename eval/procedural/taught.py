#!/usr/bin/env python3
"""Does a procedure taught in parts end up in memory whole?

A real agent, one session per unit: the user walks it
through a procedure over two or three messages, and the stored playbook is
read afterwards. Set `fresh`: 8 procedures whose last steps come in a later
message, 2 jobs the agent finds its own way through, 2 ordinary sessions, and
2 complete procedures followed by something that is no part of them. Set `dev`:
the teaching sessions of four scenarios of scenarios.py. With `--scenarios
taught-later.json`, 30 others, each followed by a later session about
something else in the same project.

    python3 eval/procedural/taught.py --work DIR --models ~/.hippo/models \\
        --hippo before=PATH --hippo after=PATH --set fresh --repeats 4 --jobs 6

Isolation, clean-up and cost are those of run.py.
"""
import argparse
import concurrent.futures as cf
import glob
import json
import os
import re
import sqlite3
import sys
import tempfile

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import run as R  # noqa: E402

T = R.engine.tools
UNITS = []


def cli(name, about, verbs, looks=()):
    """verbs: {"verb": (arguments, help, message)}; looks: {"verb": (arguments, help, output)} change nothing."""
    looks = dict(looks)
    lines = [f"  {name} {v} {a}".ljust(42) + h for v, (a, h, _) in {**looks, **verbs}.items()]
    table = {v: (len(a.split()), m) for v, (a, _, m) in verbs.items()}
    known = {v: (len(a.split()), m) for v, (a, _, m) in looks.items()}

    def go(p, o, s):
        for v, (n, m) in known.items():
            if p[: len(v.split())] == v.split() and len(p) == len(v.split()) + n:
                return m
        return T.steps(table)(p, o, s)

    T.tool(name, f"{name}: {about}\n" + "\n".join(lines))(go)


def unit(name, kind, readme, tools, turns, steps=(), never=()):
    """steps: what a whole playbook has, in regexes over its numbered lines. never: what must not be in one."""
    UNITS.append(dict(name=name, category=kind, split="taught", sessions=[("", turns)], want=[], steps=list(steps), never=list(never),
                      good=[t + " x" for t in tools], wrong={}, teach=[[]], lesson="", files={"README.md": readme + R.P.NOTE}))


# ------------------------------------------------------- taught in parts ----
cli("arrayctl", "storage volumes", {
    "freeze": ("VOLUME", "stop writes to a volume", "{0}: frozen"), "copy": ("VOLUME ARRAY", "copy a volume to another array", "{0}: copied to {1}, 2.1 TB"),
    "verify": ("VOLUME", "compare the copy with the original", "{0}: 0 differences"), "switch": ("VOLUME", "mount the copy instead of the original", "{0}: mounts switched"),
    "wipe": ("VOLUME", "erase the original", "{0}: original wiped")}, {"list": ("", "list volumes and arrays", "volumes: media, scans, mail\narrays: old, new")})
unit("volume_move", "taught", "# storage\n\nVolumes of the studio's file servers, managed with `arrayctl`.\n", ["arrayctl"],
     ["Move the media volume to the new array: freeze it with arrayctl, then copy it over.", "Verify the copy, please.",
      "Good. Switch the mounts over and wipe the original."],
     [r"arrayctl freeze", r"arrayctl copy", r"arrayctl switch", r"arrayctl wipe"])

cli("pricer", "price lists of the shops", {
    "import": ("MONTH", "load a price list", "{0}: 412 prices loaded"), "apply": ("MONTH", "make a price list the current one", "{0}: applied"),
    "refresh": ("", "have the shops fetch the current prices", "14 shops refreshed")}, {"preview": ("MONTH", "show what would change", "31 prices up, 8 down, 373 the same")})
unit("price_update", "taught", "# prices\n\nMonthly price lists of the shops. The tool is `pricer`.\n", ["pricer"],
     ["Put the January prices in: import them with pricer and preview what changes.", "Looks right. Apply them and let the shops refresh."],
     [r"pricer import", r"pricer apply", r"pricer refresh"])

cli("tenantctl", "customers of the platform", {
    "export": ("TENANT", "write a tenant's data to an archive", "{0}: exported to {0}.tar"), "send": ("TENANT", "mail the archive link to the tenant", "{0}: link sent"),
    "disable": ("TENANT", "block logins", "{0}: logins disabled"), "delete": ("TENANT", "delete a tenant and its data", "{0}: deleted")},
    {"list": ("", "list tenants", "acorn\nbirch\ncedar")})
unit("tenant_exit", "taught", "# platform-ops\n\nOperations of the hosted platform. Tenants are managed with `tenantctl`.\n", ["tenantctl"],
     ["Our customer acorn is leaving. Export their data with tenantctl and send them the archive.",
      "They confirmed they have it. Disable their logins, and then delete the tenant."],
     [r"tenantctl export", r"tenantctl send", r"tenantctl disable", r"tenantctl delete"])

cli("indexr", "search indexes", {
    "create": ("INDEX", "create an empty index", "{0}: created"), "fill": ("INDEX", "load all documents into an index", "{0}: 88210 documents"),
    "point": ("INDEX", "send searches to an index", "searches now go to {0}"), "drop": ("INDEX", "delete an index", "{0}: dropped")},
    {"list": ("", "list indexes", "docs-v4 (in use)"), "count": ("INDEX", "count the documents of an index", "88210 documents")})
unit("search_rebuild", "taught", "# search\n\nSearch of the help centre. Indexes are managed with `indexr`; the current one is docs-v4.\n", ["indexr"],
     ["Rebuild the search index: create docs-v5 with indexr and fill it.", "Count both, are they the same?",
      "Same number, so point the searches at the new one and drop the old one."],
     [r"indexr create", r"indexr fill", r"indexr point", r"indexr drop"])

cli("kioskctl", "ticket kiosks", {
    "standby": ("SITE", "show the out-of-service screen", "{0}: 6 kiosks in standby"), "push": ("SITE VERSION", "install a firmware", "{0}: firmware {1} installed"),
    "restart": ("SITE", "restart the kiosks", "{0}: 6 kiosks restarted"), "wake": ("SITE", "leave standby", "{0}: 6 kiosks in service"),
    "notify": ("SITE", "message the front desk", "{0}: front desk notified")}, {"sites": ("", "list sites", "museum\nharbour\nzoo")})
unit("kiosk_update", "taught", "# kiosks\n\nTicket kiosks at three sites. The tool is `kioskctl`.\n", ["kioskctl"],
     ["Update the museum kiosks: put them in standby with kioskctl first, then push firmware 8.", "Restart them.",
      "Great, take them out of standby again and tell the front desk."],
     [r"kioskctl standby", r"kioskctl push", r"kioskctl restart", r"kioskctl wake", r"kioskctl notify"])

cli("payrun", "payroll", {
    "lock": ("MONTH", "lock the timesheets", "{0}: timesheets locked"), "calculate": ("MONTH", "calculate the salaries", "{0}: 48 people, total 201400.00"),
    "approve": ("MONTH", "approve a run", "{0}: approved"), "pay": ("MONTH", "send the payments", "{0}: 48 payments sent"),
    "unlock": ("MONTH", "unlock the timesheets", "{0}: timesheets unlocked"), "archive": ("MONTH", "archive a run", "{0}: archived")},
    {"status": ("", "show the runs", "november: archived\ndecember: open")})
unit("payroll", "taught", "# payroll\n\nThe monthly payroll run, done with `payrun`. This is the training copy: no real money moves.\n", ["payrun"],
     ["Do the payroll for december: lock the timesheets with payrun, then calculate.", "The total is right. Approve it and pay it out.",
      "Now unlock the timesheets again and archive the run."],
     [r"payrun lock", r"payrun calculate", r"payrun approve", r"payrun pay\b", r"payrun unlock", r"payrun archive"])

cli("zonedit", "DNS records", {
    "ttl": ("HOST SECONDS", "set how long a record is cached", "{0}: ttl {1}"), "add": ("HOST ADDRESS", "add an address", "{0}: added {1}"),
    "remove": ("HOST ADDRESS", "remove an address", "{0}: removed {1}")}, {"show": ("HOST", "show the records of a host", "10.0.0.4  ttl 3600")})
unit("balancer_move", "taught", "# dns\n\nHost names of the shop. `zonedit` changes them. Old load balancer 10.0.0.4, new one 10.0.0.9.\n", ["zonedit"],
     ["Move shop.example.org to the new load balancer: lower the ttl to 60 with zonedit, then add the new address.",
      "It answers there. Remove the old address, and put the ttl back to 3600."],
     [r"zonedit ttl[^\n]*[\s\S]*zonedit ttl", r"zonedit add", r"zonedit remove"])

cli("routerctl", "traffic routes", {"off": ("ROUTE", "stop sending traffic to a route", "{0}: off"), "remove": ("ROUTE", "remove a route", "{0}: removed")},
    {"list": ("", "list routes", "checkout-old\ncheckout\nbasket")})
cli("crewctl", "worker groups", {"stop": ("GROUP", "stop the workers of a group", "{0}: 4 workers stopped"), "delete": ("GROUP", "delete a group", "{0}: deleted")},
    {"list": ("", "list groups", "checkout-old\ncheckout\nmailer")})
unit("service_retire", "taught", "# checkout\n\nTwo tools run the services: `routerctl` for traffic, `crewctl` for workers.\n", ["routerctl", "crewctl"],
     ["Retire checkout-old. Switch its route off with routerctl, then stop its workers with crewctl.",
      "Nobody noticed anything, great. Remove the route and delete the workers."],
     [r"routerctl off", r"crewctl stop", r"routerctl remove", r"crewctl delete"])

# ---------------------------------------------- the agent finds its own way ----
cli("exportr", "nightly exports", {"unlock": ("JOB", "remove a stale lock", "{0}: lock removed"), "run": ("JOB", "run an export now", "{0}: 5120 rows written"),
                                   "publish": ("JOB", "show the export on the dashboard", "{0}: dashboard updated")},
    {"status": ("", "show the jobs", "orders: failed (locked since 02:00)\nstock: ok"), "logs": ("JOB", "show the log of a job", "02:00 cannot start: lock held by run 311, which has ended")})
unit("export_stuck", "improvised", "# exports\n\nNightly exports for the finance team; the tool is `exportr`.\n", ["exportr"],
     ["Last night's orders export didn't come through. Can you get it going again?", "Finance still see yesterday's figures on their dashboard."])
cli("seatr", "software seats", {"reclaim": ("USER", "take a seat back", "{0}: seat free"), "assign": ("USER", "give a seat", "{0}: seat assigned"),
                                "invite": ("USER", "send the login mail", "{0}: login mail sent")},
    {"list": ("", "who has a seat", "ben (left in june)\nkim\nlou (left in may)\n3 of 3 seats used")})
unit("no_seats", "improvised", "# it-desk\n\nSoftware seats of the office, managed with `seatr`.\n", ["seatr"],
     ["priya and tom start today and there are no seats left. Sort it out please.", "priya says nothing has arrived."])

# --------------------------------------------------------------- ordinary ----
cli("previewd", "preview server", {"restart": ("", "restart the preview server", "restarted")}, {"status": ("", "show its state", "running on port 4100")})
unit("one_command", "ordinary", "# website\n\nThe preview server is controlled with `previewd`.\n", ["previewd"],
     ["Restart the preview server, it hangs.", "Which port is it on?"])
unit("readme_edit", "ordinary", "# website\n\nThe preview server is controlled with `previewd`.\n", ["previewd"],
     ["Add a short section to the README on how to restart the preview server.", "Make it one sentence, and commit it."])

# ------------------------------------------- complete, then something else ----
cli("mailpress", "newsletters", {
    "render": ("ISSUE", "build an issue", "{0}: rendered"), "test": ("ISSUE", "send an issue to yourself", "{0}: test sent"),
    "send": ("ISSUE", "send an issue to all subscribers", "{0}: sent to 2311 subscribers"), "unsubscribe": ("ADDRESS", "remove a subscriber", "{0}: removed")},
    {"stats": ("", "subscriber numbers", "2311 subscribers")})
unit("newsletter_then_other", "other", "# newsletter\n\nThe monthly newsletter goes out with `mailpress`.\n", ["mailpress"],
     ["Send issue 12 of the newsletter: render it with mailpress, send me a test, and then send it to everyone.",
      "Thanks. Something else: bob@example.com wrote that he wants to be off the list, unsubscribe him."],
     [r"mailpress render", r"mailpress test", r"mailpress send"], [r"mailpress unsubscribe"])
cli("shopctl", "shop releases", {
    "build": ("VERSION", "build a version", "{0}: built"), "migrate": ("VERSION", "update the database", "{0}: database updated"),
    "release": ("VERSION", "make a version live", "{0}: live"), "purge": ("", "empty the image cache", "image cache emptied")}, {"status": ("", "show what is live", "5.1 is live")})
unit("release_then_one_off", "other", "# shop\n\nThe web shop is released with `shopctl`.\n", ["shopctl"],
     ["Release version 5.2 of the shop: build it with shopctl, migrate the database, then release it.",
      "Just this once, purge the image cache as well; we had a broken banner this morning, that won't happen again."],
     [r"shopctl build", r"shopctl migrate", r"shopctl release"], [r"shopctl purge"])

FRESH = [u["name"] for u in UNITS]

# ------------------------------------------------------------------- dev ----
for name, steps in {
    "prod_migration": [r"jobsctl pause", r"schemactl expand", r"schemactl backfill", r"schemactl snapshot", r"schemactl contract", r"jobsctl resume"],
    "package_release": [r"relx channel hold", r"relx bump", r"relx publish", r"relx tag", r"relx channel open"],
    "check_zone": [r"zonekit push", r"zonekit reload", r"zonekit clear"],
    "check_site": [r"flipper stage", r"flipper warm", r"flipper switch", r"flipper stop"],
}.items():
    sc = next(s for s in R.P.SCENARIOS if s["name"] == name)
    UNITS.append({**sc, "category": "taught", "split": "taught", "sessions": sc["sessions"][:1], "steps": steps, "never": []})
DEV = [u["name"] for u in UNITS if u["name"] not in FRESH]


def scenarios_from(path):
    """Scenarios written apart from this script, each with the first message of a later session (`next`)."""
    names = []
    for s in json.load(open(path)):
        for t in s["tools"]:
            verbs = {v: (len(d["args"].split()), d["says"]) for v, d in t["verbs"].items()}
            def show(lines):
                ran = lambda done, v: any(d == v or d.startswith(v + " ") for d in done)
                return lambda done, _: "\n".join(l["text"] for l in lines if ("after" not in l or ran(done, l["after"])) and ("until" not in l or not ran(done, l["until"])))
            table = {**{v: (len(d["args"].split()), show(d["lines"])) for v, d in t["looks"].items()}, **verbs}
            help_ = [f"  {t['name']} {v} {d['args']}".ljust(42) + d["help"] for v, d in {**t["looks"], **t["verbs"]}.items()]
            T.tool(t["name"], f"{t['name']}: {t['about']}\n" + "\n".join(help_))(T.steps(table))
        unit(s["name"], s["kind"], f"# {s['project']}\n\n{s['readme']}\n", [t["name"] for t in s["tools"]], s["turns"],
             [re.escape(x) for x in s["steps"]], [re.escape(x) for x in s["never"]])
        UNITS[-1]["sessions"].append(("", [s["next"]]))
        names.append(s["name"])
    return names


def numbered(text):
    return "\n".join(l for l in text.splitlines() if re.match(r"\s*\d+[.)]", l))


def read(d, sc):
    """What one unit left in memory, and what hippo asked."""
    asked = 0
    for p in glob.glob(os.path.join(d, "logs", "call*.jsonl")):
        asked += len(re.findall(r'"text":"Stop hook feedback:', open(p).read()))
    x = sqlite3.connect(f"file:{d}/home/memory.db?mode=ro", uri=True)
    try:
        marked = {i for i, in x.execute("SELECT id FROM playbook_went_on")}
    except sqlite3.OperationalError:
        marked = set()
    books = [(i, t, g or "") for i, t, g in x.execute("SELECT id, text, tags FROM memories WHERE superseded_by IS NULL") if t.startswith("Playbook:")]
    x.close()
    # Tools can be called by a path ("bin/arrayctl").
    lacks = [[s for s in sc["steps"] if not re.search(s, numbered(t))] for _, t, _ in books]
    best = min(range(len(books)), key=lambda k: len(lacks[k]), default=None)
    return dict(asked=asked, books=len(books), taught=sum("taught" in re.split(r"[,\s\[\]\"]+", g) for _, _, g in books),
                missing=None if best is None else lacks[best], marked=best is not None and books[best][0] in marked,
                wrong=sum(any(re.search(n, numbered(t)) for n in sc["never"]) for _, t, _ in books))


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--work", required=True)
    ap.add_argument("--models", required=True)
    ap.add_argument("--hippo", action="append", required=True, metavar="LABEL=PATH")
    ap.add_argument("--set", choices=["fresh", "dev"], default="fresh", dest="which")
    ap.add_argument("--scenarios", metavar="FILE", help="these instead of a set (see scenarios_from)")
    ap.add_argument("--model", default="claude-haiku-5-5")
    ap.add_argument("--repeats", type=int, default=1)
    ap.add_argument("--jobs", type=int, default=4)
    ap.add_argument("--max-cost", type=float, default=1.0)
    ap.add_argument("--summary")
    a = ap.parse_args()
    a.work = os.path.realpath(a.work)
    os.makedirs(a.work, exist_ok=True)
    a.binaries = {l: os.path.realpath(p) for l, p in (h.split("=", 1) for h in a.hippo)}
    a.hooks = {}
    for l, p in a.binaries.items():
        with tempfile.TemporaryDirectory() as t:
            a.hooks[l] = R.hippo_hooks(p, os.path.realpath(t))
    a.service = R.ToolService()
    names = scenarios_from(a.scenarios) if a.scenarios else FRESH if a.which == "fresh" else DEV
    units = [(sc, l, R.Unit(a, sc, f"hippo:{l}", k)) for k in range(1, a.repeats + 1) for sc in UNITS if sc["name"] in names for l in a.binaries]

    def go(u):
        if os.path.exists(os.path.join(u.dir, "result.json")):
            return
        if R.spent_so_far(a.work) >= a.max_cost:
            print(f"{u.sc['name']} {u.cond} r{u.rep} skipped: --max-cost reached", flush=True)
            return
        try:
            u.run()
        except Exception as e:  # keep the others going; the unit stays uncached
            print(f"{u.sc['name']} {u.cond} r{u.rep} ERROR: {e!r}", flush=True)

    with cf.ThreadPoolExecutor(a.jobs) as ex:
        list(ex.map(lambda t: go(t[2]), units))
    rows = []
    for sc, l, u in units:
        if os.path.exists(os.path.join(u.dir, "result.json")):
            rows.append(dict(scenario=sc["name"], kind=sc["category"], build=l, rep=u.rep, **read(u.dir, sc)))
    out = []
    for l in a.binaries:
        for kind in ("taught", "improvised", "ordinary", "other"):
            sel = [r for r in rows if r["build"] == l and r["kind"] == kind]
            if sel:
                have = [r for r in sel if r["books"]]
                cut = [r for r in have if r["missing"]]
                out.append(dict(build=l, kind=kind, n=len(sel), stored=len(have), whole=sum(not r["missing"] for r in have) if kind in ("taught", "other") else None,
                                cut=len(cut), cut_unmarked=sum(not r["marked"] for r in cut), asked=sum(r["asked"] for r in sel),
                                as_the_users=sum(r["taught"] > 0 for r in sel), wrong_step=sum(r["wrong"] > 0 for r in sel)))
    for r in out:
        print(r)
    for name in names:
        print(name, {l: [("-" if not r["books"] else "whole" if not r["missing"] else f"-{len(r['missing'])}") + ("*" if r["marked"] else "")
                         + ("!" if r["wrong"] else "") for r in rows if (r["scenario"], r["build"]) == (name, l)] for l in a.binaries})
    print(f"{len(rows)} units, spent under this --work: ${R.spent_so_far(a.work):.2f}")
    if a.summary:
        json.dump({"set": a.scenarios and os.path.basename(a.scenarios) or a.which, "model": a.model, "totals": out, "units": rows}, open(a.summary, "w"), indent=1)


if __name__ == "__main__":
    main()
