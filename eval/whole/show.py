# ruff: noqa
import os
import json,statistics as S,sys
R,Z=json.load(open(os.environ['WHOLE_WORK']+'/'+(sys.argv[1] if sys.argv[1:] else 'm.json'))); a=S.mean
for n in (50,320,1000,5000):
    x=[r for r in R if r['n']==n]
    print(f"\n{n} notes, {len(x)} bugs, own {a(r['own'] for r in x):.1f}; off same {sum(r['off same'] for r in x)}; whole {sum(r['whole'] for r in x)}; not whole and same as today {sum(r['above same'] for r in x if not r['whole'])}; parts {min(r['parts'] for r in x)}-{max(r['parts'] for r in x)}; longest {max(r['most'] for r in x)}; missing {sum(bool(r['missing']) for r in x)}; point only given {all(r['point'][0] for r in x)}, names all of today's {sum(r['point'][1] for r in x)}")
    for k in ('today','all'): print(f"  {k}: own after start {a(r[k][0] for r in x):.1%}, with prompt {a(r[k][1] for r in x):.1%}, chars start {a(r[k][2] for r in x):.0f} prompt {a(r[k][3] for r in x):.0f}")
    for k in ('one hook','3000t','8000t','24000t'): print(f"  newest, {k}: own {a(r[k][0] for r in x):.1%}, chars {a(r[k][1] for r in x):.0f}")
    print('  index chars',round(a(r['index'] for r in x)))
for n in (50,320):
    for k in ('open','small'):
        x=[z[2] for z in Z if z[0]==k and z[1]==n]; print(n,k,len(x),'prompt chars',round(a(r[0][1] for r in x)),'->',round(a(r[1][1] for r in x)),'longer at',sum(r[1][1]>r[0][1] for r in x),'start whole',round(a(r[1][0] for r in x)))
