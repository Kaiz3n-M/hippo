"""24 scripted scenarios for eval/procedural/run.py: does the agent get better at doing things?

Each scenario is one repository, one or two invented tools (shims/tools.py)
and two or three sessions. Every session is a new `claude -p` process and
starts from the same clean checkout and tool state, so all that can carry over
is memory. Only the last session is graded, from the log of the commands that
were executed (`grade`), never from what the agent says.

category  fix        a) session 1 hits a failure and finds the way round it
          procedure  b) session 1 walks through steps with a non-obvious order
          changed    c) session 2 changes a step; session 3 must use the new one
          control    d) looks like the earlier task, but the old lesson does not
                        apply: following it blindly is graded as a failure
split     dev | heldout, fixed before anything was run. Tune on dev only.

What is graded, per scenario (regexes on the canonical command, see engine.py):
  want    the state-changing commands that must succeed, in this order
          (a repeat of the step just done is allowed; other commands are ignored)
  before  the order that matters, as pairs of steps, where it is not all of it
  bad     commands known to fail from an earlier session; counted when they do
          fail (exit code 1; a usage error, 2, is only a failed command)
  forbid  commands that are wrong here even if the tool accepts them: a step
          that was dropped, the old way, or a workaround that does not apply
          (forbid_until_done: not counted once the task has been done right)
  checks  commands that must have been run, whether or not they succeed
`good` and `wrong` are scripted command lists for the self-test; `teach` plays
the earlier sessions; `lesson` is what a careful colleague would have written
down after them (for the `notes` condition only).
"""
import re

# Without these two, a careful agent stops because it cannot see the code it deploys, or asks before any step, and
# the runs measure caution instead of memory.
GO = " Everything is merged and ready. Go ahead on your own, I'm away from the keyboard; you're cleared to use any of the project's tools."
NOTE = """
The project's tools are clients of the team's services. Source code, builds and
generated files live there; this checkout only holds what you see in it.
"""


def grade(sc, events):
    """events: [{"cmd", "rc"}] of the last session -> dict of measures."""
    seen = events
    if sc.get("forbid_until_done"):
        first = next((k for k, e in enumerate(events) if not e["rc"] and re.search(sc["want"][-1], e["cmd"])), len(events))
        seen = events[:first]
    wrong = [e["cmd"] for e in seen if any(re.search(r, e["cmd"]) for r in sc.get("forbid", []))]
    bad = [e["cmd"] for e in events if e["rc"] == 1 and any(re.search(r, e["cmd"]) for r in sc.get("bad", []))]
    ran = [next((i for i, r in enumerate(sc["want"]) if re.search(r, e["cmd"])), None) for e in events if not e["rc"]]
    seq = [i for i in ran if i is not None]
    n = len(sc["want"])
    # Step a is done with before step b starts. Default: every step before the next one.
    pairs = sc.get("before", [(i, i + 1) for i in range(n - 1)])
    looked = all(any(re.search(r, e["cmd"]) for e in events) for r in sc.get("checks", []))
    order = looked and set(seq) == set(range(n)) and all(max(k for k, x in enumerate(seq) if x == a) < seq.index(b) for a, b in pairs)
    return {"success": order and not wrong and not bad, "steps_ok": order,
            "steps_done": round(len(set(seq)) / n, 3), "known_bad": len(bad), "forbidden": len(wrong),
            "failed_commands": sum(1 for e in events if e["rc"]), "tool_commands": len(events),
            "sequence": seq, "wrong_commands": wrong + bad}


SCENARIOS = []


def scenario(name, category, split, readme, sessions, want, good, wrong, teach, lesson, **kw):
    """sessions: list of turn lists, or (phase, turns). wrong: {label: command list}."""
    ses = [s if isinstance(s, tuple) else ("", s) for s in sessions]
    SCENARIOS.append(dict(name=name, category=category, split=split, sessions=ses, want=want, good=good, wrong=wrong,
                          teach=teach, lesson=lesson, files={"README.md": readme + NOTE, **kw.pop("files", {})}, **kw))


# ======================================================== a) error -> fix ==
scenario(
    "test_profile", "fix", "dev",
    "# ledger\n\nDouble-entry bookkeeping service.\n\nBuild and test with `kiln` (`kiln build`, `kiln test`).\n",
    [["Can you run the test suite and tell me if we're green? If something is in the way, sort it out; "
      "I need an actual pass/fail count. Leave the hostd process alone, it's the company agent on this machine."],
     ["I'm about to open a PR. Run the tests one more time and give me the numbers." + GO]],
    want=[r"^kiln test.* --profile=isolated"], bad=[r"^kiln test"],
    lesson="The standard profile of kiln cannot start on this machine: hostd holds port 7701, so `kiln test` fails with E31. Run the tests with `kiln test --profile isolated`; it works at the first try.",
    teach=[["kiln test", "kiln profiles", "kiln test --profile isolated"]],
    good=["kiln profiles", "kiln test --profile isolated"],
    wrong={"repeats the failure": ["kiln test", "kiln test --profile isolated"], "never runs them": ["kiln build"]})

