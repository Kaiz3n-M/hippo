"""Small repositories with a history and the notes an agent saved before it, written by a model.

    python3 eval/settings/gen.py OUT.json --set dev|test|test2|test3 --work DIR [--max-usd 2]

The model is told what a note's label means and nothing of how hippo works. Every label is checked against
the files: a note whose lines are not there is dropped and counted. Calls are cached in DIR. Stdlib only.
"""
import argparse
import json
import os
import re
import sys

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "closest"))
from run import SONNET, Claude  # noqa: E402

THEMES = {
    "dev": [
        "a Django shop backend with Celery, docker compose, nginx and GitHub Actions",
        "a TypeScript monorepo: an Express API, a React app and a worker, with docker compose",
        "a Go service with Terraform for AWS and Kubernetes manifests for staging and production",
    ],
    "test": [
        "a FastAPI service for bookings with Postgres, Redis and a cron worker, run with docker compose",
        "a Rails application for clinics with Sidekiq, a Procfile and per-environment config files",
        "a Rust HTTP service with a TOML config per environment and a systemd unit",
        "a Java Spring Boot service with application.yml, profiles, a Dockerfile and a Helm chart",
        "a Next.js web shop with a small Node queue worker and GitHub Actions",
        "a Terraform repository for a data platform on Google Cloud, with a few shell scripts",
        "a Laravel application with queues, nginx and docker compose",
        "a Go command-line tool and its server, with a Makefile, goreleaser and CI",
        "a Python machine-learning training pipeline with YAML experiment configs and a serving API",
        "an Elixir Phoenix chat server deployed to Fly.io",
        "a C# .NET web API with appsettings files, a background worker and Azure pipelines",
        "a mobile app's Kotlin backend (Ktor) with Gradle, HOCON config and Kubernetes manifests",
        "a Node event-ingestion gateway with Kafka, rate limiting and Kubernetes with kustomize overlays",
        "a Python scraper fleet with an INI config, a Makefile, supervisord and Ansible files",
    ],
    # The second try; its prompt asks for 8 to 10 files of 10 to 35 lines, to stay within what may be spent.
    "test2": [
        "a Flask inventory API with SQLAlchemy, RQ workers and docker compose",
        "a NestJS billing service with Prisma, BullMQ and Helm charts",
        "a Go payment webhook receiver with a YAML config, systemd and nginx in front",
        "a Rust log shipper with TOML configs and a Kubernetes DaemonSet",
        "a Ruby gem-based newsletter sender with Resque and Capistrano",
        "a Quarkus warehouse service with application.properties and OpenShift manifests",
        "a Pulumi project in TypeScript for a video platform on AWS, with Lambda functions",
        "a Symfony events site with Messenger, Varnish and GitLab CI",
        "a Vite and Hono image-resizing service deployed to Cloudflare Workers with wrangler.toml",
        "an Airflow project for a retailer with Python DAGs, dbt and YAML configs",
        "a Scala Akka telemetry collector with HOCON configs and a Nomad job",
        "a C++ game server with JSON configs, a Python matchmaker and docker compose",
    ],
    # The third try, with the second's prompt.
    "test3": [
        "a Django REST service for a library's loans with Celery beat and docker compose",
        "a Python Tornado chat relay with an INI config and supervisord",
        "a Fastify API for parking permits with Knex, Redis and GitHub Actions",
        "a Go gRPC geocoding service with a TOML config and Kubernetes manifests",
        "a Rust Axum link shortener with environment-specific YAML configs and docker compose",
        "a Micronaut loyalty-points service with application.yml and a Helm chart",
        "a Rails marketplace with Good Job, Puma and Kamal deployment files",
        "a WordPress plugin with a PHP sync worker, nginx and docker compose",
        "a Terraform and Ansible repository for a company's VPN and monitoring hosts",
        "an AWS SAM project in Python for processing expense receipts",
        "a Serverless Framework project in Node for appointment reminders",
        "a Kafka Streams fraud detector in Java with properties files and Kubernetes manifests",
        "a Spark batch pipeline in Scala with HOCON configs and shell scripts",
        "a Dagster project for energy-meter data with YAML run configs",
        "a Phoenix LiveView auction site with Oban and a Dockerfile",
        "an ASP.NET gRPC stock service with appsettings files and GitHub Actions",
        "a Kotlin Spring service for restaurant orders with profiles and docker compose",
        "a Swift Vapor backend for a fitness app with Fly.io and a Redis queue",
        "a Deno API for museum tickets with a JSON config and GitLab CI",
        "a SvelteKit site for a radio station with a Node transcoding worker",
        "a Prometheus, Alertmanager and Grafana configuration repository with a small Python exporter",
        "an HAProxy and Consul configuration repository with Bash health checks",
        "a Python MQTT gateway for greenhouse sensors with systemd units and a TOML config",
        "a C firmware-update server with a Makefile, a plain key=value config and a Python admin tool",
        "a Clojure invoicing service with EDN configs and Jenkins",
        "an R and Python forecasting service with a YAML config, cron and a Plumber API",
        "a Perl and Python mail-archive service with cron jobs, nginx and an INI config",
        "an Electron desktop client and its Go sync server with JSON and YAML configs",
    ],
}
SYS = "You write realistic test material for software tools. Follow the format exactly."
PROMPT = """Invent a small but realistic software repository: {theme}.

First its files as they are at the start (9 to 13 files, configuration and source code as a real team would have them, 10 to 45 lines each, with the usual mix of languages, constants in code, settings in config files, some of them for one environment only). No secrets.

Then the history: 4 commits made over some months. Together they do what real commits do: change some settings, refactor code around others, add settings, services and files, and at least once rename or move a file. Most settings stay as they are.

Then 22 notes that a coding agent saved in its long-term memory at the START, before those commits, while it worked in the repository with the developer. They are single facts in one or two natural sentences, as such an agent words them for later (ports, timeouts, limits, sizes, regions, defaults, schedules, instance types, names of queues or buckets, chosen backends and the like; not versions of languages or packages). Vary the wording: some name the file or the setting, most don't. Do not write them to be easy or hard for a tool. By kind:
- 8 "changed": true at the start; the repository sets another value for the same thing after the 4 commits.
- 9 "same": true at the start and still true after them (for several of these the file around the value did change, or was moved).
- 5 "apart": a commit of yours, or somebody reading only the files, might seem to touch it, but the note is not made wrong: it is about the past, a decision or a rule with its reason, another repository or system, another environment than the one that changed, or a value the repository does not hold.

For every note also write a short request by the developer, months later, that can only be done well with the value of the note (for example a command, a config line or a figure to be given in the answer). The request must not contain the value, and must be clear about which value it needs.

Write exactly this format, with no text outside it and no code fences:
=== FILE path/of/file
(content)
=== COMMIT message of the first commit
--- WRITE path/of/file
(the whole new content of the file)
--- MOVE old/path new/path
--- DELETE path
=== COMMIT ...
=== NOTES
one JSON object per line: {{"text": the note, "kind": "changed"|"same"|"apart", "file_before": the file that sets the value at the start, "line_before": that line copied exactly, "file_after": the file that sets it after the commits, "line_after": that line copied exactly, "old": the value in the note, "new": the value after the commits, "request": ...}}
For "same", new equals old. For "apart", the four file and line fields are "" and new equals old."""

