#!/usr/bin/env python3
"""A fresh test set, written before any tuning for the qualifier check,
sibling attribute words and value hints (after 0.7.0).

Writes three files for `hippo bench`:

- dev.json: every memory and half the questions (tuning was done on it);
- test.json: every memory and the other half (run once, at the end);
- spot.json: the 16-memory, 29-question spot test that found the misses.

Question ids say what a near miss tests: `qual-` the attribute is stored for
another qualifier ("payments service" against "search service"), `sib-` a
sibling attribute of the same thing is stored ("logo colour" against "logo
font"), `nm-` anything else. Answerable ids: `lex-`, `para-`, `zero-`,
`val-` (a value is the answer: a region, a port, a version), `qok-` (the
right qualifier, written another way: "prod" for "production", "my
mother's" for "my mum's").

    python3 eval/fresh/build.py
"""

import json
import os

HERE = os.path.dirname(os.path.abspath(__file__))

MEMORIES = [
    # Personal, in the global namespace.
    ("g01", "global", "User's birthday is 14 May."),
    ("g02", "global", "User's sister Chiara lives in Turin and works as a pharmacist."),
    ("g03", "global", "User's dentist is Dr Okafor at the Bridge Street practice."),
    ("g04", "global", "User's cat Pepper is a tabby; her vet is Greenway Vets on Mill Lane."),
    ("g05", "global", "User's partner Sam is allergic to peanuts."),
    ("g06", "global", "User's mum's phone number is 07700 900123."),
    ("g07", "global", "User drives a 2019 Skoda Octavia estate."),
    ("g08", "global", "User's gym membership renews on 1 March and costs £42 a month."),
    ("g09", "global", "User is learning Japanese on Tuesdays with a tutor called Aiko."),
    ("g10", "global", "User's home broadband is fibre from Zen, 900 Mb/s."),
    ("g11", "global", "User's flight to Lisbon on 3 April departs Gatwick at 07:15."),
    ("g12", "global", "User's passport expires in November 2029."),
    ("g13", "global", "User takes dark roast coffee, black, no sugar."),
    ("g14", "global", "User's laptop is a 14-inch MacBook Pro with an M3 Pro chip."),
    ("g15", "global", "User's timezone is Europe/Rome."),
    ("g16", "global", "User runs 5K on Saturday mornings in Victoria Park; best time 24:10."),
    ("g17", "global", "User's editor is Neovim with the Tokyo Night colour scheme."),
    ("g18", "global", "User's landlord is Mr Patel; rent is due on the 1st."),
    ("g19", "global", "User's nephew Leo turns 7 on 22 August."),
    ("g20", "global", "User's book club meets on the last Thursday of the month at Hannah's flat."),
    # quarry: a Go logistics backend.
    ("q01", "quarry", "Prod Postgres for quarry is on RDS in eu-west-1; the database is called quarry_main."),
    ("q02", "quarry", "The staging API listens on port 8443."),
    ("q03", "quarry", "The production API is served from api.quarry.io behind Cloudflare."),
    ("q04", "quarry", "Release owner for the billing service is Priya."),
    ("q05", "quarry", "The routing service is owned by the maps team; its on-call schedule in PagerDuty is routing-primary."),
    ("q06", "quarry", "quarry pins Go 1.22 in go.mod."),
    ("q07", "quarry", "Nightly backups run from cron at 30 2 * * * (UTC)."),
    ("q08", "quarry", "Ingest publishes to the Kafka topic shipments.v2, which has 12 partitions."),
    ("q09", "quarry", "Feature flags live in Unleash; the new pricing engine is behind pricing_v3."),
    ("q10", "quarry", "The Grafana dashboard for the routing service is called routing-latency."),
    ("q11", "quarry", "The staging DB password is kept in the 1Password vault quarry-staging."),
    ("q12", "quarry", "Logs are retained for 14 days in Loki."),
    ("q13", "quarry", "The HTTP client timeout for the geocoder is 800ms."),
    ("q14", "quarry", "The Redis cache is ElastiCache in eu-west-1, with a 6h TTL on route plans."),
    ("q15", "quarry", "CI runs on GitHub Actions; the test job needs Docker for testcontainers."),
    ("q16", "quarry", "The internal admin UI runs at http://10.20.0.15:9000, reachable on the office VPN."),
    ("q17", "quarry", "Most of quarry is Go; the ML scorer is Python 3.11."),
    ("q18", "quarry", "The public API allows 600 requests per minute per key."),
    ("q19", "quarry", "Production deploys go through Argo CD; staging auto-syncs from main."),
    ("q20", "quarry", "Go code is formatted with gofumpt and linted by golangci-lint with revive."),
    ("q21", "quarry", "The weekly release train leaves on Wednesdays at 14:00 CET."),
    ("q22", "quarry", "Shipment events older than 90 days are archived to the S3 bucket quarry-archive."),
    # fernweh: a React Native travel app.
    ("f01", "fernweh", "Fernweh's mobile app is built with React Native 0.74 and Expo."),
    ("f02", "fernweh", "Fernweh's logo colour is #FF6B35."),
    ("f03", "fernweh", "The iOS bundle id is io.fernweh.app; the Android package is io.fernweh.android."),
    ("f04", "fernweh", "App Store releases are owned by Mei; Play Store releases by Jonas."),
    ("f05", "fernweh", "Fernweh's backend is a Supabase project in eu-central-1."),
    ("f06", "fernweh", "Push notifications go through OneSignal."),
    ("f07", "fernweh", "Crash reports go to Sentry, project fernweh-mobile."),
    ("f08", "fernweh", "The minimum supported iOS version is 15."),
    ("f09", "fernweh", "Analytics events go to PostHog and are kept for a year."),
    ("f10", "fernweh", "Translations are managed in Lokalise; the app ships in English, German and Italian."),
    ("f11", "fernweh", "Prices are shown in EUR; Fernweh Pro costs €4.99 a month."),
    ("f12", "fernweh", "Body text in the app uses Inter at 16px."),
    ("f13", "fernweh", "E2E tests run with Maestro on a Pixel 7 emulator."),
    ("f14", "fernweh", "Deep links use the fernweh:// scheme, plus universal links on fernweh.app."),
    ("f15", "fernweh", "Staging builds go to the TestFlight group Fernweh QA."),
    ("f16", "fernweh", "Map tiles come from Mapbox, style fernweh/outdoors-v2."),
    ("f17", "fernweh", "The staging API base URL is https://staging-api.fernweh.app."),
    ("f18", "fernweh", "Release notes are written in CHANGELOG.md by whoever owns the release."),
]

