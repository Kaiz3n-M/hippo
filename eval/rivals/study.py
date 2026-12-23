"""eval/ask2/study.py with ai-memory as shipped, hippo 0.14.0 ("ask") and ai-memory with its local reranker.
The report's line "0.12.0 against ..." compares ai-memory's two arms here, and its tokens are of the replies with whole pages; see served.py."""
import pathlib
import sys

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent.parent / "ask2"))
import study  # noqa: E402

study.ARMS = ["ai-memory", "ask", "ai-memory, reranker"]
study.TOOL = {a: "memory_query" for a in study.ARMS if a != "ask"}
if __name__ == "__main__":
    study.main()
