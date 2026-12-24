"""hippo-memory (kitfunso/hippo-memory, npm `hippo-memory`), which also installs
a command called `hippo`; not to be confused with this repository's hippo.

One store per namespace: a folder with its own HOME, HIPPO_HOME and `.hippo/`
made by `hippo init --no-hooks --no-schedule --no-learn` (no agent is
configured, no crontab line, nothing imported). Memories are saved one by one
with the MCP tool `hippo_remember`, then `hippo embed` fills in the vectors and
the store is checked to be embedded n/n. Auto-sleep is off, as in the project's
own retrieval runs (they use the CLI, which starts none): sleep merges memories,
so a dataset id could no longer be matched.

A question goes to `hippo recall --json --limit k` (via=cli), the command its
published retrieval figures use, or to the MCP tool `hippo_recall` (via=mcp),
which prints no ids or scores: its texts are matched back to the memories. Both
get a budget high enough not to cut the list, unless budget=N says otherwise.
via=hook asks what its prompt hook adds to a prompt unasked: at most 5 memories
that share words with it, with no vectors.
Searches run with HIPPO_READ_ONLY=1, its own setting for benchmarks, because a
recall strengthens what it returns and would change the next question's ranking.

Options: bin=<path to its bin/hippo.js>  dir=<directory for the stores>
         via=cli|mcp|hook  score=score|cosine (cli; cosine: the best cosine among the
         hits, given to every hit)  embed=1|0 (0: no embedder, keywords only)
         budget=N  reuse=1 (the stores are already there: only search)
         ca=<PEM file> (extra certificates for the one model download)
"""

import json
import os
import re
import subprocess

from .base import Adapter, McpStdio

BLOCK = re.compile(r"^\[[^\]\n]+\](?: tags: [^\n]*)? \(strength=[\d.]+\)\n", re.M)
HOOK = ["context", "--pinned-only", "--include-recent", "5", "--format", "additional-context"]
SAVED = re.compile(r"(?:Remembered|Quarantined) \[([^\]]+)\]")


