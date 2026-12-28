"""Round 11: the two tiny models on this PC, through Ollama. Rules: RULES11.md. Costs nothing, nothing leaves the PC.
Same questions as rounds 9 and 10, same tools, steps and scoring as llm9.py; only the talk with the model differs.
llm11.py demo MODEL                 one question on the demo firmware, not a test question
llm11.py run MODEL easy|hard|handed [--pilot]     finished runs are skipped
llm11.py check                      free check of the changed parts
llm11.py report"""
import argparse,json,re,sys,time,urllib.request,math
from collections import defaultdict
from pathlib import Path
H=Path(__file__).resolve().parent;sys.path.insert(0,str(H))
import llm9
easy=llm9.questions
import llm10
hard=llm10.questions
URL='http://127.0.0.1:11434/api/chat';CTX=16384;MAXOUT=2000
MODELS={'qwen3':'qwen3:1.7b','coder':'qwen2.5-coder:3b'}
llm9.CUT=6000;llm9.WORKERS=1;ROOT=H/'results11';EXTRA={};VERSION=None      # the Ollama version, written down with every step; steps without it: 0.13.5
import fnmatch,subprocess
class Tools(llm9.Tools):
    """grep repaired: a filter with a path works. In rounds 9 and 10 it silently found nothing."""
    def call(s,name,a):
        g=str(a.get('glob') or '') if name=='grep' else ''
        if '/' not in g:return super().call(name,a)
        g=re.sub(r'^(\./|/)+','',g);pat=g.replace('**/','*')+('*' if g.endswith('/') else '')
        F=[f for f in super().call('list_files',{}).split('\n') if f==g or fnmatch.fnmatch(f,pat) or fnmatch.fnmatch(f,'*/'+pat) or f.startswith(g.rstrip('/')+'/')]
        if not F:return f'no file matches the glob {g}'
        out=[]
        for i in range(0,len(F),500):
            r=subprocess.run(['grep','-nIHE']+(['-i'] if a.get('ignore_case') else [])+['-e',str(a['pattern']),'--']+F[i:i+500],cwd=s.root,capture_output=True,text=True,errors='replace',timeout=20)
            if r.returncode>1:raise llm9.Bad(r.stderr.strip()[:300])
            out+=r.stdout.split('\n')[:-1]
        return '\n'.join(l[:300] for l in out) or 'nothing found'
llm9.Tools=Tools
def written(text,names):
    """Tool calls a model wrote as text instead of using the call format: counted as calls, for both ways alike."""
    out=[];d=json.JSONDecoder();i=0
    while (i:=text.find('{',i))>=0:
        try:o,e=d.raw_decode(text,i)
        except ValueError:i+=1;continue
        if isinstance(o,dict) and o.get('name')=='answer' and isinstance(o.get('arguments'),list):       # the list itself instead of {places: list}
            L=o['arguments'];out.append(('answer',{'places':[y for x in L for y in (x if isinstance(x,list) else [x])]}));i=e;continue
        if isinstance(o,dict) and o.get('name') in names and isinstance(o.get('arguments',o.get('parameters')),dict):out.append((o['name'],o.get('arguments',o.get('parameters'))))
        i=e
    return out
def fit(msgs,tools):
    """Ollama silently drops the oldest messages, the question too. So the oldest tool results are blanked here first."""
    m=[dict(x) for x in msgs];size=lambda:(len(json.dumps(m))+len(json.dumps(tools)))/2.8
    for x in m[:-1]:
        if size()<CTX-MAXOUT:break
        if x['role']=='tool':x['content']='(old result removed to save room)'
    return m
