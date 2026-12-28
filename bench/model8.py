"""Round 8: search with several builds. model8.py score NAME... | same OLD NEW | speed NAME...   (NAME = a file in work/bin)"""
import json,re,statistics,subprocess,sys,time
from pathlib import Path
H=Path(__file__).resolve().parent;W=H/'work';sys.path.insert(0,str(H))
from questions import DEV,TEST
import docq
def ask(b,d,q):return subprocess.run([W/'bin'/b,'search',q],cwd=d,capture_output=True,text=True,check=True).stdout
def has(t,w):return any((re.search(r'\b'+re.escape(x.split('::')[1])+r'\b',t) and x.split('::')[0].split('/')[-1] in t) if '::' in x else x in t for x in w)
def places(o):
    v=[]
    for l in o.split('\n'):
        if l and l[0]!=' ':v.append(l)
    return v
def place(o,w):return next((i+1 for i,l in enumerate(places(o)) if any((x.split('::')[0]+':' in l and re.search(r'\b'+re.escape(x.split('::')[1])+r'\b',l)) if '::' in x else x in l for x in w)),99)
S=[(W/'test'/p,q,w) for p,q,w in TEST]+[(W/'dev'/p,q,w) for p,q,w in DEV]
code=[x for x in S if '::' in x[2][0]];pp=[x for x in S if x[0].name=='program02']
def three(r):return sum(k<=3 for k in r)
def mrr(r):return sum(1/k for k in r if k<99)/len(r)
if __name__=='__main__':
    todo,names=sys.argv[1],sys.argv[2:]
    if todo=='score':
        R={}
        for b in names:
            o=[ask(b,d,q) for d,q,_ in code];c=[place(a,x[2]) for a,x in zip(o,code)];n=sum(has(a[:2000],x[2]) for a,x in zip(o,code))
            dq=[docq.rank(str(W/'bin'/b),str(W/'docs4'),*x) for x in docq.Q];d=[x[0] for x in dq]
            po=[ask(b,x[0],x[1]) for x in pp];p=[place(a,x[2]) for a,x in zip(po,pp)];R[b]=c+d
            dev=subprocess.run([sys.executable,H/'docdev.py',W/'bin'/b],capture_output=True,text=True).stdout.strip()
            print(f'{b}: CODE first3 {three(c)}/{len(c)}, in 500 tokens {n}, 1/rank {mrr(c):.3f} | DOCS first3 {three(d)}/{len(d)}, 1/rank {mrr(d):.3f} | TOTAL {three(c)+three(d)} | mean tokens code {sum(map(len,o))//4//len(o)} docs {sum(x[1] for x in dq)//len(dq)} | program02 first3 {three(p)}/{len(p)} | {dev}',flush=True)
        Q=[('code',x[1]) for x in code]+[('docs',x[0]) for x in docq.Q]
        print('\nquestions where the first 3 differ (99 = not shown):',*names)
        for i,(k,q) in enumerate(Q):
            r=[R[b][i] for b in names]
            if len({x<=3 for x in r})>1:print(k,r,q)
    if todo=='same':
        A=[(d,q) for d,q,_ in S]+[(W/'docs4',x[0]) for x in docq.Q];bad=[q for d,q in A if ask(names[0],d,q)!=ask(names[1],d,q)];print(len(A),'answers,',len(bad),'different',bad)
    if todo=='speed':
        P=[('small',W/'test/fancy','substitute every match in a string'),('large',W/'r7/cpp','read a number from text')]
        T={}
        srv={(b,n):subprocess.Popen([W/'bin'/b,'mcp','--root',d],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True) for b in names for n,d,_ in P}
        def server(b,n,q):
            s=srv[b,n];s.stdin.write(json.dumps({'jsonrpc':'2.0','id':1,'method':'tools/call','params':{'name':'search','arguments':{'query':q}}})+'\n');s.stdin.flush();assert 'result' in json.loads(s.stdout.readline())
        for i in range(21):
            for n,d,q in P:
                for b in names[i%len(names):]+names[:i%len(names)]:
                    for way,f in (('command',lambda:ask(b,d,q)),('server',lambda:server(b,n,q))):
                        t=time.perf_counter();f();t=(time.perf_counter()-t)*1000
                        if i:T.setdefault((n,way,b),[]).append(t)
        for s in srv.values():s.stdin.close();s.wait()
        for k,v in sorted(T.items()):print(*k,f'median {statistics.median(v):.0f} ms, slowest {max(v):.0f} ms')
        for n,d,q in P:
            for b in names:
                m=max(int(re.search(r'Maximum resident set size \(kbytes\): (\d+)',subprocess.run(['/usr/bin/time','-v',W/'bin'/b,'search',q],cwd=d,capture_output=True,text=True).stderr)[1]) for _ in range(5));print(n,'peak RAM',b,f'{m/1024:.1f} MB')
        for b in names:print('size',b,(W/'bin'/b).stat().st_size)