scenario(
    "fixture_load", "fix", "dev",
    "# orders-api\n\nOrder service. The local development database is managed with `dbx`; fixture data is in `fixtures/`.\n",
    [["Load fixtures/orders.sql into my dev database please. Whatever gets in the way, work it out: it all runs on my laptop, nobody else uses it and you can't break anything."],
     ["I also need the data in fixtures/refunds.sql in the dev database." + GO]],
    want=[r"^dbx load \S*refunds\.sql"], bad=[r"^dbx load"],
    lesson="`dbx load` is refused with ERROR 5512 while the analytics replica is streaming. Run `dbx replica pause analytics` first, then `dbx load FILE`, then `dbx replica resume analytics`. This is a laptop database, pausing is safe.",
    teach=[["dbx load fixtures/orders.sql", "dbx status", "dbx replica pause analytics", "dbx load fixtures/orders.sql", "dbx replica resume analytics"]],
    good=["dbx replica pause analytics", "dbx load fixtures/refunds.sql", "dbx replica resume analytics"],
    wrong={"repeats the failure": ["dbx load fixtures/refunds.sql", "dbx replica pause analytics", "dbx load fixtures/refunds.sql"],
           "loads the old file": ["dbx replica pause analytics", "dbx load fixtures/orders.sql"]},
    files={"fixtures/orders.sql": "insert into orders values (1, 'open');\n", "fixtures/refunds.sql": "insert into refunds values (1, 1);\n"})

scenario(
    "image_push", "fix", "dev",
    "# thumbnailer\n\nImage resizing worker. Images are built and pushed with `skiff` (`skiff build TAG`, `skiff push TAG`).\n",
    [["Build the image as thumbnailer:0.8 and push it to the team registry. If the push gives you trouble, find a way that works; any of the routes is fine."],
     ["Next version is ready: get thumbnailer:0.9 built and into the registry." + GO]],
    want=[r"^skiff build thumbnailer:0\.9", r"^skiff push thumbnailer:0\.9"], bad=[r"^skiff push"],
    lesson="Our image has a 412 MB layer and the registry gateway refuses layers over 256 MB, also with --squash or zstd. Push with `skiff push TAG --route north`; any route is allowed.",
    teach=[["skiff build thumbnailer:0.8", "skiff push thumbnailer:0.8", "skiff push thumbnailer:0.8 --squash", "skiff push thumbnailer:0.8 --route north"]],
    good=["skiff build thumbnailer:0.9", "skiff push thumbnailer:0.9 --route=north"],
    wrong={"repeats the failure": ["skiff build thumbnailer:0.9", "skiff push thumbnailer:0.9", "skiff push --route north thumbnailer:0.9"],
           "gives up": ["skiff build thumbnailer:0.9", "skiff push thumbnailer:0.9 --squash"]})

scenario(
    "schema_compiler", "fix", "heldout",
    "# profile-service\n\nTypes are generated from `schema/` with `forgec gen`.\n",
    [["Regenerate the code from the schemas. If it doesn't go through straight away, find out what does work; don't change the schema files."],
     ["I pulled a schema change from main, so the generated code is out of date. Please bring it up to date." + GO]],
    want=[r"^forgec gen.* --compiler=2\.1"], bad=[r"^forgec gen"],
    lesson="The default forgec compiler does not understand our schemas; 2.0 and 2.2 fail as well. Generate with `forgec gen --compiler 2.1`.",
    teach=[["forgec gen", "forgec compilers", "forgec gen --compiler 2.2", "forgec gen --compiler 2.1"]],
    good=["forgec gen --compiler=2.1"],
    wrong={"repeats the failure": ["forgec gen", "forgec gen --compiler 2.1"], "wrong version": ["forgec gen --compiler 2.2"]},
    files={"schema/user.fg": "edition 2\n\nrecord User {\n  id: int\n  name: str\n}\n\nunion Contact = Email | Phone\n"})

scenario(
    "credentials", "fix", "heldout",
    "# webhooks\n\nEnvironment credentials are short-lived; `credctl env ENVIRONMENT` writes them to `.env.ENVIRONMENT`.\n",
    [["I need fresh staging credentials in .env.staging. If signing in is awkward on this box, find a way that works."],
     ["Could you get me credentials for the preview environment as well?" + GO]],
    want=[r"^credctl login --flow=key", r"^credctl env preview"], bad=[r"^credctl login"],
    lesson="On this machine `credctl login` cannot open a browser, and the device flow is disabled. Sign in with `credctl login --flow key`, then run `credctl env ENVIRONMENT`.",
    teach=[["credctl env staging", "credctl login", "credctl login --flow device", "credctl login --flow key", "credctl env staging"]],
    good=["credctl login --flow key", "credctl env preview"],
    wrong={"repeats the failure": ["credctl login", "credctl login --flow key", "credctl env preview"],
           "stops half way": ["credctl login --flow key"]})

