"""Round 2: missed, wrong and silent callers, needless warnings and answer size (RULES2.md).
A caller that is only right on another operating system (keys/NAME@Windows.json, NAME@Darwin.json) is counted apart from the wrong ones (RULES3.md).
usage: miss.py dev|test|new [project ...]   CM=other binary, Q=1 for totals only"""
import os,sys,json,subprocess,re,collections
S,ps=sys.argv[1],sys.argv[2:]
os.environ.setdefault('TOOLS','/x');os.environ.setdefault('RUN','/x');sys.argv=['run.py',S]
src=open(os.path.join(os.path.dirname(os.path.abspath(__file__)),'run.py')).read().split("def edges")[0]
src=re.sub(r"RW=glob.*?;CM=","CM=",src).replace('B=pathlib.Path(__file__)','B=pathlib.Path(os.path.abspath(__file__))');exec(src);CM=os.environ.get('CM',CM)
from concurrent.futures import ThreadPoolExecutor
sh1=lambda *a,d:subprocess.run([CM,*a],cwd=d,capture_output=True,text=True).stdout
def old_mentions(text):
    """The old version shows mentions in its text answer only."""
    o=set();on=False
    for l in text.split('\n'):
        if 'passed on or mentioned' in l:on=True;continue
        m=on and re.match(r'  (\S.*?):[\d,]+ (\S+)',l)
        if m:o.add((m[1],re.split(r'::|\.',m[2])[-1]))
        elif on:on=False
    return o
T=collections.Counter()
for p in ps or [x.name for x in sorted((B/'work'/S).iterdir()) if (B/f'keys/{x.name}.json').exists()]:
    key=Key(p);other=collections.defaultdict(set)
    for f in (B/'keys').glob(f'{p}@*.json'):
        for t in json.load(open(f))['T']:other[t['file'],t['name']]|={tuple(c) for c in t['callers']+t['allowed']}
    d=B/'work'/S/p;ask=lambda k:(json.loads(sh1('callers',f'{k[0]}::{k[1]}','--json','--limit','1000',d=d) or '{}'),sh1('callers',f'{k[0]}::{k[1]}',d=d))
    ks=list(key.m);b=subprocess.run([CM,'batch'],input=''.join(f'{k[0]}::{k[1]}\n' for k in ks),cwd=d,capture_output=True,text=True)
    if b.returncode==0:A=[(json.loads(x[0]) if isinstance(x[0],str) else x[0],x[1]+'\n') for x in map(json.loads,b.stdout.splitlines())];assert len(A)==len(ks)
    else:
        with ThreadPoolExecutor(4) as e:A=list(e.map(ask,ks))
    for (k,x),(r,text) in zip(key.m.items(),A):
        who=lambda f:{a for a in ((c['file'],key.outer(c['file'],c['name'],c['line'])) for c in r.get(f,[])) if a[1]}
        g=who('callers')-x['me'];q=x['req']-x['me'];miss=q-g;bad=g-q-x['ok'];os_=bad&other[k];bad-=os_;w=r.get('warning');out=miss-who('mentions')-who('check')-(set() if 'mentions' in r else old_mentions(text));W=text.split('\n')
        block=W[:1+sum(1 for _ in __import__('itertools').takewhile(lambda l:l.startswith('  '),W[1:]))] if text.startswith('INCOMPLETE') else []
        for a,b in dict(req=len(q),got=len(g),miss=len(miss),bad=len(bad),other_system=len(os_),silent_answers=bool(out and not w),not_in_answer=len(out),silent=0 if w else len(out),answers=1,warnings=bool(w),needless=bool(w and not miss),chars=len(text)).items():T[a]+=b
        T['largest warning tokens']=max(T['largest warning tokens'],len('\n'.join(block))//4);T['largest warning lines']=max(T['largest warning lines'],len(block))
        if (miss or bad or w) and not os.environ.get('Q'):print(p,*k,'warn' if w else 'SILENT' if out else 'shown','| MISS',len(miss),[a[0].split('/')[-1]+':'+a[1] for a in sorted(miss)[:3]],'| BAD',[a[0].split('/')[-1]+':'+a[1] for a in sorted(bad)[:3]],'| CHECK',[(c['file'].split('/')[-1],c['at'][0]) for c in r.get('check',[])][:3])
print(f"found {100*(1-T['miss']/T['req']):.1f}% wrong {100*T['bad']/max(T['got'],1):.2f}% silent misses {T['silent']} (in {T['silent_answers']} of {T['answers']} answers) other-system callers {T['other_system']} needless warnings {100*T['needless']/T['answers']:.1f}% average answer {T['chars']/4/T['answers']:.0f} tokens");print(dict(T))
