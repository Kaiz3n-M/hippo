import sys,subprocess,tempfile,importlib.util
import pathlib
R=str(pathlib.Path(__file__).resolve().parent.parent)+'/'
sys.path.insert(0,R+'ask2')
import ours as base
sp=importlib.util.spec_from_file_location('wide',R+'recall3/ours.py'); wide=importlib.util.module_from_spec(sp); sp.loader.exec_module(wide)
import ours as base
base=sys.modules['ours']
real=subprocess.Popen
ERR=[]
def Popen(cmd,**k):
    f=tempfile.NamedTemporaryFile('w+'); ERR.append(f); k['stderr']=f; return real(cmd,**k)
class Sub: 
    def __getattr__(s,n): return Popen if n=='Popen' else getattr(subprocess,n)
base.subprocess=Sub()
class P(wide.Server):
    def __init__(s,*a,**k):
        super().__init__(*a,**k); s.err=ERR[-1].name; s.at=0
    def call(s,name,**a):
        r=super().call(name,**a)
        if name!='recall' : return r
        with open(s.err,'rb') as f: f.seek(s.at); x=f.read(); s.at+=len(x)
        l=[y for y in x.decode().splitlines() if y.startswith('PROBE')]
        return r+'\n'+(l[-1] if l else 'PROBE null')
base.Server=P
if __name__=='__main__': base.main()
