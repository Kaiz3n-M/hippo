"""python3 -I sample.py ALL.jsonl BIGCAP SMALLCAP BIG,BIG.. > SAMPLE.jsonl : whole sessions at random (seed 5) up to a cap per developer"""
import json,random,sys,collections
P=[json.loads(l) for l in open(sys.argv[1])]; big=sys.argv[4].split(','); random.seed(5)
by=collections.OrderedDict()
for p in P: by.setdefault((p['dev'],p['session']),[]).append(p)
take={}
for dev in dict.fromkeys(p['dev'] for p in P):
    ks=[k for k in by if k[0]==dev]; random.shuffle(ks); left=int(sys.argv[2] if dev in big else sys.argv[3])
    for k in ks:
        if left<=0: break
        take[k]=by[k][:left]; left-=len(take[k])
for k in by:
    for p in take.get(k,[]): print(json.dumps(p))
