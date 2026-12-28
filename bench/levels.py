"""Marks 9 and 10 (RULES5.md): impact and path against the closure of gcc's call graph. usage: levels.py PROJECT KEY.json BINARY [-v]
The key pools functions of one name, so a function is only asked if no name above it is defined twice."""
import json,random,subprocess,sys,collections
P,key,B=sys.argv[1:4];K=json.load(open(key));V='-v' in sys.argv
where=collections.defaultdict(set)
for k in K['nodes']:where[k.split('|')[1]].add(k.split('|')[0])
up={n:{(f,c) for f,c,_,_ in v} for n,v in K['callers'].items()}
def above(n):
    seen=set();todo=[n]
    while todo:
        for f,c in up.get(todo.pop(),()):
            if (f,c) not in seen:seen.add((f,c));todo.append(c)
    return seen
clear=lambda n,A:all(len(where[c])<2 for c in [n]+[c for _,c in A])
pr=subprocess.Popen([B,'batch','--vendor','--root',P],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True)
def ask(q):pr.stdin.write(q+'\n');pr.stdin.flush();return json.loads(pr.stdout.readline())
need=found=okay=extra=given=skip=asked=silent=0
for n in sorted(up):
    A=above(n)-{(f,n) for f in where[n]}
    if not clear(n,A):skip+=1;continue
    r=ask('impact '+n);G={(x['file'],x['name']) for x in r['reached_by'] if f"{x['file']}|{x['name']}" in K['nodes']};asked+=1
    m=A-G;need+=len(A);found+=len(A&G);okay+=len(A) if r['warning'] else len(A&G);extra+=len(G-A);given+=len(G);silent+=bool(m and not r['warning'])
    if V and m and not r['warning']:print('  miss',n,sorted(m)[:4])
    if V and G-A:print('  extra',n,sorted(G-A)[:4])
print(f'impact: asked {asked} (left out {skip}) | listed {found}/{need} = {100*found/max(1,need):.2f}% | listed or warned {100*okay/max(1,need):.2f}% | silently incomplete answers {silent} | not in the key {extra}/{given} = {100*extra/max(1,given):.2f}%')
def pairs(name,L):
    good=chains=bad=0
    for a,b in L:
        r=ask(f'path {a} {b}');c=r['chain'] if not r.get('callback') else None;t=any(x==a for _,x in above(b));good+=(c is not None)==t;chains+=t
        if V and (c is not None)!=t:print('  path',a,b,'key',t,c and [x['name'] for x in c])
        for x,y in zip(r['chain'] or [],(r['chain'] or [])[1:]):
            w=ask(y['name'])[0];ok=any(x['name']==q['name'] and x['file']==q['file'] and x['at'] in q['at'] for q in w['callers']+(w['mentions'] if r['callback'] else []));bad+=not ok
    print(f'path, {name}: agrees {good}/{len(L)} = {100*good/len(L):.1f}% | the key has a chain for {chains} | steps that are no edge {bad}')
R=random.Random(5);N=sorted(n for n in up if len(where[n])<2);ok=[n for n in N if clear(n,above(n))];pairs('200 random pairs',[(R.choice(N),R.choice(ok)) for _ in range(200)])
# most random pairs have no chain: for information, 200 pairs that have one
T=[(a,b) for b in ok for _,a in sorted(above(b)) if a!=b];pairs('200 pairs with a chain (no mark)',R.sample(T,min(200,len(T))))
pr.stdin.close()
