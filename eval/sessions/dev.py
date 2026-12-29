"""Development set for `hippo-mem sessions search`: 20 made-up sessions and the
questions asked of them. `python3 dev.py <hippo> <scratch dir> [-v]` writes the
transcripts into a scratch CLAUDE_CONFIG_DIR, asks every question and prints how
often the exchange that answers it came first, and in the first five.

A session is a list of (user, assistant, command or file). A question is
(words, session, exchange from 1, wording): "same" repeats words of the
exchange, "other" says it differently."""

import json, os, random, shutil, subprocess, sys

S = {
"flaky": [
 ("The checkout integration test fails about one run in five on CI, can you look?",
  "I ran it 30 times. test_checkout_total fails when the currency cache is cold: the test reads the rate before the background refresh has finished.", "pytest tests/checkout -x --count=30"),
 ("Try adding a retry around it first.",
  "I added pytest-rerunfailures with 3 retries. It hides the failure but the race is still there, and one run failed all 3 times. I would not keep it.", "pytest --reruns 3 tests/checkout"),
 ("No retries then. Fix the race.",
  "Fixed: the fixture now awaits rates.refresh() before the test starts. 200 runs in a row passed. I removed pytest-rerunfailures again.", "pytest tests/checkout --count=200"),
],
"redis": [
 ("Should we put the session store in Redis?",
  "It would work, but you have one app server and about 40 requests a second. Redis would be one more service to run and back up.", "src/session/store.py"),
 ("Then no. Keep sessions in Postgres and tell me what we lose.",
  "Agreed, we reject Redis for now. Sessions stay in the Postgres table with an index on expires_at. We lose sub-millisecond reads, which nothing here needs.", "alembic revision -m session_expiry_index"),
],
"deploy": [
 ("Deploy the api to staging.",
  "The deploy stopped: the release command ran out of memory while running migrations on the 256 MB machine.", "fly deploy --config fly.staging.toml"),
 ("What can we do about that?",
  "I gave the release command its own 1 GB VM with [deploy.release_command_vm] in fly.staging.toml, and the deploy went through.", "fly deploy --config fly.staging.toml"),
],
"docker": [
 ("The docker build takes nine minutes, speed it up.",
  "Most of it is pip installing on every change. I copied requirements.txt before the source so the layer is cached; a rebuild now takes 50 seconds.", "docker build -t api ."),
 ("Also the image is huge.",
  "Switched to a multi-stage build on python:3.12-slim. The image went from 1.4 GB to 210 MB.", "docker images api"),
],
"cors": [
 ("The browser blocks requests from the dashboard with a CORS error.",
  "The preflight OPTIONS request was answered 401 by the auth middleware before CORS headers were added. I moved CORSMiddleware outside the auth middleware.", "src/app/main.py"),
],
"tz": [
 ("Invoices created late in the evening show the next day's date.",
  "The date was taken from datetime.utcnow(). I now convert to the customer's timezone (Europe/Rome for all current ones) before formatting the invoice date.", "src/billing/invoice.py"),
 ("Do old invoices need fixing?",
  "Seventeen invoices are off by one day. I wrote a script that lists them; I did not change them, accounting should decide.", "python scripts/list_misdated_invoices.py"),
],
"pool": [
 ("Production threw 'remaining connection slots are reserved' this morning.",
  "Each of the 8 gunicorn workers opens a pool of 20, which is more than Postgres' max_connections of 100. I set pool_size=5 and max_overflow=2.", "src/db/engine.py"),
],
"eslint": [
 ("Migrate the frontend to the new eslint flat config.",
  "Done. eslint-plugin-import does not support flat config yet, so I replaced it with eslint-plugin-import-x.", "npx eslint ."),
 ("Now CI complains about the lockfile.",
  "pnpm-lock.yaml was out of date after swapping the plugin. I ran pnpm install and committed it.", "pnpm install"),
],
"search": [
 ("Product search is slow with 80k products.",
  "The query used ILIKE '%term%', a sequential scan. I added a pg_trgm GIN index on name and description; p95 went from 900 ms to 40 ms.", "psql -c 'create extension pg_trgm'"),
 ("Would Elasticsearch be better?",
  "For this size no. Trigram search is enough; look again if you need typo ranking or facets.", "src/search/query.py"),
],
"mail": [
 ("Password reset emails end up in spam.",
  "The domain had no DKIM record and SPF did not include the mail provider. I wrote out the two DNS records to add; you have to add them at the registrar.", "dig TXT example.shop"),
],
"leak": [
 ("The worker's memory grows until it gets killed.",
  "tracemalloc shows the PDF renderer keeps every document in a module-level list. I removed the cache; memory now stays near 180 MB.", "python -X tracemalloc worker.py"),
 ("Put a limit on it anyway.",
  "Set --max-tasks-per-child=200 on the celery worker, so a child is replaced after 200 jobs.", "celery -A app worker --max-tasks-per-child=200"),
],
"upload": [
 ("Large file uploads fail with 413.",
  "nginx limited the body to 1 MB. I set client_max_body_size 50m in the upload location only.", "deploy/nginx.conf"),
],
"auth": [
 ("Users get logged out every hour.",
  "The access token lives 60 minutes and the frontend never used the refresh token. I added a refresh on 401 in the api client, with a single in-flight refresh.", "web/src/api/client.ts"),
 ("Where do we store the refresh token?",
  "In an httpOnly, SameSite=Lax cookie. We decided against localStorage because a script injection could read it.", "src/auth/cookies.py"),
],
"backup": [
 ("Set up nightly database backups.",
  "Added a cron job that runs pg_dump at 02:30, encrypts with age and uploads to the backups bucket; old files are kept 30 days.", "crontab -e"),
 ("Have you tried restoring one?",
  "Yes. Restoring into a scratch database took 4 minutes; the first try failed because the citext extension was missing, so the restore script creates it first.", "pg_restore -d scratch latest.dump"),
],
"rate": [
 ("Someone is hammering the login endpoint.",
  "I added a limit of 5 attempts per minute per IP and per account with slowapi, answering 429.", "src/auth/routes.py"),
],
"webhook": [
 ("Stripe sends the same webhook twice and we ship two orders.",
  "Webhook handling was not idempotent. I store the event id in processed_events with a unique constraint and skip ones already seen.", "src/payments/webhooks.py"),
],
"node": [
 ("The frontend build broke after I upgraded my laptop.",
  "You are on Node 23 and the build needs Node 20: node-sass has no binary for 23. I added .nvmrc with 20 and replaced node-sass with sass.", "nvm use 20"),
],
"log": [
 ("I can't find anything in the logs when a request fails.",
  "Logs are now JSON with a request_id set by middleware and passed to celery tasks, so one id follows a request everywhere.", "src/app/logging.py"),
],
"csv": [
 ("The CSV export opens garbled in Excel for Italian names.",
  "Excel assumed Windows-1252. I write the file with a UTF-8 byte order mark and use ';' as separator for it-IT.", "src/reports/export.py"),
],
"git": [
 ("I committed the .env file by mistake, before pushing.",
  "I removed it from the last commit with git rm --cached and amended, then added .env to .gitignore. Nothing was pushed, so no key needs rotating.", "git rm --cached .env && git commit --amend"),
],
}

