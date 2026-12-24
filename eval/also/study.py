"""eval/ask2/study.py with this test's arms: 0.14.0, this build ("ask") and mcp-memory-service, each asked by calls.py.
The report's line "0.12.0 against mcp-memory-service" is about 0.14.0 here."""
import pathlib
import sys

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent.parent / "ask2"))
import study  # noqa: E402

study.ARMS = ["0.14.0", "ask", "mcp-memory-service"]
if __name__ == "__main__":
    study.main()
