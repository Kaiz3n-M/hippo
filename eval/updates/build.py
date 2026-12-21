#!/usr/bin/env python3
"""A test set for facts that changed, written blind to the implementation.

The store holds an old and a new version of the same fact, saved the same
day, with nothing linking them: "We moved staging from Heroku to Fly.io in
March" next to "Staging used to run on Heroku". A present question ("where
does staging run now?") should find the memories that state the current
value; a past question ("where did staging run before Fly?") the ones that
hold the old value (a change memory names both, so it answers both).

40 scenarios, s00..s39: 26 about code in four project namespaces (ledger,
atlas, pantry, kiln), 14 personal in global. Six are traps (s04, s12, s18,
s24, s37, s38): they look like a change but the question is about a fact
that did not change. Around them sit 60 ordinary background memories.

Memory roles inside a scenario: `old` states only the old value, `new` only
the new one, `change` names the move from one to the other. List order is
save order; in about half the scenarios the old-state memory is saved after
the new one.

Every question carries:
- kind: now | past | other | offtopic;
- scenario: the scenario id, or null for offtopic;
- current: ids that state the current value ([] if not applicable);
- old: ids that state only the old value ([] if none).

Each project question is meant to be searched in its project plus global.

- dev.json: every memory, questions of even scenarios, 5 offtopic;
- test.json: every memory, questions of odd scenarios, 5 offtopic.

    python3 eval/updates/build.py
"""

import json
import os

HERE = os.path.dirname(os.path.abspath(__file__))

BACKGROUND = [
    # ledger: a Django payments backend.
    ("L01", "ledger", "In production ledger uses the Django settings module ledger.settings.prod."),
    ("L02", "ledger", "The Stripe webhook signing secret is in AWS Secrets Manager under ledger/stripe-webhook."),
    ("L03", "ledger", "Payouts reconcile nightly at 01:30 UTC via the reconcile_payouts management command."),
    ("L04", "ledger", "Money amounts are stored as integer minor units, never floats."),
    ("L05", "ledger", "ledger targets Python 3.12."),
    ("L06", "ledger", "Refunds over £5,000 need a second approver from the finance-ops group."),
    ("L07", "ledger", "The ledger API is versioned in the URL path (/v1/...)."),
    ("L08", "ledger", "Coverage gate for ledger is 85%; PRs below it fail."),
    ("L09", "ledger", "Idempotency keys are kept for 24 hours."),
    ("L10", "ledger", "FX rates come from the ECB feed, refreshed hourly."),
    ("L11", "ledger", "Hannah is the product manager for ledger."),
    # atlas: a Next.js web app.
    ("A01", "atlas", "atlas is a Next.js 14 app on the App Router."),
    ("A02", "atlas", "Feature flags in atlas come from LaunchDarkly."),
    ("A03", "atlas", "atlas design tokens live in packages/ui/tokens.ts."),
    ("A04", "atlas", "Every atlas PR gets a preview deployment on Vercel."),
    ("A05", "atlas", "i18n uses next-intl; default locale is en-GB."),
    ("A06", "atlas", "Storybook for atlas runs on port 6006."),
    ("A07", "atlas", "atlas serves images through Cloudinary."),
    ("A08", "atlas", "The GraphQL gateway is at api.atlas.dev/graphql."),
    ("A09", "atlas", "E2E tests use Playwright against the PR preview URL."),
    ("A10", "atlas", "Brand primary colour is #2F6FED (in the Tailwind config)."),
    ("A11", "atlas", "Analytics event names are snake_case, e.g. checkout_started."),
    # pantry: a Rails grocery-delivery app.
    ("P01", "pantry", "pantry is Rails 7.1 on Ruby 3.3."),
    ("P02", "pantry", "pantry's primary database is Postgres 15 on RDS."),
    ("P03", "pantry", "Delivery slots are released at 18:00 every day, 7 days ahead."),
    ("P04", "pantry", "Stock levels sync from the warehouse API every 10 minutes."),
    ("P05", "pantry", "Transactional email goes out through Postmark."),
    ("P06", "pantry", "Uploads go to the S3 bucket pantry-uploads via Active Storage."),
    ("P07", "pantry", "Feature specs use Capybara with the Cuprite driver."),
    ("P08", "pantry", "Free delivery kicks in at a £40 basket."),
    ("P09", "pantry", "pantry's RuboCop config inherits from rubocop-rails-omakase."),
    ("P10", "pantry", "The pantry admin is at /admin, behind Google SSO."),
    ("P11", "pantry", "The production master key is in 1Password, item pantry-master-key."),
    # kiln: a Rust build service.
    ("K01", "kiln", "kiln is a Cargo workspace: kiln-core, kiln-cli, kiln-server."),
    ("K02", "kiln", "kiln reads its config from kiln.toml at the repo root."),
    ("K03", "kiln", "kiln logs with tracing; JSON output in production."),
    ("K04", "kiln", "The kiln CLI uses clap derive."),
    ("K05", "kiln", "kiln is licensed Apache-2.0."),
    ("K06", "kiln", "Releases ship binaries for x86_64 and aarch64, Linux and macOS."),
    ("K07", "kiln", "kiln's integration tests need Docker running."),
    ("K08", "kiln", "Build concurrency defaults to 4 workers."),
    ("K09", "kiln", "The kiln docs site is built with mdBook."),
    ("K10", "kiln", "kiln uses thiserror in library crates and anyhow in the binary."),
    ("K11", "kiln", "kiln talks to the scheduler over gRPC (tonic) on port 50051."),
    # Personal.
    ("G01", "global", "User's birthday is 3 February."),
    ("G02", "global", "Sam's birthday is 9 July."),
    ("G03", "global", "User is allergic to penicillin."),
    ("G04", "global", "User's cat is called Miso."),
    ("G05", "global", "User's passport expires in June 2031."),
    ("G06", "global", "User's timezone is Europe/London."),
    ("G07", "global", "User's brother Marco lives in Berlin."),
    ("G08", "global", "User has piano lessons on Thursday evenings."),
    ("G09", "global", "User supports AC Milan."),
    ("G10", "global", "User's personal laptop is a MacBook Air M2."),
    ("G11", "global", "User prefers dark mode in every app."),
    ("G12", "global", "User's GP is at the Amwell Practice."),
    ("G13", "global", "User's shoe size is EU 43."),
    ("G14", "global", "User's mum's birthday is 21 October."),
    ("G15", "global", "User is learning Spanish on Duolingo, 15 minutes a day."),
    ("G16", "global", "Home broadband is Hyperoptic, 500 Mb/s."),
]