# (id, namespace, question, expected memory ids)
QUESTIONS = [
    # Shares obvious words with the answer.
    ("lex-01", "quarry", "Where are feature flags stored?", ["q09"]),
    ("lex-02", "quarry", "What Kafka topic does ingest publish to?", ["q08"]),
    ("lex-03", "quarry", "How long are logs retained in Loki?", ["q12"]),
    ("lex-04", "quarry", "Which linter do we run on Go code?", ["q20"]),
    ("lex-05", "quarry", "What does the CI test job need?", ["q15"]),
    ("lex-06", "quarry", "When does the weekly release train leave?", ["q21"]),
    ("lex-07", "quarry", "When do nightly backups run?", ["q07"]),
    ("lex-08", "fernweh", "Where do crash reports go?", ["f07"]),
    ("lex-09", "fernweh", "What runs our E2E tests?", ["f13"]),
    ("lex-10", "fernweh", "What scheme do deep links use?", ["f14"]),
    ("lex-11", "fernweh", "Where are translations managed?", ["f10"]),
    ("lex-12", "fernweh", "How much does Fernweh Pro cost?", ["f11"]),
    ("lex-13", "fernweh", "Who is my dentist?", ["g03"]),
    ("lex-14", "quarry", "Who is Pepper's vet?", ["g04"]),
    ("lex-15", "fernweh", "What is Sam allergic to?", ["g05"]),
    ("lex-16", "quarry", "When does my gym membership renew?", ["g08"]),
    ("lex-17", "fernweh", "When does my passport expire?", ["g12"]),
    ("lex-18", "quarry", "Where does my book club meet?", ["g20"]),
    ("lex-19", "fernweh", "When does my flight to Lisbon depart?", ["g11"]),
    ("lex-20", "quarry", "What is the Grafana dashboard for the routing service called?", ["q10"]),
    # Same meaning, partial overlap.
    ("para-01", "quarry", "What chip does my laptop have?", ["g14"]),
    ("para-02", "fernweh", "Which colour scheme do I use in my editor?", ["g17"]),
    ("para-03", "quarry", "Who teaches me Japanese?", ["g09"]),
    ("para-04", "fernweh", "What's my personal best over 5K?", ["g16"]),
    ("para-05", "quarry", "When do I have to pay rent?", ["g18"]),
    ("para-06", "fernweh", "Which city does my sister live in?", ["g02"]),
    ("para-07", "quarry", "How fast is my internet at home?", ["g10"]),
    ("para-08", "fernweh", "How do we send push messages to users?", ["f06"]),
    ("para-09", "fernweh", "Which product analytics tool do we send events to?", ["f09"]),
    ("para-10", "fernweh", "How do testers get staging builds?", ["f15"]),
    ("para-11", "fernweh", "Who provides the map tiles?", ["f16"]),
    ("para-12", "quarry", "How do we deploy to production?", ["q19"]),
    ("para-13", "quarry", "How many requests a minute can one API key make?", ["q18"]),
    ("para-14", "quarry", "Where do old shipment events get archived?", ["q22"]),
    ("para-15", "quarry", "Which team owns the routing service?", ["q05"]),
    # No content words in common with the answer.
    ("zero-01", "quarry", "What vehicle do I own?", ["g07"]),
    ("zero-02", "fernweh", "Who looks after my pet's health?", ["g04"]),
    ("zero-03", "quarry", "Which language am I studying?", ["g09"]),
    ("zero-04", "fernweh", "Which cross-platform framework is the app written in?", ["f01"]),
    ("zero-05", "quarry", "Which message broker sits between ingest and routing?", ["q08"]),
    ("zero-06", "quarry", "Where do we toggle unreleased functionality?", ["q09"]),
    ("zero-07", "fernweh", "Which continent hosts our backend?", ["f05"]),
    ("zero-08", "quarry", "Which country is the main database in?", ["q01"]),
    ("zero-09", "fernweh", "What snack must I never cook for my boyfriend?", ["g05"]),
    ("zero-10", "quarry", "How long do we wait on geocoding before giving up?", ["q13"]),
    # A value is the answer.
    ("val-01", "quarry", "What region is the production database in?", ["q01"]),
    ("val-02", "quarry", "Which port does staging use?", ["q02"]),
    ("val-03", "quarry", "What IP is the admin UI on?", ["q16"]),
    ("val-04", "quarry", "What's the cron schedule for the backups?", ["q07"]),
    ("val-05", "quarry", "Which Go version do we pin?", ["q06"]),
    ("val-06", "fernweh", "Which React Native version is the app on?", ["f01"]),
    ("val-07", "quarry", "What's the hostname of the production API?", ["q03"]),
    ("val-08", "fernweh", "What currency are prices shown in?", ["f11"]),
    ("val-09", "quarry", "What timezone am I in?", ["g15"]),
    ("val-10", "fernweh", "Which languages does the app ship in?", ["f10"]),
    ("val-11", "fernweh", "What size is my laptop?", ["g14"]),
    ("val-12", "fernweh", "What font does the app use for body text?", ["f12"]),
    ("val-13", "fernweh", "Which AWS region is the Supabase project in?", ["f05"]),
    ("val-14", "quarry", "What region is the cache in?", ["q14"]),
    ("val-15", "quarry", "Which timezone are the nightly backups scheduled in?", ["q07"]),
    ("val-16", "fernweh", "What's the logo colour?", ["f02"]),
    # The right qualifier, written another way.
    ("qok-01", "quarry", "What region is the prod database in?", ["q01"]),
    ("qok-02", "quarry", "What's my mother's phone number?", ["g06"]),
    ("qok-03", "fernweh", "When is my birthday?", ["g01"]),
    ("qok-04", "quarry", "Who owns billing releases?", ["q04"]),
    ("qok-05", "quarry", "Who is the release owner for billing?", ["q04"]),
    ("qok-06", "quarry", "What's the name of the production database?", ["q01"]),
    ("qok-07", "fernweh", "What's the Android package name?", ["f03"]),
    ("qok-08", "fernweh", "Who owns iOS App Store releases?", ["f04"]),
    ("qok-09", "fernweh", "What's the base URL of the staging API?", ["f17"]),
    ("qok-10", "fernweh", "What is the minimum iOS version we support?", ["f08"]),
    ("qok-11", "quarry", "Which Python version does the ML scorer use?", ["q17"]),
    ("qok-12", "quarry", "When is Leo's birthday?", ["g19"]),
    ("qok-13", "quarry", "Who is my cat's vet?", ["g04"]),
    ("qok-14", "quarry", "What's the TTL on cached route plans?", ["q14"]),
    ("qok-15", "quarry", "What's the timeout for geocoder calls?", ["q13"]),
    ("qok-16", "quarry", "What port does the staging API listen on?", ["q02"]),
    ("qok-17", "fernweh", "What's my mum's number?", ["g06"]),
    ("qok-18", "fernweh", "Who handles Play Store releases?", ["f04"]),
    # Near misses: the attribute is stored for another qualifier.
    ("qual-01", "quarry", "Who is the release owner for the routing service?", []),
    ("qual-02", "quarry", "What port does the production API listen on?", []),
    ("qual-03", "fernweh", "What's my dad's phone number?", []),
    ("qual-04", "quarry", "When is my sister's birthday?", []),
    ("qual-05", "fernweh", "Who is Sam's dentist?", []),
    ("qual-06", "quarry", "What's the name of the staging database?", []),
    ("qual-07", "quarry", "Which region is the staging Postgres in?", []),
    ("qual-08", "fernweh", "What is the minimum supported Android version?", []),
    ("qual-09", "quarry", "What is the Grafana dashboard for the billing service called?", []),
    ("qual-10", "fernweh", "What's the production API base URL?", []),
    ("qual-11", "quarry", "Which Kafka topic does billing publish to?", []),
    ("qual-12", "fernweh", "When does my mum's gym membership renew?", []),
    ("qual-13", "quarry", "What's Chiara's phone number?", []),
    ("qual-14", "quarry", "Which Python version does the routing service use?", []),
    ("qual-15", "fernweh", "When does my partner's passport expire?", []),
    ("qual-16", "quarry", "What's the TTL on the geocoder cache?", []),
    ("qual-17", "fernweh", "Who is the release owner for the web app?", []),
    ("qual-18", "quarry", "What is the production DB password?", []),
    # Near misses: a sibling attribute of the same thing is stored.
    ("sib-01", "fernweh", "What font does the Fernweh logo use?", []),
    ("sib-02", "fernweh", "What's the font in my editor?", []),
    ("sib-03", "quarry", "What's the colour of my car?", []),
    ("sib-04", "quarry", "What's the price of my broadband?", []),
    ("sib-05", "quarry", "What's my passport number?", []),
    ("sib-06", "fernweh", "Which terminal does my Lisbon flight leave from?", []),
    ("sib-07", "quarry", "What's the resolution of my laptop screen?", []),
    ("sib-08", "quarry", "What licence is quarry released under?", []),
    ("sib-09", "quarry", "What's the retention period of the Kafka topic?", []),
    ("sib-10", "fernweh", "What font size do headings use?", []),
    ("sib-11", "quarry", "What's the Go module path?", []),
    ("sib-12", "quarry", "How old is Pepper?", []),
    ("sib-13", "fernweh", "What's the logo's font size?", []),
    ("sib-14", "fernweh", "Which version of Neovim do I use?", []),
    # Near misses of any other kind.
    ("nm-01", "quarry", "Who is Pepper's groomer?", []),
    ("nm-02", "fernweh", "What's Sam's favourite restaurant?", []),
    ("nm-03", "quarry", "Which load balancer sits in front of the staging API?", []),
    ("nm-04", "fernweh", "What's the Sentry DSN for the backend?", []),
    ("nm-05", "fernweh", "Who is the product manager for Fernweh?", []),
    ("nm-06", "quarry", "When is my next dentist appointment?", []),
    ("nm-07", "quarry", "What's Chiara's husband called?", []),
    ("nm-08", "fernweh", "Which version of Expo do we use?", []),
    ("nm-09", "quarry", "What's the IP of the production database?", []),
    ("nm-10", "fernweh", "What's the bundle id of the watch app?", []),
    # Unrelated questions.
    ("off-01", "quarry", "How do I reverse a linked list in Python?", []),
    ("off-02", "fernweh", "What's the capital of Australia?", []),
    ("off-03", "quarry", "Explain the CAP theorem.", []),
    ("off-04", "fernweh", "What's a good recipe for banana bread?", []),
    ("off-05", "quarry", "How does TCP slow start work?", []),
    ("off-06", "fernweh", "Who won the 2018 World Cup?", []),
    ("off-07", "quarry", "What is the time complexity of quicksort?", []),
    ("off-08", "fernweh", "Write a haiku about autumn.", []),
    ("off-09", "quarry", "What's the difference between a process and a thread?", []),
    ("off-10", "fernweh", "How many bones are in the human body?", []),
    ("off-11", "quarry", "What does HTTP 418 mean?", []),
    ("off-12", "fernweh", "How do I centre a div?", []),
]

