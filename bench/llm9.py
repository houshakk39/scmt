"""Round 9: does SCMT help an offline model? Rules: RULES9.md.
llm9.py questions                                    show the 60 questions (* = pilot), costs nothing
llm9.py selftest                                     everything against a fake model on this PC, costs nothing
llm9.py run MODEL pilot|full --stop DOLLARS [--repeats N]     PAID; finished runs are skipped
llm9.py report                                       results so far"""
import argparse,json,math,os,random,re,shutil,subprocess,sys,tempfile,threading,time,urllib.error,urllib.request
from collections import Counter,defaultdict
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
H=Path(__file__).resolve().parent;W=H/'work'
OUT=H/'results9';URL='https://openrouter.ai/api/v1/chat/completions';KEYFILE=Path.home()/'.config/openrouter/key'
MODELS={'qwen4':('qwen/qwen4-35b-a3b',.02,.15),'glimmer':('meta/muse-glimmer-1.5',.30,1.20)}   # dollars per 1M tokens in, out
SLACK=1.5          # providers dearer than 1.5 times these prices are refused, and the stop counts with this price
STEPS,CUT,MAXOUT,TEMP,WORKERS=15,16000,4000,.3,3

# ---------- questions
def questions():
    from questions8 import CODE
    Q=[];seen=Counter()
    for p,use,q,w in CODE:
        seen[p,use]+=1
        if use and seen[p,use]>1:continue
        Q.append(dict(id=f'find-{p}-{sum(seen[p,u] for u in(0,1))}',kind='find',dir=f'r8/p/{p}',q=q,want=w))
    r=random.Random(9)
    for p,d in [(p,'new5') for p in('httparse','semver','idna','packaging','tomlkit')]+[('gif','new'),('werkzeug','new'),('roxmltree','new3'),('handlebars','new3'),('soupsieve','new3')]:
        T=json.loads((H/'keys'/f'{p}.json').read_text())['T'];n=Counter((t['file'],t['name']) for t in T)
        ok=[t for t in T if 2<=len(t['callers'])<=8 and not t['unknown'] and sorted(t['callers'])==sorted(t['allowed']) and n[t['file'],t['name']]==1
            and not t['name'].startswith('__') and [t['file'],t['name']] not in t['callers']]
        for i,t in enumerate(r.sample(ok,2)):
            Q.append(dict(id=f'callers-{p}-{i+1}',kind='callers',dir=f'{d}/{p}',q=f"{t['name']} ({t['file']}, line {t['line']})",want=['::'.join(c) for c in t['callers']]))
    F=[q for q in Q if q['kind']=='find'];C=[q for q in Q if q['kind']=='callers']
    assert len(F)==40 and len(C)==20
    pilot={F[i]['id'] for i in(0,5,14,19,24,29,38)}|{C[i]['id'] for i in(0,7,14)}
    for q in Q:q['pilot']=q['id'] in pilot
    assert len(pilot)==10
    return Q

# ---------- tools
def fn(name,desc,props,req):return {'type':'function','function':{'name':name,'description':desc,'parameters':{'type':'object','properties':props,'required':req}}}
S={'type':'string'};I={'type':'integer'}
READ=fn('read_file','Lines of one file, with line numbers, at most 200 at a time.',{'file':S,'start':{**I,'description':'first line, default 1'},'end':I},['file'])
GREP=fn('grep','Search the text of all files with an extended regular expression. Gives file:line:text.',{'pattern':S,'glob':{**S,'description':'only files with such a name, for example *.py'},'ignore_case':{'type':'boolean'}},['pattern'])
LIST=fn('list_files','All files of the project.',{},[])
ANSWER=fn('answer','Give the final answer. This ends the task.',{'places':{'type':'array','items':S,'description':'each one as file::name, for example src/reader.rs::parse'}},['places'])
class Bad(Exception):pass
def inside(root,f):
    p=(root/str(f)).resolve()
    if not p.is_relative_to(root.resolve()):raise Bad('only files of this project can be read')
    if not p.is_file():raise Bad(f'no such file: {f}')
    return p
