"""Score the tools. usage: run.py dev|test [tool ...]   (needs TOOLS=folder with ripwire, codegraph; scmt in ../target/release)"""
import json,sqlite3,sys,os,re,subprocess,collections,pathlib,shutil,time,glob
import concurrent.futures as cf
from questions import DEV,TEST
B=pathlib.Path(__file__).parent.resolve();SET=sys.argv[1];TOOLS=pathlib.Path(os.environ['TOOLS']);RUN=pathlib.Path(os.environ['RUN'])/SET
RW=glob.glob(f'{TOOLS}/ripwire/*/ripwire')[0];CG=glob.glob(f'{TOOLS}/codegraph/*/bin/codegraph')[0];CM=str(B.parent/'target/release/scmt')
ENV={**os.environ,'HOME':str(RUN/'home'),'DO_NOT_TRACK':'1'};NET=['unshare','--map-current-user','-n']
which=sys.argv[2:] or ['codegraph','ripwire','scmt'];Q=DEV if SET=='dev' else TEST
def sh(c,d,t=300):return subprocess.run(NET+c,cwd=d,env=ENV,capture_output=True,text=True,timeout=t,errors='replace').stdout
def copy(tool,p):
    d=RUN/tool/p
    if not d.exists():d.parent.mkdir(parents=True,exist_ok=True);(RUN/'home').mkdir(exist_ok=True);shutil.copytree(B/'work'/SET/p,d)
    return d
class Key:
    def __init__(s,p):
        D=json.load(open(B/f'keys/{p}.json'));s.near=collections.defaultdict(list)
        for k,v in D['outer'].items():
            f,n,l=k.split('|');s.near[f,n].append((int(l),v))
        s.m={}
        for t in D['T']:
            if re.fullmatch(r'__\w+__',t['name']):continue
            x=s.m.setdefault((t['file'],t['name']),dict(lang=t['lang'],req=set(),ok=set(),me=set()))
            x['req']|={tuple(c) for c in t['callers']};x['ok']|={tuple(c) for c in t['allowed']+t['unknown']};x['me'].add((t['file'],s.outer(t['file'],t['name'],t['line'])))
    def outer(s,f,n,l=None):
        c=s.near.get((f,n));return c and (min(c,key=lambda x:abs(x[0]-l)) if l else c[0])[1]
def edges(tool,d,key):
    """list of ((file,name,line),(file,name)) and the set of functions whose answer carries a warning"""
    if tool=='codegraph':
        c=sqlite3.connect(f'file:{d}/.codegraph/codegraph.db?mode=ro',uri=True)
        return [((a,b,l),(g,m)) for a,b,l,g,m in c.execute("select a.file_path,a.name,a.start_line,b.file_path,b.name from edges e join nodes a on a.id=e.source join nodes b on b.id=e.target where e.kind='calls'")],set()
    if tool=='ripwire':
        def one(k):
            o=sh([RW,str(d),f'--callers={k[0]}:{k[1]}','--limit=1000'],d)
            return [((m[2],m[1],int(m[3])),k) for m in re.finditer(r'<s t="[^"]*" n="([^"]+)" p="([^":]+):(\d+)"',o)]
        with cf.ThreadPoolExecutor(4) as e:return [x for r in e.map(one,list(key.m)) for x in r],set()
    def one(k):
        r=json.loads(sh([CM,'callers',f'{k[0]}::{k[1]}','--json','--limit','1000'],d) or '{}')
        return [((c['file'],c['name'],c['line']),k) for c in r.get('callers',[])],k if r.get('warning') else None
    with cf.ThreadPoolExecutor(4) as e:R=list(e.map(one,list(key.m)))
    return [x for r,_ in R for x in r],{w for _,w in R if w}
def ask(tool,d,q):
    return sh([CG,'explore',q],d) if tool=='codegraph' else sh([RW,str(d),'--for='+q],d) if tool=='ripwire' else sh([CM,'search',q],d)
def askdoc(tool,d,q):
    return sh([CG,'explore',q],d) if tool=='codegraph' else sh([RW,str(d),'--recall='+q],d) if tool=='ripwire' else sh([CM,'search',q],d)
if __name__=='__main__':
    projects=[p.name for p in sorted((B/'work'/SET).iterdir())];out={}
    for tool in which:
        tot=collections.Counter();t0=time.time()
        for p in projects:
            d=copy(tool,p)
            if tool=='codegraph' and not (d/'.codegraph').exists():sh([CG,'init','.'],d)
            if not (B/f'keys/{p}.json').exists():continue
            key=Key(p);E,warn=edges(tool,d,key);by=collections.defaultdict(set)
            for (f,n,l),(g,m) in E:
                o=key.outer(f,re.split(r'\.|::',n)[-1],l)
                if o:by[g,re.split(r'\.|::',m)[-1]].add((f,o))
            c=collections.Counter()
            for k,x in key.m.items():
                q=x['req']-x['me'];g=by.get(k,set())-x['me'];L=x['lang']
                miss=q-g;bad=g-q-x['ok'];r=dict(req=len(q),hit=len(q&g),got=len(g),bad=len(bad),n=1,full=not miss and not bad,blind=bool(q and not q&g),silent=bool(q and not g and k not in warn))
                for a,b in r.items():c[L,a]+=b;tot[L,a]+=b;tot['all',a]+=b
                if os.environ.get('SHOW')==tool and (miss or bad) and SET=='dev':print('  ',p,*k,'MISS',sorted(miss)[:3],'BAD',sorted(bad)[:3])
            for L in('rust','python'):
                if c[L,'n']:print(f"{tool:10s}{p:10s}{L:7s} found {100*c[L,'hit']/max(c[L,'req'],1):5.1f}%  wrong {100*c[L,'bad']/max(c[L,'got'],1):5.1f}%  fully right {100*c[L,'full']/c[L,'n']:3.0f}%  blind {c[L,'blind']:3d}  silent {c[L,'silent']:3d}",flush=True)
        for L in('rust','python','all'):
            c=tot
            if c[L,'n']:print(f"{tool:10s}{'TOTAL':10s}{L:7s} found {100*c[L,'hit']/max(c[L,'req'],1):5.1f}%  wrong {100*c[L,'bad']/max(c[L,'got'],1):5.1f}%  fully right {100*c[L,'full']/c[L,'n']:3.0f}%  blind {c[L,'blind']:3d}  silent {c[L,'silent']:3d}",flush=True)
        s=collections.Counter();size=0
        for p,q,want in Q:
            d=copy(tool,p);doc='::' not in want[0];o=(askdoc if doc else ask)(tool,d,q).replace(q,'');size+=len(o)
            def has(t):return any((re.search(r'\b'+re.escape(w.split('::')[1])+r'\b',t) and w.split('::')[0].split('/')[-1] in t) if '::' in w else w in t for w in want)
            a,b=has(o[:2000]),has(o[:10000]);k='doc' if doc else 'code';s[k,500]+=a;s[k,2500]+=b;s[k,'n']+=1
            if os.environ.get('SHOWQ')==tool and SET=='dev':print('  ',p,q,'|',a,b)
        print(f"{tool:10s}SEARCH code {s['code',500]}/{s['code',2500]} of {s['code','n']}, documents {s['doc',500]}/{s['doc',2500]} of {s['doc','n']} (in 500 / 2500 tokens), mean answer {size//4//len(Q)} tokens; {time.time()-t0:.0f}s\n",flush=True)
