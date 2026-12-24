"""Real Claude Code sessions in scratch repositories, with hippo's hooks from a given binary. Used by live.py and
eval/subagents/run.py. Isolated from the user's settings, memory and plugins; transcripts are deleted at the end."""
import json, os, re, shutil, signal, subprocess, sys, threading, uuid
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "closest"))
from run import Claude, HAIKU, JUDGE, SONNET  # noqa: E402,F401

CONFIG = os.path.expanduser(os.environ.get("CLAUDE_CONFIG_DIR", "~/.claude-personal"))
EVENTS = [("SessionStart", "session-start"), ("UserPromptSubmit", "prompt"), ("Stop", "stop"), ("PreCompact", "pre-compact")]
NEW = {"note": ("SessionEnd", "session-end"), "rules": ("SubagentStart", "subagent-start")}
LOCK, SPENT = threading.Lock(), [0.0]


def sh(args, cwd, env=None):
    return subprocess.run(args, cwd=cwd, env=env, capture_output=True, text=True).stdout


class Place:
    """A repository, a hippo home and the sessions run there."""

    def __init__(self, work, name, files, models):
        self.dir = os.path.realpath(os.path.join(work, name))
        shutil.rmtree(self.dir, ignore_errors=True)
        self.repo, self.home, self.sids, self.n = self.dir + "/repo", self.dir + "/home", [], 0
        os.makedirs(self.home); os.symlink(os.path.realpath(models), self.home + "/models")
        for p, c in files.items():
            f = os.path.normpath(os.path.join(self.repo, p))
            assert f.startswith(self.repo + "/")
            os.makedirs(os.path.dirname(f), exist_ok=True)
            open(f, "w").write(c)
        self.git("init", "-q", "-b", "main"); self.commit("Initial commit")

    def git(self, *a):
        return sh(["git", "-c", "user.name=Dev", "-c", "user.email=dev@example.com", "-c", "commit.gpgsign=false", *a], self.repo)

    def commit(self, msg):
        self.git("add", "-A"); self.git("commit", "-qm", msg)

    def env(self):
        keep = {k: v for k, v in os.environ.items() if not re.match(r"CLAUDE_CODE_|CLAUDECODE$|CLAUDE_PID$|AI_AGENT$|CLAUDE_EFFORT$|HIPPO_", k)}
        return {**keep, "CLAUDE_CONFIG_DIR": CONFIG, "HIPPO_HOME": self.home, "HIPPO_NO_MANIFEST": "1"}

    def hippo(self, binary, *args):
        return sh([os.path.realpath(binary), *args], self.repo, self.env())

    def keep(self):
        for d in ("repo", "home"):
            sh(["rsync", "-a", "--delete", f"{self.dir}/{d}/", f"{self.dir}/{d}-kept/"], self.dir)

    def back(self):
        for d in ("repo", "home"):
            sh(["rsync", "-a", "--delete", f"{self.dir}/{d}-kept/", f"{self.dir}/{d}/"], self.dir)

    def session(self, binary, prompts, events=(), tools="Read,Edit,Write,Bash", cut_after=None, timeout=420):
        """The turns of one session. `cut_after`: the last one is killed at this tool call. Returns what happened."""
        sid, turns = str(uuid.uuid4()), []
        self.sids.append(sid)
        exe = os.path.realpath(binary)
        hooks = {ev: [{"hooks": [{"type": "command", "command": f"{exe} hook {arg}", "timeout": 15}]}] for ev, arg in [*EVENTS, *events]}
        conf = json.dumps({"autoMemoryEnabled": False, "hooks": hooks})
        mcp = json.dumps({"mcpServers": {"hippo": {"command": exe, "args": ["serve"], "env": {"HIPPO_HOME": self.home}}}})
        for i, prompt in enumerate(prompts):
            cmd = ["claude", "-p", prompt, "--model", HAIKU, "--setting-sources", "project", "--settings", conf, "--strict-mcp-config",
                   "--mcp-config", mcp, "--disable-slash-commands", "--tools", tools, "--allowedTools", *tools.split(","),
                   *[f"mcp__hippo__{t}" for t in ("remember", "recall", "list", "forget")], "--max-budget-usd", "0.4", "--output-format", "stream-json",
                   "--verbose", "--session-id" if i == 0 else "--resume", sid]
            p = subprocess.Popen(cmd, cwd=self.repo, env=self.env(), stdin=subprocess.DEVNULL, stdout=subprocess.PIPE, stderr=subprocess.DEVNULL,
                                 text=True, start_new_session=True)
            timer = threading.Timer(timeout, lambda p=p: os.killpg(p.pid, signal.SIGKILL)); timer.start()
            t = {"prompt": prompt, "calls": [], "reply": "", "usd": 0.0, "tokens": 0, "turns": 0}
            for line in p.stdout:
                try:
                    d = json.loads(line)
                except ValueError:
                    continue
                if d.get("type") == "assistant":
                    for c in d["message"].get("content") or []:
                        if c.get("type") == "tool_use":
                            t["calls"].append({"sub": bool(d.get("parent_tool_use_id")), "name": c["name"], "input": c["input"]})
                    if cut_after and i == len(prompts) - 1 and len(t["calls"]) >= cut_after:
                        os.killpg(p.pid, signal.SIGKILL)
                        break
                elif d.get("type") == "result":  # one for each time the agent stops; the cost is the sum so far
                    u = d.get("usage") or {}
                    t.update(reply=d.get("result") or t["reply"], usd=max(t["usd"], d.get("total_cost_usd") or 0), turns=t["turns"] + (d.get("num_turns") or 0))
                    t["tokens"] += sum(u.get(k, 0) for k in ("input_tokens", "cache_creation_input_tokens", "output_tokens"))
            p.wait(); timer.cancel()
            with LOCK:
                SPENT[0] += t["usd"]
            turns.append(t)
        return turns

    def transcript(self, k=-1):
        return os.path.join(CONFIG, "projects", re.sub(r"[^A-Za-z0-9]", "-", self.repo), self.sids[k] + ".jsonl")

    def clean(self):
        """Delete what Claude Code wrote for these sessions, and nothing else."""
        d = os.path.dirname(self.transcript()) if self.sids else ""
        if d and "scratchpad" in d:
            shutil.rmtree(d, ignore_errors=True)
        for s in self.sids:
            for sub in ("session-env", "file-history", "todos", "tasks"):
                shutil.rmtree(os.path.join(CONFIG, sub, s), ignore_errors=True)


def show_calls(calls, max_chars=6000):
    out = []
    for c in calls:
        i = c["input"]
        what = i.get("command") or i.get("file_path") or json.dumps(i)
        if c["name"] in ("Edit", "Write"):
            what += "\n" + str(i.get("new_string") or i.get("content") or "")[:700]
        out.append(f"{c['name']}: {what[:900]}")
    return "\n".join(out)[:max_chars]


def array(text):
    return json.loads(text[text.index("["): text.rindex("]") + 1], strict=False)