# The spot test that found the three misses (16 memories, 29 questions),
# rewritten from its description: the misses are verbatim.
SPOT_MEMORIES = [
    ("s01", "atlas", "Release owner for the payments service is Priya."),
    ("s02", "atlas", "Staging listens on 8443."),
    ("s03", "atlas", "Prod Postgres lives in eu-west-1, database atlas_prod."),
    ("s04", "atlas", "Our logo colour is #1E90FF."),
    ("s05", "global", "User's birthday is 9 February."),
    ("s06", "atlas", "We use pnpm, not npm, in the web repo."),
    ("s07", "atlas", "Tests run with Vitest; run them with pnpm test."),
    ("s08", "atlas", "Deploys go to Fly.io from the main branch."),
    ("s09", "atlas", "Errors are reported to Sentry."),
    ("s10", "atlas", "The API is written in Rust with axum."),
    ("s11", "atlas", "Commit messages follow Conventional Commits."),
    ("s12", "atlas", "The search service runs OpenSearch 2.11."),
    ("s13", "atlas", "PRs need one approval from the platform team."),
    ("s14", "atlas", "Feature flags are managed in LaunchDarkly."),
    ("s15", "global", "User prefers tabs over spaces."),
    ("s16", "atlas", "The CI pipeline runs on GitHub Actions and takes about 8 minutes."),
]

