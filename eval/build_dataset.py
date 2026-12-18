#!/usr/bin/env python3
"""Build eval/dataset.json for hippo retrieval evaluation.

All data is held as literals below and emitted deterministically.
Memories are referenced by symbolic names; ids (m001..., q001...) are
assigned in array order at build time.

Run:  python3 eval/build_dataset.py
"""
import json
import os
import re
from collections import Counter

D, A, O = "default", "proj-atlas", "proj-orbit"

# (name, namespace, key, text). Inserted in this order.
MEMORIES = [
    # ---------------- default: keyed slots, original values ----------------
    ("city_old", D, "user.city", "User lives in London, in Hackney, near London Fields."),
    ("tz_old", D, "user.timezone", "User's timezone is Europe/London (GMT, BST in summer)."),
    ("coffee_old", D, "user.coffee", "User drinks oat-milk flat whites, one cup in the morning only."),
    ("editor_old", D, "user.editor", "User's main editor is VS Code with the Vim keybindings extension."),
    ("shell_old", D, "user.shell", "User's shell is bash with oh-my-bash."),
    ("phone_old", D, "user.phone", "User's phone is a Google Pixel 7."),
    ("gym_old", D, "user.gym", "User trains at PureGym Hackney on Tuesdays and Thursdays after work."),
    ("reading_old", D, "user.reading", "User is currently reading 'Designing Data-Intensive Applications' by Martin Kleppmann."),
    ("notes_old", D, "user.notes_app", "User keeps personal notes and journals in Notion."),
    ("employer_old", D, "user.employer", "User works at Fintra, a payments startup, as a senior backend engineer."),
    ("manager_old", D, "user.manager", "User's manager is Priya Nair, engineering director."),
    ("font_old", D, "user.font", "User's coding font is JetBrains Mono at 14pt in terminal and editor."),
    ("standup_old", D, "team.standup", "Team standup is daily at 9:45 on Google Meet."),
    ("laptop_old", D, "user.laptop", "User's work laptop is a MacBook Pro M1 with 16GB RAM."),

    # ---------------- default: personal life ----------------
    ("cat", D, None, "User has a ginger cat named Miso, adopted from a shelter in 2021."),
    ("cat_food", D, None, "Miso eats only Lily's Kitchen wet food; dry kibble makes him vomit."),
    ("partner", D, None, "User's partner is Elena; her birthday is March 14."),
    ("partner_job", D, None, "Elena works as an architect at a small firm."),
    ("partner_spicy", D, None, "Elena doesn't eat spicy food, keep that in mind for restaurant picks."),
    ("anniversary", D, None, "User and Elena's anniversary is 2 October; they met in 2018."),
    ("mum", D, None, "User's mum is called Rosa and lives in Naples."),
    ("sister", D, None, "User's sister Giulia is a doctor in Milan; her kids are Luca and Sara."),
    ("friend", D, None, "User's best friend is Sam; they play online chess every Tuesday night."),
    ("chess_rating", D, None, "User's chess.com rapid rating is around 1450."),
    ("birthday", D, None, "User's own birthday is 9 August."),
    ("languages", D, None, "User is a native Italian speaker, fluent in English, and learning German."),
    ("german_class", D, None, "User takes German classes at the Volkshochschule on Wednesday evenings."),
    ("football", D, None, "User supports SSC Napoli and watches every match."),
    ("vegetarian", D, None, "User is vegetarian: no meat or fish, but eats eggs and dairy."),
    ("allergy", D, None, "User is allergic to peanuts; never suggest satay or peanut-based recipes."),
    ("cuisine", D, None, "User's favourite cuisine is Japanese, especially ramen and udon."),
    ("restaurant", D, None, "User's favourite restaurant in London is Koya on Frith Street."),
    ("alcohol", D, None, "User doesn't drink alcohol; orders sparkling water or kombucha instead."),
    ("tea", D, None, "In the afternoon user switches to green tea, usually sencha."),
    ("coffee_gear", D, None, "User's home coffee setup is a Baratza Encore grinder and an AeroPress."),
    ("coffee_beans", D, None, "User buys coffee beans from Square Mile, usually a light-roast Ethiopian."),
    ("breakfast", D, None, "User eats porridge with blueberries for breakfast most days."),
    ("snack", D, None, "User snacks on 85% dark chocolate and almonds while working."),
    ("team_lunch", D, None, "Team lunch on Thursdays is usually at the Vietnamese place near the office."),
    ("bike", D, None, "User cycles to work on a Brompton folding bike."),
    ("car", D, None, "User drives a grey 2019 Volkswagen Golf, mostly for weekend trips."),
    ("running", D, None, "User runs a 10k every Sunday morning along the canal."),
    ("watch", D, None, "User wears a Garmin Forerunner 255 for running."),
    ("back", D, None, "User has mild lower back pain; uses a standing desk in the afternoons."),
    ("gp", D, None, "User's GP is Dr. Okafor at Well Street Surgery in Hackney."),
    ("band", D, None, "User plays bass guitar in a weekend cover band called The Null Pointers."),
    ("music_coding", D, None, "User listens to lo-fi and jazz while coding; Spotify playlist 'Deep Focus'."),
    ("podcast", D, None, "User listens to the Changelog podcast while commuting."),
    ("headphones", D, None, "User uses Sony WH-1000XM5 headphones for calls."),
    ("travel", D, None, "User prefers aisle seats, and trains over flights for trips under five hours."),
    ("passport", D, None, "Remind user to renew passport before it expires in May 2027."),
    ("plant", D, None, "User has a fiddle-leaf fig that needs watering once a week."),
    ("wifi", D, None, "Home wifi network is called 'miso-net'; router is a Fritz!Box 7590."),
    ("homelab", D, None, "User runs a homelab on a Raspberry Pi 5 with Home Assistant and Pi-hole."),
    ("nas", D, None, "Family photos are backed up to a Synology NAS, plus Backblaze B2 weekly."),
    ("bank", D, None, "User banks with Monzo and uses its pots for budgeting."),
    ("learning_zig", D, None, "User is learning Zig on weekends, working through Ziglings."),
    ("goal_2027", D, None, "User's 2027 goal: contribute a merged patch to an open-source database project."),
    ("talk", D, None, "User submitted a talk on memory-safe parsers to EuroRust 2027."),

    # ---------------- default: dev preferences & tooling ----------------
    ("lang_fav", D, None, "User's favourite programming language is Rust; uses Python for scripting."),
    ("java", D, None, "User dislikes Java; avoid suggesting Spring-based solutions."),
    ("indent", D, None, "User prefers 4-space indentation in Python and 2 spaces in YAML and JavaScript."),
    ("ruff", D, None, "Use ruff for Python linting and formatting, not black or flake8."),
    ("uv", D, None, "User uses uv for Python environments instead of pip or poetry."),
    ("pnpm", D, None, "For JavaScript projects user prefers pnpm over npm or yarn."),
    ("typing", D, None, "User wants type hints on all public Python functions and mypy in strict mode."),
    ("sql_style", D, None, "User's SQL style: uppercase keywords, CTEs over nested subqueries."),
    ("rust_toolchain", D, None, "Rust toolchain stays on stable via rustup; clippy runs with -D warnings in CI."),
    ("rust_crates", D, None, "User's go-to crates for Rust CLIs are clap, anyhow and serde."),
    ("git_flow", D, None, "User rebases feature branches instead of merging; squash-merge into main."),
    ("commit_msg", D, None, "Commit messages: imperative mood, subject line under 72 characters, no trailing period."),
    ("pytest", D, None, "User wants Python tests written with pytest, using fixtures rather than setUp methods."),
    ("answer_style", D, None, "User prefers short answers, no emojis, code first then explanation."),
    ("destructive", D, None, "Always ask before running destructive commands like rm -rf or git push --force."),
    ("reply_lang", D, None, "Reply in English even when user writes in Italian, unless asked otherwise."),
    ("terminal", D, None, "User's terminal emulator is WezTerm, configured in Lua."),
    ("theme", D, None, "User prefers dark themes; current colour scheme is Catppuccin Mocha."),
    ("keyboard", D, None, "User types on a Keychron Q1 mechanical keyboard with brown switches."),
    ("monitor", D, None, "User works on a single 27-inch LG 4K monitor."),
    ("browser", D, None, "User's browser is Firefox; Chrome only for debugging."),
    ("password_mgr", D, None, "User's password manager is 1Password; SSH keys are stored there too."),
    ("github", D, None, "User's personal GitHub username is quietfox."),
    ("dotfiles", D, None, "User's dotfiles live in quietfox/dotfiles and are managed with chezmoi."),
    ("side_hosting", D, None, "User's side projects deploy to Fly.io; domains registered on Cloudflare."),
    ("site", D, None, "User's personal site is quietfox.dev, built with Astro."),
    ("tidepool", D, None, "User's side project tidepool is a Rust CLI that categorises bank CSV exports for budgeting."),
    ("tidepool_db", D, None, "tidepool stores data in SQLite via the rusqlite crate."),
    ("axum", D, None, "User chose Axum over Actix for Rust web services because of the tower middleware ecosystem."),
    ("sqlite_pref", D, None, "User prefers SQLite for small personal tools; Postgres only when multiple writers are needed."),
    ("meetings", D, None, "User prefers no meetings before 10am; deep work block is 10am to 1pm."),

    # ---------------- default: work (Lumen Health) ----------------
    ("jonas", D, None, "Jonas Weber is the frontend lead and owns the design system."),
    ("aisha", D, None, "Aisha Khan is the team's SRE; ask her about Kubernetes and alerting."),
    ("marco", D, None, "Marco Bianchi is the data engineer; he maintains the Airflow DAGs."),
    ("sofia", D, None, "Sofia Lindqvist is the product manager for the billing squad."),
    ("dev", D, None, "Dev Patel is a junior backend engineer user mentors; 1:1 every Wednesday."),
    ("hannah", D, None, "Hannah Cole is the security engineer; all auth changes need her review."),
    ("kenji", D, None, "Kenji Watanabe is the QA lead and runs the release regression suite."),
    ("sprint", D, None, "Sprints are two weeks long, starting Wednesdays; planning is Wednesday at 11am."),
    ("retro", D, None, "Retros happen every other Friday at 4pm, facilitated by Sofia."),
    ("vpn", D, None, "Company VPN is Tailscale; it must be connected to reach staging."),
    ("ci", D, None, "Company CI is GitHub Actions, with self-hosted runners for heavy builds."),
    ("monitoring", D, None, "Production monitoring uses Grafana and Prometheus; logs go to Loki."),
    ("sentry", D, None, "Errors are tracked in Sentry under the project slug lumen-core."),
    ("oncall", D, None, "On-call rotation is weekly with handover Monday 10am, paged through PagerDuty."),
    ("escalation", D, None, "If paged at night and stuck, escalate to Aisha first, then the duty manager."),
    ("company_db", D, None, "Company default database is PostgreSQL 15 on AWS RDS."),
    ("redis", D, None, "Redis is used for caching and rate limiting, never as a primary store."),
    ("sqs", D, None, "Async jobs go through SQS with a dead-letter queue after 5 retries."),
    ("secrets", D, None, "Secrets live in AWS Secrets Manager; never commit .env files."),
    ("pr_rules", D, None, "PRs need two approvals, and one must come from a code owner."),
    ("deploy_freeze", D, None, "No production deploys on Fridays after 2pm."),
    ("release_branches", D, None, "Main is protected; release branches are cut as release/YYYY-MM-DD."),
    ("flags", D, None, "Feature flags are managed in LaunchDarkly."),
    ("docs", D, None, "Engineering docs and ADRs live in the Confluence space ENG."),
    ("linear", D, None, "Issue tracker is Linear; the team key is CORE."),
    ("gotcha_docker", D, None, "Docker Desktop needs Rosetta enabled to run the legacy amd64 images on Apple Silicon."),
    ("gotcha_pg_port", D, None, "Homebrew Postgres clashes with the Docker Postgres on port 5432; run brew services stop postgresql first."),
    ("gotcha_proxy", D, None, "pnpm install fails on the office network unless NODE_EXTRA_CA_CERTS points at the company root certificate."),
    ("gotcha_sed", D, None, "On macOS, sed -i needs an empty string argument; GNU sed is installed as gsed."),
    ("gotcha_distutils", D, None, "Python 3.12 removed distutils, which breaks the legacy billing scripts."),
    ("workspace", D, None, "Company uses Google Workspace; meetings are scheduled in Google Calendar."),
    ("slack", D, None, "Company chat is Slack; the incident channel is #inc-live."),
    ("gpg", D, None, "Commits to company repos must be GPG-signed; key ID ends in 7F3A."),
    ("aws_accounts", D, None, "Prod AWS account is lumen-prod in eu-west-1; staging is lumen-staging."),
    ("terraform", D, None, "Infrastructure is managed with Terraform; state in S3 with DynamoDB locking."),
    ("eks", D, None, "Services run on EKS and are deployed by Argo CD from the gitops repo."),
    ("kubectl", D, None, "Kubectl context for prod is lumen-prod-eu; always double-check the context before applying."),
    ("api_style", D, None, "Company API style guide: JSON, snake_case fields, cursor-based pagination."),
    ("pii", D, None, "Log structured JSON and never log PII such as emails or NHS numbers."),
    ("decision_gh_actions", D, None, "Team moved from Jenkins to GitHub Actions in 2025 because Jenkins maintenance ate SRE time."),
    ("decision_linear", D, None, "Team switched from Jira to Linear because Jira was too slow for small tickets."),
    ("decision_grpc", D, None, "Internal service-to-service calls use gRPC; public APIs stay REST/JSON."),

    # ---------------- proj-atlas ----------------
    ("atlas_port_old", A, "atlas.api_port", "Atlas API runs locally on port 8080."),
    ("atlas_oncall_old", A, "atlas.oncall", "Atlas on-call this sprint is Dev Patel, with Aisha as backup."),
    ("atlas_release_old", A, "atlas.release_day", "Atlas releases to production weekly on Tuesdays."),
    ("atlas_what", A, None, "Atlas is the appointment-scheduling backend for Lumen Health clinics."),
    ("atlas_repo", A, None, "Atlas repo is lumen/atlas-api, a monorepo with api/, worker/ and infra/ folders."),
    ("atlas_lang", A, None, "Atlas is written in Go 1.22 and uses the chi router, no heavy frameworks."),
    ("atlas_db", A, None, "Atlas uses PostgreSQL 15 with the pgx driver; migrations run with goose."),
    ("atlas_cache", A, None, "Atlas caches clinic availability in Redis with a 60-second TTL."),
    ("atlas_deploy", A, None, "Deploy Atlas to staging with make deploy ENV=staging; prod deploys go through Argo CD."),
    ("atlas_tests", A, None, "Run Atlas tests with make test; integration tests need docker compose up db first."),
    ("atlas_owner", A, None, "User is the Atlas tech lead; Nadia Rahman is the product owner."),
    ("atlas_mongo_decision", A, None, "Atlas chose Postgres over MongoDB because double-booking checks need transactions."),
    ("atlas_uuid", A, None, "Atlas uses UUIDv7 primary keys so inserts stay time-ordered."),
    ("atlas_errors", A, None, "Atlas error responses follow RFC 7807 problem+json."),
    ("atlas_ctx", A, None, "Atlas handlers take context.Context as first argument and must respect cancellation."),
    ("atlas_auth", A, None, "Atlas authenticates clinic staff via OIDC with Keycloak; access tokens expire after 15 minutes."),
    ("atlas_ratelimit", A, None, "Atlas public endpoints are rate limited to 100 requests per minute per API key."),
    ("atlas_utc", A, None, "Atlas stores all appointment times in UTC; convert to clinic local time only in the frontend."),
    ("atlas_flaky", A, None, "Atlas integration tests flake if the Postgres container isn't healthy yet; scripts/wait-for-db.sh fixes it."),
    ("atlas_slo", A, None, "Atlas SLO: 99.9% availability and p95 latency under 300ms."),
    ("atlas_dash", A, None, "Atlas Grafana dashboard is 'Atlas / Overview'; alerts route to #atlas-alerts."),
    ("atlas_sqs", A, None, "Atlas reminder worker consumes the atlas-reminders SQS queue."),
    ("atlas_sms", A, None, "Atlas SMS reminders go through Twilio with sender ID LUMEN."),
    ("atlas_flag", A, None, "Atlas waitlist feature is behind the LaunchDarkly flag atlas-waitlist-v2."),
    ("atlas_log", A, None, "Atlas uses zerolog for structured logging."),
    ("atlas_lint", A, None, "Atlas CI runs golangci-lint; errcheck and gosec linters are mandatory."),
    ("atlas_migrations", A, None, "Atlas migrations must be backwards compatible; never drop a column in the release that stops using it."),
    ("atlas_version", A, None, "Atlas API is versioned in the URL path, currently /v2."),
    ("atlas_mobile", A, None, "The Atlas mobile client is maintained by the Kraków team."),
    ("atlas_staging", A, None, "Atlas staging URL is atlas.staging.lumen.internal, reachable only over the VPN."),
    ("atlas_billing", A, None, "Atlas calls the Billing service over gRPC to check insurance eligibility."),
    ("atlas_outage", A, None, "Atlas outage on 3 Nov was caused by a missing index on appointments.clinic_id."),
    ("atlas_pitr", A, None, "Atlas Postgres has point-in-time recovery with 14 days of retention."),
    ("atlas_seed", A, None, "Run make seed to load fake clinics and doctors into the local Atlas database."),
    ("atlas_openapi", A, None, "Atlas OpenAPI spec at api/openapi.yaml is the source of truth; handlers generated with oapi-codegen."),
    ("atlas_testing_style", A, None, "Atlas tests are table-driven and use testify/require."),
    ("atlas_codeowners", A, None, "Changes to the Atlas auth package require Hannah Cole's review."),
    ("atlas_cluster", A, None, "Atlas runs on the eks-prod-eu cluster in the atlas namespace."),

    # ---------------- proj-orbit ----------------
    ("orbit_hosting_old", O, "orbit.hosting", "Orbit backend is hosted on Heroku, one standard dyno."),
    ("orbit_version_old", O, "orbit.version", "Orbit's live App Store version is 1.3.0."),
    ("orbit_designer_old", O, "orbit.designer", "Orbit's UI designs come from Lea, a freelance designer."),
    ("orbit_what", O, None, "Orbit is a habit-tracking mobile app user builds with Sam on weekends."),
    ("orbit_frontend", O, None, "Orbit app is React Native with Expo, written in TypeScript."),
    ("orbit_backend", O, None, "Orbit backend is a Python FastAPI service."),
    ("orbit_db", O, None, "Orbit uses Supabase Postgres for user data and authentication."),
    ("orbit_port", O, None, "Orbit API runs locally on port 8000 via uvicorn app.main:app --reload."),
    ("orbit_repo", O, None, "Orbit repo is github.com/quietfox/orbit, kept private for now."),
    ("orbit_deploy", O, None, "Deploy the Orbit backend with fly deploy from the backend/ folder."),
    ("orbit_push", O, None, "Orbit push notifications are sent through the Expo Push service."),
    ("orbit_analytics", O, None, "Orbit uses self-hosted PostHog in the EU for product analytics."),
    ("orbit_pricing", O, None, "Orbit Pro subscription costs £3.99/month, billed through RevenueCat."),
    ("orbit_expo_decision", O, None, "Orbit chose Expo over Flutter because user and Sam already know TypeScript."),
    ("orbit_ts", O, None, "Orbit TypeScript uses strict mode and Zod for runtime validation."),
    ("orbit_tests", O, None, "Run Orbit backend tests with uv run pytest -q."),
    ("orbit_xcode", O, None, "Orbit iOS builds fail unless Xcode is 15.4; the EAS build profile pins that image."),
    ("orbit_release", O, None, "Orbit ships a TestFlight build every second Sunday."),
    ("orbit_mau", O, None, "Orbit had about 2,300 monthly active users as of November."),
    ("orbit_support", O, None, "Sam handles Orbit support emails; user handles backend incidents."),
    ("orbit_naming", O, None, "Orbit API routes are kebab-case and JSON fields are camelCase."),
    ("orbit_streak", O, None, "Orbit streaks reset at 4am local time, not midnight, by design."),
    ("orbit_landing", O, None, "Orbit landing page is orbithabits.app, hosted on Vercel."),
    ("orbit_cache", O, None, "Orbit has no Redis; caching is in-process with cachetools."),
    ("orbit_secrets", O, None, "Orbit secrets are stored in Doppler."),
    ("orbit_sentry", O, None, "Orbit errors go to Sentry free tier, project orbit-mobile."),
    ("orbit_icon", O, None, "Orbit app icon colour is #6C5CE7 purple."),
    ("orbit_i18n", O, None, "Orbit supports English, Italian and Spanish; translations live in locales/ JSON files."),
    ("orbit_cron", O, None, "Orbit nightly streak recalculation runs as a scheduled Fly machine at 03:00 UTC."),

    # ---------------- updates (later values for keyed slots) ----------------
    ("city_new", D, "user.city", "User moved from London to Berlin in September; lives in Kreuzberg now."),
    ("tz_new", D, "user.timezone", "User's timezone is now Europe/Berlin (CET)."),
    ("coffee_new", D, "user.coffee", "User gave up milk in coffee; now drinks black filter coffee, two cups before noon."),
    ("editor_new", D, "user.editor", "User switched from VS Code to Neovim with a LazyVim config."),
    ("shell_new", D, "user.shell", "User switched default shell to fish with the Tide prompt."),
    ("phone_new", D, "user.phone", "User replaced the Pixel with an iPhone 15 Pro."),
    ("gym_new", D, "user.gym", "User cancelled the gym; now goes bouldering at Boulderklub Kreuzberg twice a week."),
    ("reading_new", D, "user.reading", "User finished DDIA and is now reading 'Rust for Rustaceans' by Jon Gjengset."),
    ("notes_new", D, "user.notes_app", "User moved personal notes from Notion to Obsidian; vault synced via iCloud."),
    ("employer_new", D, "user.employer", "User left Fintra and joined Lumen Health as a staff engineer in March."),
    ("manager_new", D, "user.manager", "After the reorg, user reports to Tom Becker, head of platform."),
    ("font_new", D, "user.font", "User changed coding font to Berkeley Mono at 13pt."),
    ("standup_new", D, "team.standup", "Team standup moved to 10:15 daily, still on Google Meet."),
    ("laptop_new", D, "user.laptop", "User got a new work laptop: MacBook Pro M3 Max with 36GB RAM."),
    ("atlas_port_new", A, "atlas.api_port", "Atlas API local port changed to 8443 to avoid clashing with the Keycloak container."),
    ("atlas_oncall_new", A, "atlas.oncall", "Atlas on-call rotated: Marco Bianchi is primary now, user is backup."),
    ("atlas_release_new", A, "atlas.release_day", "Atlas release day moved from Tuesday to Thursday."),
    ("orbit_hosting_new", O, "orbit.hosting", "Orbit backend migrated from Heroku to Fly.io in the Frankfurt region."),
    ("orbit_version_new", O, "orbit.version", "Orbit 1.4.0 shipped and is now the live App Store version."),
    ("orbit_designer_new", O, "orbit.designer", "Lea stopped freelancing for Orbit; Sam's sister Nora now does the designs."),
]

