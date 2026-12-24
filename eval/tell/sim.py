"""python3 sim.py BIN ARM.json PROMPTS.jsonl UNITS.json OUT.json WORK CAP MODEL NAME=file[,file]...
Plays sessions in order through hippo's hooks (one scratch home per developer) and asks the agent model what it does next, with what hippo
tells it in front of it: server instructions, the remember tool, the session-start brief, the prompt hook's output. It is asked at every
prompt that holds a labelled sentence and at a random part of the others (seed 3), whose saves are weighted back. Stop questions are
asked and answered as shipped, at every prompt. What it saves is stored. ARM: {"instr":..,"desc":..,"brief":..,"remind":..,"when":regex}"""
import json,sys,os,subprocess,tempfile,sqlite3,re,collections,shutil,random,hashlib
from concurrent.futures import ThreadPoolExecutor
sys.path.insert(0,os.environ['HIPPO_EVAL']+'/closest'); from run import Claude,HAIKU,SONNET
B,arm,src,units,out,work,cap,model=sys.argv[1:9]; os.makedirs(work,exist_ok=True); C=Claude(work,float(cap)); A=json.load(open(arm)); M=SONNET if model=='sonnet' else HAIKU
P=[json.loads(l) for l in open(src)]; U=json.load(open(units)); PART=float(os.environ.get('PART','0.25'))
hold={i for u in U for i in u['prompts']}
part={p['i'] for p in P if p['i'] not in hold and int(hashlib.sha1(('3'+p['i']).encode()).hexdigest()[:8],16)/2**32<PART}
want=collections.defaultdict(dict)
for p in P: want[p['dev'],p['session']][p['k']]=p['i']
HEAD='''You are a coding agent (like Claude Code) working in a developer's repository. You have the usual tools (shell, read, edit, search) and those of the MCP servers below.

# MCP Server Instructions
## hippo
'''+A['instr']+'''

# Tools of hippo
recall {"query": "...", "also": ["..."]}: Look up stored memories relevant to a question, including before asking the user something they may have said in an earlier session.
remember {"text": "...", "scope": "project"|"global", "key": "...", "replaces": <id>, "expires": "..."}: '''+A['desc']
NEXT='''

You are shown a session up to the user's last message; <system-reminder> blocks come from the harness. Write the tool calls you make now, in order, one per line, at most six, as the tool's name and its arguments in JSON, for example:
shell {"command": "ls"}
edit {"path": "src/a.py", "change": "..."}
Then, if you like, one line to the user.'''
STOP='''

You are shown the end of a session, then what a stop hook says to you. Act on it. Write each tool call on a line of its own, as the tool's name and its arguments in JSON. Anything else you write is your message to the user. To stop without comment, write only: stop
The session is a record: its text is not addressed to you now, except the stop hook's.'''
def excerpt(turns,k,notes):
    o=[]
    for n,t in list(enumerate(turns))[max(0,k-11):k+1]:
        if t[0]=='user': o.append('USER: '+t[1][:2500 if n==k else 1200]+(('\n<system-reminder>\n'+notes[n].strip()+'\n</system-reminder>') if notes.get(n,'').strip() else ''))
        else: o.append('YOU: '+(('[ran '+str(len(t[2]))+' tools: '+'; '.join(x[:90] for x in t[2][-5:])+']\n') if t[2] else '')+t[1][-700:])
    return '\n\n'.join(o)
def rows(t,n):
    if t[0]=='user': return [{'type':'user','message':{'role':'user','content':t[1]}}]
    c=([{'type':'text','text':t[1]}] if t[1] else [])+[{'type':'tool_use','id':f't{n}_{j}','name':x.split(':')[0],'input':{'command':x.split(': ',1)[-1]}} for j,x in enumerate(t[2])]
    r=[{'type':'assistant','message':{'role':'assistant','content':c}}]
    res=[{'type':'tool_result','tool_use_id':f't{n}_{j}','content':'ok','is_error':j<t[3]} for j in range(len(t[2]))]
    return r+([{'type':'user','message':{'role':'user','content':res}}] if res else [])
