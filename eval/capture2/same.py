"""With capture off, does this build do byte for byte what the build before does?   same.py BASE_BINARY
Both go through the same sessions with the same clock (the hooks of every event, the tools over MCP, the commands, the files of `hippo setup`): each output and the whole database are compared."""
import json
import os
import re
import shutil
import subprocess
import sys

import tools
from gen import read
from llm import path
from tools import Hippo, lines

tools.BIN["base"] = sys.argv[1]
OUT = {}
for which in ("base", "new"):
    w = path("same", which)
    shutil.rmtree(w, ignore_errors=True)
    os.makedirs(w)
    rows, h = [], Hippo(w, "shop", which)
    rows.append(json.dumps([h.init, h.tools], sort_keys=True))
    for p in ("marrowby", "tansley"):
        for s in read(path("material", f"{p}.json"))["sessions"]:
            sid, file = f"{p}-{s['n']}", os.path.join(w, f"{p}-{s['n']}.jsonl")
            h.at(s["date"])
            rows.append(h.hook("session-start", sid, file, source="startup"))
            for i, x in lines(s, sid, h.cwd, h.t):
                h.at(s["date"], i)
                if x["type"] == "user" and isinstance(x["message"]["content"], str):
                    rows.append(h.hook("stop", sid, file))
                    rows.append(h.hook("prompt", sid, file, prompt=x["message"]["content"]))
                    if i % 3 == 0:
                        rows.append(h.call("remember", text=x["message"]["content"][:300]))
                        rows.append(h.call("recall", query=x["message"]["content"][:80]))
                with open(file, "a", encoding="utf-8") as f:
                    f.write(json.dumps(x, ensure_ascii=False, separators=(",", ":")) + "\n")
            rows.append(h.hook("pre-tool", sid, file, tool_name="Bash", tool_input={"command": "cargo test"}))
            answers = {"answers": {"Which linter should the project use?": "Biome"}}
            rows.append(h.hook("post-tool", sid, file, hook_event_name="PostToolUse", tool_name="AskUserQuestion", tool_input=answers, tool_response=answers))
            look = {"tool": "Bash", "input": {"command": "make deploy"}, "session": sid}
            rows.append(json.dumps(h.rpc("tools/call", {"name": "look", "arguments": {"event": "PostToolUseFailure", "error": "port 5432 is not open", **look}})["content"]))
            rows.append(h.hook("pre-compact", sid, file))
            rows.append(h.hook("stop", sid, file))
            rows.append(h.hook("session-start", sid, file, source="compact"))
    for c in (["list"], ["tidy"], ["last"], ["stats"], ["doctor"], ["scan"], ["setup", "claude-code", "--dry-run"]):
        r = h.run(*c, check=False)
        rows.append(" ".join(c) + f" {r.returncode}\n{r.stdout}\n{r.stderr}")
    for agent in ("claude-code", "codex", "cursor", "gemini"):  # the files as setup really writes them, and what --remove leaves
        for more in ([], ["--remove"]):
            r = h.run("setup", agent, *more, check=False)
            files = [os.path.join(d, x) for d, _, fs in os.walk(h.home) for x in fs if x.endswith((".json", ".toml", ".md")) and ".hippo/" not in d + "/" and os.path.basename(d) in (".claude", ".codex", ".cursor", ".gemini")]
            rows.append(f"{agent} {more} {r.returncode}\n{r.stdout}\n" + "\n".join(f + "\n" + open(f, encoding="utf-8").read() for f in sorted(files) if not f.endswith(".claude.json")))
    h.close()
    db = os.path.join(h.home, ".hippo", "memory.db")
    rows.append(subprocess.run(["sqlite3", db, ".dump"], capture_output=True).stdout.decode(errors="replace"))
    OUT[which] = [re.sub(r"\d+(\.\d+)? ?ms", "N ms", r.replace(w, "W").replace(os.path.dirname(os.path.realpath(h.bin)), "B").replace(os.path.dirname(h.bin), "B")) for r in rows]
a, b = OUT["base"], OUT["new"]
diff = [i for i, (x, y) in enumerate(zip(a, b)) if x != y]
print(len(a), "outputs,", sum(map(len, a)), "characters;", len(diff), "differ" + (f", first: {diff[:5]}" if diff else ""))
for i in diff[:4]:
    import difflib
    print("\n".join(list(difflib.unified_diff(a[i].splitlines(), b[i].splitlines(), lineterm="", n=0))[:12])[:1500])
sys.exit(bool(diff) or len(a) != len(b))