# (namespace, question, [expected memory names])
LEXICAL = [
    (D, "What is my cat's name?", ["cat"]),
    (D, "What wet food does Miso eat?", ["cat_food"]),
    (D, "When is Elena's birthday?", ["partner"]),
    (D, "What does Elena work as?", ["partner_job"]),
    (D, "When is my anniversary with Elena?", ["anniversary"]),
    (D, "Where does my mum Rosa live?", ["mum"]),
    (D, "What are my sister Giulia's kids called?", ["sister"]),
    (D, "What is my chess.com rating?", ["chess_rating"]),
    (D, "When is my own birthday?", ["birthday"]),
    (D, "Which football team do I support?", ["football"]),
    (D, "Am I allergic to peanuts?", ["allergy"]),
    (D, "What is my favourite cuisine?", ["cuisine"]),
    (D, "What's my favourite restaurant in London?", ["restaurant"]),
    (D, "What tea do I drink in the afternoon?", ["tea"]),
    (D, "Which coffee grinder do I have at home?", ["coffee_gear"]),
    (D, "Where do I buy coffee beans?", ["coffee_beans"]),
    (D, "What do I eat for breakfast?", ["breakfast"]),
    (D, "Where is team lunch on Thursdays?", ["team_lunch"]),
    (D, "What folding bike do I cycle on?", ["bike"]),
    (D, "Which Garmin watch do I wear?", ["watch"]),
    (D, "What band do I play bass in?", ["band"]),
    (D, "Which podcast do I listen to while commuting?", ["podcast"]),
    (D, "When does my passport expire?", ["passport"]),
    (D, "What's the home wifi network called?", ["wifi"]),
    (D, "What runs on my Raspberry Pi homelab?", ["homelab"]),
    (D, "Where are family photos backed up?", ["nas"]),
    (D, "What is my favourite programming language?", ["lang_fav"]),
    (D, "Should I use black or ruff for Python formatting?", ["ruff"]),
    (D, "Which JavaScript package manager do I prefer?", ["pnpm"]),
    (D, "What's the rule for commit message subject lines?", ["commit_msg"]),
    (D, "What terminal emulator do I use?", ["terminal"]),
    (D, "What colour scheme is my current theme?", ["theme"]),
    (D, "Which password manager stores my SSH keys?", ["password_mgr"]),
    (D, "What is my personal GitHub username?", ["github"]),
    (D, "How are my dotfiles managed?", ["dotfiles"]),
    (D, "What is the tidepool side project?", ["tidepool"]),
    (D, "Where does tidepool store data?", ["tidepool_db"]),
    (D, "Why did I choose Axum over Actix?", ["axum"]),
    (D, "Who is the frontend lead?", ["jonas"]),
    (D, "Who maintains the Airflow DAGs?", ["marco"]),
    (D, "Who is the product manager for the billing squad?", ["sofia"]),
    (D, "Who is the QA lead?", ["kenji"]),
    (D, "When is sprint planning?", ["sprint"]),
    (D, "When do retros happen?", ["retro"]),
    (D, "Which CI does the company use?", ["ci", "decision_gh_actions"]),
    (D, "What is the Sentry project slug?", ["sentry"]),
    (D, "When is the on-call rotation handover?", ["oncall"]),
    (D, "What is the company default database?", ["company_db"]),
    (D, "Is Redis used as a primary store?", ["redis"]),
    (D, "How many retries before a job goes to the SQS dead-letter queue?", ["sqs"]),
    (D, "Where do secrets live?", ["secrets"]),
    (D, "How many approvals do PRs need?", ["pr_rules"]),
    (D, "How are release branches named?", ["release_branches"]),
    (D, "Where do engineering docs and ADRs live?", ["docs"]),
    (D, "What is the Linear team key?", ["linear"]),
    (D, "Why does Homebrew Postgres clash on port 5432?", ["gotcha_pg_port"]),
    (D, "What's the incident channel in Slack?", ["slack"]),
    (D, "What region is the prod AWS account in?", ["aws_accounts"]),
    (D, "Where is Terraform state stored?", ["terraform"]),
    (D, "What does the API style guide say about pagination?", ["api_style"]),
    (D, "Why did the team switch from Jira to Linear?", ["decision_linear"]),
    (D, "What's the kubectl context for prod?", ["kubectl"]),
    (D, "Who is my GP?", ["gp"]),
    (D, "Which crates do I use for Rust CLIs?", ["rust_crates"]),
    (A, "What is the Atlas repo?", ["atlas_repo"]),
    (A, "What router does Atlas use?", ["atlas_lang"]),
    (A, "What is the Redis TTL for Atlas clinic availability?", ["atlas_cache"]),
    (A, "What is the Atlas rate limit per API key?", ["atlas_ratelimit"]),
    (A, "What is the Atlas p95 latency SLO?", ["atlas_slo"]),
    (A, "Which Twilio sender ID do Atlas SMS reminders use?", ["atlas_sms"]),
    (A, "What's the flag for the Atlas waitlist feature?", ["atlas_flag"]),
    (A, "What is the Atlas staging URL?", ["atlas_staging"]),
    (A, "How do I seed the local Atlas database?", ["atlas_seed"]),
    (A, "Which linters are mandatory in Atlas CI?", ["atlas_lint"]),
    (O, "What does Orbit use for push notifications?", ["orbit_push"]),
    (O, "How much does Orbit Pro cost?", ["orbit_pricing"]),
    (O, "What time do Orbit streaks reset?", ["orbit_streak"]),
    (O, "Which languages does Orbit support?", ["orbit_i18n"]),
    (O, "What's the Orbit landing page domain?", ["orbit_landing"]),
]

