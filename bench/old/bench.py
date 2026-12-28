import json,sqlite3,sys,os,re,subprocess,collections,concurrent.futures as cf
S=sys.argv[1];D=json.load(open(S+'/truth.json'));T=D['T'];OUT={}
near=collections.defaultdict(list)
for k,v in D['outer'].items():
    f,n,l=k.split('|');near[f,n].append((int(l),v))
def outer(f,n,l=None):
    c=near.get((f,n))
    if not c:return None
    return (min(c,key=lambda x:abs(x[0]-l)) if l else c[0])[1]
def merge(T):
    m={}
    for t in T:
        k=(t['file'],t['name']);x=m.setdefault(k,{**t,'callers':[],'allowed':[],'me':set()})
        x['callers']=x['callers']+t['callers'];x['allowed']=x['allowed']+t['allowed'];x['me'].add((t['file'],outer(t['file'],t['name'],t['line'])))
    return list(m.values())
M=merge(T)
def score(name,pairs,only=None,pre=''):
    # pairs: (caller file,name,line|None) -> (callee file,name)
    by=collections.defaultdict(set)
    for (f,n,l),(g,m) in pairs:
        f=pre+f;g=pre+g;o=outer(f,n.split('.')[-1].split('::')[-1],l)
        if o:by[g,m.split('.')[-1].split('::')[-1]].add((f,o))
    r=[]
    for L in('rust','python'):
        if only and L!=only:r.append('      -      ');continue
        req=hit=bad=got=blind=0;full=n=0
        for t in M:
            if t['lang']!=L:continue
            q={tuple(x) for x in t['callers']};a={tuple(x) for x in t['allowed']}|q
            me=t['me'];q-=me;g=by.get((t['file'],t['name']),set())-me
            req+=len(q);hit+=len(q&g);got+=len(g);bad+=len(g-a);n+=1;full+=(q<=g and not g-a);blind+=bool(q and not q&g)
        r.append(f'found {100*hit/max(req,1):5.1f}%  wrong {100*bad/max(got,1):5.1f}%  fully right {100*full/max(n,1):3.0f}%  blind {blind:3d}')
    print(f'{name:22s} RUST {r[0]} | PY {r[1]}',flush=True)
def db(p):return sqlite3.connect('file:'+p+'?mode=ro',uri=True)
def sq(p,q):return db(p).execute(q).fetchall()
def rows(R,strip=''):
    return [((a.removeprefix(strip),b,c),(d.removeprefix(strip),e)) for a,b,c,d,e in R]
Q="select a.{f},a.name,a.{l},b.{f},b.name from edges e join nodes a on a.{i}=e.{s} join nodes b on b.{i}=e.{t} where e.{k}='{v}'"
def grep():
    # baseline: every textual name( in any function body
    src={};R=S+'/program01c/'
    fs=sorted({k.split('|')[0] for k in D['outer']});starts={f:sorted((int(k.split('|')[2]),k.split('|')[1]) for k in D['outer'] if k.split('|')[0]==f and D['outer'][k]==k.split('|')[1]) for f in fs}
    P=[];names=collections.defaultdict(list)
    for t in T:names[t['name']].append(t['file'])
    for f in fs:
        for i,s in enumerate(open(R+f),1):
            b=[x for x in starts[f] if x[0]<=i]
            if not b:continue
            for m in set(re.findall(r'\b(\w+)\s*\(',s)):
                if m in names and not re.search(r'(fn|def)\s+'+m+r'\b',s):
                    for g in names[m]:P.append(((f,b[-1][1],b[-1][0]),(g,m)))
    return P
def ripwire(scip=None):
    rw=os.environ['RW'];root=S+'/r-ripwire'
    def one(t):
        o=subprocess.run(['unshare','--map-current-user','-n',rw,root,f"--callers={t['file']}:{t['name']}",'--limit=1000']+([f'--scip={scip}'] if scip else []),capture_output=True,text=True).stdout
        return [((m[2],m[1],int(m[3])),(t['file'],t['name'])) for m in re.finditer(r'<s t="[^"]*" n="([^"]+)" p="([^":]+):(\d+)"',o)]
    with cf.ThreadPoolExecutor(4) as e:return [x for r in e.map(one,T) for x in r]
def infi(root,home):
    o=subprocess.run([os.path.expanduser('~/.local/opt/infigraph-3.2.18/infigraph'),'query','MATCH (a)-[r:CALLS]->(b) RETURN a.id,b.id'],cwd=root,env={**os.environ,'HOME':home},capture_output=True,text=True).stdout
    P=[]
    for l in o.splitlines():
        if ' | ' in l:
            a,b=l.strip().split(' | ')[:2]
            if '::' in a and '::' in b:
                f,n=a.split('::',1);g,m=b.split('::',1);P.append(((f,n,None),(g,m)))
    return P
if __name__=='__main__':
    score('grep (baseline)',grep())
    score('infigraph default',infi(S+'/program01b',S+'/fakehome2'))
    score('infigraph crate+RA',infi(S+'/program01crate',S+'/fakehome2'),'rust','program01/')
    score('codebase-memory',rows(sq(S+'/tools/home/.cache/codebase-memory-mcp/tmp-claude-1000-s-073280032569-scratchpad-r-cbm.db',Q.format(f='file_path',l='start_line',i='id',s='source_id',t='target_id',k='type',v='CALLS'))))
    score('gortex',rows(sq(S+'/tools/home/.gortex/store/store.sqlite',Q.format(f='file_path',l='start_line',i='id',s='from_id',t='to_id',k='kind',v='calls')),'r-gortex/'))
    score('codegraph',rows(sq(S+'/r-codegraph/.codegraph/codegraph.db',Q.format(f='file_path',l='start_line',i='id',s='source',t='target',k='kind',v='calls'))))
    score('tokensave',rows(sq(S+'/r-tokensave/.tokensave/tokensave.db',Q.format(f='file_path',l='start_line',i='id',s='source',t='target',k='kind',v='calls'))))
    score('code-review-graph',rows(sq(S+'/r-crg/.code-review-graph/graph.db',Q.format(f='file_path',l='line_start',i='qualified_name',s='source_qualified',t='target_qualified',k='kind',v='CALLS')),S+'/r-crg/'))
    g=json.load(open(S+'/r-graphify/graphify-out/graph.json'));N={}
    for n in g['nodes']:
        m=re.match(r'L(\d+)',str(n.get('source_location') or ''));N[n['id']]=(n.get('source_file') or '',re.sub(r'\(.*','',n['label']).lstrip('.'),int(m[1]) if m else None)
    score('graphify',[(N[e['source']],N[e['target']][:2]) for e in g['links'] if e['relation'] in('calls','indirect_call') and e['source'] in N and e['target'] in N])
    os.environ.setdefault('RW',sys.argv[2]);score('ripwire',ripwire())
