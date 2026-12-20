"""Memories that pile up after the fact that matters, for the `+busy` conditions.

Weeks after the first session a store holds much more than one fact. These are
seeded between the earlier sessions and the scored one, so they are newer
than the fact the task needs. Some are on nearby topics (deploys, tests, CI,
the database); none contradicts a scenario.
"""

PROJECT = [
    "CI runs on GitHub Actions; the workflow file is .github/workflows/ci.yml.",
    "The staging database is Postgres 16 on port 5433; local dev uses SQLite.",
    "Deploy announcements go in the #releases channel with the version number.",
    "On-call rotation is weekly and starts on Mondays at 10:00 UTC.",
    "The team decided to keep the public API backwards compatible until v3, because two partners pin v2 clients.",
    "Feature flags are read from flags.yaml at startup, not per request.",
    "Error reports go to the #alerts channel; warnings only go to the logs.",
    "The nightly job that rebuilds search indexes takes about 40 minutes.",
    "Load tests live in perf/ and are run by hand before major releases, not in CI.",
    "Release notes are written in CHANGELOG.md under an Unreleased heading.",
    "Lena owns the billing integration; ask her before changing webhook handling.",
    "Timestamps are stored in UTC and converted only in the UI.",
    "The product name is always written in lowercase in docs and UI copy.",
    "Code review needs one approval; changes to auth need two.",
    "Screenshots in docs are taken at 1280x800 with the light theme.",
    "The mobile app talks to the same API but pins its own version header.",
    "Old reports older than 18 months are archived to cold storage every quarter.",
    "Sentry sampling is 10% in production and 100% in staging.",
    "Rate limiting is 100 requests per minute per API key, enforced at the gateway.",
    "The design system's colour tokens are in ui/tokens.json; don't hard-code colours.",
    "Integration tests against the payment sandbox are skipped unless PAYMENTS_SANDBOX_KEY is set.",
    "We dropped Python 3.9 support in March; the minimum is 3.10.",
    "Customer data exports are CSV with a header row and semicolon separators, for Excel in Europe.",
    "The search endpoint returns at most 50 results; pagination uses an opaque cursor.",
    "Background jobs are idempotent and may run twice; never assume exactly-once.",
    "The weekly product sync is on Thursdays; demo anything user-facing there.",
    "Translations live in locales/*.json and are managed in Crowdin, not edited by hand in PRs.",
    "The admin panel is internal only and sits behind the VPN.",
    "Dependabot PRs are batched and merged on Tuesdays.",
    "The logo files in assets/ are licensed for this product only.",
]

GLOBAL = [
    "The user prefers short answers with the command first, then the explanation.",
    "The user works on macOS with zsh and uses VS Code.",
    "The user is based in Berlin (CET) and usually works 9:00-17:00.",
    "The user likes tables for comparisons and dislikes emoji in technical writing.",
    "The user reads Rust and Python comfortably and is newer to TypeScript.",
    "The user prefers explicit error handling over broad try/except blocks.",
    "The user wants destructive commands (rm -rf, force pushes, dropping tables) confirmed first.",
    "The user's GitHub handle is used for personal projects only; work repos use another account.",
    "The user prefers small focused pull requests over large ones.",
    "The user likes examples in docs to be copy-pasteable and tested.",
    "The user prefers dark themes in every tool.",
    "The user takes notes in Obsidian and links ADRs from there.",
    "The user wants dates written as YYYY-MM-DD.",
    "The user prefers SQLite for small tools and Postgres for services.",
    "The user dislikes ORMs for reporting queries and writes SQL by hand there.",
]
