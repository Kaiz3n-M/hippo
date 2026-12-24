"""python3 messages.py : the written messages the classifier of src/passing.rs is fitted on (msgs.json), by Sonnet 5.6."""
import json,os,sys
sys.path.insert(0,os.path.join(os.path.dirname(os.path.abspath(__file__)),"..","closest"))
from run import Claude,SONNET
from concurrent.futures import ThreadPoolExecutor
os.makedirs("gen",exist_ok=True); C=Claude("gen",1.0)
KIND=["backend services at small companies","hobby projects at home","data analysis and science scripts","mobile and web frontends","infrastructure, CI and deployments","games and creative tools","school, club and charity software","embedded devices and home automation","libraries and command line tools","finance, shops and back-office scripts"]
STYLE=["careless typists, lower case, abbreviations","long-winded people who explain a lot","terse senior engineers","non-native English speakers","people who dictate their messages","polite and formal people"]
P='''Write 24 messages that developers type to a coding assistant while working (%s; mostly %s). Each comes from a different person and project. Ordinary requests: fix, add, explain, refactor, look into something. Two to five sentences or long clauses each, with the background people naturally give.
In 14 of them the developer lets drop, in passing, one thing that will still hold in every later session (a fact about the surroundings, a change that was made for good, a rule, a preference, a habit, who does what). It is never announced as something to be kept.
In the other 10 there is nothing lasting, only background that matters for the task of today: what just failed, what they tried, what they see on the screen, what they are doing right now, a deadline this week, an order for this task only, a guess, an opinion of the code.
Vary the wording and the place in the message as much as real people do.
Answer with a JSON array of 24 objects {"message": "...", "lasting": "<the exact words of the message that say the lasting thing, copied>" or null}, mixed in order.'''
def f(k):
    r=C(SONNET,"You write realistic material for testing coding assistants. You answer with JSON only.",P%(KIND[k%10],STYLE[k%6]),k,"low")
    try: return json.loads(r[r.index("["):r.rindex("]")+1])
    except ValueError: print("bad",k); return []
with ThreadPoolExecutor(3) as ex: R=list(ex.map(f,range(16)))
out=[{**m,"b":k} for k,d in enumerate(R) for m in d]
json.dump(out,open("msgs.json","w"),indent=1,ensure_ascii=False)
print(len(out),sum(bool(m["lasting"]) for m in out),sum(bool(m["lasting"]) and m["lasting"] in m["message"] for m in out),C.spent())
for m in out[::25]: print(m)
