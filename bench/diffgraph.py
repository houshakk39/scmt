"""Mark 19: what changed in the call graph between two binaries. usage: diffgraph.py OLD NEW PROJECT...   V=1 lists the changes"""
import json,subprocess,sys,pathlib,os
def g(b,p):
    d=json.loads(subprocess.run([str(pathlib.Path(b).resolve()),'dump'],cwd=p,capture_output=True,text=True).stdout)
    return {(e[0],e[1],e[2],*map(str,c[:3])) for e in d['edges'] for c in e[3]} if d['edges'] and len(d['edges'][0])>3 else {(*map(str,e[:2]),*map(str,c[:3])) for e in d['edges'] for c in e[2]},set(map(str,d['open']))
T=[0,0,0,0]
for p in sys.argv[3:]:
    (a,o),(b,q)=g(sys.argv[1],p),g(sys.argv[2],p);r=[len(b-a),len(a-b),len(q-o),len(o-q)];T=[x+y for x,y in zip(T,r)]
    print(f"{p.split('work/')[-1]:18s} calls {len(b):5d}  new {r[0]}  gone {r[1]}  names with an open place: new {r[2]} gone {r[3]}")
    if os.environ.get('V'):
        for s,x in(('+',b-a),('-',a-b)):
            for k in sorted(x):print('   ',s,*k)
        if q^o:print('    open',sorted(q-o),'no longer',sorted(o-q))
print('total: new %d, gone %d, open new %d, open gone %d'%tuple(T))
