#!/usr/bin/env python3
"""How much would a "where and verify" trail have to save, in real work?

Reads coding-agent sessions that developers published themselves (dataclaw
exports, see README.md) and asks two questions of every later session in a
project:

  verify  Did a command fail that had failed, and then worked, in an earlier
          session? How many tool calls until it worked again?
  where   Was the first file it edited one an earlier session had edited? How
          many searches came before it was opened?

    python3 -I sessions.py a.jsonl b.jsonl
    python3 -I sessions.py --sample 50 a.jsonl   # print repeats, to read them

Nothing is sent anywhere. --sample prints commands from the files you give it.
"""

import argparse
import collections
import datetime
import json
import math
import random
import re
import statistics

KEEP_SESSIONS, KEEP_DAYS, NEAR = 50, 30, 15
SHELL = {"bash", "exec_command", "shell_command", "run_shell_command", "shell"}
EDIT = {"edit", "write", "replace", "write_file", "apply_patch", "multiedit"}
LOOK = {"read", "read_file", "grep", "glob", "search_file_content", "list_directory", "list"}
LOOKS = re.compile(
    r"^\s*(?:cd\s+\S+\s*(?:&&|;)\s*)?(?:ls|cat|head|tail|grep|rg|find|tree|wc|sed -n|pwd|which|file|stat|nl|"
    r"echo|type|git (?:status|log|show|diff|branch|ls-files|grep|blame)|Get-ChildItem|Get-Content|Select-String)\b"
)
# Agents pipe output into `tail`, so the status is often lost. These give a failure away.
LOUD = re.compile(r"command not found|No module named|unrecognized arguments|is not recognized|can.t open file|Traceback")
MARK = re.compile(r"\b(?:exit|rc|code|status)\w*\s*[=:]+\s*[1-9]", re.I)
WRAPPERS = {"sudo", "time", "timeout", "env", "nohup", "uv", "run", "poetry"}
NOT_PROGRAMS = set(
    "cd source export set for if while do done then else fi test true echo printf sleep kill pkill ps rm mkdir cp mv "
    "curl ssh sshpass awk sed sort xargs tee cut jq git".split()
)


def as_dict(value):
    if isinstance(value, dict) and str(value.get("text", "")).startswith('{"'):
        value = value["text"]
    if isinstance(value, str) and value.lstrip().startswith("{"):
        try:
            return json.loads(value)
        except ValueError:
            pass
    return value


def program(part):
    """`FOO=1 timeout 60 python3 -m pytest -q x` -> `python -m pytest`; None for shell syntax and small tools."""
    words = [w for w in part.split() if not re.match(r"^[A-Z_]+=", w)]
    while words and (words[0] in WRAPPERS or words[0].isdigit()):
        words = words[1:]
    if not words:
        return None
    name = words[0].split("/")[-1]
    if name in NOT_PROGRAMS or not re.fullmatch(r"[A-Za-z][\w.+-]*", name):
        return None
    plain = [w for w in words[1:] if not w.startswith("-")]
    if name.startswith("python"):
        if "-m" in words[:-1]:
            return "python -m " + words[words.index("-m") + 1]
        return None if "-c" in words or "-" in words or not plain else "python " + plain[0].split("/")[-1]
    return f"{name} {plain[0].split('/')[-1]}" if plain else name


def programs(command):
    command = re.sub(r"<<-?\s*['\"]?(\w+)['\"]?.*?\n\1", "", command, flags=re.S)
    parts = [p for p in re.split(r"&&|\|\||;|\n|\|", command) if p.strip() and not LOOKS.match(p)]
    return {p for p in map(program, parts) if p}


