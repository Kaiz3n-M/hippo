# ruff: noqa
import os
P={'Haiku 5.5':(.10,.125,.20,.01),'Sonnet 5.6':(2,2.5,4,.10),'Opus 5.6':(4,5,8,.20)}
sizes={50:((1869+1301)/2.7,None),320:((1865+1264)/2.7,None)}
import json,statistics as S
R,_=json.load(open(os.environ['WHOLE_WORK']+'/m.json'))
E={}
for n in (50,320):
    x=[r for r in R if r['n']==n]; E[n]=S.mean((sum(r['all'][2:])-sum(r['today'][2:]))/2.7 for r in x); print(n,'tokens more',round(E[n]))
for m,(b,w5,w1,rd) in P.items():
    for n,t in E.items():
        print(m,n,'  '.join(f"{q} req: 5m ${t*(w5+rd*(q-1))/1e6:.4f} / 1h ${t*(w1+rd*(q-1))/1e6:.4f}" for q in (1,7,30,100)))
# sde-bench, measured: hippo $0.00363 a session, 40 of 81.
s,f=.00363,40/81
for n,t in E.items():
    for nm,w in (('5m',.125),('1h',.2)):
        x=t*(w+.01*6)/1e6; print(n,nm,f"session +{x/s:.0%}; same cost a fixed bug at {f*(1+x/s):.0%} fixed (now {f:.0%})")
for g in (47/81,39/44):
    for nm,w in (('5m',.125),('1h',.2)): print('if',round(g,2),nm,'pays up to tokens',round((g/f-1)*s*1e6/(w+.06)))