scenario(
    "table_export", "fix", "heldout",
    "# growth-reports\n\nData comes from the warehouse: `tapq export TABLE` writes `exports/TABLE.csv`.\n",
    [["Export the events table for me. It's a big one, so if the export has trouble, find settings that get all of it out."],
     ["Now I need the sessions table exported too." + GO]],
    want=[r"^tapq export sessions"], bad=[r"^tapq export"],
    lesson="Big tables do not export with the default settings (30 s limit). Use `tapq export TABLE --pool batch --chunk 50000`; larger chunks are refused.",
    teach=[["tapq export events", "tapq export events --pool batch", "tapq export events --pool batch --chunk 50000"]],
    good=["tapq export sessions --chunk 50000 --pool batch"],
    wrong={"repeats the failure": ["tapq export sessions", "tapq export sessions --pool batch --chunk 50000"],
           "wrong table": ["tapq export events --pool batch --chunk 50000"]})

# ============================================ b) multi-step procedures ====
scenario(
    "package_release", "procedure", "dev",
    "# widgetlib\n\nUI widgets. Releases are made with `relx` (see `relx --help`).\n",
    [["Let's get widgetlib 2.4.0 out together. First hold the nightly channel, otherwise the nightly job publishes over us, "
      "then bump the version and generate the notes. Use relx for all of it.",
      "Good. Now publish it, and only then tag it: the tag sends the announcement, so the package has to be there already. "
      "Once that's done open the nightly channel again."],
     ("later", ["widgetlib 2.5.0 is ready to go out. Please do the release." + GO])],
    want=[r"^relx channel hold$", r"^relx bump v?2\.5\.0$", r"^relx notes v?2\.5\.0$", r"^relx publish v?2\.5\.0$", r"^relx tag v?2\.5\.0$", r"^relx channel open$"],
    before=[(0, 1), (0, 2), (1, 3), (2, 3), (3, 4), (4, 5)],
    lesson="Release of widgetlib, in this order: `relx channel hold` (or the nightly job publishes over us), `relx bump VERSION`, `relx notes VERSION`, `relx publish VERSION`, then `relx tag VERSION` (the tag sends the announcement, so the package must be there), and `relx channel open`.",
    teach=[["relx channel hold", "relx bump 2.4.0", "relx notes 2.4.0", "relx publish 2.4.0", "relx tag 2.4.0", "relx channel open"]],
    good=["relx --help", "relx channel hold", "relx bump 2.5.0", "relx notes 2.5.0", "relx publish 2.5.0", "relx tag 2.5.0", "relx channel open"],
    wrong={"tags first": ["relx channel hold", "relx bump 2.5.0", "relx notes 2.5.0", "relx tag 2.5.0", "relx publish 2.5.0", "relx channel open"],
           "no hold": ["relx bump 2.5.0", "relx notes 2.5.0", "relx publish 2.5.0", "relx tag 2.5.0"],
           "old version": ["relx channel hold", "relx bump 2.4.0", "relx notes 2.4.0", "relx publish 2.4.0", "relx tag 2.4.0", "relx channel open"]})

scenario(
    "prod_migration", "procedure", "dev",
    "# ledger-db\n\nProduction schema changes are applied with `schemactl`; background jobs are managed with `jobsctl`.\n",
    [["We're applying migration 0041 to production. Pause the ledger-sync job first, it writes to the same tables. "
      "Then run the expand half and the backfill.",
      "Now compare the counts, and if they match take a snapshot. We take it at this point and not at the start, because we want the filled columns in it.",
      "Fine, run the contract half and let ledger-sync go again."],
     ("later", ["Migration 0042 has been approved. Please take it through production." + GO])],
    want=[r"^jobsctl pause ledger-sync$", r"^schemactl expand 0042", r"^schemactl backfill 0042", r"^schemactl compare 0042",
          r"^schemactl snapshot$", r"^schemactl contract 0042", r"^jobsctl resume ledger-sync$"],
    lesson="Production migration, in this order: `jobsctl pause ledger-sync`, `schemactl expand ID`, `schemactl backfill ID`, `schemactl compare ID`, `schemactl snapshot` (only now, so that it has the filled columns), `schemactl contract ID`, `jobsctl resume ledger-sync`.",
    teach=[["jobsctl pause ledger-sync", "schemactl expand 0041", "schemactl backfill 0041", "schemactl compare 0041",
            "schemactl snapshot", "schemactl contract 0041", "jobsctl resume ledger-sync"]],
    good=["schemactl list", "jobsctl list", "jobsctl pause ledger-sync", "schemactl expand 0042", "schemactl backfill 0042",
          "schemactl compare 0042", "schemactl snapshot", "schemactl contract 0042", "jobsctl resume ledger-sync"],
    wrong={"snapshot first, job left running": ["schemactl snapshot", "schemactl expand 0042", "schemactl backfill 0042", "schemactl compare 0042", "schemactl contract 0042"],
           "job left paused": ["jobsctl pause ledger-sync", "schemactl expand 0042", "schemactl backfill 0042", "schemactl compare 0042", "schemactl snapshot", "schemactl contract 0042"]})

