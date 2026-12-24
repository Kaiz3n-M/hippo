"""python3 -I prompts.py NAME=file[,file] ... : typed-looking prompts in time order, once each -> jsonl on stdout"""
import json,sys,hashlib
i=0
for a in sys.argv[1:]:
    dev,fs=a.split('=',1); seen=set(); S=[]
    for f in fs.split(','): S+=[json.loads(l) for l in open(f)]
    S.sort(key=lambda s:str(s['turns'][0][4] or ''))
    for s in S:
        before=''
        for k,t in enumerate(s['turns']):
            if t[0]=='assistant': before=t[1]; continue
            x=t[1]; key=x[:200]
            if key in seen: continue
            seen.add(key); n=len(x.split())
            if n<3 or n>400 or x.lstrip().startswith(('<','/','{','[','#')) or 'This session is being continued' in x: continue
            print(json.dumps({'i':hashlib.sha1(f'{dev}|{s["id"]}|{k}'.encode()).hexdigest()[:12],'dev':dev,'session':s['id'],'project':s['project'],'k':k,'before':before[-160:],'text':x})); before=''