class Tools:
    """The tools of one run. SCMT runs as its own tool server, as it would for a real user."""
    def __init__(s,way,root):
        s.way,s.root,s.p=way,root,None
        if way=='scmt':
            s.p=subprocess.Popen([shutil.which('scmt') or 'scmt','mcp','--root',str(root)],stdin=subprocess.PIPE,stdout=subprocess.PIPE,stderr=subprocess.DEVNULL,text=True)
            s.rpc('initialize',{'protocolVersion':'2024-11-05','capabilities':{},'clientInfo':{'name':'llm9','version':'1'}});s.names={}
            L=[]
            for t in s.rpc('tools/list',{})['tools']:
                a=json.loads(json.dumps(t['inputSchema']));a['properties'].pop('project',None);s.names[t['name']]=a
                L.append(fn(t['name'],t['description'],a['properties'],a.get('required',[])))
            s.list=L+[READ,ANSWER]
        else:s.list=[GREP,LIST,READ,ANSWER]
        s.known={t['function']['name']:t['function']['parameters'] for t in s.list}
    def rpc(s,m,a):
        s.p.stdin.write(json.dumps({'jsonrpc':'2.0','id':1,'method':m,'params':a})+'\n');s.p.stdin.flush();r=json.loads(s.p.stdout.readline())
        if 'error' in r:raise Bad(str(r['error'].get('message')))
        return r['result']
    def close(s):
        if s.p:s.p.stdin.close();s.p.wait(20)
    def check(s,name,args):
        if name not in s.known:raise Bad(f'no tool named {name}')
        k=s.known[name]
        if not isinstance(args,dict):raise Bad('arguments must be an object')
        for r in k['required']:
            if r not in args:raise Bad(f'missing argument: {r}')
        for a in args:
            if a not in k['properties']:raise Bad(f'unknown argument: {a}')
    def call(s,name,a):
        if name=='read_file':
            L=inside(s.root,a['file']).read_text(errors='replace').split('\n');b=max(1,int(a.get('start') or 1));e=min(len(L),int(a.get('end') or b+199),b+199)
            return '\n'.join(f'{i}: {L[i-1][:300]}' for i in range(b,e+1))+(f'\n({len(L)} lines in the file)' if e<len(L) else '') if b<=len(L) else f'the file has {len(L)} lines'
        if name=='list_files' and not s.p:return '\n'.join(sorted(str(p.relative_to(s.root)) for p in s.root.rglob('*') if p.is_file() and not any(x.startswith('.') for x in p.relative_to(s.root).parts)))
        if name=='grep':
            c=['grep','-rnIE','--exclude-dir=.?*']+(['-i'] if a.get('ignore_case') else [])+([f"--include={a['glob']}"] if a.get('glob') else [])+['-e',str(a['pattern']),'.']
            r=subprocess.run(c,cwd=s.root,capture_output=True,text=True,errors='replace',timeout=20)
            if r.returncode>1:raise Bad(r.stderr.strip()[:300])
            return '\n'.join(l[2:302] for l in r.stdout.split('\n')) or 'nothing found'
        for v in a.values():
            if isinstance(v,str) and (v.startswith(('/','~')) or '..' in Path(v).parts):raise Bad('only files of this project can be read')
        r=s.rpc('tools/call',{'name':name,'arguments':a});return '\n'.join(c.get('text','') for c in r['content'])

# ---------- money
class Stop(Exception):pass
class Net(Exception):pass
class Money:
    """Every request is written down at once, so a crash or a second run cannot forget it."""
    def __init__(s,f,stop):
        s.f,s.stop,s.held,s.lock=f,stop,0.,threading.Lock();s.spent=sum(json.loads(l)['cost'] for l in f.read_text().splitlines()) if f.exists() else 0.
    def hold(s,x):
        with s.lock:
            if s.spent+s.held+x>s.stop:raise Stop(f'spending stop: ${s.spent:.4f} spent, ${s.held:.4f} under way, next request at most ${x:.4f}, stop ${s.stop:.2f}')
            s.held+=x
    def book(s,held,cost,**k):
        with s.lock:
            s.held-=held;s.spent+=cost
            with s.f.open('a') as o:o.write(json.dumps({'cost':cost,**k})+'\n')
