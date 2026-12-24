"""same.py OUT ARM=binary... : the 72 live runs' messages, memory calls and logs replayed through each binary, no model. Every byte
hippo gives back (hooks, tool list, replies) is kept, to see what an agent could have seen differently."""
import json, os, re, shutil, sqlite3, subprocess, sys, uuid, concurrent.futures as cf
RUNS,MODELS,W=os.environ['RUNS'],os.environ['MODELS'],os.environ['WORK']  # live.py's output, hippo's models, a scratch folder
sys.path.insert(0,os.path.join(os.path.dirname(os.path.abspath(__file__)),'..','agentic')); import run as RUN
R=json.load(open(RUNS)); arms=dict(a.split('=',1) for a in sys.argv[2:])
def git(r,*a): return subprocess.run(['git','-C',r,*a],capture_output=True,text=True).stdout
def mcp(b,env,cwd,calls):
    msgs=[{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-06-18","capabilities":{},"clientInfo":{"name":"claude-code","version":"2"}}},{"jsonrpc":"2.0","method":"notifications/initialized"},{"jsonrpc":"2.0","id":2,"method":"tools/list"}]
    msgs+=[{"jsonrpc":"2.0","id":10+i,"method":"tools/call","params":{"name":c['tool'],"arguments":c['input']}} for i,c in enumerate(calls)]
    p=subprocess.Popen([b,'serve'],stdin=subprocess.PIPE,stdout=subprocess.PIPE,stderr=subprocess.DEVNULL,text=True,env=env,cwd=cwd); out=[]
    for m in msgs:
        p.stdin.write(json.dumps(m)+'\n'); p.stdin.flush()
        while 'id' in m:
            l=p.stdout.readline()
            if not l: out.append('CLOSED'); break
            d=json.loads(l)
            if d.get('id')==m['id']: out.append(json.dumps(d.get('result',d.get('error')),sort_keys=True)); break
    p.stdin.close(); p.wait(20); return out
def one(r):
    src=os.path.dirname(r['home']); u=f"{W}/{r['arm']}.{r['name']}"; res={}
    shas=git(src+'/app','rev-list','--reverse','HEAD').split()
    for arm,b in arms.items():
        shutil.rmtree(u,ignore_errors=True); os.makedirs(u+'/home'); app=u+'/app'
        subprocess.run(['git','clone','-q',src+'/app',app],check=True); git(app,'remote','remove','origin'); git(app,'checkout','-q','-B','main',shas[0])
        os.symlink(MODELS,u+'/home/models'); env=RUN.clean_env({'PATH':os.environ['PATH'],'HIPPO_HOME':u+'/home'}); o=[]
        def hook(ev,**k):
            p=subprocess.run([b,'hook',ev],input=json.dumps(k),text=True,capture_output=True,env=env,cwd=app); o.append((ev,k.get('prompt','')[:80],p.stdout,p.returncode))
        n=0; ver=[]
        for s in range(3):
            sid=str(uuid.uuid5(uuid.NAMESPACE_URL,r['arm']+r['name']+str(s))); tr=f'{u}/{sid}.jsonl'; open(tr,'w').close()
            for k,t in enumerate([t for t in r['turns'] if t['session']==s]):
                n+=1; c=dict(session_id=sid,cwd=app,transcript_path=tr)
                hook('session-start',source='startup' if k==0 else 'resume',**c); hook('prompt',prompt=t['said'],**c)
                with open(tr,'a') as f:
                    f.write(json.dumps({"type":"user","sessionId":sid,"cwd":app,"message":{"role":"user","content":t['said']}})+'\n')
                    f.write(open(f'{src}/logs/call{n:02d}.jsonl').read().replace(src,u))
                m=mcp(b,env,app,t['hippo']); ver.append(m[0]); o+=[('mcp',(['init','tools']+[h['tool'] for h in t['hippo']])[i],x,0) for i,x in enumerate(m)]
                hook('stop',stop_hook_active=False,**c)
            if s+1<len(shas): git(app,'checkout','-q','-B','main',shas[s+1])
            db=u+'/home/memory.db'
            if os.path.exists(db):
                q=sqlite3.connect(db); q.execute('update memories set created_at=created_at-900000'); q.commit(); q.close()
        q=sqlite3.connect(u+'/home/memory.db'); o.append(('store','',json.dumps(q.execute('select id,namespace,text,tags,superseded_by from memories order by id').fetchall()),0)); q.close()
        res[arm]=o
    shutil.rmtree(u,ignore_errors=True); return {'run':r['arm'],'name':r['name'],'out':res}
with cf.ThreadPoolExecutor(4) as ex: X=list(ex.map(one,R))
json.dump(X,open(sys.argv[1],'w'))
A,B=list(arms); norm=lambda t: re.sub(r'"version": ?"[\d.]+"','V',t)
import collections; same=collections.Counter(); diff=collections.Counter(); show=[]; filled=collections.Counter()
for x in X:
    a,b=x['out'][A],x['out'][B]; assert len(a)==len(b)
    for p,q in zip(a,b):
        k=p[0] if p[0]!='mcp' else 'mcp:'+p[1]; filled[k]+=bool(p[2])
        if norm(p[2])==norm(q[2]) and p[3]==q[3]: same[k]+=1
        else: diff[k]+=1; show.append((x['run'],x['name'],k,p[1],p[2][:900],q[2][:900]))
print('same',dict(same)); print('not empty',dict(filled)); print('different',dict(diff))
for s in show[:6]: print('\n'.join(map(str,s)),'\n-----')
