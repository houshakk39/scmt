"""Round 20: Qwen3.5-4B, thinking on, working alone, with SCMT and without, the 98 questions round 18 did not use. Rules: RULES20.md.
llm20.py dry       every run with a stand-in for the server, into a scratch folder
llm20.py queue     checks SCMT and thinking, then the runs that are not done yet
llm20.py report"""
import collections,hashlib,json,math,statistics as S,subprocess,sys,tempfile,time
from pathlib import Path
import llm9,llm11,llm13 as t,llm17
OUT=llm17.R17.parent/'results20';N='4b-think-alone';EXE=Path.home()/'llm-ab/scmt-r20/scmt';SHA='fda78cc3ee3398066905da841a13732238996255caf43115a1193964fcfd7461'
HTTP=t.http;NOW=['']
def http(url,b=None,**k):
    d=HTTP(url,b,**k) if b is not None else HTTP(url,**k)
    if b is not None:
        c=d['choices'][0];m=c['message']
        with (llm9.OUT/'thinking.jsonl').open('a') as f:f.write(json.dumps(dict(run=NOW[0],thinking=m.get('reasoning_content') or '',text=m.get('content') or '',calls=[x['function'] for x in m.get('tool_calls') or []],end=c.get('finish_reason')))+'\n')
    return d
def ask(model,msgs,tools,money,key,run):NOW[0]=run;return t.ask(model,msgs,tools,money,key,run)
def ready(out):
    assert hashlib.sha256(EXE.read_bytes()).hexdigest()==SHA,'not the frozen SCMT'
    llm9.shutil.which=lambda _:str(EXE);out.mkdir(parents=True,exist_ok=True);t.http=http;t.CTX=32768;llm11.CTX=28000
    llm9.OUT=out;llm9.WORKERS=1;llm9.ask=ask;llm9.one=llm11.ONE;llm9.MODELS[N]=('Qwen3.5-4B',0,0)
    Q=[q for src in(llm11.easy,llm11.hard) for q in src() if not q['pilot'] and q['id'] not in llm11.TWO];assert len(Q)==98==len({q['id'] for q in Q}),len(Q)
    used={json.loads(l)['q'] for l in (llm17.R17.parent/'results18/runs.jsonl').open()};assert not used&{q['id'] for q in Q};llm9.questions=lambda:Q
def dry():
    global HTTP
    seen=collections.Counter()
    def fake(url,b,**k):
        names={x['function']['name'] for x in b['tools']};n=sum(m['role']=='assistant' for m in b['messages']);seen[tuple(sorted(names))]+=n==0;assert b['max_tokens']==2000 and b['temperature']==.3 and 'secret thought' not in json.dumps(b['messages'])
        if b['messages'][-1]['role']=='tool':assert not b['messages'][-1]['content'].startswith('error'),b['messages'][-1]['content']
        f,g=[('search',{'query':'parse'}) if 'callers' in names else ('grep',{'pattern':'main'}),('answer',{'places':['a::b']})][n]
        return dict(choices=[dict(finish_reason='tool_calls',message=dict(role='assistant',content='',reasoning_content='secret thought',tool_calls=[dict(id='x',type='function',function=dict(name=f,arguments=json.dumps(g)))]))],usage=dict(prompt_tokens=1,completion_tokens=1))
    HTTP=fake;d=Path(tempfile.mkdtemp());ready(d);llm9.run(N,'full',1,1,'');R=llm9.rows();T=[json.loads(l) for l in (d/'thinking.jsonl').open()]
    print(len(R),'runs',{w:sum(r['way']==w for r in R) for w in('scmt','text')},'malformed',sum(r['bad'] for r in R),'| thinking saved for',sum(x['thinking']=='secret thought' for x in T),'of',sum(r['steps'] for r in R),'steps, runs named',len({x['run'] for x in T}));print(dict(seen));report(d)
def queue():
    ready(OUT);t.http=HTTP;n=llm17.thinks(llm17.ON);t.http=http;print(time.strftime('%T'),'thinking text:',n,'characters',flush=True)
    if not n:print('thinking is not on, stopping here');return
    p=subprocess.Popen([str(t.SERVER),'-m',str(t.FILES[llm17.ON]),'-ngl','99','-c','32768','-np','1','--host','127.0.0.1','--port','8080']+t.SETUPS[llm17.ON],stdout=(llm11.H/'work/server20.log').open('w'),stderr=subprocess.STDOUT)
    try:
        for _ in range(90):
            try:t.http(t.BASE+'/health',t=5);break
            except OSError:time.sleep(1)
        halt=llm9.run(N,'full',1,1,'')
        if not halt and len(llm9.rows())<196:llm9.run(N,'full',1,1,'')      # failed requests once more
        print(time.strftime('%T'),len(llm9.rows()),'of 196 runs done')
    finally:p.terminate();p.wait(30)
def report(out=OUT):
    llm9.OUT=out;R=llm9.rows();G={w:{r['q']:r for r in R if r['way']==w} for w in('scmt','text')};both=[q for q in G['scmt'] if q in G['text']];small={q['id'] for q in llm11.easy()}
    print(len(both),'of 98 questions done both ways','' if len(both)==98 else '- UNFINISHED, no marks')
    for w,name in(('scmt','SCMT tools'),('text','search and file reading')):
        g=[G[w][q] for q in both];c=[r for r in g if r['kind']=='callers'];k=len(g) or 1;part=lambda f:f"{sum(r['right'] for r in g if f(r))}/{sum(1 for r in g if f(r))}"
        print(f"{name:24} right {part(lambda r:1)} | small {part(lambda r:r['q'] in small)} large {part(lambda r:r['q'] not in small)} | where {part(lambda r:r['kind']!='callers')} who calls {part(lambda r:r['kind']=='callers')} | callers found {sum(r['hit'] for r in c)}/{sum(r['need'] for r in c)} wrong {sum(r['wrong'] for r in c)} | no answer {sum(r['places'] is None for r in g)} | sec {sum(r['sec'] for r in g)/k:.1f} median {S.median([r['sec'] for r in g] or [0]):.1f} | tool calls {sum(r['calls']-r['used'].get('answer',0) for r in g)/k:.1f} malformed {sum(r['bad'] for r in g)} | tokens {sum(r['tin']+r['tout'] for r in g)/k:.0f}")
    a=sum(G['scmt'][q]['right'] and not G['text'][q]['right'] for q in both);b=sum(G['text'][q]['right'] and not G['scmt'][q]['right'] for q in both);n=a+b;p=min(1,2*sum(math.comb(n,i) for i in range(max(a,b),n+1))/2**n);print(f'only SCMT right {a}, only search right {b}, chance {p:.4f}')
    if len(both)==98:print('useful:',{w:sum(r['right'] for r in G[w].values())>=79 for w in G},'| SCMT 10 points ahead:',a-b>=10,'| better without reservation:',a-b>=10 and p<.05)
if __name__=='__main__':{'dry':dry,'queue':queue,'report':report}.get(sys.argv[1] if len(sys.argv)>1 else '',lambda:print(__doc__))()
