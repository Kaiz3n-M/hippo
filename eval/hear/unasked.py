"""python3 unasked.py PROMPTS UNITS.json OUT WORK CAP NAME=files... : no question at all. Haiku, with hippo's instructions and a CLAUDE.md
line, says what it does next after each prompt that holds a labelled rule, and after as many others."""
import json,sys,os,re,random,importlib.util
sys.path.insert(0,os.environ['HIPPO_EVAL']+'/closest'); from run import Claude,HAIKU
src=open(os.path.join(os.path.dirname(os.path.abspath(__file__)),'replay.py')).read()
INSTR=eval(re.search(r'INSTR=(\(.*?\))\n',src,re.S)[1]); exec(src[src.index('def excerpt'):src.index('def rows')])
P=[json.loads(l) for l in open(sys.argv[1])]; U=json.load(open(sys.argv[2])); C=Claude(sys.argv[4],float(sys.argv[5])) if not os.makedirs(sys.argv[4],exist_ok=True) else 0
S={}
for a in sys.argv[6:]:
    dev,fs=a.split('=',1)
    for f in fs.split(','):
        for l in open(f): s=json.loads(l); S.setdefault((dev,s['id']),s)
SYS='''You are a coding agent (like Claude Code) working in a developer's repository. You have the usual tools (shell, read, edit, search) and hippo, a memory server. Its instructions: '''+INSTR+'''
Its remember tool takes text (one self-contained fact, written so it makes sense on its own later) and scope ("project", the default: about the current project; "global": about the user and true everywhere).
The project's CLAUDE.md says: "Save with hippo's remember tool whatever the user says that should still hold in later sessions."
You are shown a session up to the user's last message. Write the tool calls you make now, in order, one per line, at most six, as the tool's name and its arguments in JSON, for example:
shell {"command": "ls"}
remember {"text": "...", "scope": "project"}
Then, if you like, one line to the user.'''
hold={i for u in U if u['kind']!='F' for i in u['prompts']}; rest=[p['i'] for p in P if p['i'] not in hold]; random.Random(3).shuffle(rest); pick=hold|set(rest[:len(hold)])
Q=[p for p in P if p['i'] in pick]
A=C.many([(HAIKU,SYS,'<session>\n'+excerpt(S[p['dev'],p['session']]['turns'],p['k'])+'\n</session>\n\nYour tool calls:',0,'low') for p in Q])
R=[]
for p,a in zip(Q,A):
    sv=[]
    for l in a.split('\n'):
        l=l.strip().strip('`')
        if l.startswith('remember'):
            m=re.search(r'\{.*\}',l)
            try: sv.append(json.loads(m[0])['text'])
            except Exception: print('unread',l[:80])
    R.append({'i':p['i'],'dev':p['dev'],'session':p['session'],'k':p['k'],'holds':p['i'] in hold,'saved':sv,'answer':a})
json.dump(R,open(sys.argv[3],'w'),indent=0); print(len(R),'prompts',sum(bool(r['saved']) for r in R if r['holds']),'of',len(hold),'saved something;',sum(bool(r['saved']) for r in R if not r['holds']),'of the others; $%.2f'%C.spent())