Q = [
 # flaky
 ("what did we try on the flaky checkout test", "flaky", 2, "same"),
 ("why does test_checkout_total fail", "flaky", 1, "same"),
 ("which change finally cured the intermittent CI failure", "flaky", 3, "other"),
 ("did rerunning the test automatically help", "flaky", 2, "other"),
 # redis
 ("why did we reject Redis", "redis", 2, "same"),
 ("should the session store go in Redis", "redis", 1, "same"),
 ("reason for not adding a separate cache server for logins state", "redis", 1, "other"),
 # deploy
 ("why did the staging deploy stop", "deploy", 1, "same"),
 ("how did we get past the out of memory during release", "deploy", 2, "same"),
 ("shipping to the test environment crashed, what was the remedy", "deploy", 2, "other"),
 # docker
 ("how did we make the docker build faster", "docker", 1, "same"),
 ("what shrank the container size", "docker", 2, "other"),
 # cors
 ("CORS error from the dashboard", "cors", 1, "same"),
 ("why could the web page not call our backend", "cors", 1, "other"),
 # tz
 ("invoices showing the next day's date", "tz", 1, "same"),
 ("billing documents stamped with tomorrow, what caused it", "tz", 1, "other"),
 ("did we correct the old wrong ones", "tz", 2, "other"),
 # pool
 ("remaining connection slots are reserved", "pool", 1, "same"),
 ("the database refused new clients in prod, what setting did we change", "pool", 1, "other"),
 # eslint
 ("eslint flat config migration plugin", "eslint", 1, "same"),
 ("CI complained about the lockfile", "eslint", 2, "same"),
 ("which linter add-on did we swap out", "eslint", 1, "other"),
 # search
 ("product search slow index", "search", 1, "same"),
 ("why not Elasticsearch", "search", 2, "same"),
 ("how we sped up finding items in the catalogue", "search", 1, "other"),
 # mail
 ("password reset emails spam", "mail", 1, "same"),
 ("messages to customers land in junk, what was missing", "mail", 1, "other"),
 # leak
 ("worker memory grows until killed", "leak", 1, "same"),
 ("how do we recycle the background processes", "leak", 2, "other"),
 # upload
 ("uploads fail with 413", "upload", 1, "same"),
 ("people cannot send big attachments, which limit was it", "upload", 1, "other"),
 # auth
 ("users logged out every hour", "auth", 1, "same"),
 ("where do we store the refresh token", "auth", 2, "same"),
 ("why not keep credentials in the browser's local storage", "auth", 2, "other"),
 # backup
 ("nightly database backups cron", "backup", 1, "same"),
 ("did anyone check that a dump can actually be loaded back", "backup", 2, "other"),
 # rate
 ("login endpoint being hammered", "rate", 1, "same"),
 ("what protects against password guessing", "rate", 1, "other"),
 # webhook
 ("Stripe webhook twice two orders", "webhook", 1, "same"),
 ("customers received duplicate parcels after paying", "webhook", 1, "other"),
 # node
 ("which Node version does the frontend need", "node", 1, "same"),
 ("compile broke on the new machine", "node", 1, "other"),
 # log
 ("request_id in the logs", "log", 1, "same"),
 ("how can we trace one call through all services", "log", 1, "other"),
 # csv
 ("CSV export garbled in Excel", "csv", 1, "same"),
 ("accented characters look broken in the spreadsheet download", "csv", 1, "other"),
 # git
 ("I committed the .env file", "git", 1, "same"),
 ("do we have to change our keys after that accidental secret in version control", "git", 1, "other"),
]