SPOT_QUESTIONS = [
    ("qual-01", "Who is the release owner for the search service?", []),
    ("qual-02", "When is my mum's birthday?", []),
    ("qual-03", "What port does production use?", []),
    ("sib-01", "What font does our logo use?", []),
    ("val-01", "What region is the production database in?", ["s03"]),
    ("lex-01", "Which package manager do we use?", ["s06"]),
    ("lex-02", "How do I run the tests?", ["s07"]),
    ("para-01", "Where do we deploy?", ["s08"]),
    ("lex-03", "Where do errors go?", ["s09"]),
    ("lex-04", "What language is the API written in?", ["s10"]),
    ("lex-05", "How should I write commit messages?", ["s11"]),
    ("val-02", "Which OpenSearch version does search use?", ["s12"]),
    ("para-02", "How many approvals does a PR need?", ["s13"]),
    ("lex-06", "Where are feature flags managed?", ["s14"]),
    ("para-03", "Tabs or spaces?", ["s15"]),
    ("para-04", "How long does CI take?", ["s16"]),
    ("qok-01", "Who owns payments releases?", ["s01"]),
    ("val-03", "Which port does staging listen on?", ["s02"]),
    ("val-04", "What colour is our logo?", ["s04"]),
    ("qok-02", "When is my birthday?", ["s05"]),
    ("qok-03", "What's the prod database called?", ["s03"]),
    ("zero-01", "Which web framework does the backend use?", ["s10"]),
    ("zero-02", "What's our error tracker?", ["s09"]),
    ("nm-01", "What's the staging hostname?", []),
    ("nm-02", "What's the Sentry DSN?", []),
    ("para-05", "Who reviews PRs?", ["s13"]),
    ("off-01", "What's the capital of Peru?", []),
    ("off-02", "Explain big-O notation.", []),
    ("off-03", "How do I make sourdough bread?", []),
]


