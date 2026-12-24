"""Synthetic notes of a made-up user and project, and questions about them.

FILES: path (project/... or home/...) -> text. Written by run.py into a
scratch folder, so that no agent working in this repository loads them.
ASK: (question, string the reply must hold, the fact as saved by hand, scope).
NONE: questions these notes do not answer.
"""

FILES = {
    "project/CLAUDE.md": """# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project Overview

Harborline is a booking service for small ferry operators. The backend is written in Go 1.25 and the web client is SvelteKit.

## Commands

```bash
make dev            # Start the API and the web client with hot reload
make test-unit      # Run the unit tests only
make seed           # Fill the local database with three operators and forty sailings
```

```bash
# Regenerate the SQL query code after changing queries/
sqlc generate

# Deploy the current branch to the preview environment
./scripts/ship.sh preview
```

## Architecture

- `internal/fares/` computes prices; it must never call the network
- `internal/manifest/` builds the passenger list sent to the coast guard
- Background jobs run on River, which keeps its queue in Postgres, so there is no Redis
- **Authentication**: sessions are opaque tokens stored in the `sessions` table, not JWTs
- The seat map is rendered on the server:
  - it is cached for 90 seconds
  - the cache is dropped when a booking is cancelled

## Local ports

| Service | Port | Notes |
|---|---|---|
| API | 7410 | plain HTTP |
| Web client | 7420 | proxies /api |
| Postgres | 5439 | user harbor, trust auth |
| Mailpit | 8125 | catches all outgoing mail |

## Conventions

- Money is stored as integer cents in columns ending in `_cents`
- Times are stored in UTC and shown in the harbour's own time zone
- Commit messages start with the ticket number, like `HBL-214: fix refunds`
- Do not use testify; the standard library's testing package is enough
- Error messages shown to passengers live in `web/src/lib/messages.ts`

## Releasing

1. Run `make verify` and wait for it to pass
2. Bump the version in `version.txt`
3. Tag the commit `release-YYYYMMDD`
4. Ask in #harborline-ops before pressing deploy

<!-- Maintainers: this file is reviewed each quarter by Odile. -->

## Gotchas

The payment provider's sandbox rejects amounts over 500 euros, so large group bookings cannot be tested there. Use the fake gateway instead by setting `PAY_GATEWAY=fake`.

Migrations are forward only. To undo one, write a new migration that reverses it.
""",
    "project/AGENTS.md": """# Harborline agent notes

## Testing

Integration tests need Docker running, because they start Postgres with testcontainers.

Browser tests:

- are written with Playwright and live in `web/e2e`
- run only against Chromium in CI
- record a video when they fail, kept for 14 days

## Deployment

Production runs on Hetzner behind Caddy. Staging is at https://staging.harborline.example and is reset every Sunday night.

- Feature flags are kept in `flags.yaml`; a flag older than two months should be removed
- Logs go to Grafana Loki and are kept for 30 days
- The on-call rota changes on Wednesdays

## Code review

* Every pull request needs one approval, two if it touches `internal/fares`
* Pull requests over 400 changed lines get split
""",
    "project/.cursor/rules/svelte.mdc": """---
description: Rules for Svelte components
globs: web/src/**/*.svelte
alwaysApply: false
---

# Svelte components

- Use runes ($state, $derived), never the old stores
- Component styles use Open Props tokens; no Tailwind
- Every form field gets its label from the `Field` component
""",
    "project/.github/copilot-instructions.md": """The analytics events are defined in `docs/events.csv`; add a row before sending a new event.

We name database indexes `ix_<table>_<columns>`.

Third-party calls time out after 4 seconds and are retried twice.
""",
    "home/.claude/CLAUDE.md": """# About me

- I prefer short answers with the command first and the explanation after
- I work on an M4 MacBook with the fish shell, so no bash-only syntax
- My editor is Helix
- I am based in Lisbon and usually online from 8 to 16

## Git

- Never force-push to a shared branch
- I sign commits with an SSH key, not GPG

## Languages

I am fluent in Go and Python, and new to Svelte: explain Svelte idioms when they come up.
""",
    "memory/MEMORY.md": """# Memory index

- [Release freeze](project_freeze.md) — no deploys in the summer peak
- [Reviews](feedback_reviews.md) — how Mira wants review comments
- [Dashboards](reference_dashboards.md) — where the graphs are
- [Role](user_role.md) — what the user does
- The flaky test `TestTideTable` depends on the system clock
""",
    "memory/project_freeze.md": """---
name: project_freeze
description: Release freeze during the summer peak
type: project
modified: 2026-06-20T09:12:00Z
---

No production deploys between 10 July and 25 August.

**Why:** operators sell most of their tickets then, and an outage in 2025 cost them a weekend.

**How to apply:** merge to main as usual, but hold the release tag unless Tomasz agrees.
""",
    "memory/feedback_reviews.md": """---
name: feedback_reviews
description: Preferred style of review comments
type: feedback
modified: 2026-09-02T15:40:00Z
---

Group review comments by file and lead with the most serious one. Leave out remarks on formatting; the linter takes care of it.
""",
    "memory/reference_dashboards.md": """---
name: reference_dashboards
description: Where dashboards and tickets live
type: reference
modified: 2026-08-11T08:00:00Z
---

Latency graphs are in Grafana under the folder "Harborline / Edge". Tickets are in Linear, team HBL. The list of operators and their contacts is a Notion page called "Operators A to Z".
""",
    "memory/user_role.md": """---
name: user_role
description: The user's role
type: user
modified: 2026-05-01T10:00:00Z
---

The user leads the platform team of four and reports to Ingrid. Before this job they spent six years on railway signalling software.
""",
}