def steps_of(session):
    """The first thing the user asked, and every tool call as a small record."""
    prompt, steps = "", []
    for message in session["messages"]:
        content = message.get("content") or ""
        if message["role"] == "user" and not prompt and isinstance(content, str) and len(content) > 8:
            if not re.match(r"\s*(?:<[a-zA-Z_-]+>|# AGENTS.md|Caveat)", content):
                prompt = content[:6000]
        for use in message.get("tool_uses") or []:
            tool, given, out = (use.get("tool") or "").lower(), as_dict(use.get("input")), as_dict(use.get("output"))
            given = given if isinstance(given, dict) else {"file_path": str(given), "command": str(given)}
            text = str(out.get("output") or out.get("text") or "") if isinstance(out, dict) else str(out or "")
            path = str(given.get("filePath") or given.get("file_path") or given.get("path") or "")
            step = {"kind": "other", "cmd": "", "programs": set(), "failed": False, "paths": {path} - {""}, "edits": []}
            if tool in SHELL:
                cmd = str(given.get("command") or given.get("cmd") or "")
                code = re.match(r"-?\d+", str(out.get("exit_code"))) if isinstance(out, dict) else None
                code = code or re.search(r"(?:exited with code|Exit code:?)\s*(\d+)", text[:300])
                code = int(re.search(r"-?\d+", code.group(0)).group(0)) if code else 0
                failed = code != 0 or use.get("status") == "error" or bool(MARK.search(text[-4000:]))
                looks = bool(LOOKS.match(cmd))
                step.update(
                    kind="look" if looks else "run",
                    cmd=cmd,
                    out=text[-1500:],
                    programs=programs(cmd),
                    failed=failed or (not looks and bool(LOUD.search(text[-3000:]))),
                    paths=set(re.findall(r"[\w~./\\-]+\.[a-z]{1,5}\b", cmd)),
                )
            elif tool in EDIT:
                patch = str(given.get("patch") or given.get("patchText") or "")
                updated = re.findall(r"\*\*\* Update File: (.+)", patch) or ([path] if path and "write" not in tool else [])
                step.update(kind="edit", edits=updated, paths=set(updated))
            elif tool in LOOK:
                step["kind"] = "look"
            steps.append(step)
    return prompt, steps


def passes_after(steps, at, name):
    near = range(at + 1, min(len(steps), at + 1 + NEAR))
    return next((i for i in near if name in steps[i]["programs"] and not steps[i]["failed"]), None)


def solved_in(steps):
    found = {}
    for at, step in enumerate(steps):
        for name in step["programs"] if step["failed"] else ():
            good = passes_after(steps, at, name)
            if good is not None:
                found[name] = (step, steps[good])
    return found


def repeats(solved, steps):
    """(program, tool calls until it worked, earlier pair, now, now working)"""
    out, done = [], -1
    for at, step in enumerate(steps):
        names = sorted(step["programs"] & set(solved)) if step["failed"] and at > done else []
        if names:
            good = passes_after(steps, at, names[0])
            done = good if good is not None else at + 1
            out.append((names[0], done - at, solved[names[0]], step, steps[good] if good is not None else None))
    return out


def same_file(a, b):
    short = lambda p: "/".join(re.split(r"[/\\]", p)[-2:])
    return bool(a and b) and (short(a) == short(b) or a.endswith(b) or b.endswith(a))


def words(text):
    return {w.lower() for w in re.findall(r"[A-Za-z_]\w{3,}|[\u4e00-\u9fff]{2}", text)}


def six_files(sessions):
    return list(dict.fromkeys(f for _, _, steps in sessions for s in steps for f in s["edits"]))[:6]


