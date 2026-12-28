"""Does the same search give the same answer in every new process, and does the fix keep the answers?  stable9.py RUNS BINARY...  (names in work/bin)
80 names per project, asked as search words by RUNS fresh servers: how many questions have more than one answer."""
import os,random,sys
src=open(os.path.join(os.path.dirname(os.path.abspath(__file__)),'again.py')).read().split('if sys.argv[2] == "edits"')[0];exec(src)
P=['work/r8/p/cjson','work/r8/p/hound','work/r8/p/sqlparse','work/r8/p/plog','work/dev/click','work/dev/csv']
seen={}
for b in sys.argv[2:]:
    n=v=0
    for d in P:
        ns=names(d);ns=random.Random(9).sample(ns,min(80,len(ns)));A=[]
        for _ in range(int(sys.argv[1])):
            s=Server('work/bin/'+b,d);A.append([s.ask('search',query=x.replace('_',' ')) for x in ns]);s.close()
        for i,x in enumerate(ns):
            k={str(a[i]) for a in A};n+=1;v+=len(k)>1;seen.setdefault((d,x),{})[b]=k
    print(f'{b}: {n} questions, {v} with more than one answer in {sys.argv[1]} runs',flush=True)
a,b=sys.argv[2],sys.argv[-1]
if a!=b:print(f'{b} gives an answer that {a} never gave: {sum(not q[b]<=q[a] for q in seen.values())} of {len(seen)}')
