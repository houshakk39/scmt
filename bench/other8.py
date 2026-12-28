"""Mark 8 of round 8: every command except search, asked of two builds through a server, byte for byte.  other8.py OLD NEW PROJECT..."""
import os,random,sys
src=open(os.path.join(os.path.dirname(os.path.abspath(__file__)),'again.py')).read().split('if sys.argv[2] == "edits"')[0];exec(src)
total=bad=0
for d in sys.argv[3:]:
    r=random.Random(8);a,b=(Server(x,d) for x in sys.argv[1:3]);ns=names(d);ns=r.sample(ns,min(300,len(ns)));n=x=0;kinds={}
    Q=[(t,{'name':m}) for m in ns for t in('callers','callees','impact','show')]+[('path',{'from':r.choice(ns),'to':r.choice(ns)}) for _ in range(100 if ns else 0)]+[('outline',{'file':os.path.relpath(f,d)}) for f in files(d)]
    for t,k in Q:
        n+=1
        if a.ask(t,**k)!=b.ask(t,**k):x+=1;print('DIFFERENT',d,t,k)
    a.close();b.close();total+=n;bad+=x;print(f'{d}: {len(ns)} names, {n} answers, {x} different',flush=True)
print(f'total: {total} answers compared, {bad} different')
