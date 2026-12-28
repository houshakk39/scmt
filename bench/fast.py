"""Development helper: score `scmt dump` with the frozen scoring. usage: fast.py [project] [SHOW]"""
import os,sys,json,subprocess,collections,re
os.environ.setdefault('TOOLS','/x');os.environ.setdefault('RUN','/x');sys.argv=[sys.argv[0],'dev']+sys.argv[1:]
src=open(os.path.join(os.path.dirname(os.path.abspath(__file__)),'run.py')).read().replace("RW=glob","RW=CG='';0 and glob").split("def edges")[0]
src=re.sub(r"RW=CG='';0 and .*?CM=","CM=",src);src=src.replace('B=pathlib.Path(__file__)','B=pathlib.Path(os.path.abspath(__file__))');exec(src)
only=sys.argv[2:3];show=len(sys.argv)>3;tot=collections.Counter()
for p in only or ['csv','tar','click','program01']:
    t=time.time();D=json.loads(subprocess.run([CM,'dump'],cwd=B/'work/dev'/p,capture_output=True,text=True).stdout);t=time.time()-t
    key=Key(p);by=collections.defaultdict(set);c=collections.Counter()
    for g,m,v in D['edges']:
        for f,n,l,s in v:
            o=key.outer(f,n,l)
            if o:by[g,m].add((f,o))
    op=set(D['open'])
    for k,x in key.m.items():
        q=x['req']-x['me'];g=by.get(k,set())-x['me'];L=x['lang'];miss=q-g;bad=g-q-x['ok']
        for a,b in dict(req=len(q),hit=len(q&g),got=len(g),bad=len(bad),blind=bool(q and not q&g),silent=bool(q and not g and k[1] not in op),n=1).items():c[L,a]+=b;tot['all',a]+=b
        if show and (miss or bad):print(' ',*k,'MISS',[a[0].split('/')[-1]+':'+a[1] for a in sorted(miss)[:4]],'BAD',[a[0].split('/')[-1]+':'+a[1] for a in sorted(bad)[:4]])
    for L in('rust','python'):
        if c[L,'n']:print(f"{p:8s}{L:7s} found {100*c[L,'hit']/c[L,'req']:5.1f}% wrong {100*c[L,'bad']/max(1,c[L,'got']):5.1f}% blind {c[L,'blind']} silent {c[L,'silent']}  open {len(D['open'])}  {t:.2f}s")
c=tot;print(f"ALL found {100*c['all','hit']/c['all','req']:5.1f}% wrong {100*c['all','bad']/max(1,c['all','got']):5.1f}%")
