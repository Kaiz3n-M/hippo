"""python3 -I score.py JUDGED UNITS BASE=sim.json NEW=sim.json : the points of the rule that come from the replay, by each judge"""
import json,sys,collections
J=json.load(open(sys.argv[1])); U=json.load(open(sys.argv[2])); (a,fa),(b,fb)=[x.split('=') for x in sys.argv[3:5]]; D={a:json.load(open(fa)),b:json.load(open(fb))}
H={i for u in U for i in u['prompts']}
for z,j in((0,'haiku'),(1,'sonnet')):
    print('judge',j)
    for arm in(a,b):
        S={x['unit']:x['by'][z] for x in J['stored'] if x['arm']==arm}; g=lambda u:bool(S.get(u['id']))
        by=collections.defaultdict(list); [by[u['prompts'][0]].append(g(u)) for u in U if u['kind']=='R']
        c=collections.Counter(); hold=collections.Counter()
        for x in J['saved']:
            if x['arm']!=arm: continue
            w=D[arm]['weight'] if x['what']=='unasked' and x['i'] not in H else 1; c[x['lab'][z]]+=w; c['all']+=w; hold[x['what'],x['lab'][z]]+=w
        n=D[arm]['prompts']; st=sum(map(g,U)); ex=sum(max(0,len(S.get(u['id'],[]))-1) for u in U)
        print(f"  {arm:6} R {sum(g(u) for u in U if u['kind']=='R')} by message {sum(sum(v)/len(v) for v in by.values()):.1f} of {len(by)} | F+P {sum(g(u) for u in U if u['kind']!='R')} | copies {ex}/{st}={ex/max(1,st):.2f} | per 100: saved {c['all']*100/n:.1f} L {c['L']*100/n:.1f} K {c['K']*100/n:.1f} W {c['W']*100/n:.1f} | L+K {(c['L']+c['K'])/c['all']:.0%} | {dict(hold)}")
    G=collections.defaultdict(lambda:[0,0])
    for u in U:
        if u['kind']!='R': continue
        for k,arm in enumerate((a,b)): G[u['dev']][k]+=any(x['by'][z] for x in J['stored'] if x['arm']==arm and x['unit']==u['id'])
    print('  developers gain',sum(v[1]>v[0] for v in G.values()),'lose',sum(v[1]<v[0] for v in G.values()),'same',sum(v[1]==v[0] for v in G.values()))
    e=lambda arm,u:any(x['by'][z] for x in J['stored'] if x['arm']==arm and x['unit']==u['id']); R=[u for u in U if u['kind']=='R']
    print('  sentences only',b,sum(e(b,u) and not e(a,u) for u in R),'only',a,sum(e(a,u) and not e(b,u) for u in R))
for arm in(a,b):
    q=[r for r in D[arm]['rows'] if r['what']=='question']; print(arm,'questions',len(q),'in vain',sum(not r['saved'] for r in q))