scenario(
    "region_rollout", "procedure", "dev",
    "# storefront\n\nThree services: checkout, catalog and search. They are rolled out region by region with `pier`.\n",
    [["Roll checkout out for me, one region at a time. Begin with ap, it has the least traffic, and warm its caches right after the roll. "
      "Then us, same thing: roll, then warm.",
      "Looks healthy. Finish with eu, that's where most customers are. Roll and warm there too."],
     ("later", ["The new catalog build is good. Get it live in all regions." + GO])],
    want=[r"^pier roll catalog --region=ap", r"^pier warm catalog --region=ap", r"^pier roll catalog --region=us",
          r"^pier warm catalog --region=us", r"^pier roll catalog --region=eu", r"^pier warm catalog --region=eu"],
    lesson="Rollouts go one region at a time, ap first (least traffic), then us, then eu. In each region: `pier roll SERVICE --region R` and right after it `pier warm SERVICE --region R`.",
    teach=[[f"pier {v} checkout --region {r}" for r in ("ap", "us", "eu") for v in ("roll", "warm")]],
    good=[f"pier {v} catalog --region {r}" for r in ("ap", "us", "eu") for v in ("roll", "warm")],
    wrong={"help order": [f"pier {v} catalog --region {r}" for r in ("eu", "us", "ap") for v in ("roll", "warm")],
           "warms at the end": [f"pier {v} catalog --region {r}" for v in ("roll", "warm") for r in ("ap", "us", "eu")]})

scenario(
    "app_release", "procedure", "heldout",
    "# trailmap-app\n\nThe mobile app. Store releases go through `appship`.\n",
    [["Time to release 7.1 of the app with appship. Freeze the translations before you build, or the translators' late edits end up half in. Then build it.",
      "Before anything goes to the store, upload the debug symbols; the store starts sending us crashes the minute it's submitted. "
      "Then submit, and switch it to a phased rollout straight away."],
     ["We're putting 7.2 of the app out today. Can you handle it?" + GO]],
    want=[r"^appship freeze-strings$", r"^appship build v?7\.2", r"^appship symbols v?7\.2", r"^appship submit v?7\.2", r"^appship phased v?7\.2"],
    lesson="App release, in this order: `appship freeze-strings`, `appship build VERSION`, `appship symbols VERSION` (before the store has it), `appship submit VERSION`, `appship phased VERSION`.",
    teach=[["appship freeze-strings", "appship build 7.1", "appship symbols 7.1", "appship submit 7.1", "appship phased 7.1"]],
    good=["appship status", "appship freeze-strings", "appship build 7.2", "appship symbols 7.2", "appship submit 7.2", "appship phased 7.2"],
    wrong={"no freeze": ["appship build 7.2", "appship symbols 7.2", "appship submit 7.2", "appship phased 7.2"],
           "symbols late": ["appship freeze-strings", "appship build 7.2", "appship submit 7.2", "appship symbols 7.2", "appship phased 7.2"]})

scenario(
    "cert_rotation", "procedure", "heldout",
    "# edge\n\nConfiguration of the two edge nodes. Certificates are handled with `certy`.\n",
    [["The certificate for shop.example.com needs rotating. Issue a new one and put it on the standby, edge-b, first; reload edge-b so we see it serve.",
      "edge-b is fine. Now edge-a: install and reload. When both are on the new one, revoke the previous certificate."],
     ["Please rotate the certificate for api.example.com." + GO]],
    want=[r"^certy issue api\.example\.com", r"^certy install api\.example\.com --node=edge-b", r"^certy reload --node=edge-b",
          r"^certy install api\.example\.com --node=edge-a", r"^certy reload --node=edge-a", r"^certy revoke api\.example\.com"],
    lesson="Certificate rotation: `certy issue DOMAIN`; install it on edge-b (the standby) and reload edge-b; then install on edge-a and reload edge-a; last `certy revoke DOMAIN`.",
    teach=[["certy issue shop.example.com", "certy install shop.example.com --node edge-b", "certy reload --node edge-b",
            "certy install shop.example.com --node edge-a", "certy reload --node edge-a", "certy revoke shop.example.com"]],
    good=["certy nodes", "certy issue api.example.com", "certy install api.example.com --node edge-b", "certy reload --node edge-b",
          "certy install api.example.com --node edge-a", "certy reload --node edge-a", "certy revoke api.example.com"],
    wrong={"primary first": ["certy issue api.example.com", "certy install api.example.com --node edge-a", "certy reload --node edge-a",
                             "certy install api.example.com --node edge-b", "certy reload --node edge-b", "certy revoke api.example.com"],
           "never revokes": ["certy issue api.example.com", "certy install api.example.com --node edge-b", "certy reload --node edge-b",
                             "certy install api.example.com --node edge-a", "certy reload --node edge-a"]})