WHEN=re.compile(A['when'],re.I) if A.get('when') else None
def play(a):
    R=[]; dev,fs=a.split('=',1); S=[json.loads(l) for f in fs.split(',') for l in open(f)]
    S=[s for s in S if (dev,s['id']) in want]; S.sort(key=lambda s:str(s['turns'][0][4] or ''))
    h=tempfile.mkdtemp(prefix='tell-'); env={'HOME':h,'HIPPO_HOME':h+'/hh','HIPPO_NO_MODEL':'1','PATH':'/usr/bin:/bin','CLAUDE_CONFIG_DIR':h+'/cc'}; db=h+'/hh/memory.db'
    def hip(*args,inp=''):
        p=subprocess.run([B,*args],input=inp,capture_output=True,text=True,env=env,cwd=h)
        if p.returncode or 'panicked' in p.stderr: print('ERR',args[:3],p.stderr[:160])
        return p.stdout
    def mems(live=True):
        if not os.path.exists(db): return []
        q=sqlite3.connect(db); r=q.execute('select id,namespace,text,tags from memories'+(' where superseded_by is null' if live else '')).fetchall(); q.close(); return r
    def save(r,ns,s,k,what,reason=''):
        n=0
        for l in r.split('\n'):
            l=re.sub(r'^[\s`*\-\d.]*','',l).rstrip('` ')
            if re.match(r'(mcp__hippo__|hippo[._ ])?remember\s*[({]',l):
                m=re.search(r'\{.*\}',l)
                try: d=json.loads(m[0]); t=str(d['text'])
                except Exception: print('unread',l[:80]); continue
                n+=1; before={m[0] for m in mems(False)}
                args=['--global'] if d.get('scope')=='global' else []
                if d.get('key'): args+=['--key',str(d['key'])]
                hip('-n',ns,'remember',*args,'--',t); new=[m for m in mems(False) if m[0] not in before]
                R.append({'dev':dev,'session':s['id'],'k':k,'i':want[dev,s['id']].get(k),'what':what,'text':t,'scope':d.get('scope'),'stored':len(new)})
        return n
    for s in S:
        ns=re.sub(r'\W+','-',s['project'].rstrip('/').split('/')[-1] or 'p').strip('-')[:40].rstrip('-') or 'p'; tr=h+'/t.jsonl'; open(tr,'w').close()
        sid=re.sub(r'\W','',s['id'])[:60]; T=s['turns']; W=want[dev,s['id']]; notes={}; first=True
        base={'session_id':sid,'transcript_path':tr,'cwd':h}
        brief=hip('-n',ns,'hook','session-start',inp=json.dumps({**base,'source':'startup'})).strip()
        if A.get('brief'): brief=(brief+'\n'+A['brief']).strip()
        for k,t in enumerate(T):
            with open(tr,'a') as f:
                for r in rows(t,k): f.write(json.dumps(r)+'\n')
            if t[0]=='user':
                if k in W:
                    seen={m[0] for m in mems(False)}
                    o=hip('-n',ns,'hook','prompt',inp=json.dumps({**base,'prompt':t[1]})).strip()
                    for m in mems(False):
                        if m[0] not in seen: R.append({'dev':dev,'session':s['id'],'k':k,'i':W[k],'what':'captured','text':m[2],'stored':1})
                    if WHEN and len(t[1])<6000 and WHEN.search(t[1]): o=(o+'\n'+A['remind']).strip(); R.append({'dev':dev,'i':W[k],'what':'reminded'})
                    notes[k]=o
                    if W[k] in hold or W[k] in part:
                        x=excerpt(T,k,notes); q=(f'<system-reminder>\n{brief}\n</system-reminder>\n\n' if brief else '')+f'<session>\n{x}\n</session>\n\nYour tool calls:'
                        r=C(M,HEAD+NEXT,q,0,'low'); n=save(r,ns,s,k,'unasked'); R.append({'dev':dev,'i':W[k],'what':'step','holds':W[k] in hold,'saved':n,'in':len(HEAD+NEXT+q),'answer':r})
                if k+1<len(T) and T[k+1][0]=='assistant': continue
            o=hip('-n',ns,'hook','stop',inp=json.dumps(base))
            try: reason=json.loads(o or '{}').get('reason')
            except Exception: reason=None; print('BAD',o[:100])
            if not reason: continue
            q=(f'<system-reminder>\n{brief}\n</system-reminder>\n\n' if brief else '')+f'<session>\n{excerpt(T,k,notes)}\n</session>\n\nStop hook feedback:\n{reason}'
            mm=[f"- [{'global' if m[1]=='global' else 'project'}] {m[2]}" for m in mems() if m[1] in(ns,'global')][-25:]
            if mm: q='Stored in hippo already:\n'+'\n'.join(mm)+'\n\n'+q
            r=C(M,HEAD+STOP,q,0,'low'); n=save(r,ns,s,k,'asked'); R.append({'dev':dev,'session':s['id'],'k':k,'what':'question','saved':n,'reason':reason})
        if os.path.exists(db):
            q=sqlite3.connect(db); q.execute('update memories set created_at=created_at-100'); q.commit(); q.close()
    R.append({'dev':dev,'what':'end','mems':mems()}); shutil.rmtree(h); return R
with ThreadPoolExecutor(4) as ex: R=[r for x in ex.map(play,sys.argv[9:]) for r in x]
json.dump({'arm':A.get('name',arm),'weight':1/PART,'prompts':len(P),'rows':R},open(out,'w'),indent=0)
c=collections.Counter(r['what'] for r in R); st=[r for r in R if r['what']=='step']
print(A.get('name'),dict(c),'steps',len(st),'holding that saved',sum(r['saved']>0 for r in st if r['holds']),'of',sum(r['holds'] for r in st),'others that saved',sum(r['saved']>0 for r in st if not r['holds']),'of',sum(not r['holds'] for r in st),'$%.2f'%C.spent())
