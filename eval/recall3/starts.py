"""Does every reply that answered before still start with the same bytes, and is no reply over the cap?

    python3 eval/recall3/starts.py MAIN.json NEW.json [NAME …]     # both from ours.py, over the same stores
"""
import json
import sys

a, b = (json.load(open(f, encoding="utf-8"))["replies"] for f in sys.argv[1:3])
ans = [(x, y) for x, y in zip(a, b, strict=True) if x != "no memory"]
bad = [(x, y) for x, y in ans if not (y == x or y.startswith(x + "\n"))]
over = [(x, y) for x, y in zip(a, b) if len(y) / 4 > 500 and y != x]
print(f"{len(ans)} of {len(a)} answered before, {len(ans) - len(bad)} start with the same bytes; {len(over)} over 500 tokens that were not already "
      f"({max(len(y) / 4 for y in b):.0f} the longest, {sum(map(len, b)) / 4 / len(b):.0f} on average)")
for x, y in bad[:5]:
    print("---\n" + x + "\n+++\n" + y)
sys.exit(bool(bad or over))