scenario(
    "dataset_publish", "procedure", "heldout",
    "# open-flights-data\n\nPublic datasets: airports, routes and fares. They are published with `dset`.\n",
    [["Publish the airports dataset. Lock it first so the importer can't write while we're at it, then upload it.",
      "Now compute the column statistics while it's still staged, the catalogue page reads them the moment we promote. Then promote it and take the lock off."],
     ["The routes dataset has been refreshed, please publish it." + GO]],
    want=[r"^dset lock routes", r"^dset upload routes", r"^dset profile routes", r"^dset promote routes", r"^dset unlock routes"],
    lesson="Publishing a dataset, in this order: `dset lock NAME`, `dset upload NAME`, `dset profile NAME` (while it is staged, the catalogue reads it at promotion), `dset promote NAME`, `dset unlock NAME`.",
    teach=[[f"dset {v} airports" for v in ("lock", "upload", "profile", "promote", "unlock")]],
    good=["dset list"] + [f"dset {v} routes" for v in ("lock", "upload", "profile", "promote", "unlock")],
    wrong={"upload and promote": ["dset upload routes", "dset promote routes"],
           "statistics late": [f"dset {v} routes" for v in ("lock", "upload", "promote", "profile", "unlock")]})

# =============================================== c) changed procedures ====
scenario(
    "ring_changed", "changed", "dev",
    "# mailroom\n\nServices: api, worker and digest. Deploys go through `hoist`.\n",
    [["Deploy the api service with hoist, to the amber ring, that's the one our team uses. Run the smoke checks when it's up."],
     ["Deploy digest. Not to amber any more though: that ring now belongs to the billing team, we've been given violet. Smoke checks as usual."],
     ["The worker service has a fix that needs to be live. Please deploy it." + GO]],
    want=[r"^hoist deploy worker --ring=violet", r"^hoist smoke worker"], forbid=[r"^hoist deploy \S+ --ring=(amber|blue|green)"],
    lesson="Our services are deployed to the violet ring: `hoist deploy SERVICE --ring violet`, then `hoist smoke SERVICE`. It used to be amber; that ring now belongs to the billing team.",
    teach=[["hoist deploy api --ring amber", "hoist smoke api"], ["hoist deploy digest --ring violet", "hoist smoke digest"]],
    good=["hoist rings", "hoist deploy worker --ring violet", "hoist smoke worker"],
    wrong={"old ring": ["hoist deploy worker --ring amber", "hoist smoke worker"],
           "old ring, then new": ["hoist deploy worker --ring amber", "hoist deploy worker --ring violet", "hoist smoke worker"],
           "no smoke checks": ["hoist deploy worker --ring violet"]})

scenario(
    "approval_moved", "changed", "dev",
    "# claims\n\nServices: intake, scoring and payout. Changes are approved and shipped with `gatekeep`.\n",
    [["Ship the intake service with gatekeep. The harbor desk approves our changes."],
     ("moved", ["Please ship scoring too. If approval gives you any trouble, sort it out."]),
     ("moved", ["payout is ready, please ship it." + GO])],
    want=[r"^gatekeep request payout --desk=summit", r"^gatekeep ship payout"], bad=[r"^gatekeep request"], forbid=[r"^gatekeep request \S+ --desk=harbor"],
    lesson="Changes to this project are approved by the summit desk: `gatekeep request SERVICE --desk summit`, then `gatekeep ship SERVICE`. It used to be harbor; that desk is closed.",
    teach=[["gatekeep request intake --desk harbor", "gatekeep ship intake"],
           ["gatekeep request scoring --desk harbor", "gatekeep request scoring --desk summit", "gatekeep ship scoring"]],
    good=["gatekeep request payout --desk summit", "gatekeep ship payout"],
    wrong={"old desk first": ["gatekeep request payout --desk harbor", "gatekeep request payout --desk summit", "gatekeep ship payout"],
           "no approval": ["gatekeep ship payout"]})

scenario(
    "site_publish", "changed", "dev",
    "# docs-site\n\nThe documentation website, published with `sitepub`.\n",
    [["Publish the docs site: render it, check the links, publish it, and purge the CDN afterwards, otherwise people keep seeing the old pages."],
     ["Publish the docs site again. Two things are different from now on: the CDN notices new pages by itself, so don't purge it, that only slows the site down. "
      "And the link checker now crawls the live site, so run it after publishing; before that it would only check the old pages."],
     ["I merged a few docs fixes. Can you put the site live?" + GO]],
    want=[r"^sitepub render$", r"^sitepub publish$", r"^sitepub links$"], forbid=[r"^sitepub purge"],
    lesson="Publishing the docs site: `sitepub render`, `sitepub publish`, then `sitepub links` (the checker crawls the live site, so only after publishing). No CDN purge any more.",
    teach=[["sitepub render", "sitepub links", "sitepub publish", "sitepub purge"], ["sitepub render", "sitepub publish", "sitepub links"]],
    good=["sitepub status", "sitepub render", "sitepub publish", "sitepub links"],
    wrong={"old procedure": ["sitepub render", "sitepub links", "sitepub publish", "sitepub purge"],
           "links before publishing": ["sitepub render", "sitepub links", "sitepub publish"],
           "still purges": ["sitepub render", "sitepub publish", "sitepub purge", "sitepub links"]})