ASK = [
    ("what language is the backend written in", "Go 1.25", "The Harborline backend is written in Go 1.25", "p"),
    ("which framework does the web client use", "SvelteKit", "The web client is built with SvelteKit", "p"),
    ("how do I start everything with hot reload", "make dev", "`make dev` starts the API and web client with hot reload", "p"),
    ("command to run only the unit tests", "make test-unit", "`make test-unit` runs the unit tests only", "p"),
    ("how do I get sample data into my local db", "make seed", "`make seed` fills the local database with sample operators and sailings", "p"),
    ("I edited a file in queries/, what do I run now", "sqlc generate", "Run `sqlc generate` after changing queries/", "p"),
    ("how to deploy my branch to preview", "ship.sh preview", "`./scripts/ship.sh preview` deploys the current branch to the preview environment", "p"),
    ("can the fares package make http requests", "never call the network", "`internal/fares/` computes prices and must never call the network", "p"),
    ("where is the passenger list for the coast guard built", "internal/manifest", "`internal/manifest/` builds the passenger list sent to the coast guard", "p"),
    ("do we use Redis for the job queue", "no Redis", "Background jobs run on River with its queue in Postgres, so there is no Redis", "p"),
    ("are we using JWTs for login", "not JWTs", "Sessions are opaque tokens stored in the `sessions` table, not JWTs", "p"),
    ("how long is the seat map cached", "90 seconds", "The seat map is cached for 90 seconds", "p"),
    ("what clears the seat map cache", "booking is cancelled", "The seat map cache is dropped when a booking is cancelled", "p"),
    ("which port does the API listen on", "7410", "The API runs on port 7410 locally", "p"),
    ("local postgres port", "5439", "Local Postgres is on port 5439, user harbor, trust auth", "p"),
    ("where can I see the emails the app sends in dev", "8125", "Mailpit on port 8125 catches all outgoing mail locally", "p"),
    ("port of the web client", "7420", "The web client runs on port 7420 locally", "p"),
    ("how should prices be stored in the database", "_cents", "Money is stored as integer cents in columns ending in `_cents`", "p"),
    ("which time zone are times saved in", "UTC", "Times are stored in UTC and shown in the harbour's time zone", "p"),
    ("commit message format", "ticket number", "Commit messages start with the ticket number, like `HBL-214: fix refunds`", "p"),
    ("can I use testify in the tests", "Do not use testify", "Do not use testify; use the standard testing package", "p"),
    ("where do passenger-facing error texts live", "messages.ts", "Error messages shown to passengers live in `web/src/lib/messages.ts`", "p"),
    ("what do I do before pressing deploy", "#harborline-ops", "Ask in #harborline-ops before pressing deploy", "p"),
    ("how are release tags named", "release-YYYYMMDD", "Release commits are tagged `release-YYYYMMDD`", "p"),
    ("which file holds the version number", "version.txt", "The version is in `version.txt`; bump it when releasing", "p"),
    ("why does my 800 euro test payment fail in the sandbox", "over 500", "The payment sandbox rejects amounts over 500 euros", "p"),
    ("how do I use the fake payment gateway", "PAY_GATEWAY=fake", "Set `PAY_GATEWAY=fake` to use the fake payment gateway", "p"),
    ("how do I roll back a migration", "forward only", "Migrations are forward only; write a new migration to reverse one", "p"),
    ("do I need docker for the integration tests", "Docker running", "Integration tests need Docker running because they use testcontainers", "p"),
    ("which browser do the e2e tests use in CI", "Chromium", "Browser tests run only against Chromium in CI", "p"),
    ("where are the playwright tests", "web/e2e", "Browser tests are written with Playwright and live in `web/e2e`", "p"),
    ("how long are videos of failed browser tests kept", "14 days", "Failed browser tests record a video, kept for 14 days", "p"),
    ("where is production hosted", "Hetzner", "Production runs on Hetzner behind Caddy", "p"),
    ("what is the staging url", "staging.harborline.example", "Staging is at https://staging.harborline.example", "p"),
    ("when does staging get wiped", "Sunday", "Staging is reset every Sunday night", "p"),
    ("where are feature flags defined", "flags.yaml", "Feature flags are kept in `flags.yaml`", "p"),
    ("how long do we keep logs", "30 days", "Logs go to Grafana Loki and are kept for 30 days", "p"),
    ("which day does on-call switch", "Wednesday", "The on-call rota changes on Wednesdays", "p"),
    ("how many approvals does a change to the fares code need", "two if", "Pull requests need one approval, two if they touch `internal/fares`", "p"),
    ("how large may a pull request be", "400", "Pull requests over 400 changed lines get split", "p"),
    ("should svelte components use stores", "never the old stores", "Svelte components use runes, never the old stores", "p"),
    ("do we use tailwind", "no Tailwind", "Component styles use Open Props tokens; no Tailwind", "p"),
    ("how do form fields get their labels", "`Field`", "Every form field gets its label from the `Field` component", "p"),
    ("where do I register a new analytics event", "docs/events.csv", "Analytics events are defined in `docs/events.csv`; add a row before sending a new one", "p"),
    ("naming convention for database indexes", "ix_<table>_<columns>", "Database indexes are named `ix_<table>_<columns>`", "p"),
    ("timeout for calls to third parties", "4 seconds", "Third-party calls time out after 4 seconds and are retried twice", "p"),
    ("how do I like my answers", "command first", "User prefers short answers with the command first", "g"),
    ("which shell do I use", "fish", "User works on an M4 MacBook with the fish shell", "g"),
    ("what editor am I using", "Helix", "User's editor is Helix", "g"),
    ("where am I based", "Lisbon", "User is based in Lisbon", "g"),
    ("how do I sign my commits", "SSH key", "User signs commits with an SSH key, not GPG", "g"),
    ("may you force push", "force-push", "Never force-push to a shared branch", "g"),
    ("which framework am I new to", "new to Svelte", "User is new to Svelte; explain its idioms", "g"),
    ("when can't we deploy to production", "10 July", "No production deploys between 10 July and 25 August", "p"),
    ("who can approve a release during the freeze", "Tomasz", "During the summer freeze, release only if Tomasz agrees", "p"),
    ("how should review comments be ordered", "most serious", "Group review comments by file, most serious first", "p"),
    ("should reviews mention formatting", "linter", "Leave formatting out of reviews; the linter handles it", "p"),
    ("where are the latency graphs", "Harborline / Edge", "Latency graphs are in Grafana, folder Harborline / Edge", "p"),
    ("which tool do we track tickets in", "Linear", "Tickets are in Linear, team HBL", "p"),
    ("where is the list of operator contacts", "Operators A to Z", "Operator contacts are in the Notion page \"Operators A to Z\"", "p"),
    ("who is my manager", "Ingrid", "User reports to Ingrid", "g"),
    ("how big is my team", "team of four", "User leads the platform team of four", "g"),
    ("what did I work on before this job", "railway", "User spent six years on railway signalling software before this job", "g"),
    ("why is TestTideTable flaky", "system clock", "The flaky test `TestTideTable` depends on the system clock", "p"),
]

NONE = [
    "what is the best way to cook rice",
    "which kubernetes cluster do we use",
    "write a regular expression that matches an email address",
    "how do I reverse a linked list",
    "what is my dentist's phone number",
    "which payment provider sends us invoices for hosting",
    "translate good morning into Japanese",
    "what is the capital of Australia",
    "does the mobile app support dark mode",
    "how many vacation days do I have left",
    "explain the difference between tcp and udp",
    "which airline did I fly with last year",
    "center a div with css",
    "what is our GraphQL schema version",
    "when is Bob's birthday",
]
