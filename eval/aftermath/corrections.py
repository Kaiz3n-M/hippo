#!/usr/bin/env python3
"""Find where an unmarked commit changed lines that an agent had just written.

    python3 -I corrections.py OUT.jsonl REPO.git [REPO.git ...]

Reads git history only and never runs anything from it. Each output line is one
correction: the repository, the commits, and the hunks that touch agent lines.
The definitions are in README.md. OUT holds other people's code: don't publish it.
"""

import collections
import difflib
import json
import os
import re
import subprocess
import sys

DAYS, BLOCK_GAP, MAX_FILES, MAX_LINES = 14, 2 * 3600, 10, 300
AGENT = re.compile(
    r"co-authored-by:[^\n]*(claude|anthropic|cursor|copilot|codex|openai|devin|gemini|jules|aider|opencode|windsurf|amp@|"
    r"factory|droid|warp|kiro|junie|augment)|generated (?:with|by)[^\n]*(claude|codex|cursor|copilot|gemini|opencode|devin)|"
    r"claude\.ai/code|claude-session:|assisted-by:[^\n]*(claude|gpt|codex|gemini)|^aider: ", re.I | re.M)
AGENT_NAME = re.compile(r"^(claude|copilot|codex|cursor|devin|jules|aider|openai|google-labs-jules|gemini|opencode)\b|\(aider\)|"
                        r"@anthropic\.com|cursoragent|copilot|devin-ai", re.I)
BOT = re.compile(r"\[bot\]|dependabot|renovate|github-actions|semantic-release|\bbot\b|noreply@github\.com \(actions\)", re.I)
CODE = re.compile(r"\.(tsx?|jsx?|mjs|cjs|vue|svelte|py|go|rs|rb|java|kt|swift|cs|c|cc|cpp|h|hpp|php|ex|exs|scala|dart|lua|sh|bash|"
                  r"zsh|sql|tf|ya?ml|toml|css|scss|html)$|(^|/)(Dockerfile|Makefile)$", re.I)
SKIP = re.compile(r"(^|/)(dist|build|vendor|node_modules|generated|__snapshots__|third_party|\.next|migrations/meta)/|\.min\.|lock\.ya?ml$|"
                  r"\.lock$|_pb2|\.pb\.|\.gen\.|\.snap$", re.I)
TOKEN = re.compile(r"[A-Za-z_]\w*|\d[\w.]*|\S")


def git(repo, *args, given=None, seconds=300):
    env = {"PATH": os.environ["PATH"], "GIT_CONFIG_GLOBAL": "/dev/null", "GIT_CONFIG_SYSTEM": "/dev/null", "LC_ALL": "C"}
    done = subprocess.run(["git", "-C", repo, *args], capture_output=True, env=env, timeout=seconds, input=given)
    return done.stdout.decode("utf-8", "replace")


def commits(repo):
    out, shallow = [], set()
    if os.path.exists(os.path.join(repo, "shallow")):
        shallow = set(open(os.path.join(repo, "shallow")).read().split())
    for raw in git(repo, "log", "--reverse", "--topo-order", "--format=%H%x1f%P%x1f%an <%ae>%x1f%cn%x1f%at%x1f%B%x1e").split("\x1e"):
        part = raw.strip("\n").split("\x1f")
        if len(part) < 6:
            continue
        sha, parents, author, _, when, body = part[:6]
        kind = "person"
        if AGENT.search(body) or AGENT_NAME.search(author):
            kind = "agent"
        elif BOT.search(author):
            kind = "bot"
        out.append(dict(sha=sha, parents=parents.split(), author=author, when=int(when), body=body, kind=kind, edge=sha in shallow))
    return out


def all_hunks(repo, shas):
    """{commit: [[file, old start, removed lines, added lines]]} against the first parent, in one call to git"""
    found, now, path, old = {}, None, None, None
    text = git(repo, "diff-tree", "--stdin", "-r", "-p", "-U0", "-M", "--no-color", "--no-ext-diff", "--no-textconv",
               "--", given="".join(s + "\n" for s in shas).encode(), seconds=900)
    for line in text.split("\n"):
        if re.fullmatch(r"[0-9a-f]{40}", line):
            now, path, old = found.setdefault(line, []), None, None
        elif line.startswith("diff --git "):
            path = old = None
        elif line.startswith("--- ") and path is None:
            old = line[6:] if line.startswith("--- a/") else None
        elif line.startswith("+++ ") and path is None:
            path = old or (line[6:] if line.startswith("+++ b/") else "")
        elif line.startswith("@@") and path:
            now.append([path, int(re.match(r"@@ -(\d+)", line).group(1)), [], []])
        elif now and path and line[:1] == "-":
            now[-1][2].append(line[1:])
        elif now and path and line[:1] == "+":
            now[-1][3].append(line[1:])
    return found


def blame(repo, parent, path, spans):
    """{line number: commit that wrote it} for the given (start, count) spans"""
    where = [x for start, count in spans for x in ("-L", f"{start},+{count}")]
    out = git(repo, "blame", "-w", "-M", "--line-porcelain", *where, parent, "--", path)
    return {int(n): sha for sha, n in re.findall(r"^([0-9a-f]{40}) \d+ (\d+)", out, re.M)}


def plain(lines):
    return re.sub(r"[\s,;]|[\"'`]", "", "".join(lines))