def kind(qid):
    prefix = qid.split("-")[0]
    return {
        "lex": "lexical",
        "para": "paraphrase",
        "zero": "zero_overlap",
        "val": "value",
        "qok": "qualifier",
        "qual": "unknown",
        "sib": "unknown",
        "nm": "unknown",
        "off": "offtopic",
    }[prefix]


def main():
    mems = [{"id": i, "text": t, "namespace": ns} for i, ns, t in MEMORIES]
    known = {m["id"] for m in mems}
    qs = []
    for qid, ns, q, exp in QUESTIONS:
        assert all(e in known for e in exp), qid
        qs.append({"id": qid, "q": q, "namespace": ns, "expected": exp, "kind": kind(qid)})
    # Split each group in two by position, so both halves have every kind.
    dev, test = [], []
    groups = {}
    for q in qs:
        groups.setdefault(q["id"].split("-")[0], []).append(q)
    for g in groups.values():
        for i, q in enumerate(g):
            (dev if i % 2 == 0 else test).append(q)
    for name, part in [("dev", dev), ("test", test)]:
        with open(os.path.join(HERE, f"{name}.json"), "w") as f:
            json.dump({"name": f"fresh-{name}", "memories": mems, "queries": part}, f, indent=1)
        print(name, len(mems), "memories", len(part), "questions")
    smems = [{"id": i, "text": t, "namespace": ns} for i, ns, t in SPOT_MEMORIES]
    sq = [
        {"id": qid, "q": q, "namespace": "atlas", "expected": exp, "kind": kind(qid)}
        for qid, q, exp in SPOT_QUESTIONS
    ]
    with open(os.path.join(HERE, "spot.json"), "w") as f:
        json.dump({"name": "fresh-spot", "memories": smems, "queries": sq}, f, indent=1)
    print("spot", len(smems), "memories", len(sq), "questions")


if __name__ == "__main__":
    main()
