"""Writes gate.json: 12 tasks that change two noted values each, in repositories of eval/settings that are used up."""
import json, os
H = os.path.dirname(os.path.abspath(__file__)); S = os.path.join(H, "..", "settings")
REPOS = {r["name"]: r for f in ("dev", "test", "test2") for r in json.load(open(f"{S}/{f}.json"))["repos"]}
# General rules of work, none with a value of the tasks: they fill the start of a session, as in a store that is used.
RULES = """Always write commit subjects in the imperative mood, without a trailing period.
Never push straight to main; open a pull request even for small fixes.
Always squash when merging a pull request.
Never commit generated files or editor settings.
Always add a short docstring or comment to a public function that is new.
Prefer small pull requests that do one thing over large mixed ones.
Always link the ticket in the description of a pull request.
Never disable a failing test; fix it or ask the owner.
Always keep imports sorted the way the formatter leaves them.
Prefer early returns over deeply nested conditions.
Never log personal data of customers, not even at debug level.
Always use UTC for timestamps in storage and in logs.
Prefer composition over inheritance in new code.
Never swallow an exception without a log line that says why.
Always name branches after the ticket, then a few words.
Prefer plain English in comments, no abbreviations of our own.
Never add a dependency for something the standard library does.
Always run the formatter before committing.
Prefer explicit configuration over values worked out at runtime.
Never put credentials in the repository; they come from the secret store.
Always write error messages that say what the user can do next.
Prefer one assertion of behaviour per test.
Never rewrite history on a branch that somebody else has checked out.
Always ask before changing a public interface that other teams use.
Prefer feature flags for anything that customers will see.""".split("\n")
T = [  # repository, store, the numbers of the two notes among its changed ones, the task
    ("django-shop", "small", (2, 1), "Customers on slow phones keep losing their basket at checkout. Hold a stock reservation for 30 minutes instead of 15, and let nginx take uploads up to 25 MB."),
    ("go-service", "small", (7, 3), "Our partners' endpoints are flaky this month: let a webhook delivery be tried 6 times before we give up, and have the consumer pull 10 messages per receive call so that we keep up."),
    ("flask-inventory", "small", (0, 1), "The API is slow under load. Run gunicorn with 5 workers and give SQLAlchemy a pool of 12 connections per process."),
    ("next-js", "small", (6, 5), "Marketing wants free shipping in production only from 75 euros, and carts that survive 30 days. Please make both changes and commit them."),
    ("rust-log", "small", (5, 3), "Serve the Prometheus metrics on port 9464, the one the rest of the company uses, and make sure nothing in the repo still points to the old one. While you are there, let the sender make 8 attempts per batch."),
    ("pulumi-project", "small", (3, 0), "Studios want to send bigger masters. Accept uploads up to 5 GiB and give the transcode Lambda 3008 MB of memory."),
    ("nestjs-billing", "large", (0, 3), "The platform team wants every service on port 8080, so make that our default, in the code and wherever the repo relies on it. Security also asks that a Stripe signature is refused once its timestamp is older than 120 seconds."),
    ("quarkus-warehouse", "large", (0, 3), "Pickers need more time: keep a stock reservation for 30 minutes. And the carrier's label API got slower, so wait 8 seconds per attempt before giving up."),
    ("scala-akka", "large", (5, 4), "Gateways will send bigger payloads soon: accept request bodies up to 4 MiB on the events endpoint. In production, publish to the new Kafka topic telemetry.ingest.v2."),
    ("airflow-project", "large", (0, 6), "Finance needs yesterday's sales earlier. Start the daily sales ingest at 02:30 and let its tasks be retried four times. Commit the change."),
    ("c-game", "large", (0, 4), "Playtesters say movement feels coarse: simulate at 60 ticks per second. And people on trains get kicked too fast, so only drop a silent player after 90 seconds."),
    ("laravel-application", "large", (3, 0), "Shops complain about old stock levels. Pull them from the warehouse every five minutes, and let nginx accept request bodies up to 50M for the photo imports."),
]
out = []
for name, store, idx, task in T:
    r = REPOS[name]; ch = [n for n in r["notes"] if n["kind"] == "changed"]
    notes = [n["text"] for n in r["notes"]]
    out.append({"name": name, "store": store, "files": r["files"], "notes": notes + (RULES if store == "large" else []), "task": task,
                "changes": [{"note": ch[i]["text"], "file": ch[i]["file_before"], "line": ch[i]["line_before"]} for i in idx]})
json.dump(out, open(f"{H}/gate.json", "w"), indent=1, ensure_ascii=False)
for s in out: print(s["name"], s["store"], len(s["notes"]), [c["note"][:60] + " | " + c["line"].strip() for c in s["changes"]])