PARAPHRASE = [
    (D, "Which brand of food is my cat okay with?", ["cat_food"]),
    (D, "What's my partner's name?", ["partner"]),
    (D, "Is there anything Elena won't eat?", ["partner_spicy"]),
    (D, "When did Elena and I first meet?", ["anniversary"]),
    (D, "Which city is Rosa, my mother, in?", ["mum"]),
    (D, "What does my sister do for a living?", ["sister"]),
    (D, "Who do I play chess with each week?", ["friend"]),
    (D, "Which languages am I fluent in?", ["languages"]),
    (D, "Do I eat meat?", ["vegetarian"]),
    (D, "Any foods I'm allergic to?", ["allergy"]),
    (D, "Can I suggest a bar for after-work drinks with me?", ["alcohol"]),
    (D, "How do I brew coffee at home?", ["coffee_gear"]),
    (D, "What roast of beans do I like?", ["coffee_beans"]),
    (D, "What do I usually snack on during work?", ["snack"]),
    (D, "How do I get to work each day?", ["bike"]),
    (D, "What car do I drive?", ["car"]),
    (D, "How often do I go for a 10k run?", ["running"]),
    (D, "Why do I use a standing desk?", ["back"]),
    (D, "What instrument do I play?", ["band"]),
    (D, "What music do I put on while coding?", ["music_coding"]),
    (D, "Which headphones do I take calls with?", ["headphones"]),
    (D, "Do I prefer trains or planes?", ["travel"]),
    (D, "How often should the fig be watered?", ["plant"]),
    (D, "What home automation do I self-host?", ["homelab"]),
    (D, "What am I learning on weekends?", ["learning_zig"]),
    (D, "Which conference did I submit a talk to?", ["talk"]),
    (D, "What's my open-source goal for next year?", ["goal_2027"]),
    (D, "Which language should I avoid recommending?", ["java"]),
    (D, "How many spaces for Python indentation?", ["indent"]),
    (D, "How should I set up Python virtual environments?", ["uv"]),
    (D, "Should I merge or rebase my branches?", ["git_flow"]),
    (D, "How do I like my Python tests structured?", ["pytest"]),
    (D, "How long should your answers be?", ["answer_style"]),
    (D, "What language should you reply in when I write Italian?", ["reply_lang"]),
    (D, "What keyboard switches do I have?", ["keyboard"]),
    (D, "What screen do I work on?", ["monitor"]),
    (D, "Which web browser is my daily driver?", ["browser"]),
    (D, "Where do my hobby projects get deployed?", ["side_hosting"]),
    (D, "What framework powers my personal website?", ["site"]),
    (D, "Should a small tool use SQLite or Postgres?", ["sqlite_pref"]),
    (D, "When am I free for meetings?", ["meetings"]),
    (D, "Who handles Kubernetes questions?", ["aisha"]),
    (D, "Which junior engineer am I mentoring?", ["dev"]),
    (D, "Who needs to review authentication changes?", ["hannah"]),
    (D, "How long is a sprint?", ["sprint"]),
    (D, "How do I access staging from my laptop?", ["vpn"]),
    (D, "Where can I find production logs?", ["monitoring"]),
    (D, "Who do I call if I'm stuck on a night page?", ["escalation"]),
    (D, "What do we use for caching?", ["redis"]),
    (D, "Can I deploy to prod on a Friday afternoon?", ["deploy_freeze"]),
    (D, "Where do we manage feature toggles?", ["flags"]),
    (D, "Why can't pnpm install packages in the office?", ["gotcha_proxy"]),
    (D, "Why does sed -i behave differently on macOS?", ["gotcha_sed"]),
    (D, "Do commits need to be signed?", ["gpg"]),
    (D, "How do services get deployed to the cluster?", ["eks"]),
    (D, "What field naming convention do our APIs use?", ["api_style"]),
    (D, "Can I log a patient's email address?", ["pii"]),
    (D, "Why did we leave Jenkins?", ["decision_gh_actions"]),
    (D, "How should internal services talk to each other?", ["decision_grpc"]),
    (D, "How do I like SQL formatted?", ["sql_style"]),
    (D, "How strict is type checking in my Python code?", ["typing"]),
    (D, "Which Rust channel do I stay on, and how is clippy configured?", ["rust_toolchain"]),
    (D, "Where are all-hands and other meetings scheduled?", ["workspace"]),
    (A, "What does Atlas do?", ["atlas_what"]),
    (A, "Which migration tool does Atlas use?", ["atlas_db"]),
    (A, "Why isn't Atlas on MongoDB?", ["atlas_mongo_decision"]),
    (A, "How long do Atlas access tokens last?", ["atlas_auth"]),
    (A, "Why are Atlas integration tests flaky?", ["atlas_flaky"]),
    (A, "Where do Atlas alerts show up?", ["atlas_dash"]),
    (A, "What caused the November Atlas outage?", ["atlas_outage"]),
    (A, "How far back can we restore the Atlas Postgres database?", ["atlas_pitr"]),
    (A, "Which API version is Atlas on?", ["atlas_version"]),
    (A, "How does Atlas check insurance?", ["atlas_billing"]),
    (A, "What kind of IDs does Atlas use for primary keys?", ["atlas_uuid"]),
    (O, "Who does Orbit's customer support?", ["orbit_support"]),
    (O, "What tool does Orbit use for analytics?", ["orbit_analytics"]),
    (O, "Why does Orbit's iOS build break?", ["orbit_xcode"]),
    (O, "How many active users does Orbit have?", ["orbit_mau"]),
    (O, "How should Orbit API endpoints be named?", ["orbit_naming"]),
]

