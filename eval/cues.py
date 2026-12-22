#!/usr/bin/env python3
"""Write eval/cues.json: the cues an agent gives when it saves each memory of our datasets.

    python3 eval/cues.py --hippo target/release/hippo --work /tmp/cues --out eval/cues.json

One `claude -p` session per memory (Claude Haiku 5.5), with hippo's MCP server and no other tool or setting.
The model sees the memory's text and hippo's tool descriptions, never a question. Measure with
`HIPPO_BENCH_CUES=eval/cues.json hippo bench eval/dataset.json`. About $0.0006 a memory at list price.

    python3 eval/cues.py --playbooks --hippo ... --work ... --out eval/playbooks/cues.json

does the same for the playbooks of eval/playbooks (dev.json, heldout.json). Measure with
`HIPPO_BENCH_CUES=eval/playbooks/cues.json hippo playbook-eval eval/playbooks/heldout.json`.
"""
import argparse
import concurrent.futures as cf
import json
import os
import shutil
import subprocess
import sys
import uuid

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "agentic"))
from run import CONFIG_DIR, clean_env, slug  # noqa: E402

SETS = ["dataset", "dev_dataset", "fresh/dev", "heldout_dataset", "fresh/test"]


def cues(args, text):
    """(cues the model gave with its first `remember`, or None if it saved nothing; cost)."""
    sid = str(uuid.uuid4())
    d = os.path.realpath(os.path.join(args.work, sid[:8]))
    cwd, home = os.path.join(d, "proj"), os.path.join(d, "home")
    os.makedirs(cwd)
    json.dump({"autoMemoryEnabled": False}, open(os.path.join(d, "settings.json"), "w"))
    env = {"HOME": home, "HIPPO_HOME": home, "CLAUDE_CONFIG_DIR": os.path.join(home, ".claude"), "HIPPO_NO_MODEL": "1"}
    server = {"command": os.path.realpath(args.hippo), "args": ["serve"], "env": env}
    json.dump({"mcpServers": {"hippo": server}}, open(os.path.join(d, "mcp.json"), "w"))
    out = subprocess.run(
        ["claude", "-p", text + "\n\nKeep this playbook for future sessions, as it is." if args.playbooks
         else text.rstrip(".") + ". Keep that in mind for future sessions.", "--model", args.model,
         "--setting-sources", "project", "--settings", os.path.join(d, "settings.json"), "--strict-mcp-config",
         "--mcp-config", os.path.join(d, "mcp.json"), "--disable-slash-commands", "--tools", "",
         "--allowedTools", "mcp__hippo__remember", "mcp__hippo__recall", "--max-budget-usd", "0.25",
         "--output-format", "stream-json", "--verbose", "--session-id", sid],
        cwd=cwd, env=clean_env({}), stdin=subprocess.DEVNULL, capture_output=True, text=True, timeout=300).stdout
    # Delete the transcript this session left, and nothing else.
    shutil.rmtree(os.path.join(CONFIG_DIR, "projects", slug(cwd)), ignore_errors=True)
    given, cost = None, 0.0
    for line in out.splitlines():
        try:
            m = json.loads(line)
        except ValueError:
            continue
        if m.get("type") == "result":
            cost = m.get("total_cost_usd") or 0.0
        for it in (m.get("message") or {}).get("content") or [] if m.get("type") == "assistant" else []:
            if it.get("type") == "tool_use" and it["name"].endswith("remember") and given is None:
                given = it["input"].get("cues") or []
    return given, cost


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--hippo", required=True)
    ap.add_argument("--work", required=True, help="scratch directory")
    ap.add_argument("--out", required=True)
    ap.add_argument("--model", default="claude-haiku-5-5")
    ap.add_argument("--jobs", type=int, default=4)
    ap.add_argument("--playbooks", action="store_true", help="the playbooks of eval/playbooks instead of the memories")
    args = ap.parse_args()
    texts = sorted({m["text"] for s in SETS for m in json.load(open(os.path.join(HERE, s + ".json")))["memories"]})
    if args.playbooks:
        texts = sorted({b for s in ("dev", "heldout") for p in json.load(open(os.path.join(HERE, "playbooks", s + ".json")))["projects"]
                        for b in p["playbooks"]})
    with cf.ThreadPoolExecutor(args.jobs) as ex:
        got = list(ex.map(lambda t: cues(args, t), texts))
    json.dump({t: c for t, (c, _) in zip(texts, got) if c}, open(args.out, "w"), indent=1, ensure_ascii=False)
    print(f"{len(texts)} memories, {sum(c is not None for c, _ in got)} saved, "
          f"{sum(bool(c) for c, _ in got)} with cues, ${sum(x for _, x in got):.2f}")


if __name__ == "__main__":
    main()