def ask(model,msgs,tools,money,key,run):
    M=[]
    for x in fit(msgs,tools):
        y={'role':x['role'],'content':x.get('content') or ''}
        if x.get('tool_calls'):y['tool_calls']=[{'function':{'name':c['function']['name'],'arguments':json.loads(c['function']['arguments'])}} for c in x['tool_calls']]
        M.append(y)
    b={'model':MODELS[model],'messages':M,'tools':tools,'stream':False,'keep_alive':'10m','options':{'temperature':llm9.TEMP,'num_ctx':CTX,'num_predict':MAXOUT,**EXTRA}}
    for i in range(3):
        try:
            with urllib.request.urlopen(urllib.request.Request(URL,json.dumps(b).encode(),{'Content-Type':'application/json'}),timeout=1800) as r:d=json.load(r);break
        except (OSError,ValueError) as e:
            t=e.read().decode(errors='replace')[:200] if hasattr(e,'read') else type(e).__name__
            if i==2:raise llm9.Net(t)
            time.sleep(3)
    m=d['message'];tc=[(c['function']['name'],c['function'].get('arguments') or {}) for c in m.get('tool_calls') or []];text=0
    if not tc:tc=written(m.get('content') or '',{t['function']['name'] for t in tools});text=len(tc)
    a,o=d.get('prompt_eval_count',0),d.get('eval_count',0)
    with (llm9.OUT/'steps.jsonl').open('a') as f:f.write(json.dumps(dict(run=run,ollama=VERSION,tin=a,tout=o,as_text=text,sec=round(d.get('total_duration',0)/1e9,1),cut=d.get('done_reason')=='length'))+'\n')
    out={'role':'assistant','content':(m.get('content') or '') if not text else ''}
    if tc:out['tool_calls']=[{'id':f'c{i}','type':'function','function':{'name':n,'arguments':json.dumps(g)}} for i,(n,g) in enumerate(tc)]
    return out,a,o,0.,0,'this PC'
llm9.ask=ask
def version():
    with urllib.request.urlopen(URL.replace('/api/chat','/api/version'),timeout=20) as r:return json.load(r)['version']
TWO=set(llm10.DROPPED)
def split(q):
    m=re.match(r'(\S+) \((.+), line (\d+)\)$',q['q']);return m[1],m[2]
def handed(q,way):
    """What the program looks up for the model."""
    n,f=split(q);T=Tools(way,llm9.W/q['dir'])
    try:o=T.call('callers',{'name':f'{f}::{n}'}) if way=='scmt' else T.call('grep',{'pattern':rf'\b{n}\b'})
    finally:T.close()
    return o if len(o)<=llm9.CUT else o[:llm9.CUT]+'\n(cut here)'
def program(o):
    """SCMT's own answer taken over without a model: the confirmed callers only, not the unsure places listed before them."""
    P=[];on=False
    for l in o.split('\n'):
        if re.search(r' — \d+ callers?$',l):on=True
        elif on and (m:=re.match(r'  (\S+?):\d+(?:,\d+)* (\S+)',l)):P.append(m[1]+'::'+m[2])
    return P
def one_handed(model,q,way,rep,money,key):
    rid=f"{model}|{q['id']}|{way}|{rep}";t0=time.time();o=handed(q,way);what='the answer of the code map SCMT to "callers"' if way=='scmt' else 'every line of the project with this name (file:line:text)'
    M=[{'role':'system','content':'You answer one question about source code. The information you need is given. Finish by calling the tool answer.'},
       {'role':'user','content':llm9.prompt(q)+f'\n\nThis is {what}:\n\n{o}\n\nNow call the tool answer with every caller, each one as file::name.'}]
    r=dict(run=rid,model=model,q=q['id'],kind='callers',way=way,rep=rep,steps=0,calls=0,bad=0,tin=0,tout=0,cached=0,cost=0.,places=None)
    for step in range(3):
        m,a,b,*_=ask(model,M,[llm9.ANSWER],money,key,rid);r['steps']+=1;r['tin']+=a;r['tout']+=b;M.append(m);tc=m.get('tool_calls') or []
        for x in tc:
            r['calls']+=1;g=json.loads(x['function']['arguments'])
            if x['function']['name']=='answer' and isinstance(g.get('places'),list):r['places']=[str(p) for p in g['places']];break
            r['bad']+=1
        if r['places'] is not None:break
        M=M[:2]+[{'role':'user','content':'Call the tool answer with {"places": ["file::name", ...]}.'}]
    r.update(llm9.score(q,r['places'] or []));r['sec']=round(time.time()-t0,1);return r,M
ONE=llm9.one
def run(model,part,pilot,repeats=1):
    global VERSION;VERSION=version()
    llm9.OUT=ROOT/part;llm9.OUT.mkdir(parents=True,exist_ok=True);src=easy if part=='easy' else hard
    llm9.questions=lambda:[q for q in src() if q['id'] not in TWO];llm9.one=one_handed if part=='handed' else ONE
    return llm9.run(model,'pilot' if pilot else 'full',1,repeats,'')