# Chatter that every real session has, so that words like "test" and "fix" are common.
FILLER = [
 ("Run the tests.", "All tests pass.", "pytest -q"),
 ("Commit that.", "Committed with a short message describing the change.", "git commit -am fix"),
 ("Can you check the types too?", "The type check reports no errors in the files I changed.", "mypy src"),
 ("Looks good, what's left?", "Nothing is left for this task. The docs could mention the change.", "README.md"),
 ("Show me the diff.", "Here is the diff of the two files I touched.", "git diff --stat"),
]


def write(config, cwd):
    rnd = random.Random(7)
    out = os.path.join(config, "projects", "-scratch-shop")
    os.makedirs(out, exist_ok=True)
    ids = {}
    for i, (name, exchanges) in enumerate(S.items()):
        sid = f"{i:04d}{name}-0000-4000-8000-000000000000"
        ids[name] = sid
        lines = []
        fill = rnd.sample(FILLER, 3)
        for k, (u, a, r) in enumerate(exchanges + fill):
            at = f"2026-12-{1 + i:02d}T10:{k:02d}:00.000Z"
            base = {"sessionId": sid, "cwd": cwd, "timestamp": at}
            key, value = ("command", r) if " " in r else ("file_path", r)
            lines.append({**base, "type": "user", "message": {"role": "user", "content": u}})
            lines.append({**base, "type": "assistant", "message": {"role": "assistant", "content": [
                {"type": "tool_use", "name": "Bash" if key == "command" else "Edit", "input": {key: value}}]}})
            lines.append({**base, "type": "assistant", "message": {"role": "assistant", "content": [
                {"type": "text", "text": a}]}})
        with open(os.path.join(out, sid + ".jsonl"), "w") as f:
            f.writelines(json.dumps(l) + "\n" for l in lines)
    return ids


def main():
    hippo, work = os.path.abspath(sys.argv[1]), os.path.abspath(sys.argv[2])
    shutil.rmtree(work, ignore_errors=True)
    project = os.path.join(work, "shop")
    os.makedirs(os.path.join(project, ".git"))
    ids = write(os.path.join(work, "claude"), project)
    env = {**os.environ, "HOME": work, "HIPPO_HOME": os.path.join(work, "hippo"),
           "CLAUDE_CONFIG_DIR": os.path.join(work, "claude")}
    env.pop("CLAUDE_CODE_SESSION_ID", None)
    score = {}
    for q, session, n, wording in Q:
        out = subprocess.run([hippo, "sessions", "search", "--json", q], cwd=project, env=env,
                             capture_output=True, text=True, check=True).stdout
        got = [(r["session"], r["message"]) for r in json.loads(out)["results"]]
        want = (ids[session], n)
        rank = got.index(want) + 1 if want in got else 0
        for key in (wording, "all"):
            s = score.setdefault(key, [0, 0, 0, 0.0])
            s[0] += 1
            s[1] += rank == 1
            s[2] += rank > 0
            s[3] += 1 / rank if rank else 0
        if "-v" in sys.argv and rank != 1:
            print(f"  rank {rank}: {q} ({session} {n})")
    for key, (n, first, five, mrr) in score.items():
        print(f"{key:6} n={n}  first {first}  in five {five}  mrr {mrr / n:.3f}")


if __name__ == "__main__":
    main()
