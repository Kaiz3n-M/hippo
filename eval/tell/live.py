"""python3 live.py SCEN.json OUT.json WORK CAP JOBS REPS MODEL ARM=binary... : the sessions of gen.py through real Claude Code with hippo's hooks and server
(no models, own HIPPO_HOME), arms interleaved. Uses eval/agentic/run.py's isolation; its transcripts are deleted after each unit."""
import sys,os,json,types,uuid,concurrent.futures as cf,threading
sys.path.insert(0,os.environ['HIPPO_EVAL']+'/agentic'); import run as RUN
scen,out,work,cap,jobs,reps,model=sys.argv[1:8]; assert model in('claude-haiku-5-5','claude-sonnet-5-6'),model; arms=dict(a.split('=') for a in sys.argv[8:]); os.makedirs(work+'/nomodels',exist_ok=True); L=threading.Lock(); spent=[0.0]
def one(j):
    rep,s,arm=j; res=os.path.join(work,f'{arm}.{model}.{s["name"]}.{rep}.json')
    if os.path.exists(res): return json.load(open(res))
    with L:
        if spent[0]>float(cap): return None
    a=types.SimpleNamespace(work=os.path.join(os.path.realpath(work),'u',f'{model}-{arm}'),hippo=arms[arm],models=work+'/nomodels',model=model)
    sc={'name':s['name'],'kind':'x','repos':{'app':s['files']}}; u=RUN.Unit(a,sc,'hippo',rep); u.model=model; u.setup(); u.env['HIPPO_NO_MODEL']='1'
    m=json.load(open(u.dir+'/mcp.json')); m['mcpServers']['hippo']['env']['HIPPO_NO_MODEL']='1'; json.dump(m,open(u.dir+'/mcp.json','w'))
    sid=str(uuid.uuid4()); u.sids.append(sid); calls=[]
    try:
        for k,t in enumerate(s['turns']):
            c=u.claude(u.repo('app'),t,sid,k==0); c['mems']=u.hippo_memories(); calls.append(c)
    finally: u.cleanup_transcripts()
    r={'arm':arm,'model':model,'name':s['name'],'rep':rep,'lasting':s['lasting'],'one_off':s['one_off'],'mems':u.hippo_memories(),'cost':sum(c['cost'] for c in calls),
       'turns':[{'said':c['prompt'],'n':c['turns'],'tools':[t['name'] for t in c['tools']],'saved':[t['input'] for t in c['tools'] if t['name'].endswith('remember')],'usage':c['usage'],'err':c.get('is_error'),'init':c.get('init',{}).get('mcp')} for c in calls]}
    json.dump(r,open(res,'w'),indent=0)
    with L: spent[0]+=r['cost']
    return r
J=[(rep,s,a) for rep in range(int(reps)) for s in json.load(open(scen)) for a in arms]
with cf.ThreadPoolExecutor(int(jobs)) as ex: R=[r for r in ex.map(one,J) if r]
json.dump(R,open(out,'w'),indent=0); print(len(R),'sessions of',len(J),'$%.3f'%sum(r['cost'] for r in R),'errors',sum(bool(t['err']) for r in R for t in r['turns']))
for a in arms:
    x=[r for r in R if r['arm']==a]; print(a,'memories',sum(len(r['mems']) for r in x),'sessions with one',sum(bool(r['mems']) for r in x),'of',len(x),'$%.4f each'%(sum(r['cost'] for r in x)/max(1,len(x))))