def where(before, prompt, steps, count, searches):
    first = next(((i, s["edits"][0]) for i, s in enumerate(steps) if s["edits"]), None)
    if first is None:
        return
    count["edits an existing file"] += 1
    at, target = first
    opened = next((i for i, s in enumerate(steps) if any(same_file(p, target) for p in s["paths"])), at)
    looked = sum(s["kind"] == "look" for s in steps[:opened])
    stem = re.split(r"[/\\]", target)[-1].split(".")[0].lower()
    named = len(stem) > 3 and stem in prompt.lower()
    asked, bags = words(prompt), [words(p) for _, p, _ in before]
    seen_in = collections.Counter(w for bag in bags for w in bag)
    score = [sum(math.log(1 + len(before) / seen_in[w]) for w in asked & b) / math.sqrt(1 + len(b)) for b in bags]
    best = [i for i in sorted(range(len(before)), key=lambda i: (-score[i], -i)) if score[i] > 0][:3]
    trail = six_files([before[i] for i in best])
    hit = lambda files: any(same_file(target, f) for f in files)
    count["the prompt names that file"] += named
    count["a trail chosen by the prompt would be shown"] += bool(trail)
    count["... and names that file"] += hit(trail)
    count["the last three sessions name it"] += hit(six_files(before[-3:][::-1]))
    count["three random sessions name it"] += hit(six_files(random.sample(before, min(3, len(before)))))
    if hit(trail) and not named:
        count["the trail names it and the prompt does not"] += 1
        searches.append(looked)


def without_copies(sessions):
    """A resumed session is exported with the history it started from. Count that work once, where it was done."""
    known, kept = set(), []
    for start, prompt, steps in sessions:
        marks = [(s["cmd"], s["out"]) for s in steps if len(s["cmd"]) > 20]
        if not marks or sum(m in known for m in marks) <= len(marks) / 5:
            kept.append((start, prompt, steps))
        known.update(marks)
    return kept


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("files", nargs="+")
    ap.add_argument("--sample", type=int, default=0)
    args = ap.parse_args()
    random.seed(1)
    count, searches, found, projects = collections.Counter(), [], [], 0
    for path in args.files:
        by_project = collections.defaultdict(list)
        for line in open(path, encoding="utf-8"):
            session = json.loads(line)
            prompt, steps = steps_of(session)
            project = re.sub(r"^\w+:", "", str(session.get("project")))
            if session.get("start_time") and prompt and len(steps) > 2 and project.lower() not in ("unknown", "none", ""):
                start = datetime.datetime.fromisoformat(session["start_time"].replace("Z", "+00:00")).replace(tzinfo=None)
                by_project[project].append((start, prompt, steps))
        projects += len(by_project)
        for sessions in by_project.values():
            whole = sorted(sessions, key=lambda s: s[0])
            sessions = without_copies(whole)
            count["sessions left out as copies"] += len(whole) - len(sessions)
            solved = [solved_in(steps) for _, _, steps in sessions]
            for i, (start, prompt, steps) in enumerate(sessions):
                kept = [j for j in range(max(0, i - KEEP_SESSIONS), i) if (start - sessions[j][0]).days <= KEEP_DAYS]
                if not kept:
                    continue
                count["later sessions"] += 1
                count["tool calls"] += len(steps)
                known = {}
                for j in kept:
                    known.update(solved[j])
                again = repeats(known, steps)
                count["repeat a failure of a command that had worked"] += bool(again)
                count["tool calls until it worked"] += sum(r[1] for r in again)
                found += again
                where([sessions[j] for j in kept], prompt, steps, count, searches)
    print(f"{projects} projects")
    for name, n in count.items():
        print(f"{name:48}{n:8}")
    calls = count["tool calls"]
    print(f"share of calls spent on repeats (before reading them): {count['tool calls until it worked'] / calls:.2%}")
    if searches:
        spare = sum(max(0, s - 1) for s in searches)
        print(f"searches before a file only the trail names: median {statistics.median(searches)}, {spare / calls:.2%} of calls")
    for name, lost, (bad, good), now, fixed in random.sample(found, min(args.sample, len(found))):
        flat = lambda s, field, n: re.sub(r"\s+", " ", s[field])[-n:] if s else "-"
        print(f"\n{name} ({lost} calls)\n  then {flat(bad, 'cmd', 160)}\n       {flat(bad, 'out', 130)}\n    ok {flat(good, 'cmd', 160)}")
        print(f"  now  {flat(now, 'cmd', 160)}\n       {flat(now, 'out', 130)}\n    ok {flat(fixed, 'cmd', 160)}")


if __name__ == "__main__":
    main()
