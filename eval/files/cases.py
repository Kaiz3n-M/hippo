#!/usr/bin/env python3
"""Build the made-up cases of eval/files/PLAN.md, run `hippo-mem lint` on each and
count its lines against the labels:

    python3 -I cases.py <new folder> <this repository> <hippo-mem binary>

Only for a look at what is still found: these cases are like those the marks
were built on, and say nothing of how right the warnings are on real notes.
"""
import json,os,subprocess,shutil,sys
S=os.path.abspath(sys.argv[1]); W=sys.argv[2]; BIN=sys.argv[3]
os.makedirs(S+'/home',exist_ok=True); os.makedirs(S+'/cases',exist_ok=True)
env=dict(os.environ,HOME=S+'/home',GIT_CONFIG_NOSYSTEM='1')
def git(r,*a): return subprocess.run(['git','-C',r,'-c','user.name=t','-c','user.email=t@example.invalid','-c','commit.gpgsign=false','-c','core.hooksPath=/dev/null',*a],check=True,capture_output=True,text=True,env=env).stdout
def write(root,rel,c):
    p=os.path.join(root,rel); os.makedirs(os.path.dirname(p),exist_ok=True); open(p,'w').write(c)
cases=[]
for name,half in (('scenario','dev'),('heldout','held')):
    d=json.load(open(W+'/eval/staleness/%s.json'%name))
    for repo in d['repos']:
        root=f"{S}/cases/{name}-{repo['name']}"; shutil.rmtree(root,ignore_errors=True); os.makedirs(root)
        for rel,c in list(repo['files'].items())+list((repo.get('untracked') or {}).items()): write(root,rel,c)
        notes={}; labels={}
        for m in repo['memories']:
            if m.get('global'): continue
            f=os.path.join(m.get('cwd',''),'CLAUDE.md') if m.get('cwd') else 'CLAUDE.md'
            notes.setdefault(f,['# Notes','']).append('- '+m['text'].replace('\n',' '))
            labels[f"{f}:{len(notes[f])}"]=m['stale']
        for f,l in notes.items(): write(root,f,'\n'.join(l)+'\n')
        git(root,'init','-q'); git(root,'add','-A'); git(root,'commit','-q','-m','initial')
        for op in repo['refactor']:
            o=op['op']
            if o=='write': write(root,op['path'],op['content'])
            elif o=='rm': git(root,'rm','-r','-q',op['path'])
            elif o=='delete':
                p=os.path.join(root,op['path']); shutil.rmtree(p) if os.path.isdir(p) else os.remove(p)
            else: os.makedirs(os.path.dirname(os.path.join(root,op['to'])),exist_ok=True); git(root,'mv',op['from'],op['to'])
        git(root,'add','-A'); git(root,'commit','-q','-m','refactor')
        cases.append(dict(repo=root,files=list(notes),half=half,set=name,labels=labels))
run=dict(PATH=os.environ['PATH'],HOME=S+'/home',USERPROFILE=S+'/home',HIPPO_HOME=S+'/home/hippo',CLAUDE_CONFIG_DIR=S+'/home/claude',GIT_CONFIG_NOSYSTEM='1')
total={}
for c in cases:
    out=subprocess.run([os.path.abspath(BIN),'lint'],cwd=c['repo'],env=run,check=True,capture_output=True,text=True).stdout
    said={':'.join(l.split(':')[:2]) for l in out.splitlines() if l.split(':')[0].endswith('.md')}
    t=total.setdefault(c['half'],[0,0,0,0])
    for at,stale in c['labels'].items():
        if not os.path.exists(os.path.join(c['repo'],at.rsplit(':',1)[0])): continue
        t[0 if stale else 2]+=1; t[1 if stale else 3]+=at in said
    for l in out.splitlines(): print(c['set'],os.path.basename(c['repo']),l)
for half,(st,hit,va,fp) in total.items(): print(f'{half}: outdated lines said {hit} of {st}; current lines said {fp} of {va}')