def rows(part):
    f=ROOT/part/'runs.jsonl';return [json.loads(l) for l in f.read_text().splitlines()] if f.exists() else []
def report():
    for part in('easy','hard','handed'):
        R=rows(part)
        for m in MODELS:
            for w in('scmt','text'):
                g=[r for r in R if r['model']==m and r['way']==w]
                if g:print(f"{part:7}{m:6}{w:5} right {sum(r['right'] for r in g)}/{len(g)} | callers found {sum(r.get('hit',0) for r in g)}/{sum(r.get('need',0) for r in g)} wrong {sum(r.get('wrong',0) for r in g)} | no answer {sum(r['places'] is None for r in g)} | steps {sum(r['steps'] for r in g)/len(g):.1f} tokens {sum(r['tin']+r['tout'] for r in g)/len(g):.0f} sec {sum(r['sec'] for r in g)/len(g):.0f}")
    Q=[q for q in hard() if q['id'] not in TWO];P=[llm9.score(q,program(handed(q,'scmt'))) for q in Q]
    print(f"handed, program without a model: right {sum(p['right'] for p in P)}/{len(P)} | callers found {sum(p['hit'] for p in P)}/{sum(p['need'] for p in P)} wrong {sum(p['wrong'] for p in P)}")
def check():
    q=[q for q in hard() if q['id']=='common-tokio-6'][0];T=Tools('text',llm9.W/q['dir']);n=lambda g:len(T.call('grep',{'pattern':'local_addr','glob':g}).split('\n'))
    a=[n(g) for g in('stream.rs','src/net/tcp/stream.rs','./src/net/tcp/stream.rs','src/net/**/*.rs','src/net/','src/net/tcp')];print('lines per filter',a);assert min(a)>1 and a[1]==a[2]
    assert T.call('grep',{'pattern':'x','glob':'no/such.rs'}).startswith('no file')
    assert written('x {"name": "answer", "arguments": [["a::b"]]}',{'answer'})==[('answer',{'places':['a::b']})]==written('{"name":"answer","arguments":{"places":["a::b"]}}',{'answer'})
    assert written('{"name":"rm","arguments":{}} {bad',{'answer'})==[]
    L=[len(handed(q,w)) for q in hard() for w in('scmt','text')];print('handed text: longest scmt',max(L[::2]),'text',max(L[1::2]),'| cut:',sum(x>llm9.CUT for x in L[::2]),sum(x>llm9.CUT for x in L[1::2]));print(handed(q,'scmt')[:500]);print(program(handed(q,'scmt')),q['want'])
if __name__=='__main__':
    A=argparse.ArgumentParser(description=__doc__,formatter_class=argparse.RawDescriptionHelpFormatter);U=A.add_subparsers(dest='do',required=True)
    d=U.add_parser('demo');d.add_argument('model',choices=MODELS)
    r=U.add_parser('run');r.add_argument('model',choices=MODELS);r.add_argument('part',choices=['easy','hard','handed']);r.add_argument('--pilot',action='store_true');U.add_parser('report');U.add_parser('check');a=A.parse_args()
    if a.do=='run':sys.exit(bool(run(a.model,a.part,a.pilot)))
    if a.do in('report','check'):sys.exit(globals()[a.do]())
    if a.do!='demo':sys.exit()
    llm9.OUT=Path('/tmp/claude-1000/s/669129878880/scratchpad/demo11');llm9.OUT.mkdir(parents=True,exist_ok=True)
    q=dict(id='demo',kind='callers',dir='../../brag-output/work/demo',q='motor_stop (Core/Src/motor.c, line 9)',want=['Core/Src/battery.c::battery_check','Core/Src/fault.c::fault_report','Core/Src/stm32f4xx_it.c::EXTI0_IRQHandler'])
    for way in('scmt','text'):
        r,M=llm9.one(a.model,q,way,0,None,'');print({k:r[k] for k in('way','right','hit','wrong','steps','calls','bad','tin','tout','places','sec','used')})
        for m in M[2:]:print('   ',m['role'],'|',str(m.get('content'))[:160].replace('\n','⏎'),'|',[(c['function']['name'],c['function']['arguments'][:140]) for c in m.get('tool_calls',[])] or '')
