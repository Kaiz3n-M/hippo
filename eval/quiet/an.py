import json,sys,itertools
W='WORK/'
def load(x):
    d=json.load(open(W+f'd/{x}.json')); o=json.load(open(W+x+'.out')); T={m['id']:m['text'] for m in d['memories']}; R=[]
    for q,r in zip(d['queries'],o['replies']):
        t,_,p=r.rpartition('\nPROBE '); p=json.loads(p)
        g=p['gte']; rr=p['rr']; a=q['kind'] in('plain','reworded')
        R.append(dict(q=q['q'],kind=q['kind'],ans=a,held=a and any(T[e] in t for e in q['expected']),hits=p['hits'],g1=g[0][0] if g else 0,gap=(g[0][0]-g[min(9,len(g)-1)][0]) if g else 0,rr=rr[0][0] if rr else -99,tok=len(t)/4))
    return R
D={x:load(x) for x in('A0','B0','C0','D0','A1','B1','C1','D1')}
def auc(p,n): return sum((a>b)+.5*(a==b) for a in p for b in n)/max(1,len(p)*len(n))
if __name__=='__main__':
    for x,R in D.items():
        N=[r for r in R if not r['hits']]; h=[r for r in N if r['held']]
        print(x,'silent by threshold',len(N),'| of these held',len(h),'offtopic',sum(r['kind']=='offtopic' for r in N),'near',sum(r['kind']=='nearmiss' for r in N),'wrongst',sum(r['kind']=='wrongstore' for r in N))
        for f in('g1','gap','rr'):
            print('   ',f,'AUC held vs offtopic %.3f  vs near+wrong %.3f'%(auc([r[f] for r in h],[r[f] for r in N if r['kind']=='offtopic']),auc([r[f] for r in h],[r[f] for r in N if r['kind'] in('nearmiss','wrongstore')])))
        for f,ts in(('g1',(.76,.77,.78,.79,.80,.81,.82)),):
            print('    g1 floor: lost held/offtopic silenced/other silenced',[(t,sum(r[f]<t for r in h),sum(r[f]<t for r in N if r['kind']=='offtopic'),sum(r[f]<t for r in N if r['kind'] in('nearmiss','wrongstore'))) for t in ts])
    print()
    for nm,xs in(('small',('A0','B0','C0','D0')),('large',('A1','B1','C1','D1'))):
        R=[r for x in xs for r in D[x]]; off=[r for r in R if r['kind']=='offtopic']; an=[r for r in R if r['ans']]; ot=[r for r in R if r['kind'] in('nearmiss','wrongstore')]
        base=sum(r['held'] for r in an); print(nm,'answerable',len(an),'held',base,'offtopic',len(off),'other',len(ot),'tokens %.0f'%(sum(r['tok'] for r in R)/len(R)))
        for t in(.78,.785,.79,.795,.80,.81):
            s=lambda r:not r['hits'] and r['g1']<t
            print(f"| {t:.3f} | {sum(r['held'] and s(r) for r in an)} | {sum(map(s,off))} | {sum(map(s,ot))} | {sum((3 if s(r) else r['tok']) for r in R)/len(R):.0f} |")