ZERO_OVERLAP = [
    (D, "What vehicle do I own?", ["car"]),
    (D, "What's my pet called?", ["cat"]),
    (D, "What should I feed my pet?", ["cat_food"]),
    (D, "When should I plan a celebration for my significant other?", ["partner", "anniversary"]),
    (D, "What does my significant other do for a living?", ["partner_job"]),
    (D, "Can my significant other handle chilli heat?", ["partner_spicy"]),
    (D, "Is there any food I can't tolerate?", ["allergy"]),
    (D, "Does the user avoid animal flesh?", ["vegetarian"]),
    (D, "Which kind of dishes do I like most?", ["cuisine"]),
    (D, "How do I commute to the office?", ["bike"]),
    (D, "How far do I jog, and when?", ["running"]),
    (D, "What's my mother tongue?", ["languages"]),
    (D, "What musical instrument do I perform with?", ["band"]),
    (D, "What audio show do I follow on the way to the office?", ["podcast"]),
    (D, "When shouldn't I be booked for calls?", ["meetings"]),
    (D, "What's the SSID at my house?", ["wifi"]),
    (D, "How often should the houseplant get hydrated?", ["plant"]),
    (D, "Is wine or beer okay to offer me?", ["alcohol"]),
    (D, "What tunes help me concentrate when programming?", ["music_coding"]),
    (D, "Which input device with clicky keys do I have?", ["keyboard"]),
    (D, "Where do I keep my credentials vault?", ["password_mgr"]),
    (D, "How should I word git log entries?", ["commit_msg"]),
    (D, "How verbose should replies to me be?", ["answer_style"]),
    (D, "Is a JVM enterprise stack a good recommendation for me?", ["java"]),
    (D, "Which tool should create virtualenvs?", ["uv"]),
    (D, "How should Node dependencies be installed?", ["pnpm"]),
    (D, "What do I open websites in?", ["browser"]),
    (D, "Where do my hobby apps get hosted?", ["side_hosting"]),
    (D, "What hardware hosts my DNS ad blocker?", ["homelab"]),
    (D, "Where are my pictures archived?", ["nas"]),
    (D, "Do I need to confirm with someone prior to deleting stuff irreversibly?", ["destructive"]),
    (D, "Who's in charge of UI components?", ["jonas"]),
    (D, "Whom should I consult about cluster reliability?", ["aisha"]),
    (D, "Who looks after our ETL pipelines?", ["marco"]),
    (D, "Who must sign off on login-related modifications?", ["hannah"]),
    (D, "Who's responsible for testing before we ship?", ["kenji"]),
    (D, "Whom am I coaching?", ["dev"]),
    (D, "Who decides the roadmap for payments?", ["sofia"]),
    (D, "How do I get onto the private network from home?", ["vpn"]),
    (D, "When are releases to live forbidden?", ["deploy_freeze"]),
    (D, "What service toggles experimental functionality?", ["flags"]),
    (D, "Where do I file bugs and tickets?", ["linear"]),
    (D, "Why won't old x86 containers start on my new Mac?", ["gotcha_docker"]),
    (D, "Why does in-place editing of text behave oddly on my Mac?", ["gotcha_sed"]),
    (D, "Why did the old invoicing code crash after upgrading the interpreter?", ["gotcha_distutils"]),
    (D, "What brewing equipment do I own?", ["coffee_gear"]),
    (D, "Which roaster do I order from?", ["coffee_beans"]),
    (D, "Where do we coordinate during outages?", ["slack"]),
    (D, "What cryptographic requirement applies to my git history?", ["gpg"]),
    (D, "What IaC tool do we use for cloud resources?", ["terraform"]),
    (D, "Can personal patient data appear in output traces?", ["pii"]),
    (D, "Any physical ailment I deal with?", ["back"]),
    (D, "What's my usual morning meal?", ["breakfast"]),
    (D, "What nibbles do I like at my desk?", ["snack"]),
    (D, "How do I like to get around on short journeys?", ["travel"]),
    (D, "Which travel document needs updating soon?", ["passport"]),
    (D, "What are my niece and nephew called?", ["sister"]),
    (D, "Who's my closest mate?", ["friend"]),
    (D, "Which soccer club do I cheer for?", ["football"]),
    (D, "What fitness tracker is on my wrist?", ["watch"]),
    (D, "What noise-cancelling cans do I own?", ["headphones"]),
    (A, "Which zone are booking timestamps persisted in?", ["atlas_utc"]),
    (A, "Which vendor texts patients?", ["atlas_sms"]),
    (A, "Which office builds the phone app?", ["atlas_mobile"]),
    (A, "What broke production in early November?", ["atlas_outage"]),
    (A, "Who decides what features get built here?", ["atlas_owner"]),
    (O, "When does a consecutive-day count roll over?", ["orbit_streak"]),
    (O, "How much is the premium tier?", ["orbit_pricing"]),
    (O, "What hue is the logo?", ["orbit_icon"]),
    (O, "Why did we pick this mobile toolkit?", ["orbit_expo_decision"]),
    (O, "Who replies to customers' complaints?", ["orbit_support"]),
]

