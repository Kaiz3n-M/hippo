"""Questions for the second test of the filter: python3 filter_gen.py WORK OUT.json. The same instruction as gen.py, 12 other projects."""
import json, os, sys
from concurrent.futures import ThreadPoolExecutor
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import gen  # noqa: E402
import run as R  # noqa: E402

SUBJECTS = ("a roster tool for a small airport's ground crew (C# and SQL Server)", "a web shop for second-hand bicycles (Django)", "a chess club's rating server (Elixir)", "a radio telescope's observation planner (Python, C)",
            "a parking app for a ski resort (Flutter, Firebase)", "a veterinary practice's record system (Java, Angular)", "a static site generator for poetry (Haskell)", "a fleet tracker for delivery bikes (Go, React)",
            "a seed bank's catalogue (Laravel)", "a plugin for a 3D printing slicer (C++)", "an accounting import tool for sports clubs (Rust)", "a voting tool for housing cooperatives (Svelte, Node.js)")
gen.SUBJECTS = [("claude-opus-5-6" if i % 2 else "claude-sonnet-5-6", s) for i, s in enumerate(SUBJECTS)]
if __name__ == "__main__":
    os.makedirs(sys.argv[1], exist_ok=True)
    c = R.Claude(sys.argv[1], 10)
    with ThreadPoolExecutor(2) as ex:
        out = list(ex.map(lambda i: gen.make(c, i), range(len(SUBJECTS))))
    assert all(out)
    json.dump(out, open(sys.argv[2], "w"), indent=1, ensure_ascii=False)