def ask(model,msgs,tools,money,key,run):
    name,pi,po=MODELS[model]
    body={'model':name,'messages':msgs,'tools':tools,'temperature':TEMP,'max_tokens':MAXOUT,'usage':{'include':True},
          'provider':{'sort':'price','require_parameters':True,'max_price':{'prompt':pi*SLACK,'completion':po*SLACK}}}
    raw=json.dumps(body).encode();worst=(len(raw)/2*pi+MAXOUT*po)*SLACK/1e6     # 2 characters a token is on the safe side for code
    for i in range(4):
        money.hold(worst)
        try:
            with urllib.request.urlopen(urllib.request.Request(URL,raw,{'Authorization':'Bearer '+key,'Content-Type':'application/json'}),timeout=240) as r:d=json.load(r)
        except urllib.error.HTTPError as e:
            t=e.read().decode(errors='replace')[:300];money.book(worst,0,run=run,error=e.code)
            if e.code in(408,429,500,502,503,504) and i<3:time.sleep(PAUSE*2**i);continue
            raise Net(f'HTTP {e.code}: {t}')
        except (OSError,ValueError) as e:          # no answer: it may still be billed, so count the highest price
            money.book(worst,worst,run=run,error=type(e).__name__)
            if i<3:time.sleep(PAUSE*2**i);continue
            raise Net(type(e).__name__)
        u=d.get('usage') or {};c=u.get('cost');a,b=u.get('prompt_tokens',0),u.get('completion_tokens',0)
        if c is None:c=(a*pi+b*po)*SLACK/1e6 if a else worst
        money.book(worst,c,run=run,tokens=[a,b],provider=d.get('provider'))
        if d.get('choices') and not d['choices'][0].get('error'):return d['choices'][0]['message'],a,b,c,(u.get('prompt_tokens_details') or {}).get('cached_tokens') or 0,d.get('provider')
        if i<3:time.sleep(PAUSE*2**i)
    raise Net('no usable reply: '+str(d.get('error') or (d.get('choices') or [{}])[0].get('error'))[:300])
PAUSE=3

# ---------- one run
RULE='''You answer one question about the source code in a project folder. Use the tools to find out; do not answer from memory.
Finish by calling the tool answer. You have at most %d steps.'''%STEPS
def prompt(q):
    if q['kind']=='find':return f"Where is the code that does this: {q['q']}?\nGive the function or type that does it. If you are not sure, give up to 3 places, best first."
    return f"Which functions call {q['q']} directly?\nGive every function that does, tests included, and no others. Leave out calls that stand outside any function. If a call is in a function nested in another function, give the outer function."
def norm(x):
    f,_,n=str(x).strip().strip('`').partition('::');return re.sub(r'^\./','',f.strip()),re.split(r'::|\.|#',n.strip().removesuffix('()'))[-1].strip()
def same(a,w):return a[1]==w[1] and (a[0]==w[0] or a[0].endswith('/'+w[0]) or (a[0]!='' and w[0].endswith('/'+a[0])))
def score(q,places):
    A=list(dict.fromkeys(map(norm,places)));V=list(map(norm,q['want']))
    if q['kind']=='find':return dict(right=any(same(a,w) for a in A[:3] for w in V),first=bool(A) and any(same(A[0],w) for w in V))
    hit=sum(any(same(a,w) for a in A) for w in V);wrong=sum(not any(same(a,w) for w in V) for a in A);return dict(right=hit==len(V) and not wrong,hit=hit,need=len(V),wrong=wrong)