# Answer is NOT in the store (for that namespace). Most are topically close.
# Off-topic: general questions an agent may send to recall at the start of an
# unrelated task. Nothing stored answers them; the right reply is "no memory".
# Added after the original 338 queries (by the hippo author, not the dataset
# agent), so the earlier dev/test split is unchanged.
OFFTOPIC = [
    (D, "How do I reverse a linked list in Python?"),
    (D, "What's the time complexity of quicksort?"),
    (D, "Explain the CAP theorem."),
    (D, "What is the capital of Peru?"),
    (D, "Write a haiku about autumn."),
    (D, "How tall is Mount Everest?"),
    (D, "What's a good lasagna recipe?"),
    (D, "How does a TLS handshake work?"),
    (D, "What does HTTP status 418 mean?"),
    (D, "Summarise the plot of Hamlet."),
    (D, "How do I center a div in CSS?"),
    (D, "What is the derivative of sin(x)?"),
    (D, "Who won the 2018 football World Cup?"),
    (D, "How do mRNA vaccines work?"),
    (D, "Give me a regex that validates an email address."),
    (D, "What is the difference between TCP and UDP?"),
    (D, "What is a monad?"),
    (D, "How many bones are in the human body?"),
    (D, "Translate 'good morning' into Japanese."),
    (D, "How does garbage collection work in Java?"),
    (D, "What causes the northern lights?"),
    (D, "How does a hash map handle collisions?"),
    (D, "What year did the Berlin Wall fall?"),
    (D, "How do I compute a moving average in pandas?"),
    (D, "Explain photosynthesis simply."),
    (A, "How do I write a binary search in Go?"),
    (A, "What's the difference between a process and a thread?"),
    (A, "Explain eventual consistency."),
    (O, "How do I make a SwiftUI list swipeable?"),
    (O, "What is the Pythagorean theorem?"),
]

