"""What `similar #…` names: labels pairs (new memory, the older one it was shown) from saved runs.   similar.py OUT SAVES.jsonl..."""
import json, os, random, re, sys
sys.path.insert(0, os.environ["CODE"])
from common import arr, ask, each, obj

out, pairs = sys.argv[1], []
for f in sys.argv[2:]:
    for r in map(json.loads, open(f, encoding="utf-8")):
        for x in r["made"] + r.get("pass", []):
            if x.startswith("remember(") and "\n-> " in x:
                call, reply = x[9:].split(")\n-> ", 1)
                c = json.loads(call)
                for n, t in re.findall(r"(?m)^similar #(\d+)(?: \([^)]*\))?: (.*)$", reply):
                    pairs.append({"new": c["text"], "key": c.get("key", ""), "old": t, "f": os.path.basename(os.path.dirname(f))})
random.Random(3).shuffle(pairs)
pairs = pairs[:int(os.environ.get("MAX", 480))]
L = {"type": "string", "enum": ["update", "repeat", "beside", "other"]}


def one(part):
    return ask("label", "sonnet", "You compare notes exactly.", "Each pair has an older and a newer note of one team's memory. Label it:\nupdate = with the newer one, something the older one says no longer holds, or is corrected or "
               "extended to the point that the older one should go\nrepeat = both say the same thing\nbeside = both hold, about the same thing or person, different facts\nother = different subjects\n\n" +
               "\n".join(f"[{i + 1}] OLDER: {p['old']}\n    NEWER: {p['new']}" for i, p in enumerate(part)), obj(labels=arr(L, minItems=len(part), maxItems=len(part))))["labels"]


parts = [pairs[i:i + 30] for i in range(0, len(pairs), 30)]
for part, ls in zip(parts, each(one, parts)):
    for p, x in zip(part, ls):
        p["is"] = x
with open(out, "w", encoding="utf-8") as f:
    f.writelines(json.dumps(p, ensure_ascii=False) + "\n" for p in pairs)
import collections  # noqa: E402
print(collections.Counter(p["is"] for p in pairs))