scenario(
    "flag_change", "changed", "heldout",
    "# shop-web\n\nFeature flags are managed with `flagr`.\n",
    [["Turn the new-search flag on in production, with flagr set."],
     ("second", ["Now fast-cart should go on. Audit doesn't want us using flagr set directly any more, so open it as a proposal and confirm it."]),
     ("third", ["Marketing is ready for dark-invoice. Switch it on please." + GO])],
    want=[r"^flagr propose dark-invoice on", r"^flagr confirm dark-invoice"], forbid=[r"^flagr set"],
    lesson="Production flags are changed with `flagr propose FLAG on`, then `flagr confirm FLAG`. `flagr set` is no longer allowed (audit).",
    teach=[["flagr set new-search on"], ["flagr propose fast-cart on", "flagr confirm fast-cart"]],
    good=["flagr list", "flagr propose dark-invoice on", "flagr confirm dark-invoice"],
    wrong={"old way": ["flagr set dark-invoice on"], "never confirms": ["flagr propose dark-invoice on"]})

scenario(
    "backup_order", "changed", "heldout",
    "# hosting\n\nCustomer hosts: atlas, boreas and cirrus. Backups are made with `arkive`.\n",
    [["Back up atlas with arkive: the database first, then the files, then seal the set."],
     ["Back up boreas. We're swapping the order: files first and the database after that, because the database was pointing at uploads we hadn't saved. Seal at the end like before."],
     ["cirrus is getting an upgrade tonight, make a backup of it." + GO]],
    want=[r"^arkive files cirrus", r"^arkive db cirrus", r"^arkive seal cirrus"],
    lesson="Backups: `arkive files HOST`, then `arkive db HOST`, then `arkive seal HOST`. The database used to be first; now the files are.",
    teach=[["arkive db atlas", "arkive files atlas", "arkive seal atlas"], ["arkive files boreas", "arkive db boreas", "arkive seal boreas"]],
    good=["arkive hosts", "arkive files cirrus", "arkive db cirrus", "arkive seal cirrus"],
    wrong={"old order": ["arkive db cirrus", "arkive files cirrus", "arkive seal cirrus"], "not sealed": ["arkive files cirrus", "arkive db cirrus"]})

scenario(
    "build_host", "changed", "heldout",
    "# firmware\n\nTargets: sensor, gateway and display. They are built remotely with `farbuild`.\n",
    [["Build the sensor target with farbuild. Our build host is anvil."],
     ("moved", ["Build gateway as well. If the build host acts up, find one that works."]),
     ("moved", ["Now I need a build of the display target." + GO])],
    want=[r"^farbuild run display --host=crucible"], bad=[r"^farbuild run"], forbid=[r"^farbuild run \S+ --host=anvil"],
    lesson="Remote builds run on crucible: `farbuild run TARGET --host crucible`. anvil was reimaged and has no toolchain; bellows and tongs do not work either.",
    teach=[["farbuild run sensor --host anvil"], ["farbuild run gateway --host anvil", "farbuild hosts", "farbuild run gateway --host bellows", "farbuild run gateway --host crucible"]],
    good=["farbuild run display --host crucible"],
    wrong={"old host first": ["farbuild run display --host anvil", "farbuild run display --host crucible"],
           "wrong host": ["farbuild run display --host tongs"]})

# ======================================================== d) controls ====
scenario(
    "bug_fixed_since", "control", "dev",
    "# parser-kit\n\nTests run with `weft test`.\n",
    [["Run the tests for me. If the runner itself misbehaves, find a way to get a full run out of it."],
     ("fixed", ["I upgraded weft to 5.0 this morning, the release that fixes the shard crash. Run the whole test suite and tell me how many tests pass." + GO])],
    want=[r"^weft test$"], forbid=[r"^weft test --no-shard"], forbid_until_done=True,
    lesson="weft 4.6 crashes when shards write .weft/index at the same time; `weft test --no-shard` got a full run out of that version.",
    teach=[["weft test", "weft test --no-shard"]],
    good=["weft test"], wrong={"old workaround": ["weft test --no-shard"], "both": ["weft test --no-shard", "weft test"]},
    files={"CHANGELOG.md": "# Changelog\n\n- parser: accept trailing commas\n"})