UNKNOWN = [
    (D, "What's the name of my dog?"),
    (D, "Who is Miso's vet?"),
    (D, "When is Miso's birthday?"),
    (D, "What's Elena's favourite flower?"),
    (D, "What's Elena's phone number?"),
    (D, "When is my mum's birthday?"),
    (D, "What's my sister Giulia's husband called?"),
    (D, "What's my dad's name?"),
    (D, "What's my blood type?"),
    (D, "Which dentist do I go to?"),
    (D, "What's my favourite coffee shop in Berlin?"),
    (D, "What brand of green tea do I buy?"),
    (D, "What's my favourite pizza topping?"),
    (D, "Which Berlin restaurant do I like best?"),
    (D, "What's my 10k personal best time?"),
    (D, "What bouldering grade can I climb?"),
    (D, "What bass guitar model do I own?"),
    (D, "When is The Null Pointers' next gig?"),
    (D, "What's my chess.com username?"),
    (D, "What's my Spotify username?"),
    (D, "What's my Neovim leader key?"),
    (D, "What email address is on my GitHub account?"),
    (D, "What's the home wifi password?"),
    (D, "What's the IP address of my Raspberry Pi?"),
    (D, "How much storage does my Synology NAS have?"),
    (D, "What's my passport number?"),
    (D, "When does my driving licence expire?"),
    (D, "What's my car's number plate?"),
    (D, "What's my salary at Lumen?"),
    (D, "When is my next performance review?"),
    (D, "What's Tom Becker's email address?"),
    (D, "What's Aisha's phone number?"),
    (D, "Who is the CTO at Lumen Health?"),
    (D, "What's the AWS account ID for lumen-prod?"),
    (D, "Which Kubernetes version does our EKS cluster run?"),
    (D, "How long are logs retained in Loki?"),
    (D, "What's the staging database hostname?"),
    (D, "What's the Redis eviction policy?"),
    (D, "Which Terraform version do we pin?"),
    (D, "On what date does the current sprint end?"),
    (D, "Has my EuroRust talk been accepted?"),
    (D, "What licence is tidepool released under?"),
    (D, "What's my German teacher's name?"),
    (D, "What's the LaunchDarkly SDK key?"),
    (D, "Which train do I take to visit my mum?"),
    (D, "What's my frequent flyer number?"),
    (D, "When is my next holiday?"),
    (D, "What's my Monzo account number?"),
    (D, "Who is on call this week for the company rotation?"),
    (D, "Who manages the data team?"),
    (D, "What's the Grafana admin password?"),
    (D, "What's the SQS visibility timeout?"),
    (D, "Which Rust edition does tidepool use?"),
    (D, "What's the capital of Australia?"),
    (D, "How do I make a sourdough starter?"),
    (D, "Who won the 2018 World Cup?"),
    (D, "What's the boiling point of water in Fahrenheit?"),
    (A, "What's the Atlas production database hostname?"),
    (A, "Who designs the Atlas UI?"),
    (A, "What's the Atlas Twilio account SID?"),
    (A, "How many clinics use Atlas?"),
    (A, "What's the Atlas p99 latency target?"),
    (A, "How big is the Atlas Redis instance?"),
    (A, "When was Atlas first launched?"),
    (A, "How long do Atlas refresh tokens last?"),
    (A, "What's my cat's name?"),
    (O, "How many paying subscribers does Orbit have?"),
    (O, "What's Orbit's Google Play package name?"),
    (O, "How much does Orbit's hosting cost per month?"),
    (O, "What's Orbit's App Store rating?"),
    (O, "Who wrote the Orbit privacy policy?"),
    (O, "What's Orbit's annual subscription price?"),
    (O, "Which editor do I use?"),
]

