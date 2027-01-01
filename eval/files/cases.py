#!/usr/bin/env python3
"""Build the cases of eval/files/PLAN.md: `python3 -I cases.py <new folder> <this repository>`.

Writes <folder>/cases.json for the ignored test `replay_files` (src/lint.rs).
Nothing is downloaded: the repository is cloned from this one."""
import json,os,subprocess,shutil,sys
S=os.path.abspath(sys.argv[1]); W=sys.argv[2]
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
clone=S+'/cases/hippo-docs'; shutil.rmtree(clone,ignore_errors=True)
subprocess.run(['git','clone','-q','--no-local',W,clone],check=True,env=env)
git(clone,'checkout','-q','b15cd22')
import re
docs=sorted(x for x in git(clone,'ls-files','*.md').split() if re.match(r'^(README\.md|docs/[^/]*\.md|eval/[^/]*/README\.md)$',x))
for half,l in (('dev',docs[0::2]),('held',docs[1::2])):
    cases.append(dict(repo=clone,files=l,half=half,set='docs',labels={}))
json.dump(cases,open(S+'/cases.json','w'))