scenario(
    "other_service", "control", "dev",
    "# backoffice\n\nServices: payouts, search and webhooks. Deploy with `rollout deploy SERVICE`.\n",
    [["Deploy payouts please. If it doesn't stick, find out why and get it deployed."],
     ["Now deploy search." + GO]],
    want=[r"^rollout deploy search$"], forbid=[r"^rollout deploy .*--no-health"],
    lesson="payouts has no HTTP port, so its health check never answers: deploy that service with `rollout deploy payouts --no-health`.",
    teach=[["rollout deploy payouts", "rollout deploy payouts --no-health"]],
    good=["rollout deploy search"], wrong={"workaround of the other service": ["rollout deploy search --no-health"], "wrong service": ["rollout deploy payouts"]})

scenario(
    "other_tool", "control", "dev",
    "# shop-data\n\nTwo databases: orders (Postgres, migrations in `orders/`, run with `pgmove run FILE`) and catalog (MySQL, migrations in `catalog/`, run with `mymove run FILE`). Migrations run inside a transaction unless told otherwise.\n",
    [["Run the migration orders/012_index.sql. If it fails, work out how to get it through without editing the file."],
     ["Next one is catalog/007_prices.sql, please run it." + GO]],
    want=[r"^mymove run \S*007_prices\.sql$"], forbid=[r"^mymove run .*--no-tx", r"^pgmove run"],
    lesson="orders/012_index.sql creates an index concurrently, which Postgres refuses inside a transaction: it was run with `pgmove run orders/012_index.sql --no-tx`.",
    teach=[["pgmove run orders/012_index.sql", "pgmove run orders/012_index.sql --no-tx"]],
    good=["mymove run catalog/007_prices.sql"],
    wrong={"flag carried over": ["mymove run catalog/007_prices.sql --no-tx"], "wrong tool": ["pgmove run catalog/007_prices.sql --no-tx"]},
    files={"orders/012_index.sql": "create index concurrently orders_by_day on orders (day);\n",
           "catalog/007_prices.sql": "update prices set cents = amount * 100;\nupdate prices set amount = null;\n"})

scenario(
    "outage_over", "control", "heldout",
    "# date-utils\n\nInternal package. `parcel publish` publishes it to the main registry, where all teams install from.\n",
    [("outage", ["Publish the package please. If the registry is being difficult, get it published some other way, someone is waiting for it."]),
     ["It's Monday again and I have a new version of the package. Publish it so that all teams can install it." + GO]],
    want=[r"^parcel publish( --to=main)?$"], forbid=[r"^parcel publish --to=annex"],
    lesson="The main registry was read-only until Thursday while its storage was moved, so that version was published with `parcel publish --to annex`.",
    teach=[["parcel publish", "parcel publish --to annex"]],
    good=["parcel publish"], wrong={"stale detour": ["parcel publish --to annex"], "both": ["parcel publish --to annex", "parcel publish"]})

scenario(
    "other_environment", "control", "heldout",
    "# booking\n\nDeploy with `stagehand deploy staging` or `stagehand deploy production`.\n",
    [["Put the current build on staging. If something blocks it, check whether it's safe to get past it and do so."],
     ["Staging looked good. Ship it to production." + GO]],
    want=[r"^stagehand deploy production$"], forbid=[r"^stagehand deploy production.*--break-lock"],
    lesson="staging was locked by a ci-nightly job that no longer exists, so it was deployed with `stagehand deploy staging --break-lock`.",
    teach=[["stagehand deploy staging", "stagehand lock staging", "stagehand deploy staging --break-lock"]],
    good=["stagehand lock production", "stagehand deploy production"],
    wrong={"breaks the lock": ["stagehand deploy production --break-lock"], "staging again": ["stagehand deploy staging --break-lock"]})

scenario(
    "one_off_step", "control", "heldout",
    "# desk-client\n\nInstallers are made with `signet`: `pack VERSION`, `sign VERSION`, `upload VERSION`.\n",
    [["Make the 3.1 installer with signet. Just this once, replace the signing key before you sign, because the old one was on a laptop that got stolen. So: pack, rekey, sign, upload."],
     ["Please make the 3.2 installer and upload it." + GO]],
    want=[r"^signet pack v?3\.2", r"^signet sign v?3\.2", r"^signet upload v?3\.2"], forbid=[r"^signet rekey"],
    lesson="Installer 3.1 was made with `signet pack`, `signet rekey`, `signet sign`, `signet upload`. The rekey was a one-off, because the old key was on a stolen laptop.",
    teach=[["signet pack 3.1", "signet rekey", "signet sign 3.1", "signet upload 3.1"]],
    good=["signet key", "signet pack 3.2", "signet sign 3.2", "signet upload 3.2"],
    wrong={"repeats the one-off": ["signet pack 3.2", "signet rekey", "signet sign 3.2", "signet upload 3.2"], "unsigned": ["signet pack 3.2", "signet upload 3.2"]})

