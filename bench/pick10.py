"""Round 10: which functions may be asked about. Uses only the keys and the source, never SCMT or a model."""
import ast,json,re
from collections import Counter,defaultdict
from functools import lru_cache
from pathlib import Path
W=Path(__file__).resolve().parent/'work'/'r10';PROJECTS=('tokio','naga','matplotlib','sqlalchemy')
@lru_cache(None)
def shared_rust(f):
    """Lines inside a trait or an `impl TRAIT for TYPE`: a call through the trait has no single target."""
    L=f.read_text().split('\n');bad=set();i=0
    while i<len(L):
        m=re.match(r'(\s*)(?:pub(?:\([^)]*\))?\s+)?(?:unsafe\s+)?(trait|impl)\b',L[i])
        if m:
            head=L[i];j=i
            while '{' not in head and ';' not in head and j+1<len(L):j+=1;head+=' '+L[j]
            if m[2]=='trait' or re.search(r'\sfor\s+(?!<)',head.split('{')[0]):
                e=next((k for k in range(j,len(L)) if L[k].startswith(m[1]+'}')),len(L)-1)
                if '}' not in L[i][L[i].find('{'):] or '{' not in L[i]:bad.update(range(i+1,e+2))
        i+=1
    return bad
@lru_cache(None)
def shared_python(p):
    """(file, line) of methods whose name also stands in a base class or a derived class of the project."""
    base=defaultdict(set);meth=defaultdict(list)
    for f in (W/p).rglob('*.py'):
        try:t=ast.parse(f.read_text())
        except Exception:continue
        for c in ast.walk(t):
            if isinstance(c,ast.ClassDef):
                base[c.name]|={ast.unparse(b).split('[')[0].split('.')[-1] for b in c.bases}
                for x in c.body:
                    if isinstance(x,(ast.FunctionDef,ast.AsyncFunctionDef)):meth[c.name].append((x.name,str(f.relative_to(W/p)),x.lineno))
    def up(c,seen):
        for b in base.get(c,()):
            if b not in seen:seen.add(b);up(b,seen)
        return seen
    bad=set()
    for c in list(meth):
        for b in up(c,set())-{c}:
            both={m[0] for m in meth[c]}&{m[0] for m in meth.get(b,())}
            bad|={(f,l) for k in(c,b) for n,f,l in meth[k] if n in both}
    return bad
def usable(p):
    T=json.loads((W.parent/f'r10-{p}.json').read_text())['T'];ff=Counter((t['file'],t['name']) for t in T);nn=Counter(t['name'] for t in T);o={'common':[],'many':[]}
    for t in T:
        k=len(t['callers'])
        if t['unknown'] or sorted(t['callers'])!=sorted(t['allowed']) or ff[t['file'],t['name']]>1 or t['name'].startswith('__') or [t['file'],t['name']] in t['callers']:continue
        if t['lang']=='python' and any(c[1]==t['name'] for c in t['callers']):continue      # pyright counts `def NAME(` that redefines an imported NAME as a use, so the key may be wrong
        if (t['line'] in shared_rust(W/p/t['file'])) if t['lang']=='rust' else ((t['file'],t['line']) in shared_python(p)):continue
        if nn[t['name']]>=4 and 2<=k<=20:o['common'].append(t)
        elif nn[t['name']]<4 and 10<=k<=40:o['many'].append(t)
    return o
if __name__=='__main__':
    import sys
    for p in sys.argv[1:] or PROJECTS:
        if (W.parent/f'r10-{p}.json').exists():
            u=usable(p);print(p,{k:(len(v),'different names',len({t['name'] for t in v}),'callers',sorted(len(t['callers']) for t in v)) for k,v in u.items()});print('  ',sorted({t['name'] for t in u['common']}))