# (namespace, question, key) -> expected = latest memory for that key
UPDATE = [
    (D, "Which city do I live in?", "user.city"),
    (D, "What timezone am I in?", "user.timezone"),
    (D, "How do I take my coffee?", "user.coffee"),
    (D, "What editor do I use?", "user.editor"),
    (D, "Which shell do I use?", "user.shell"),
    (D, "What phone do I have?", "user.phone"),
    (D, "Where do I work out?", "user.gym"),
    (D, "What book am I reading right now?", "user.reading"),
    (D, "Where do I keep my notes?", "user.notes_app"),
    (D, "Which company do I work for?", "user.employer"),
    (D, "Who is my manager?", "user.manager"),
    (D, "What font do I code in?", "user.font"),
    (D, "What time is standup?", "team.standup"),
    (D, "What laptop do I have for work?", "user.laptop"),
    (A, "What port does the Atlas API run on locally?", "atlas.api_port"),
    (A, "Who is on call for Atlas?", "atlas.oncall"),
    (A, "Which day does Atlas release to production?", "atlas.release_day"),
    (O, "Where is the Orbit backend hosted?", "orbit.hosting"),
    (O, "What's the current Orbit App Store version?", "orbit.version"),
    (O, "Who designs Orbit's UI?", "orbit.designer"),
]