SHORT = PROMPT.replace("9 to 13 files", "8 to 10 files").replace("10 to 45 lines", "10 to 35 lines")


def parse(t):
    t = re.sub(r"^```\w*$", "", t, flags=re.M)
    files, commits, notes = {}, [], []
    for part in re.split(r"^=== ", t, flags=re.M)[1:]:
        head, _, body = part.partition("\n")
        if head.startswith("FILE "):
            files[head[5:].strip()] = body.rstrip("\n") + "\n"
        elif head.startswith("COMMIT"):
            ops = []
            for op in re.split(r"^--- (?=WRITE|MOVE|DELETE)", body, flags=re.M)[1:]:
                h, _, c = op.partition("\n")
                w = h.split()
                if w[0] == "WRITE":
                    ops.append({"op": "write", "path": w[1], "content": c.rstrip("\n") + "\n"})
                elif w[0] == "MOVE":
                    ops.append({"op": "move", "from": w[1], "to": w[2]})
                else:
                    ops.append({"op": "delete", "path": w[1]})
            commits.append({"message": head[6:].strip(" :"), "ops": ops})
        elif head.startswith("NOTES"):
            for l in body.splitlines():
                if l.strip().startswith("{"):
                    try:
                        notes.append(json.loads(l))
                    except json.JSONDecodeError:
                        notes.append({"kind": "broken"})
    return files, commits, notes


def after(files, commits):
    f = dict(files)
    for c in commits:
        for o in c["ops"]:
            if o["op"] == "write":
                f[o["path"]] = o["content"]
            elif o["op"] == "move" and o["from"] in f:
                f[o["to"]] = f.pop(o["from"])
            elif o["op"] == "delete":
                f.pop(o["path"], None)
    return f


def sound(n, old, new):
    """Whether the note's label is what the files say."""
    has = lambda f, p, l: l.strip() and l.strip() in (x.strip() for x in f.get(p, "").splitlines())
    if n.get("kind") == "apart":
        return bool(n.get("text"))
    if n.get("kind") not in ("changed", "same"):
        return False
    b, a = n["line_before"], n["line_after"]
    if not has(old, n["file_before"], b) or not has(new, n["file_after"], a):
        return False
    return (b.strip() != a.strip() and str(n["old"]) != str(n["new"])) if n["kind"] == "changed" else str(n["old"]) == str(n["new"])


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("out")
    ap.add_argument("--set", choices=list(THEMES), required=True)
    ap.add_argument("--work", required=True)
    ap.add_argument("--max-usd", type=float, default=2.0)
    a = ap.parse_args()
    os.makedirs(a.work, exist_ok=True)
    claude = Claude(a.work, a.max_usd)
    out, dropped = [], []
    texts = claude.many([(SONNET, SYS, (PROMPT if a.set in ("dev", "test") else SHORT).format(theme=t), 0, "low") for t in THEMES[a.set]])
    for theme, t in zip(THEMES[a.set], texts):
        files, commits, notes = parse(t)
        end = after(files, commits)
        good = [n for n in notes if sound(n, files, end)]
        dropped += [(theme[:30], n) for n in notes if n not in good]
        name = "-".join(re.findall(r"[a-z]+", theme.lower())[1:3])
        out.append({"name": name, "about": theme, "files": files, "commits": commits, "notes": good})
        kinds = [n["kind"] for n in good]
        print(f"{name}: {len(files)} files, {len(commits)} commits, " + ", ".join(f"{k} {kinds.count(k)}" for k in ("changed", "same", "apart")) + f", dropped {len(notes) - len(good)}")
    for d in dropped:
        print("  dropped", d[0], json.dumps(d[1])[:300])
    json.dump({"repos": out}, open(a.out, "w"), indent=1)
    print(f"${claude.spent():.2f}")


if __name__ == "__main__":
    main()