LAST_ONLY=False   # from round 24: at the last step only `answer` is offered, both ways
def one(model,q,way,rep,money,key):
    rid=f"{model}|{q['id']}|{way}|{rep}";T=Tools(way,W/q['dir']);t0=time.time()
    M=[{'role':'system','content':RULE},{'role':'user','content':prompt(q)}]
    r=dict(run=rid,model=model,q=q['id'],kind=q['kind'],way=way,rep=rep,steps=0,calls=0,bad=0,tin=0,tout=0,cached=0,cost=0.,places=None,used=Counter(),providers=[])
    try:
        for step in range(STEPS):
            m,a,b,c,ch,prov=ask(model,M,[ANSWER] if LAST_ONLY and step==STEPS-1 else T.list,money,key,rid);r['steps']+=1;r['tin']+=a;r['tout']+=b;r['cost']+=c;r['cached']+=ch
            if prov not in r['providers']:r['providers'].append(prov)
            tc=m.get('tool_calls') or [];M.append({k:v for k,v in m.items() if k in('role','content','tool_calls','reasoning_details') and v is not None})
            M[-1].setdefault('content','')
            left=STEPS-step-1;note=f'\n(last step: call answer now)' if left==1 else ''
            if not tc:M.append({'role':'user','content':'Call a tool, or finish by calling the tool answer.'+note});continue
            for x in tc:
                n=x['function'].get('name');r['calls']+=1;r['used'][n]+=1
                try:
                    try:g=json.loads(x['function'].get('arguments') or '{}')
                    except ValueError:raise Bad('arguments are not valid JSON')
                    T.check(n,g)
                    if n=='answer':
                        if not isinstance(g['places'],list):raise Bad('places must be a list')
                        r['places']=[str(p) for p in g['places']];break
                except Bad as e:r['bad']+=1;o=f'error: {e}'
                else:
                    try:o=T.call(n,g)
                    except (Bad,ValueError,TypeError,subprocess.TimeoutExpired) as e:o=f'error: {e}'      # a wrong file or pattern is a normal mistake, not a malformed call
                if len(o)>CUT:o=o[:CUT]+'\n(cut here: ask for less)'
                M.append({'role':'tool','tool_call_id':x.get('id'),'content':o+note})
            if r['places'] is not None:break
    finally:T.close()
    r.update(score(q,r['places'] or []));r['sec']=round(time.time()-t0,1);r['used']=dict(r['used']);return r,M

# ---------- many runs
def rows():return [json.loads(l) for l in (OUT/'runs.jsonl').read_text().splitlines()] if (OUT/'runs.jsonl').exists() else []
def run(model,part,stop,repeats,key):
    (OUT/'talk').mkdir(parents=True,exist_ok=True);money=Money(OUT/'money.jsonl',stop);done={r['run'] for r in rows()};lock=threading.Lock();halt=[];lost=[]
    J=[(q,w,i) for i in range(repeats) for q in questions() if part=='full' or q['pilot'] for w in('scmt','text')]
    J=[j for j in J if f"{model}|{j[0]['id']}|{j[1]}|{j[2]}" not in done];print(f'{len(J)} runs to do, ${money.spent:.4f} spent so far in all, stop at ${stop:.2f}',flush=True)
    def go(j):
        if halt:return
        try:r,M=one(model,*j,money,key)
        except Stop as e:halt.append(str(e));return
        except Net as e:
            lost.append(str(e));print('  not counted:',j[0]['id'],j[1],e,flush=True)
            if len(lost)>=5 or re.match(r'HTTP 40[0-3]',str(e)):halt.append('too many failed requests')
            return
        with lock:
            with (OUT/'runs.jsonl').open('a') as o:o.write(json.dumps(r)+'\n')
            (OUT/'talk'/(r['run'].replace('|','_')+'.json')).write_text(json.dumps(M,indent=1))
            print(f"  {'right' if r['right'] else 'wrong' if r['places'] is not None else 'NO ANSWER':9} {r['way']} {r['q']:24} steps {r['steps']:2} tokens {r['tin']+r['tout']:7} ${r['cost']:.4f} {r['sec']} s",flush=True)
    with ThreadPoolExecutor(WORKERS) as X:
        for f in [X.submit(go,j) for j in J]:f.result()
    if halt:print('STOPPED:',halt[0])
    print(f'spent in all: ${money.spent:.4f}');return halt
