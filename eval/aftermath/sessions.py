#!/usr/bin/env python3
"""Changes that no commit shows: what happened to the agent's lines between its last edit and its next look at the file.

    python3 -I sessions.py OUT.jsonl EXPORT.jsonl [EXPORT.jsonl ...]

Reads coding sessions that developers published themselves (dataclaw exports).
For every file whose whole text is known (read in full, or written, then
edited by the agent) it compares that text with the next full read. A hunk
counts when it changes a line the agent had written and no command in between,
in any session of the project, names the file or could have rewritten it.
OUT holds other people's code: don't publish it.
"""

import collections
import difflib
import json
import re
import sys

READ, EDIT, WRITE = {"read", "read_file"}, {"edit", "replace"}, {"write", "write_file"}
SHELL = {"bash", "exec_command", "shell_command", "run_shell_command", "shell"}
REWRITES = re.compile(r"\b(git (checkout|restore|reset|stash|pull|merge|rebase|apply|switch|clean|revert|cherry-pick)|prettier|black|ruff|"
                      r"clang-format|gofmt|cargo fmt|eslint|isort|pre-commit|lint|format|npm run|make)\b")
LINE = re.compile(r"^\s*(\d+)(?:→|\t|: ?|\| ?)(.*)$")


def text_of(output):
    if isinstance(output, dict):
        return str(output.get("text") or output.get("output") or "")
    return str(output or "")


def whole_file(tool, given, output):
    """The file's lines when this read shows all of it, else None."""
    if given.get("offset") or given.get("limit") or given.get("start_line"):
        return None
    text = text_of(output)
    if re.search(r"truncated|Use offset=|use offset", text) or not text:
        return None
    if tool == "read_file":
        return text.split("\n")
    text = re.split(r"\n+<system-reminder>|\n+\(End of file|\n</content>", text.split("<content>\n")[-1].split("<content>")[-1])[0]
    lines = [LINE.match(x) for x in text.split("\n")]
    if not lines or any(m is None for m in lines) or int(lines[0].group(1)) != 1:
        return None
    return [m.group(2) for m in lines]


def main():
    out, exports = sys.argv[1], sys.argv[2:]
    count, found = collections.Counter(), []
    for export in exports:
        projects = collections.defaultdict(list)
        for line in open(export, encoding="utf-8"):
            s = json.loads(line)
            if s.get("start_time"):
                for m in s["messages"]:
                    for n, use in enumerate(m.get("tool_uses") or []):
                        projects[re.sub(r"^\w+:", "", str(s.get("project")))].append(
                            ((m.get("timestamp") or s["start_time"]), n, s["session_id"], use))
        for project, uses in projects.items():
            uses.sort(key=lambda u: u[:2])
            known, mine, risky, seen_edit = {}, collections.defaultdict(set), {}, set()
            edited_in = set()
            for when, _, sid, use in uses:
                tool, given = (use.get("tool") or "").lower(), use.get("input")
                if not isinstance(given, dict) or use.get("status") in ("error", "cancelled"):
                    continue
                path = str(given.get("filePath") or given.get("file_path") or "")
                if tool in SHELL:
                    cmd = str(given.get("command") or given.get("cmd") or "")
                    for p in known:
                        if re.split(r"[/\\]", p)[-1] in cmd or REWRITES.search(cmd):
                            risky[p] = True
                elif tool == "apply_patch":
                    for p in re.findall(r"\*\*\* \w+ File: (.+)", str(given.get("patch") or given.get("patchText") or "")):
                        for k in [k for k in known if k.endswith(p) or p.endswith(k)]:
                            known.pop(k)
                elif tool in WRITE and path:
                    known[path], risky[path] = str(given.get("content") or "").split("\n"), False
                    mine[path] = {x.strip() for x in known[path] if len(x.strip()) > 3}
                    edited_in.add((sid, path))
                elif tool in EDIT and path in known:
                    a = str(given.get("old_string") or given.get("oldString") or "")
                    b = str(given.get("new_string") or given.get("newString") or "")
                    now = "\n".join(known[path])
                    if not a or a not in now:
                        known.pop(path)
                        continue
                    every = str(given.get("replace_all") or given.get("replaceAll")).lower() == "true"
                    known[path] = now.replace(a, b, -1 if every else 1).split("\n")
                    mine[path] |= {x.strip() for x in b.split("\n") if len(x.strip()) > 3} - {x.strip() for x in a.split("\n")}
                    edited_in.add((sid, path))
                elif tool in READ and path:
                    lines = whole_file(tool, given, use.get("output"))
                    if lines is None:
                        continue
                    if path in known and mine[path]:
                        count["agent files read again in full"] += 1
                        before = known[path]
                        if risky.get(path):
                            count["... a command may have changed it"] += 1
                        elif [x.rstrip() for x in before if x.strip()] != [x.rstrip() for x in lines if x.strip()]:
                            ops = difflib.SequenceMatcher(None, before, lines, autojunk=False).get_opcodes()
                            hits = [(before[i:j], lines[k:m]) for op, i, j, k, m in ops
                                    if op != "equal" and any(x.strip() in mine[path] for x in before[i:j])
                                    and re.sub(r"\s", "", "".join(before[i:j])) != re.sub(r"\s", "", "".join(lines[k:m]))]
                            if hits:
                                count["... the agent's lines had changed"] += 1
                                found.append(dict(project=project, path=path, hunks=hits[:20], n=len(hits), when=when))
                    if path in known and lines != known[path]:
                        mine[path] &= {x.strip() for x in lines}
                    known[path], risky[path] = lines, False
            count["sessions that edited a file whose text is known"] += len({s for s, _ in edited_in})
    for k, v in count.items():
        print(f"{k:52}{v}")
    with open(out, "w") as sink:
        sink.writelines(json.dumps(f) + "\n" for f in found)


if __name__ == "__main__":
    main()
