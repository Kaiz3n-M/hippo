"""Mem0 (mem0ai 2.2.1, the open library, set up as in eval/compare/stage1) as a reference: saves the sessions message pair by message pair and answers searches.
Run with Mem0's own Python:   reference_arm.py save|serve PROJECT     (serve: one JSON request a line on stdin, one reply a line)"""
import datetime as dt
import json
import os
import sys
import time

for k in ("MEM0_TELEMETRY", "ANONYMIZED_TELEMETRY"):
    os.environ[k] = "False"
os.environ["MEM0_DIR"] = os.path.join(os.environ["MEM0"], "home", ".mem0")
os.environ["HOME"] = os.path.join(os.environ["MEM0"], "home")
import mem0.configs.prompts as prompts  # noqa: E402
import mem0.memory.main as main  # noqa: E402

NOW = [dt.datetime(2026, 1, 1, tzinfo=dt.timezone.utc)]


class Clock(dt.datetime):
    @classmethod
    def now(cls, tz=None):
        return NOW[0]


prompts.datetime = main.datetime = Clock
what, proj = sys.argv[1:3]
where = os.path.join(os.environ["CAP2"], "stores", f"mem0-{proj}")
os.makedirs(where, exist_ok=True)
m = main.Memory.from_config({
    "llm": {"provider": "openai", "config": {"model": "haiku", "api_key": "none", "openai_base_url": "http://127.0.0.1:28190/mem0/haiku/v1"}},  # mem0_held_ok: an address
    "embedder": {"provider": "ollama", "config": {"model": "qwen3-embedding:0.6b", "embedding_dims": 1024, "ollama_base_url": "http://127.0.0.1:21435"}},
    "vector_store": {"provider": "qdrant", "config": {"collection_name": "memories", "embedding_model_dims": 1024, "path": os.path.join(where, "qdrant"), "on_disk": True}},
    "history_db_path": os.path.join(where, "history.db")})
m.llm.client = m.llm.client.with_options(timeout=86400, max_retries=2)
data = json.load(open(os.path.join(os.environ["CAP2"], "material", f"{proj}.json"), encoding="utf-8"))
if what == "save":
    log = os.path.join(where, "done.txt")
    done = set(open(log).read().split()) if os.path.exists(log) else set()
    for s in data["sessions"]:
        ex = []
        for e in s["entries"]:
            if e["who"] == "user" or not ex:
                ex.append([])
            if e["who"] != "tool":  # as in stage 1: the talk, no tool output
                ex[-1].append({"role": e["who"], "content": e["text"]})
        for i, msgs in enumerate(ex):
            key = f"{s['n']}.{i}"
            if key in done or not msgs:
                continue
            NOW[0] = dt.datetime.fromisoformat(s["date"] + "T09:00:00+00:00") + dt.timedelta(minutes=i)
            m.add(msgs, user_id="team")
            with open(log, "a") as f:
                f.write(key + "\n")
    rows = m.get_all(filters={"user_id": "team"}, top_k=5000)["results"]
    json.dump({"live": [{"id": i + 1, "text": r["memory"], "at": int(dt.datetime.fromisoformat(r["created_at"]).timestamp()), "source": "mem0"} for i, r in enumerate(sorted(rows, key=lambda r: r["created_at"]))], "gone": [], "refused": []},
              open(os.path.join(where, "proto.json"), "w"), ensure_ascii=False)
    print("mem0", proj, len(rows), "memories")
else:
    print(json.dumps("ready"), flush=True)
    for line in sys.stdin:
        q = json.loads(line)
        r = m.search(q["query"], filters={"user_id": "team"})["results"]
        print(json.dumps("\n".join(f"- {x['memory']} ({x['created_at'][:10]})".replace("\n", " ") for x in r) or "No memories found."), flush=True)
m.vector_store.client.close()
time.sleep(0)