def report():
    R=rows();n=len(questions())
    for model in MODELS:
        G=defaultdict(list)
        for r in R:
            if r['model']==model:G[r['way']].append(r)
        if not G:continue
        both={(r['q'],r['rep']) for r in G['scmt']}&{(r['q'],r['rep']) for r in G['text']};print(f'\n{MODELS[model][0]}: {len(both)} pairs of runs')
        if not both:continue
        P={};K={};Tk={}
        for way in('scmt','text'):
            g=[r for r in G[way] if (r['q'],r['rep']) in both];pct=lambda v:100*sum(r['right'] for r in v)/len(v) if v else math.nan
            P[way]=pct(g);K[way]={k:pct([r for r in g if r['kind']==k]) for k in('find','callers')};Tk[way]=sum(r['tin']+r['tout'] for r in g)/len(g)
            c=[r for r in g if r['kind']=='callers'];need=sum(r['need'] for r in c) or 1
            print(f"  {way}: right {sum(r['right'] for r in g)}/{len(g)} ({P[way]:.0f} %), find {K[way]['find']:.0f} %, callers {K[way]['callers']:.0f} % (found {sum(r['hit'] for r in c)}/{need}, wrong {sum(r['wrong'] for r in c)}) | a run: {sum(r['steps'] for r in g)/len(g):.1f} steps, {sum(r['tin'] for r in g)/len(g):.0f} tokens in ({100*sum(r['cached'] for r in g)/max(1,sum(r['tin'] for r in g)):.0f} % cached), {sum(r['tout'] for r in g)/len(g):.0f} out, ${sum(r['cost'] for r in g)/len(g):.5f}, {sum(r['sec'] for r in g)/len(g):.0f} s")
        g=[r for w in G for r in G[w]];end=100*sum(r['places'] is not None for r in g)/len(g);bad=100*sum(r['bad'] for r in g)/max(1,sum(r['calls'] for r in g))
        print(f"  can use the tools: {'yes' if end>=80 and bad<=10 else 'NO'} ({end:.0f} % of runs answered, {bad:.1f} % malformed calls)")
        reps=len({r['rep'] for r in g});full=len(both)==n*3;cost=sum(r['cost'] for r in g)/len(both)
        print(f"  expected cost: 60 questions once ${cost*60:.2f}, three times ${cost*180:.2f}")
        a=P['scmt']-P['text'];b=Tk['scmt']/Tk['text'];c=min((K['scmt'][k]-K['text'][k] for k in K['scmt'] if not math.isnan(K['scmt'][k]+K['text'][k])),default=0)
        print(f"  marks ({'full test' if full else 'NOT the full test: a first indication only'}): 1. right {a:+.0f} points {'pass' if a>=10 else 'fail'} | 2. tokens {b:.2f} times {'pass' if b<=.7 else 'fail'} | 3. worst kind {c:+.0f} points {'pass' if c>=-5 else 'fail'}")
    if (OUT/'money.jsonl').exists():print(f"\nspent in all: ${Money(OUT/'money.jsonl',0).spent:.4f}")

