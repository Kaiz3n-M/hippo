"""What asking for message and file together takes in the running server, at 655, 1,655 and 10,000 notes.   ms.py KEEP WORK BIN

The 10,000 are the notes of the large store in eight wordings, each with another service and number. The file is six times the small module, as real ones are longer."""
import json
import sqlite3
import statistics
import time

from files import MODULES
from replay import K, W, store
from ways import Server

if __name__ == "__main__":
    texts = [t for (t,) in sqlite3.connect(f"file:{K}together/large.db?mode=ro&immutable=1", uri=True).execute("SELECT text FROM memories")]
    many = store("ten-thousand", [{"text": f"{t} (service {n * len(texts) + i}, {w})", "date": "2026-11-01"} for n, w in enumerate(("north", "south", "east", "west", "upper", "lower", "inner", "outer")) for i, t in enumerate(texts)][:10000])
    asks = {q["id"]: q["q"] for q in json.load(open(f"{K}together/blind.json", encoding="utf-8"))["queries"]}
    for db in (f"{K}together/small.db", f"{K}together/large.db", many):
        n = sqlite3.connect(f"file:{db}?mode=ro&immutable=1", uri=True).execute("SELECT count(*) FROM memories").fetchone()[0]
        s, took = Server("ms", db, "proj", 60), []
        for i, (path, code) in MODULES.items():
            if i in asks:
                x = json.dumps({"file_path": path, "old_string": "", "new_string": asks[i] + "\n" + code * 6})
                at = time.perf_counter()
                s.call("tools/call", {"name": "look", "arguments": {"tool": "Edit", "input": x, "error": "", "dump": "1"}})
                took.append(1e3 * (time.perf_counter() - at))
        s.close()
        took.sort()
        print(f"{n} notes: {statistics.median(took):.1f} ms at the median, {took[int(0.95 * len(took))]:.1f} ms at 95%", flush=True)
