"""python3 label2.py PROMPTS OUT_UNITS WORK CAP : cheap labels for DEVELOPMENT prompts: Haiku reads all, Sonnet those Haiku marked and as many it did not; Sonnet's word counts where it read."""
import json,sys,re,os,collections,random
sys.path.insert(0,os.environ['HIPPO_EVAL']+'/closest'); from run import Claude,HAIKU,SONNET
s=open(os.path.join(os.path.dirname(os.path.abspath(__file__)),'..','hear','label.py')).read(); SYS=eval(re.search(r'SYS=(".*?")\n',s)[1]); DEF=eval(re.search(r"DEF=('''.*?''')",s,re.S)[1]); ASK=DEF+eval(re.search(r"ASK=DEF\+('''.*?''')",s,re.S)[1])
src,out,work,cap=sys.argv[1:5]; os.makedirs(work,exist_ok=True); C=Claude(work,float(cap)); P=[json.loads(l) for l in open(src)]
show=lambda b:'\n\n'.join(f'<message n="{k}">\n(agent before: …{p["before"][-160:]!r})\n{p["text"][:1500]}\n</message>' for k,p in enumerate(b,1))
def run(m,P):
    B=[P[k:k+20] for k in range(0,len(P),20)]; res={}
    for b,r in zip(B,C.many([(m,SYS,ASK%(len(b),show(b)),0,'low') for b in B])):
        for l in r.split('\n'):
            g=re.match(r'`?\{"n": ?(\d+), "kind": ?"(\w)", "quote": ?"(.*)"\}',l.strip())
            if g and 1<=int(g[1])<=len(b): res.setdefault(b[int(g[1])-1]['i'],[]).append((g[2],g[3]))
    return res
h=run(HAIKU,P); q=[p for p in P if p['i'] in h]; s=run(SONNET,q); W=lambda t:set(re.findall(r'\w+',t.lower())); by={p['i']:p for p in P}; U=[]
for p in q:
    for k,t in s.get(p['i'],[]):
        m=next((u for u in U if u['dev']==p['dev'] and u['kind']==k and len(W(t)&W(u['quotes'][0]))/max(1,min(len(W(t)),len(W(u['quotes'][0]))))>=.7),None)
        if m:
            if p['i'] not in m['prompts']: m['prompts'].append(p['i']); m['quotes'].append(t)
        else: U.append({'id':len(U),'kind':k,'dev':p['dev'],'prompts':[p['i']],'quotes':[t]})
json.dump(U,open(out,'w'),indent=0); print(len(P),'prompts, haiku marks',len(h),'units',collections.Counter(u['kind'] for u in U),collections.Counter(u['dev'] for u in U if u['kind']=='R'),'$%.2f'%C.spent())
for u in U: print(u['id'],u['dev'],u['kind'],len(u['prompts']),u['quotes'][0][:130])
