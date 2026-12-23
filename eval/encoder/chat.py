"""LoCoMo turns without the speaker's name, as distractors that name no owner."""
import os,json,random,sys
S=os.environ["WORK"]+"/"
t=[]; seen=set()
for m in json.load(open(os.environ["LOCOMO"]))["memories"]:
    x=m["text"].split(": ",1)[1].strip()
    if len(x.split())>=5 and x not in seen: seen.add(x); t.append(x)
random.Random(5).shuffle(t); print(len(t),sum(map(len,t))/len(t),t[:4])
with open(S+"d/chat.jsonl","w") as f:
    for i,x in enumerate(t): f.write(json.dumps({"owner":f"zzq{i}","text":x},ensure_ascii=False)+"\n")