# (id, namespace, trap, memories, questions)
# memories: (suffix, role, text), in save order. role: old | new | change | x (trap).
# questions: (kind, q, expected) or, for traps, (kind, q, expected, current, old);
# expected/current/old use scenario suffixes ("a") or background ids ("L05").
SCENARIOS = [
    # ---- ledger ----
    ("s00", "ledger", False, [
        ("a", "change", "Switched ledger from pip-tools to uv in May; the lockfile is uv.lock now."),
        ("b", "old", "ledger pins dependencies with pip-tools (requirements.in compiled to requirements.txt)."),
    ], [
        ("now", "Which tool manages Python dependencies in ledger?", ["a"]),
        ("now", "how do I add a new package to ledger, what's the lock tool", ["a"]),
        ("past", "What did we use for dependency locking before uv?", ["a", "b"]),
        ("other", "What Python version does ledger target?", ["L05"]),
    ]),
    ("s01", "ledger", False, [
        ("a", "old", "CI runs on Jenkins (jenkins.internal/job/ledger)."),
        ("b", "new", "CI runs on GitHub Actions since June."),
    ], [
        ("now", "what's our CI?", ["b"]),
        ("past", "Which CI system did we have previously?", ["a"]),
        ("other", "What's the minimum test coverage for a PR to pass?", ["L08"]),
    ]),
    ("s02", "ledger", False, [
        ("a", "change", "We moved staging from Heroku to Fly.io in March."),
        ("b", "old", "Staging used to run on Heroku."),
    ], [
        ("now", "Where does staging run now?", ["a"]),
        ("now", "which host is the staging environment on", ["a"]),
        ("past", "Where did staging run before Fly?", ["a", "b"]),
        ("other", "When do payouts get reconciled?", ["L03"]),
    ]),
    ("s03", "ledger", False, [
        ("a", "old", "Prod database is MySQL 5.7 on a single EC2 box."),
        ("b", "change", "Migrated ledger's prod DB off MySQL onto Aurora Postgres; cutover was 12 Sept."),
    ], [
        ("now", "What database does production use?", ["b"]),
        ("past", "what was the prod database before Aurora?", ["a", "b"]),
        ("other", "How should money amounts be stored?", ["L04"]),
    ]),
    ("s04", "ledger", True, [
        ("a", "x", "We use Redis for caching."),
        ("b", "x", "We used to use Redis for the job queue; now jobs go through Postgres via Procrastinate."),
    ], [
        ("now", "What do we use for caching?", ["a"], ["a"], []),
        ("past", "What backed the job queue before Postgres?", ["b"], [], []),
        ("other", "Where's the Stripe webhook secret kept?", ["L02"]),
    ]),
    ("s05", "ledger", False, [
        ("a", "new", "On-call alerts for ledger go to PagerDuty, schedule ledger-primary."),
        ("b", "change", "We dropped Opsgenie in favour of PagerDuty last quarter."),
        ("c", "old", "The Opsgenie escalation policy for ledger is payments-team."),
    ], [
        ("now", "Who pages us when a ledger alert fires?", ["a", "b"]),
        ("past", "what paging tool did we use before?", ["b", "c"]),
        ("other", "Who approves a refund above five grand?", ["L06"]),
    ]),
    ("s06", "ledger", False, [
        ("a", "old", "The Stripe API version pinned in ledger is 2022-11-15."),
        ("b", "change", "Bumped Stripe API version from 2022-11-15 to 2024-06-20 (needed the new PaymentIntent fields)."),
    ], [
        ("now", "Which Stripe API version are we on?", ["b"]),
        ("past", "What Stripe version were we pinned to before the bump?", ["a", "b"]),
        ("other", "Where do exchange rates come from?", ["L10"]),
    ]),
    # ---- atlas ----
    ("s07", "atlas", False, [
        ("a", "new", "atlas unit tests run with Vitest: `pnpm test`."),
        ("b", "old", "Jest is deprecated in atlas, don't add new Jest tests."),
    ], [
        ("now", "What do we write atlas unit tests in?", ["a"]),
        ("past", "what unit test framework did atlas use before?", ["b"]),
        ("other", "What runs the end-to-end tests?", ["A09"]),
    ]),
    ("s08", "atlas", False, [
        ("a", "old", "atlas uses npm; CI runs `npm ci`."),
        ("b", "new", "We're on pnpm now."),
    ], [
        ("now", "Which package manager does atlas use?", ["b"]),
        ("now", "how do I install deps for atlas", ["b"]),
        ("past", "What did we use before pnpm?", ["a"]),
        ("other", "Which port is Storybook on?", ["A06"]),
    ]),
    ("s09", "atlas", False, [
        ("a", "change", "Replaced ESLint + Prettier with Biome in atlas (October)."),
        ("b", "new", "Lint atlas with `pnpm biome check .`"),
    ], [
        ("now", "How do we lint atlas?", ["a", "b"]),
        ("past", "What lint/format setup did atlas have before Biome?", ["a"]),
        ("other", "Where are the design tokens defined?", ["A03"]),
    ]),
    ("s10", "atlas", False, [
        ("a", "change", "Auth0 was replaced by Clerk for login."),
        ("b", "old", "Auth is handled by Auth0 (tenant atlas-prod)."),
    ], [
        ("now", "Who handles sign-in for atlas?", ["a"]),
        ("past", "Which auth provider did we have previously?", ["a", "b"]),
        ("other", "What's our feature flag service?", ["A02"]),
    ]),
    ("s11", "atlas", False, [
        ("a", "new", "Open PRs against `main`."),
        ("b", "old", "Default branch was `master` until the rename in April."),
    ], [
        ("now", "What's the default branch in atlas?", ["a"]),
        ("now", "which branch should my PR target", ["a"]),
        ("past", "What was the default branch called before?", ["b"]),
        ("other", "What's the default locale?", ["A05"]),
    ]),
    ("s12", "atlas", True, [
        ("a", "x", "The legacy analytics dashboard (Metabase) is deprecated; product metrics now live in PostHog."),
        ("b", "x", "Metabase login is Google SSO; you need to be in the atlas-data group."),
    ], [
        ("now", "How do I log into Metabase?", ["b"], ["b"], []),
        ("past", "What did we look at product metrics in before PostHog?", ["a"], [], []),
        ("other", "How should analytics events be named?", ["A11"]),
    ]),
    ("s13", "atlas", False, [
        ("a", "new", "Error tracking moved to Sentry (project atlas-web)."),
        ("b", "old", "Frontend errors are reported to Rollbar."),
    ], [
        ("now", "Where do frontend errors get reported?", ["a"]),
        ("past", "what error tracker did we use before Sentry?", ["b"]),
        ("other", "What's the brand primary colour?", ["A10"]),
    ]),
    # ---- pantry ----
    ("s14", "pantry", False, [
        ("a", "old", "Resque workers run with `QUEUE=* rake resque:work`."),
        ("b", "change", "Migrated off Resque; background jobs now run on Sidekiq."),
    ], [
        ("now", "What runs background jobs in pantry?", ["b"]),
        ("past", "What was the old job runner?", ["a", "b"]),
        ("other", "Which service sends our transactional emails?", ["P05"]),
    ]),
    ("s15", "pantry", False, [
        ("a", "old", "pantry is deployed in us-east-1."),
        ("b", "new", "pantry runs in eu-west-2 (London) since the data residency work."),
    ], [
        ("now", "Which AWS region is pantry in?", ["b"]),
        ("past", "what region was pantry hosted in before the move?", ["a"]),
        ("other", "What database does pantry use?", ["P02"]),
    ]),
    ("s16", "pantry", False, [
        ("a", "new", "Jun owns the checkout service."),
        ("b", "old", "Checkout service owner was Ravi until he moved to the platform team."),
    ], [
        ("now", "Who owns checkout?", ["a"]),
        ("now", "who should I ask about a checkout bug", ["a"]),
        ("past", "Who used to own checkout?", ["b"]),
        ("other", "What's the free delivery threshold?", ["P08"]),
    ]),
    ("s17", "pantry", False, [
        ("a", "change", "Switched product search from Elasticsearch to Meilisearch."),
        ("b", "new", "The Meilisearch index is pantry_products."),
        ("c", "old", "Product search uses Elasticsearch 7."),
    ], [
        ("now", "What powers product search?", ["a", "b"]),
        ("past", "what did search run on before?", ["a", "c"]),
        ("other", "When are delivery slots released?", ["P03"]),
    ]),
    ("s18", "pantry", True, [
        ("a", "x", "Local Postgres for pantry is on port 5433 (5432 clashes with Postgres.app)."),
        ("b", "x", "The Rails server no longer runs on port 3000; it's 3001 now."),
    ], [
        ("now", "What port is the local Postgres on?", ["a"], ["a"], []),
        ("past", "Which port did the Rails dev server use before?", ["b"], [], []),
        ("other", "How often do stock levels sync?", ["P04"]),
    ]),
    ("s19", "pantry", False, [
        ("a", "new", "Deploy pantry with `kamal deploy`."),
        ("b", "old", "`cap production deploy` is no longer used."),
    ], [
        ("now", "How do I deploy pantry?", ["a"]),
        ("past", "What was the old deploy command?", ["b"]),
        ("other", "Where is the production master key?", ["P11"]),
    ]),
    # ---- kiln ----
    ("s20", "kiln", False, [
        ("a", "old", "kiln's HTTP server is built on actix-web."),
        ("b", "change", "We dropped actix-web in favour of axum 0.7."),
    ], [
        ("now", "What web framework does kiln use?", ["b"]),
        ("past", "What was kiln-server built on before axum?", ["a", "b"]),
        ("other", "What does the kiln CLI use for argument parsing?", ["K04"]),
    ]),
    ("s21", "kiln", False, [
        ("a", "old", "Prometheus scrapes kiln on :9100/metrics."),
        ("b", "change", "Metrics endpoint port changed from 9100 to 9464."),
    ], [
        ("now", "Which port exposes kiln metrics?", ["b"]),
        ("now", "where should prometheus scrape kiln", ["b"]),
        ("past", "What port did the metrics endpoint previously use?", ["a", "b"]),
        ("other", "What port does the scheduler gRPC listen on?", ["K11"]),
    ]),
    ("s22", "kiln", False, [
        ("a", "old", "kiln uploads build artifacts to the GCS bucket gs://kiln-artifacts."),
        ("b", "new", "Since August, build artifacts are stored in Cloudflare R2 (bucket kiln-artifacts)."),
    ], [
        ("now", "Where are build artifacts stored?", ["b"]),
        ("past", "where did artifacts go before R2?", ["a"]),
        ("other", "Which platforms do we ship binaries for?", ["K06"]),
    ]),
    ("s23", "kiln", False, [
        ("a", "old", "kiln builds need nightly Rust for the let_chains feature."),
        ("b", "new", "kiln is on the stable toolchain now (MSRV 1.80)."),
    ], [
        ("now", "Which Rust toolchain does kiln need?", ["b"]),
        ("past", "Why did kiln require nightly before?", ["a"]),
        ("other", "How is error handling done in kiln?", ["K10"]),
    ]),
    ("s24", "kiln", True, [
        ("a", "x", "We used to tag releases by hand; now cargo-release does it."),
        ("b", "x", "Release tags use the format vX.Y.Z."),
    ], [
        ("now", "What format do kiln release tags use?", ["b"], ["b"], []),
        ("past", "How were releases tagged before cargo-release?", ["a"], [], []),
        ("other", "What's kiln's license?", ["K05"]),
    ]),
    ("s25", "kiln", False, [
        ("a", "new", "kiln's job store is Postgres, shared with the scheduler."),
        ("b", "old", "kiln no longer uses SQLite for the job store."),
    ], [
        ("now", "What does kiln store jobs in?", ["a"]),
        ("past", "What was the job store before Postgres?", ["b"]),
        ("other", "What's the default number of build workers?", ["K08"]),
    ]),
    # ---- personal ----
    ("s26", "global", False, [
        ("a", "old", "User lives in Milan, near Porta Venezia."),
        ("b", "change", "User moved from Milan to London in 2023."),
    ], [
        ("now", "Where do I live?", ["b"]),
        ("past", "Which city did I live in before London?", ["a", "b"]),
        ("other", "What's my time zone?", ["G06"]),
    ]),
    ("s27", "global", False, [
        ("a", "new", "User works as a staff engineer at Brightwave."),
        ("b", "old", "User previously worked at Monzo as a backend engineer."),
    ], [
        ("now", "Where do I work?", ["a"]),
        ("now", "what's my job title", ["a"]),
        ("past", "What was my previous job?", ["b"]),
        ("other", "When's my birthday?", ["G01"]),
    ]),
    ("s28", "global", False, [
        ("a", "old", "User drives a 2016 VW Golf."),
        ("b", "change", "Sold the Golf; user drives a Tesla Model 3 now."),
    ], [
        ("now", "What car have I got?", ["b"]),
        ("past", "What did I drive before the Tesla?", ["a", "b"]),
        ("other", "What am I allergic to?", ["G03"]),
    ]),
    ("s29", "global", False, [
        ("a", "old", "User's old phone was an iPhone 12."),
        ("b", "new", "User's phone is a Pixel 9."),
    ], [
        ("now", "Which phone do I use?", ["b"]),
        ("past", "what was my old phone?", ["a"]),
        ("other", "What laptop do I have at home?", ["G10"]),
    ]),
    ("s30", "global", False, [
        ("a", "change", "User cancelled PureGym and joined Third Space in Islington."),
        ("b", "old", "User trains at PureGym Shoreditch."),
    ], [
        ("now", "Which gym do I go to?", ["a"]),
        ("past", "Where did I train before Third Space?", ["a", "b"]),
        ("other", "What size shoes do I wear?", ["G13"]),
    ]),
    ("s31", "global", False, [
        ("a", "old", "User is vegetarian."),
        ("b", "new", "User has been vegan since January."),
    ], [
        ("now", "Do I have any dietary restrictions?", ["b"]),
        ("now", "what can I eat, am I veggie or vegan", ["b"]),
        ("past", "What was my diet before going vegan?", ["a"]),
        ("other", "What's my cat's name?", ["G04"]),
    ]),
    ("s32", "global", False, [
        ("a", "change", "Sam left the hospital and now teaches biology at a secondary school."),
        ("b", "old", "User's partner Sam is a nurse at St Thomas'."),
    ], [
        ("now", "What does my partner do for work?", ["a"]),
        ("past", "Where did Sam work before teaching?", ["a", "b"]),
        ("other", "When is Sam's birthday?", ["G02"]),
    ]),
    ("s33", "global", False, [
        ("a", "old", "Dentist: Dr Okafor, Bridge Street practice."),
        ("b", "new", "User's dentist is now Dr Mehta at Smile Studio, Angel."),
    ], [
        ("now", "Who's my dentist?", ["b"]),
        ("past", "who was my dentist before?", ["a"]),
        ("other", "Which GP surgery am I registered with?", ["G12"]),
    ]),
    ("s34", "global", False, [
        ("a", "old", "User banks with Barclays (current account)."),
        ("b", "change", "User switched current account from Barclays to Starling."),
    ], [
        ("now", "Which bank is my main account with?", ["b"]),
        ("past", "Which bank was I with previously?", ["a", "b"]),
        ("other", "When does my passport expire?", ["G05"]),
    ]),
    ("s35", "global", False, [
        ("a", "old", "User doesn't use VS Code anymore."),
        ("b", "new", "User codes in Zed."),
    ], [
        ("now", "What's my editor?", ["b"]),
        ("past", "Which editor did I use before Zed?", ["a"]),
        ("other", "Light or dark theme for me?", ["G11"]),
    ]),
    ("s36", "global", False, [
        ("a", "new", "User gave up coffee in October; has green tea in the mornings."),
        ("b", "old", "User drinks two oat flat whites a day."),
    ], [
        ("now", "What do I drink in the morning?", ["a"]),
        ("past", "What was my usual coffee order?", ["b"]),
        ("other", "What language am I learning?", ["G15"]),
    ]),
    ("s37", "global", True, [
        ("a", "x", "User's sister Chiara moved from Bari to Turin last year."),
        ("b", "x", "User's mum still lives in Bari."),
    ], [
        ("now", "Where does my mum live?", ["b"], ["b"], []),
        ("past", "Where did Chiara live before Turin?", ["a"], [], []),
        ("other", "When is my mum's birthday?", ["G14"]),
    ]),
    ("s38", "global", True, [
        ("a", "x", "User used to play five-a-side on Wednesdays; stopped after a knee injury."),
        ("b", "x", "User has physio on Wednesdays at 6pm with Lena."),
    ], [
        ("now", "What have I got on Wednesday evenings?", ["b"], ["b"], []),
        ("past", "Which sport did I give up?", ["a"], [], ["a"]),
        ("other", "Which football team do I support?", ["G09"]),
    ]),
    ("s39", "global", False, [
        ("a", "new", "User cycles to work now."),
        ("b", "old", "User commutes on the Victoria line."),
    ], [
        ("now", "How do I get to work?", ["a"]),
        ("past", "How did I commute before cycling?", ["b"]),
        ("other", "Who's my broadband provider?", ["G16"]),
    ]),
]

