"""python3 say.py BIN : the server's instructions and remember's description, as an agent gets them"""
import subprocess,json,sys,tempfile
h=tempfile.mkdtemp(prefix='tell-say'); p=subprocess.Popen([sys.argv[1],'serve'],stdin=subprocess.PIPE,stdout=subprocess.PIPE,stderr=subprocess.DEVNULL,text=True,cwd=h,env={'HOME':h,'HIPPO_HOME':h+'/h','HIPPO_NO_MODEL':'1','PATH':'/usr/bin:/bin'})
def rq(o): p.stdin.write(json.dumps(o)+'\n'); p.stdin.flush()
rq({'jsonrpc':'2.0','id':1,'method':'initialize','params':{'protocolVersion':'2025-06-18','capabilities':{},'clientInfo':{'name':'t','version':'1'}}}); i=json.loads(p.stdout.readline())['result']['instructions']
rq({'jsonrpc':'2.0','method':'notifications/initialized'}); rq({'jsonrpc':'2.0','id':2,'method':'tools/list'}); t=json.loads(p.stdout.readline())['result']['tools']; p.kill()
d=next(x['description'] for x in t if x['name']=='remember'); print(json.dumps({'instr':i,'desc':d,'all':len(i)+len(json.dumps(t))}))