class HippoMemory(Adapter):
    def __init__(self, opts):
        self.js, self.dir = os.path.abspath(opts["bin"]), os.path.abspath(opts["dir"])
        self.via, self.score = opts.get("via", "cli"), opts.get("score", "score")
        self.embed, self.reuse = opts.get("embed", "1") == "1", opts.get("reuse") == "1"
        self.budget, self.ca = opts.get("budget", "1000000"), opts.get("ca")
        self.mcp, self.child = None, None

    def version(self):
        return json.load(open(os.path.join(os.path.dirname(self.js), "..", "package.json")))["version"]

    def pids(self):
        return [p.pid for p in (self.mcp and self.mcp.p, self.child) if p]

    def data_dir(self):
        return self.dir

    def env(self, root, **extra):
        env = {"PATH": os.environ["PATH"], "HOME": os.path.join(root, "home"),
               "HIPPO_HOME": os.path.join(root, "global"), "CLAUDE_CONFIG_DIR": os.path.join(root, "home", ".claude"),
               "TMPDIR": os.environ.get("TMPDIR", "/tmp"), "HIPPO_SKIP_AUTO_INTEGRATIONS": "1",
               "HIPPO_SKIP_SCHEDULE": "1", "HIPPO_SKIP_EMBEDDER_INSTALL": "1", **extra}
        if self.ca:
            env["NODE_EXTRA_CA_CERTS"] = self.ca
        return env

    def cli(self, root, *args, stdin=None, **extra):
        self.child = subprocess.Popen(["node", self.js, *args], cwd=os.path.join(root, "work"),
                                      env=self.env(root, **extra), stdin=subprocess.PIPE,
                                      stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True)
        out, err = self.child.communicate(stdin, timeout=3600)
        code, self.child = self.child.returncode, None
        if code:
            raise RuntimeError(f"hippo {args[0]}: exit {code}: {err[:400]}")
        return out

    def serve(self, root, **extra):
        self.mcp = McpStdio(["node", self.js, "mcp"], env=self.env(root, **extra), cwd=os.path.join(root, "work"))

    def stop(self):
        if self.mcp:
            self.mcp.close()
            self.mcp = None

    def open(self, name):
        root = os.path.join(self.dir, re.sub(r"[^\w.-]", "_", name))
        if not self.reuse:
            for d in ("work", "home", "global"):
                os.makedirs(os.path.join(root, d))
            self.cli(root, "init", "--no-hooks", "--no-schedule", "--no-learn")
            config = {"autoSleep": {"enabled": False}}
            if not self.embed:
                config["embeddings"] = {"enabled": False}
            with open(os.path.join(root, "work", ".hippo", "config.json"), "w") as f:
                json.dump(config, f)
        return {"root": root, "ids": {}, "texts": {}}

    def add(self, store, memories):
        root, side = store["root"], os.path.join(store["root"], "ids.json")
        if self.reuse:
            store["ids"] = json.load(open(side))
        else:
            self.serve(root)
            # it refuses texts under 3 characters ("hi", "OK")
            memories = [m for m in memories if len(m["text"].strip()) >= 3]
            for m in memories:
                said = self.mcp.call("hippo_remember", {"text": m["text"]})["content"][0]["text"]
                found = SAVED.search(said)
                if not found:
                    raise RuntimeError(f"not saved: {said[:200]}")
                store["ids"][found[1]] = m["id"]
            self.stop()
            if self.embed:
                self.cli(root, "embed")
                done = re.search(r"(\d+)/(\d+) memories embedded", self.cli(root, "embed", "--status"))
                if not done or done[1] != done[2] or int(done[2]) != len(memories):
                    raise RuntimeError(f"vectors missing: {done and done[0]} of {len(memories)}")
            json.dump(store["ids"], open(side, "w"))
        for m in memories:
            store["texts"].setdefault(" ".join(m["text"].split()), m["id"])
        if self.via == "mcp":
            self.serve(root, HIPPO_READ_ONLY="1")

    def hook(self, store, query, k):
        said = self.cli(store["root"], *HOOK, HIPPO_READ_ONLY="1", stdin=json.dumps(
            {"prompt": query, "cwd": os.path.join(store["root"], "work"), "hook_event_name": "UserPromptSubmit"}))
        shown = said.strip() and json.loads(said)["hookSpecificOutput"]["additionalContext"]
        lines = [" ".join(x.split()) for x in re.split(r"^- ", shown or "", flags=re.M)[1:]]
        hits = [next((i for t, i in store["texts"].items() if t in x), None) for x in lines]
        if None in hits:
            print(f"  {hits.count(None)} result(s) not matched to a memory", flush=True)
        return [(h, None) for h in hits if h][:k]

    def search(self, store, query, k):
        if self.via == "hook":
            return self.hook(store, query, k)
        if self.via == "mcp":
            text = self.mcp.call("hippo_recall", {"query": query, "budget": min(int(self.budget), 100000)})
            text = text["content"][0]["text"]
            starts = [(b.start(), b.end()) for b in BLOCK.finditer(text)]
            ends = [s for s, _ in starts[1:]] + [len(text)]
            hits = [store["texts"].get(" ".join(text[s:e].split())) for (_, s), e in zip(starts, ends)]
            if None in hits:
                print(f"  {hits.count(None)} result(s) not matched to a memory", flush=True)
            return [(h, None) for h in hits if h][:k]
        out = json.loads(self.cli(store["root"], "recall", query, "--json", "--why", "--limit", str(k),
                                  "--budget", self.budget, HIPPO_READ_ONLY="1"))["results"]
        if self.score == "cosine":
            best = max((r.get("cosine") or 0.0 for r in out), default=0.0)
            return [(store["ids"][r["id"]], best) for r in out]
        return [(store["ids"][r["id"]], r["score"]) for r in out]

    def close(self, store):
        self.stop()


def make(opts):
    return HippoMemory(opts)