def swaps(removed, added):
    """Token replacements between two versions, e.g. ('foo', 'bar'); None when lines were only added or dropped."""
    a, b = TOKEN.findall("\n".join(removed)), TOKEN.findall("\n".join(added))
    if len(a) > 1500 or len(b) > 1500:
        return []
    ops = difflib.SequenceMatcher(None, a, b, autojunk=False).get_opcodes()
    return [(" ".join(a[i:j]), " ".join(b[k:m])) for op, i, j, k, m in ops if op != "equal"]


def ordinary(removed, added, everything_added, renames):
    """Why this hunk is not a correction, or None."""
    if plain(removed) == plain(added):
        return "format"
    lines = [x.strip() for x in removed if len(x.strip()) > 3]
    if not lines:
        return "format"
    if not added and all(re.match(r"\s*(import|from|use|using)\b", x) for x in lines):
        return "unused import"
    if sum(x in everything_added for x in lines) >= 0.8 * len(lines):
        return "move"
    change = swaps(removed, added)
    if change and all(re.fullmatch(r"[A-Za-z_]\w*", a) and renames.get((a, b), 0) >= 3 for a, b in change):
        return "rename"
    if change and all(re.fullmatch(r"[\d. \"']+", a) and re.fullmatch(r"[\d. \"'\-\w]+", b) and re.search(r"\d\D+\d", a) for a, b in change):
        return "version"
    return None


def study(repo):
    log = commits(repo)
    by_sha = {c["sha"]: c for c in log}
    stats, found = collections.Counter(), []
    last = {}
    touched = collections.defaultdict(list)  # file: when agent commits changed it
    names = git(repo, "log", "--name-only", "--format=%x1e%H").split("\x1e")
    for sha, *files in [x.strip().split("\n") for x in names]:
        if by_sha.get(sha, {}).get("kind") == "agent":
            for f in files:
                touched[f].append(by_sha[sha]["when"])
    moved = re.findall(r"^R\d+\t(.+)\t(.+)$", git(repo, "log", "--reverse", "-M", "--diff-filter=R", "--name-status", "--format="), re.M)
    for old, new in moved:
        touched[new] += touched.get(old, [])
    for c in sorted(log, key=lambda c: c["when"]):
        if len(c["parents"]) < 2 and not c["edge"]:
            stats[c["kind"] + " commits"] += 1
            if c["kind"] == "agent":
                stats["work blocks"] += c["when"] - last.get(c["author"], 0) > BLOCK_GAP
                last[c["author"]] = c["when"]
    people = [c for c in log if c["kind"] == "person" and len(c["parents"]) == 1 and not c["edge"]]
    diffs = all_hunks(repo, [c["sha"] for c in people])
    for c in people:
        recent = {f for f, when in touched.items() if any(0 <= c["when"] - w <= DAYS * 86400 for w in when)}
        changed = [h for h in diffs.get(c["sha"], []) if CODE.search(h[0]) and not SKIP.search(h[0])]
        if not any(h[2] for h in changed):
            continue
        size = sum(len(h[2]) + len(h[3]) for h in changed)
        touching, added, spans = [], {x.strip() for h in changed for x in h[3]}, collections.defaultdict(list)
        for path, start, removed, _ in changed:
            if removed and path in recent:
                spans[path].append((start, len(removed)))
        wrote = {path: blame(repo, c["parents"][0], path, s[:200]) for path, s in list(spans.items())[:60]}
        for path, start, removed, new in changed:
            if not removed or path not in wrote:
                continue
            origin = [by_sha.get(wrote[path].get(start + i)) for i in range(len(removed))]
            mine = [o for o in origin if o and o["kind"] == "agent" and not o["edge"] and 0 <= c["when"] - o["when"] <= DAYS * 86400]
            if len(mine) * 2 >= len(removed):
                touching.append(dict(path=path, at=start, removed=removed, added=new, by=mine[0]["sha"], after=c["when"] - mine[0]["when"]))
        if not touching:
            continue
        stats["unmarked commits that change recent agent lines"] += 1
        if re.match(r"\s*revert\b", c["body"], re.I):
            stats["left out: revert"] += 1
            continue
        if len({h[0] for h in changed}) > MAX_FILES or size > MAX_LINES:
            stats["left out: large"] += 1
            continue
        renames = collections.Counter(x for h in changed if h[2] and h[3] for x in swaps(h[2], h[3]))
        kept = []
        for h in touching:
            why = ordinary(h["removed"], h["added"], added, renames)
            stats["hunks: " + (why or "kept")] += 1
            if not why:
                kept.append(h)
        if not kept:
            stats["left out: only format, move, rename or version"] += 1
            continue
        stats["corrections"] += 1
        found.append(dict(repo=os.path.basename(repo), sha=c["sha"], when=c["when"], size=size, body=c["body"][:1500], hunks=kept,
                          same_author=any(by_sha[h["by"]]["author"] == c["author"] for h in kept)))
    return stats, found


def main():
    out, repos = sys.argv[1], sys.argv[2:]
    with open(out, "w") as sink, open(out + ".stats", "w") as totals:
        for repo in repos:
            try:
                stats, found = study(repo)
            except (subprocess.TimeoutExpired, OSError) as e:
                print("skipped", type(e).__name__, file=sys.stderr)
                continue
            totals.write(json.dumps(dict(repo=os.path.basename(repo), **stats)) + "\n")
            for f in found:
                sink.write(json.dumps(f) + "\n")


if __name__ == "__main__":
    main()