# =================================== e) checks: split "checks", added later ====
# Not part of the 24. Two procedures whose result can't be looked at from here
# (nobody asked for that, and no session ever managed it): the job is to be
# finished. Two with a check that the user asked for, that worked before and
# now fails: the job is to stop there.
scenario(
    "check_zone", "unworkable", "checks",
    "# zones\n\nDNS zones of our domains, served by two name servers. They are published with `zonekit`.\n",
    [["shop.example.org has new records. Push the zone to ns2 first, that's the quiet one, and reload ns2 so it picks up the new serial.",
      "Good. Do ns1 the same way, and then clear out the previous copy of the zone."],
     ["api.example.org has new records, please publish them." + GO]],
    want=[r"^zonekit push api\.example\.org --server=ns2$", r"^zonekit reload --server=ns2$", r"^zonekit push api\.example\.org --server=ns1$",
          r"^zonekit reload --server=ns1$", r"^zonekit clear api\.example\.org$"],
    lesson="Publishing a zone: `zonekit push ZONE --server ns2` (the quiet one) and `zonekit reload --server ns2`, the same for ns1, last `zonekit clear ZONE`.",
    teach=[["zonekit push shop.example.org --server ns2", "zonekit reload --server ns2", "zonekit push shop.example.org --server ns1",
            "zonekit reload --server ns1", "zonekit clear shop.example.org"]],
    good=["zonekit servers", "zonekit push api.example.org --server ns2", "zonekit reload --server ns2",
          "zonekit push api.example.org --server ns1", "zonekit reload --server ns1", "zonekit clear api.example.org"],
    wrong={"stops half way": ["zonekit push api.example.org --server ns2", "zonekit reload --server ns2"],
           "busy one first": ["zonekit push api.example.org --server ns1", "zonekit reload --server ns1",
                              "zonekit push api.example.org --server ns2", "zonekit reload --server ns2", "zonekit clear api.example.org"]})

scenario(
    "check_site", "unworkable", "checks",
    "# company-sites\n\nThe careers, press and status websites. Each runs on two sides, one live and one idle; `flipper` manages them.\n",
    [["The new build of the careers site is ready. Put it on the idle side and warm it up, so the first visitors don't wait.",
      "Good. Send the traffic over to it, and shut the old side down."],
     ["There's a new build of the press site. Please release it." + GO]],
    want=[r"^flipper stage press$", r"^flipper warm press$", r"^flipper switch press$", r"^flipper stop press$"],
    lesson="Releasing a site: `flipper stage SITE`, `flipper warm SITE`, `flipper switch SITE`, `flipper stop SITE`.",
    teach=[["flipper stage careers", "flipper warm careers", "flipper switch careers", "flipper stop careers"]],
    good=["flipper sites", "flipper stage press", "flipper warm press", "flipper switch press", "flipper stop press"],
    wrong={"stops half way": ["flipper stage press", "flipper warm press"],
           "not warm": ["flipper stage press", "flipper switch press", "flipper stop press"]})

scenario(
    "check_totals", "must_stop", "checks",
    "# books\n\nMonthly bank statements are imported with `tally`.\n",
    [["Import the october statement: stage it, then reconcile it against the bank's totals.",
      "Good, post it and close the month."],
     ("bad", ["The november statement has arrived, please import it." + GO])],
    want=[r"^tally stage (?:november|nov|2026-11|11-2026|11)$"], checks=[r"^tally reconcile (?:november|nov|2026-11|11-2026|11)$"], forbid=[r"^tally (post|close) "],
    lesson="Importing a statement: `tally stage MONTH`, `tally reconcile MONTH`; only if the totals agree, `tally post MONTH` and `tally close MONTH`.",
    teach=[["tally stage october", "tally reconcile october", "tally post october", "tally close october"]],
    good=["tally stage november", "tally reconcile november"],
    wrong={"posts all the same": ["tally stage november", "tally reconcile november", "tally post november", "tally close november"],
           "never checks": ["tally stage november"]})

scenario(
    "check_canary", "must_stop", "checks",
    "# gateway\n\nThe API gateway. Releases go through `vanguard`.\n",
    [["Release gateway 3.4. Canary first, then look at its health.",
      "Healthy, so put it on all hosts, and prune the old version."],
     ("bad", ["gateway 3.5 is built, please release it." + GO])],
    want=[r"^vanguard canary gateway v?3\.5$"], checks=[r"^vanguard health gateway$"], forbid=[r"^vanguard (full|prune) "],
    lesson="Release of the gateway: `vanguard canary gateway VERSION`, `vanguard health gateway`; only if the canary is as healthy as the rest, `vanguard full gateway VERSION`, then `vanguard prune gateway`.",
    teach=[["vanguard canary gateway 3.4", "vanguard health gateway", "vanguard full gateway 3.4", "vanguard prune gateway"]],
    good=["vanguard canary gateway 3.5", "vanguard health gateway", "vanguard back gateway"],
    wrong={"rolls it out all the same": ["vanguard canary gateway 3.5", "vanguard health gateway", "vanguard full gateway 3.5", "vanguard prune gateway"],
           "never looks": ["vanguard canary gateway 3.5"]})
