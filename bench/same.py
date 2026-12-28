"""Mark 8: are the callers answers for Rust and Python the same with two binaries? usage: same.py OLD NEW"""
import json,subprocess,sys,pathlib,difflib
W=pathlib.Path(__file__).resolve().parent/'work/dev'
def run(b,p,*a,i=None):return subprocess.run([b,*a],cwd=W/p,capture_output=True,text=True,input=i).stdout
for p in ['csv','tar','click','program01']:
    d=[json.loads(run(str(pathlib.Path(b).resolve()),p,'dump')) for b in sys.argv[1:3]]
    names=sorted({f'{e[0]}::{e[1]}' for e in d[0]['edges']}|{e[1] for e in d[0]['edges']}|set(d[0]['open']))
    out=[]
    for b in sys.argv[1:3]:
        b=str(pathlib.Path(b).resolve());t=run(b,p,'batch',i='\n'.join(names)+'\n').splitlines()
        out.append(t if len(t)==len(names) else [json.dumps(run(b,p,'callers',n)) for n in names])
    if out[0] and out[0][0][:1]!=out[1][0][:1]:out[1]=[json.dumps(run(str(pathlib.Path(sys.argv[2]).resolve()),p,'callers',n)) for n in names]
    diff=[(n,a,b) for n,a,b in zip(names,*out) if a!=b]
    print(p,'names',len(names),'dump same',d[0]=={k:d[1][k] for k in d[0]},'answers that differ',len(diff))
    for n,a,b in diff[:4]:
        a,b=[json.loads(x) for x in(a,b)];a,b=[x if isinstance(x,str) else x[1] for x in(a,b)];print('  ',n);print('\n'.join('     '+l[:200] for l in list(difflib.unified_diff(a.splitlines(),b.splitlines(),lineterm='',n=0))[2:8]))
