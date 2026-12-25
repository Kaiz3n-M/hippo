"""python3 said.py SAY.json KIND[,KIND] WORK MODELS NAME=binary... : single messages through the prompt hook, each in an empty home of its own.
How many leave a memory, or a sentence in the session's file (which hippo later asks the agent to save)."""
import json, os, sys; sys.path.insert(0, os.path.dirname(os.path.abspath(__file__))); from auto import Place, rows
say, kinds, work, models, *bins = sys.argv[1:]; D = json.load(open(say)); os.makedirs(work, exist_ok=True)
for k in kinds.split(","):
    for s in bins:
        n, b = s.split("=", 1); mem, sig = [], []
        for i, m in enumerate(D[k]):
            p = Place(b, os.path.join(os.path.realpath(work), n, k, str(i)), models); p.hook("prompt", prompt=m); p.close()
            r = rows(p.home); f = p.home + "/sessions/s1.json"; g = json.load(open(f))["signals"] if os.path.exists(f) else []
            if r: mem.append((m, [x["text"] for x in r]))
            if g: sig.append((m, g))
        print(f"{n} {k}: {len(D[k])} messages, {len(mem)} left a memory, {len(sig)} a sentence in the session's file")
        for m, r in mem + sig: print("   ", m[:140], "->", str(r)[:160])
