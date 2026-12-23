"""eval/ask2/theirs.py for a set with personal (`global`) memories: they also get the tag `personal`, as hippo knows them apart
by their namespace and says so in its reply. mcp-memory-service prints the tags in its replies.

    python3 eval/recall3/theirs.py DATA.json OUT.json --home DIR [--bases DIR]
"""
import pathlib
import sys

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent.parent / "ask2"))
import theirs  # noqa: E402


def save(s, mems, conversation, _):
    for m in mems:
        tags = [t for t in (m.get("key"), "personal" if m.get("namespace") == "global" else None) if t]
        r = s.call("memory_store", content=m["text"], conversation_id=conversation, **({"metadata": {"tags": tags}} if tags else {}))
        if "stored successfully" not in r and "uplicate" not in r:
            sys.exit(f"{m['id']} not stored: {r}")


theirs.save = save
if __name__ == "__main__":
    theirs.main()