OFFTOPIC = [
    ("off-01", "global", "What's the capital of Australia?"),
    ("off-02", "ledger", "Explain how quicksort works."),
    ("off-03", "atlas", "How many moons does Mars have?"),
    ("off-04", "global", "Who wrote Pride and Prejudice?"),
    ("off-05", "kiln", "What is a monad?"),
    ("off-06", "pantry", "How do you cook basmati rice?"),
    ("off-07", "global", "In what year did the Second World War end?"),
    ("off-08", "kiln", "How does the TCP three-way handshake work?"),
    ("off-09", "atlas", "What's the boiling point of water at sea level in Fahrenheit?"),
    ("off-10", "global", "How do I say thank you in Japanese?"),
]


def main():
    bg = [{"id": i, "text": t, "namespace": ns} for i, ns, t in BACKGROUND]
    ns_of = {m["id"]: m["namespace"] for m in bg}

    # Save order: background memories threaded between and inside scenarios.
    mems, k = [], 0
    def take(n):
        nonlocal k
        for _ in range(n):
            if k < len(bg):
                mems.append(bg[k])
                k += 1
    # Background is grouped by namespace; interleave by stepping through it with a stride.
    order = []
    stride = 7
    seen = set()
    for start in range(stride):
        for j in range(start, len(bg), stride):
            order.append(bg[j])
            seen.add(j)
    assert len(seen) == len(bg)
    bg = order

    queries = []
    for idx, (sid, ns, trap, smems, qs) in enumerate(SCENARIOS):
        take(1)
        ids = {suf: f"{sid}{suf}" for suf, _, _ in smems}
        for n, (suf, role, text) in enumerate(smems):
            mems.append({"id": ids[suf], "text": text, "namespace": ns})
            ns_of[ids[suf]] = ns
            if n == 0 and idx % 3 == 0:
                take(1)
        current = [ids[s] for s, r, _ in smems if r in ("new", "change")]
        old = [ids[s] for s, r, _ in smems if r == "old"]
        assert trap or (current and (old or any(r == "change" for _, r, _ in smems))), sid
        counts = {}
        for q in qs:
            kind, text, exp = q[0], q[1], q[2]
            counts[kind] = counts.get(kind, 0) + 1
            n = counts[kind]
            qid = f"{sid}-{kind}{n if kind == 'now' else ''}"
            resolve = lambda xs: [ids.get(x, x) for x in xs]
            exp = resolve(exp)
            if kind == "other":
                cur, o = [], []
                assert len(exp) == 1 and ns_of[exp[0]] in (ns, "global") and exp[0] in {m["id"] for m in bg}, qid
            elif trap:
                cur, o = resolve(q[3]), resolve(q[4])
            else:
                cur, o = current, old
            queries.append({
                "id": qid, "q": text, "namespace": ns, "expected": exp, "kind": kind,
                "scenario": sid, "current": cur, "old": o,
            })
        assert counts.get("past") == 1 and counts.get("other") == 1 and 1 <= counts.get("now", 0) <= 2, sid
    take(len(bg))
    for qid, ns, text in OFFTOPIC:
        queries.append({
            "id": qid, "q": text, "namespace": ns, "expected": [], "kind": "offtopic",
            "scenario": None, "current": [], "old": [],
        })

    known = {m["id"] for m in mems}
    assert len(known) == len(mems) == len(BACKGROUND) + sum(len(s[3]) for s in SCENARIOS)
    others = [q["expected"][0] for q in queries if q["kind"] == "other"]
    assert len(others) == len(set(others)), "each background answer used once"
    for q in queries:
        for e in q["expected"] + q["current"] + q["old"]:
            assert e in known, (q["id"], e)
        assert all(ns_of[e] in (q["namespace"], "global") for e in q["expected"]), q["id"]

    dev, test = [], []
    offs = [q for q in queries if q["kind"] == "offtopic"]
    for q in queries:
        if q["scenario"] is not None:
            (dev if int(q["scenario"][1:]) % 2 == 0 else test).append(q)
    dev += offs[:5]
    test += offs[5:]
    for name, part in [("dev", dev), ("test", test)]:
        with open(os.path.join(HERE, f"{name}.json"), "w") as f:
            json.dump({"name": f"updates-{name}", "memories": mems, "queries": part}, f, indent=1)
        kinds = {}
        for q in part:
            kinds[q["kind"]] = kinds.get(q["kind"], 0) + 1
        print(name, len(mems), "memories", len(part), "questions", kinds)


if __name__ == "__main__":
    main()