# ---------- fake model
def selftest():
    global OUT,URL,PAUSE
    from http.server import BaseHTTPRequestHandler,ThreadingHTTPServer
    Q=questions();byq={prompt(q):q for q in Q};n=Counter();lk=threading.Lock();mode=['good'];seen=[]
    class F(BaseHTTPRequestHandler):
        def log_message(s,*a):pass
        def do_POST(s):
            b=json.loads(s.rfile.read(int(s.headers['Content-Length'])));q=byq[b['messages'][1]['content']];k=sum(m['role']=='assistant' for m in b['messages']);names=[t['function']['name'] for t in b['tools']]
            with lk:n['all']+=1;x=n['all'];seen.append((s.headers['Authorization'],b))
            if mode[0]=='flaky' and x%3==0:s.send_response(503);s.end_headers();s.wfile.write(b'busy');return
            if mode[0]=='nocredit':s.send_response(402);s.end_headers();s.wfile.write(b'no credit');return
            c=lambda f,a:{'role':'assistant','content':None,'tool_calls':[{'id':f'c{k}','type':'function','function':{'name':f,'arguments':a if isinstance(a,str) else json.dumps(a)}}]}
            if mode[0]=='silent':m={'role':'assistant','content':'hm'}
            elif k==0:m=c('search',{'query':q['q']}) if 'search' in names else c('grep',{'pattern':'('})
            elif k==1:m=c('read_file',{'file':'../../../../../../../../../../etc/passwd'})
            elif k==2:m=c('outline',{'file':'/etc/passwd'}) if 'search' in names else c('list_files',{})
            elif k==3:m=c('read_file','{broken')
            else:m=c('answer',{'places':q['want'] if 'search' in names else ['nowhere.py::nothing']})
            o=json.dumps({'provider':'fake','choices':[{'message':m}],'usage':{'prompt_tokens':1000,'completion_tokens':100,'cost':.001}}).encode()
            s.send_response(200);s.end_headers();s.wfile.write(o)
    for q in Q:          # both ways must really be able to reach the right place
        a,b=Tools('text',W/q['dir']),Tools('scmt',W/q['dir'])
        for f,name in map(norm,q['want']):
            for g in({},{'glob':'*'+Path(f).suffix},{'glob':Path(f).name}):assert any(l.startswith(f+':') for l in a.call('grep',{'pattern':r'\b'+name+r'\b',**g}).split('\n')),('grep',q['id'],f,name,g)
            assert f in a.call('list_files',{}).split('\n') and name in b.call('outline',{'file':f,'limit':5000}),('list or outline',q['id'],f,name)
        a.close();b.close()
    sv=ThreadingHTTPServer(('127.0.0.1',0),F);threading.Thread(target=sv.serve_forever,daemon=True).start();old=(OUT,URL,PAUSE);URL=f'http://127.0.0.1:{sv.server_port}';PAUSE=.01
    try:
        with tempfile.TemporaryDirectory() as t:
            def fresh(name,m):
                global OUT
                OUT=Path(t)/name;mode[0]=m;n.clear();seen.clear()
            fresh('good','good');assert not run('qwen4','full',5,1,'FAKE');R=rows();assert len(R)==120
            assert all(r['right']==(r['way']=='scmt') and r['bad']==1 and r['steps']==5 for r in R),'scores'
            talk=''.join(p.read_text() for p in (OUT/'talk').iterdir());assert 'root:x' not in talk and talk.count('only files of this project')>=120,'a model could read outside the project'
            assert 'FAKE' not in talk+(OUT/'runs.jsonl').read_text()+(OUT/'money.jsonl').read_text(),'key saved'
            assert not any('project' in t['function']['parameters']['properties'] for _,b in seen for t in b['tools'])
            assert abs(Money(OUT/'money.jsonl',9).spent-.6)<1e-9;k=n['all'];run('qwen4','full',5,1,'FAKE');assert n['all']==k,'finished runs were run again';report()
            fresh('flaky','flaky');run('qwen4','pilot',5,1,'FAKE');assert len(rows())==20
            fresh('silent','silent');run('qwen4','pilot',5,1,'FAKE');assert len(rows())==20 and all(r['places'] is None and not r['right'] and r['steps']==STEPS for r in rows())
            fresh('stop','good');assert run('glimmer','full',.05,1,'FAKE');s=Money(OUT/'money.jsonl',9).spent;assert 0<s<=.05,s
            fresh('nocredit','nocredit');assert run('qwen4','full',5,1,'FAKE');assert n['all']<=WORKERS*2 and not rows()
        q=dict(kind='callers',want=['a/x.py::f','a/x.py::g'])
        assert score(q,['a/x.py::K.f','./a/x.py::g()'])['right'] and not score(q,['a/x.py::f'])['right'] and not score(q,['a/x.py::f','a/x.py::g','b.py::h'])['right'] and not score(q,[])['right']
        q=dict(kind='find',want=['src/lib.rs::check_loop']);assert score(q,['src/lib.rs::IntoIter::check_loop'])['right'] and not score(q,['a::b','c::d','e::f','src/lib.rs::check_loop'])['right'] and not score(q,['src/lib.rs'])['right']
    finally:OUT,URL,PAUSE=old;sv.shutdown()
    print('\nselftest: all good, nothing spent')

if __name__=='__main__':
    sys.path.insert(0,str(H));A=argparse.ArgumentParser(description=__doc__,formatter_class=argparse.RawDescriptionHelpFormatter);U=A.add_subparsers(dest='do',required=True)
    for c in('questions','selftest','report'):U.add_parser(c)
    r=U.add_parser('run');r.add_argument('model',choices=MODELS);r.add_argument('part',choices=['pilot','full']);r.add_argument('--stop',type=float,required=True);r.add_argument('--repeats',type=int,default=1);a=A.parse_args()
    if a.do=='questions':
        for q in questions():print('*' if q['pilot'] else ' ',q['id'],'|',q['q'],'|',len(q['want']))
    elif a.do=='run':sys.exit(bool(run(a.model,a.part,a.stop,a.repeats,KEYFILE.read_text().strip())))
    else:globals()[a.do]()