# Answer only in the query's project namespace; a similar distractor exists elsewhere.
NAMESPACE = [
    (A, "Which database does this project use?", ["atlas_db", "atlas_mongo_decision", "atlas_pitr", "atlas_flaky"]),
    (O, "Which database does this project use?", ["orbit_db"]),
    (A, "How do I run the tests?", ["atlas_tests"]),
    (O, "How do I run the tests?", ["orbit_tests"]),
    (A, "How do I deploy?", ["atlas_deploy"]),
    (O, "How do I deploy?", ["orbit_deploy"]),
    (O, "Where are secrets stored?", ["orbit_secrets"]),
    (O, "Which Sentry project do errors go to?", ["orbit_sentry"]),
    (A, "Which logging library do we use?", ["atlas_log"]),
    (O, "Where's the repo?", ["orbit_repo"]),
    (A, "What language is the backend written in?", ["atlas_lang"]),
    (O, "What language is the backend written in?", ["orbit_backend"]),
    (O, "How is caching done?", ["orbit_cache"]),
    (O, "How often do we ship a release?", ["orbit_release"]),
    (A, "How should tests be written?", ["atlas_testing_style"]),
    (A, "Who must review auth changes?", ["atlas_codeowners"]),
]

# ---------------------------------------------------------------------------
STOPWORDS = set("""
a an the and or but if then else of to in on at by for with from into onto over under
about as is are was were be been being am do does did done doing have has had having
i me my mine myself we us our ours you your yours he him his she her hers it its they
them their theirs this that these those there here what whats which who whos whom whose
when where why how whats wheres hows im ive id ill dont doesnt didnt cant wont isnt arent
shouldnt wouldnt couldnt not no any all each every some much many more most very
can could should would will shall may might must need get got go goes going use uses used
using user users one also just so than too up out now right currently usually
like other s t
""".split())


def tokens(text):
    text = text.lower().replace("'", "").replace("’", "")
    out = set()
    for w in re.split(r"[^a-z0-9]+", text):
        if not w or w in STOPWORDS:
            continue
        if len(w) > 3 and w.endswith("s"):
            w = w[:-1]
        out.add(w)
    return out


def main():
    # ---- memories ----
    names = {}
    memories = []
    for i, (name, ns, key, text) in enumerate(MEMORIES, 1):
        assert name not in names, f"duplicate memory name {name}"
        mid = f"m{i:03d}"
        names[name] = mid
        nwords = len(text.split())
        assert 6 <= nwords <= 30, f"{name}: {nwords} words"
        memories.append({"id": mid, "text": text, "key": key, "namespace": ns})
    by_id = {m["id"]: m for m in memories}

    # key resolution: latest memory per (ns, key); superseded set
    latest, superseded = {}, set()
    for m in memories:
        if m["key"]:
            k = (m["namespace"], m["key"])
            if k in latest:
                superseded.add(latest[k])
            latest[k] = m["id"]
    n_updated_keys = sum(1 for m in memories if m["key"]) - len(latest)

    # ---- queries ----
    queries = []

    def add(kind, ns, q, expected_ids):
        queries.append({"id": f"q{len(queries) + 1:03d}", "q": q, "namespace": ns,
                        "expected": expected_ids, "kind": kind})

    for kind, rows in (("lexical", LEXICAL), ("paraphrase", PARAPHRASE),
                       ("zero_overlap", ZERO_OVERLAP), ("namespace", NAMESPACE)):
        for ns, q, exp in rows:
            for n in exp:
                assert n in names, f"unknown memory name {n!r} in {q!r}"
            add(kind, ns, q, [names[n] for n in exp])
    for ns, q in UNKNOWN:
        add("unknown", ns, q, [])
    for ns, q, key in UPDATE:
        assert (ns, key) in latest, f"no such key {key} in {ns}"
        add("update", ns, q, [latest[(ns, key)]])
    for ns, q in OFFTOPIC:
        add("offtopic", ns, q, [])

    # ---- assertions ----
    assert len({m["id"] for m in memories}) == len(memories)
    assert len({q["id"] for q in queries}) == len(queries)
    seen_q = set()
    for q in queries:
        sig = (q["namespace"], q["q"].lower())
        assert sig not in seen_q, f"duplicate query {sig}"
        seen_q.add(sig)
        for e in q["expected"]:
            assert e in by_id, f"{q['id']} expects missing {e}"
            assert by_id[e]["namespace"] == q["namespace"], f"{q['id']} expected {e} in wrong namespace"
            assert e not in superseded, f"{q['id']} expects superseded memory {e}"
        if q["kind"] in ("unknown", "offtopic"):
            assert q["expected"] == []
        else:
            assert q["expected"], f"{q['id']} has no expected"
        qt = tokens(q["q"])
        if q["kind"] == "zero_overlap":
            for e in q["expected"]:
                ov = qt & tokens(by_id[e]["text"])
                assert not ov, f"{q['id']} zero_overlap shares {ov} with {e}: {q['q']!r} / {by_id[e]['text']!r}"
        if q["kind"] in ("lexical", "paraphrase"):
            ov = set().union(*(qt & tokens(by_id[e]["text"]) for e in q["expected"]))
            assert ov, f"{q['id']} {q['kind']} has no word overlap: {q['q']!r}"
        if q["kind"] == "update":
            e = q["expected"][0]
            k = (q["namespace"], by_id[e]["key"])
            assert by_id[e]["key"] and latest[k] == e
            assert any(m["id"] != e and (m["namespace"], m["key"]) == k for m in memories), "key never updated"
        if q["kind"] == "namespace":
            assert q["namespace"] != "default"

    data = {"name": "hippo-personal-v1", "memories": memories, "queries": queries}
    out = os.path.join(os.path.dirname(os.path.abspath(__file__)), "dataset.json")
    with open(out, "w", encoding="utf-8") as f:
        json.dump(data, f, indent=2, ensure_ascii=False)
        f.write("\n")

    print(f"wrote {out}")
    print("memories:", len(memories), dict(Counter(m["namespace"] for m in memories)))
    print("keyed memories:", sum(1 for m in memories if m["key"]), "update pairs:", n_updated_keys)
    print("queries:", len(queries), dict(Counter(q["kind"] for q in queries)))
    print("queries by namespace:", dict(Counter(q["namespace"] for q in queries)))


if __name__ == "__main__":
    main()
