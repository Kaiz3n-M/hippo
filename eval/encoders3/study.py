"""eval/ask2/study.py with this test's arms: the 0.14 build (one encoder), this build ("ask", three encoders) and mcp-memory-service.
The report's line "0.12.0 against mcp-memory-service" is about the 0.14 build here."""
import pathlib
import sys

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent.parent / "ask2"))
import study  # noqa: E402

study.ARMS = ["one encoder", "ask", "mcp-memory-service"]
if __name__ == "__main__":
    study.main()
