"""python3 -I norm.py DATA OUT : every export into one shape, one file per dataset, of sessions
{id, project, turns:[[role, text, [tool lines], errors, ts]]}. Handles dataclaw, Claude Code, Codex and pi logs."""
import json,sys,os,glob,re,collections
data,out=sys.argv[1:3]; os.makedirs(out,exist_ok=True)
def txt(c):
    if isinstance(c,str): return c
    if isinstance(c,list): return '\n'.join(x.get('text') or '' for x in c if isinstance(x,dict) and x.get('type') in(None,'text','input_text','output_text'))
    return ''
def brief(n,a):
    if isinstance(a,str):
        try: a=json.loads(a)
        except Exception: return f"{n}: {a}"[:220]
    if isinstance(a,dict):
        for k in('command','cmd','file_path','path','pattern','query','url','description'):
            if a.get(k): 
                v=a[k]; v=' '.join(map(str,v)) if isinstance(v,list) else str(v); return f"{n}: {v}"[:220]
    return str(n)[:60]
def add(T,role,text,tools=(),err=0,ts=None):
    text=(text or '').strip()
    if role=='user':
        if text: T.append(['user',text[:6000],[],0,ts])
    else:
        if T and T[-1][0]=='assistant':
            t=T[-1]; t[1]=(t[1]+'\n'+text).strip()[-3000:]; t[2]=(t[2]+list(tools))[-40:]; t[3]+=err
        elif text or tools or err: T.append(['assistant',text[-3000:],list(tools)[-40:],err,ts])
def lines(rows,name):
    """Claude Code, Codex or pi rows of one file -> sessions"""
    S=collections.OrderedDict(); proj={}; seen=set(); cx=any(r.get('type')=='event_msg' for r in rows)
    sid=name
    for r in rows:
        ty=r.get('type'); p=r.get('payload') if isinstance(r.get('payload'),dict) else {}; ts=r.get('timestamp')
        if ty in('session_meta','session'):
            m=p or r; sid=str(m.get('id') or name); proj[sid]=str(m.get('cwd') or ''); continue
        if ty=='turn_context' and p.get('cwd'): proj.setdefault(sid,p['cwd']); continue
        if ty in('user','assistant') and isinstance(r.get('message'),dict):       # Claude Code
            if r.get('isSidechain') or r.get('isMeta') or r.get('isCompactSummary'): continue
            u=r.get('uuid')
            if u and u in seen: continue
            seen.add(u); s=str(r.get('sessionId') or name); proj.setdefault(s,str(r.get('cwd') or '')); T=S.setdefault(s,[]); c=r['message'].get('content')
            if ty=='user':
                e=sum(1 for x in c if isinstance(x,dict) and x.get('is_error')) if isinstance(c,list) else 0
                if e: add(T,'assistant','',(),e)
                if not(isinstance(c,list) and any(isinstance(x,dict) and x.get('type')=='tool_result' for x in c)): add(T,'user',txt(c),ts=ts)
            else: add(T,'assistant',txt(c),[brief(x.get('name'),x.get('input')) for x in c if isinstance(x,dict) and x.get('type')=='tool_use'] if isinstance(c,list) else (),0,ts)
        elif ty=='message' and isinstance(r.get('message'),dict):                 # pi
            m=r['message']; T=S.setdefault(sid,[]); c=m.get('content')
            if m.get('role')=='user': add(T,'user',txt(c),ts=ts)
            elif m.get('role')=='assistant': add(T,'assistant',txt(c),[brief(x.get('name'),x.get('arguments')) for x in c if isinstance(x,dict) and x.get('type')=='toolCall'] if isinstance(c,list) else (),0,ts)
            elif m.get('role')=='toolResult' and m.get('isError'): add(T,'assistant','',(),1)
        elif ty=='event_msg' and p.get('type')=='user_message': add(S.setdefault(sid,[]),'user',str(p.get('message') or ''),ts=ts)
        elif ty=='response_item':                                                   # Codex
            T=S.setdefault(sid,[])
            if p.get('type')=='message' and p.get('role')=='assistant': add(T,'assistant',txt(p.get('content')),ts=ts)
            elif p.get('type')=='message' and p.get('role')=='user' and not cx: add(T,'user',txt(p.get('content')),ts=ts)
            elif p.get('type') in('function_call','custom_tool_call','local_shell_call'): add(T,'assistant','',[brief(p.get('name') or 'shell',p.get('arguments') or p.get('input') or (p.get('action') or {}))],0,ts)
            elif p.get('type')=='function_call_output' and re.search(r'exit(ed with)? code:? ?[1-9]',str(p.get('output'))[:300],re.I): add(T,'assistant','',(),1)
    return [{'id':s,'project':proj.get(s,''),'turns':t} for s,t in S.items()]
def whole(o,name,i):
    ms=o.get('messages') or o.get('conversations') or o.get('conversation'); T=[]
    if isinstance(ms,str):
        try: ms=json.loads(ms)
        except Exception: return None
    if not isinstance(ms,list): return None
    for m in ms:
        if not isinstance(m,dict): continue
        ro=m.get('role') or m.get('from'); c=m.get('content') if 'content' in m else m.get('value')
        if ro in('user','human'): add(T,'user',txt(c),ts=m.get('timestamp'))
        elif ro in('assistant','gpt'):
            tu=[t for t in (m.get('tool_uses') or m.get('tool_calls') or []) if isinstance(t,dict)]
            add(T,'assistant',txt(c),[brief(t.get('tool') or t.get('name') or (t.get('function') or {}).get('name'),t.get('input') or t.get('arguments') or (t.get('function') or {}).get('arguments')) for t in tu],sum(t.get('status')=='error' for t in tu),m.get('timestamp'))
    return {'id':str(o.get('session_id') or o.get('id') or f'{name}-{i}'),'project':str(o.get('project') or o.get('cwd') or ''),'turns':T}
for d in sorted(glob.glob(data+'/*')):
    o=os.path.join(out,os.path.basename(d)+'.jsonl')
    if os.path.exists(o): continue
    R=[]; ids=set()
    for f in sorted(glob.glob(d+'/*')):
        if f.endswith('CARD.md'): continue
        n=os.path.basename(f); rows=[]
        try:
            if f.endswith('.json'):
                v=json.load(open(f,errors='replace')); rows=v if isinstance(v,list) else [v]
            else:
                for l in open(f,errors='replace'):
                    try: rows.append(json.loads(l))
                    except Exception: pass
        except Exception: continue
        rows=[r for r in rows if isinstance(r,dict)]
        w=[x for x in (whole(r,n,i) for i,r in enumerate(rows) if 'type' not in r or 'messages' in r) if x]
        R+= w or lines(rows,n)
    with open(o,'w') as g:
        for s in R:
            if sum(t[0]=='user' for t in s['turns']) and s['id'] not in ids: ids.add(s['id']); g.write(json.dumps(s)+'\n')
