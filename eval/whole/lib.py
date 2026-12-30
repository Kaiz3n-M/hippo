# ruff: noqa
import json,os,sqlite3,subprocess,shutil,glob,random,re,sys,time
# WHOLE_WORK: a scratch folder; WHOLE_KEEP: the kept material; WHOLE_STORES: the stores of eval/together; WHOLE_OLD, WHOLE_NEW: the two builds.
W,K,TOG,OLD,NEW=(os.environ[k] for k in ('WHOLE_WORK','WHOLE_KEEP','WHOLE_STORES','WHOLE_OLD','WHOLE_NEW'))
def home(tag,db,budget=0,bin=NEW):
    h=f'{W}/h/{tag}'; shutil.rmtree(h,ignore_errors=True); os.makedirs(h+'/hippo'); os.makedirs(h+'/cwd'); os.makedirs(h+'/claude')
    os.symlink(K+'models',h+'/hippo/models'); subprocess.run(['cp','-c',db,h+'/hippo/memory.db'],check=True)
    n=1
    if budget:
        n=hooks(budget); hk=lambda p:{'hooks':[{'type':'command','command':f'{bin} hook session-start --all-notes {budget}'+(f' --part {p}' if p>1 else '')}]}
        json.dump({'hooks':{'SessionStart':[hk(p) for p in range(1,n+1)]}},open(h+'/claude/settings.json','w'))
    return h,n
# As `whole::hooks` since the first hook carries no notes; before: 1+-(-max(0,int(min(t,24000)*2.7)-6520)//(9600-480-300)).
def hooks(t): return 1+-(-int(min(t,24000)*2.7)//(9120-300))
# HIPPO_TEST_ALL_NOTES_MOST: for builds before 0.33.0, which took 8,000 without it.
def env(h): return {'HIPPO_TEST_ALL_NOTES_MOST':'24000','PATH':'/usr/bin:/bin','HOME':h,'HIPPO_HOME':h+'/hippo','CLAUDE_CONFIG_DIR':h+'/claude','CLAUDE_PROJECT_DIR':h+'/cwd','HF_HUB_OFFLINE':'1','TZ':'UTC','RAYON_NUM_THREADS':'1','VECLIB_MAXIMUM_THREADS':'1'}
def run(b,h,ev,ns,prompt='',args=(),sid='s1',source='startup'):
    r=subprocess.run(['nice',b,'hook',ev,'--namespace',ns,*args],cwd=h+'/cwd',env=env(h),text=True,capture_output=True,input=json.dumps({'cwd':h+'/cwd','session_id':sid,'prompt':prompt,'source':source}))
    if r.returncode or r.stderr: print('ERR',r.returncode,r.stderr[:300])
    return r.stdout
def start(b,h,n,ns,budget=0,**k):
    out=[]
    for p in range(1,n+1): out.append(run(b,h,'session-start',ns,args=(['--all-notes',str(budget)] if budget else [])+(['--part',str(p)] if p>1 else []),**k))
    return out
ids=lambda t:{int(x) for x in re.findall(r'(?m)^#(\d+)\b(?!.*\[a note of \d+ characters, not shown;)',t)}
