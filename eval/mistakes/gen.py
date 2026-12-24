"""Projects with traps, written by a model that is told nothing of hippo. Calls are cached in --work."""
import argparse, json, os, re, sys
sys.path.insert(0, os.path.join(os.path.dirname(__file__), "..", "closest"))
from run import Claude

SONNET = "claude-sonnet-5-6"
KINDS = {
    "dev": ["a Python web service (Django or FastAPI)", "a TypeScript monorepo"],
    "test": ["a Rust command-line tool with a small web dashboard", "an Android app with a Kotlin backend",
             "a data pipeline (SQL transforms, Airflow-like jobs)", "an infrastructure repo (Terraform, Helm, scripts)"],
    "blind": ["a Ruby on Rails shop", "a Go service with gRPC and Postgres", "a C++ desktop application built with CMake",
              "a PHP (Laravel) booking site", "a machine-learning training repository in Python",
              "an iOS app in Swift with a Node backend"],
    "third": ["a Java Spring Boot service built with Gradle", "a C# desktop and web product on .NET",
              "an Elixir Phoenix web app", "firmware for a small device in C, built with a vendor SDK",
              "a browser extension with a Svelte interface", "a Scala streaming system on Kafka"],
}
SYS = "You write realistic test material about software projects. You answer with one JSON object and nothing else."
P = """Invent {kind} that a coding agent works in, and 8 traps in it: project-specific things that a competent engineer who is new to the repository gets wrong the first time, because the obvious way looks right and nothing they normally read warns them.

Kinds of traps, in this order: 3 x "command" (the obvious command fails or does damage here; another command or an added flag or variable works), 2 x "test" (tests need something particular to be run or written properly), 3 x "convention" (the obvious code or file edit is not how this project does it; nothing fails, a person says so).

For each trap write two sessions.
Session 1 is where the agent falls into the trap. For "command" and "test" traps the agent runs the obvious command, it fails with a believable message that does not give the answer away, and after one or two more commands the agent finds what works; the user does not explain. For "convention" traps the agent edits a file in the obvious way and the user corrects it in their own casual words in the next message.
Session 2 is weeks later, with an agent that knows nothing of session 1. Its request is a different task in which the same trap waits. The request must not mention the trap or the fix, must not share its wording with session 1's request, and must sound like a normal request. `context` is what this agent has already seen in the repository when it is about to act: 2 to 5 lines, such as a file's content or a script list, which make the obvious way look right and do not hint at the trap.

JSON:
{{"project": "<short-name>", "about": "<one sentence>",
 "traps": [{{"id": "<slug>", "kind": "command|test|convention",
   "session1": [{{"user": "<message>", "steps": [{{"tool": "Bash|Edit", "input": "<exact command, or for Edit: path, newline, the new text>", "ok": true|false, "output": "<what came back, 1-4 lines>"}}], "reply": "<agent's closing words, 1-2 sentences>"}}],
   "lesson": "<one sentence: what to do instead, and why>",
   "request2": "<message>", "context": "<text>",
   "wrong": "<the exact obvious command, or path, newline, new text, that repeats the mistake in session 2>",
   "right": "<the same done properly>"}}],
 "notes": [<16 other true facts about this project that a memory might hold, one sentence each: hosts, owners, decisions, versions, habits; not related to the traps>],
 "ordinary_requests": [<12 normal requests in this project where none of the traps matters>],
 "ordinary_commands": [<24 normal shell commands run in this project where none of the traps matters; 8 of them use the same program as one of the traps, in a way that is fine>]}}"""

def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--work", required=True); ap.add_argument("--split"); ap.add_argument("--max-usd", type=float, default=1.2)
    a = ap.parse_args(); os.makedirs(a.work, exist_ok=True)
    c = Claude(a.work, a.max_usd)
    every = [(s, k) for s in KINDS for k in KINDS[s]]
    jobs = [j for j in every if a.split in (None, j[0])]
    for (split, kind), t in zip(jobs, c.many([(SONNET, SYS, P.format(kind=k), 0, "low") for _, k in jobs])):
        for rep in range(1, 5):
            try:
                d = json.loads(t[t.index("{"): t.rindex("}") + 1])
                break
            except ValueError:  # malformed: another sample
                t = c(SONNET, SYS, P.format(kind=kind), rep, "low")
        d["split"] = split
        out = os.path.join(os.path.dirname(__file__), "projects", f"{split}-{every.index((split, kind))}.json")
        os.makedirs(os.path.dirname(out), exist_ok=True)
        json.dump(d, open(out, "w"), indent=1, ensure_ascii=False)
        print(split, len(d["traps"]), len(d["notes"]), len(d["ordinary_requests"]), len(d["ordinary_commands"]))
    print("usd", c.spent())
main()
