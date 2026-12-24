import json,re,sys,random,collections,numpy as np
sys.path.insert(0,sys.argv[1]); sys.argv=[sys.argv[0],sys.argv[2]]+sys.argv[3:]
from clf import *
w=np.array([int(x) for x in open(sys.argv[2]).read().split()])/1000
PASS=re.compile(r"(?i)\b(?:for (?:this (?:one|task|change|pr)|now|today)|(?:just|only) this|this (?:once|time)|right now|today)\b")
P=[json.loads(l) for l in open(sys.argv[3])]
en=lambda t:len(re.findall(r"\b(the|to|a|is|and|it|of|in|you|i|for|on|this|that)\b",t.lower()))>=max(1,len(t.split())*.08)
P=[p for p in P if en(p['text'])]; random.seed(5); by=collections.defaultdict(list)
for p in P: by[p['dev']].append(p)
S=[]
for d,v in sorted(by.items()): random.shuffle(v); S+=v[:250]
def hear(t):
    t=t.strip()
    if len(t)>1500 or '```' in t or t.startswith(('Stop hook','Another Claude session','[','<','/','Caveat:')): return []
    c=clauses(t)
    if not c: return []
    z=X(c)@w; k=sorted([j for j in range(len(c)) if z[j]>.2 and '?' not in c[j] and not PASS.search(c[j])],key=lambda j:-z[j])[:2]
    return [(round(float(z[j]),2),c[j]) for j in sorted(k)]
for p in S: p['heard']=hear(p['text'])
json.dump(S,open(sys.argv[4],'w'))
for d,v in sorted(by.items()): s=[p for p in S if p['dev']==d]; print(d,len(v),'sampled',len(s),'marked',sum(bool(p['heard']) for p in s))
print('all',len(S),'marked',sum(bool(p['heard']) for p in S))
