"""Round 18: Qwen3.5-4B, thinking on, working alone: with SCMT's tools and with text search and file reading. Rules: RULES18.md.
llm18.py dry       every run with a stand-in for the model, into a scratch folder: checks tools and questions
llm18.py queue     waits for round 17, checks thinking, then the 40 runs
llm18.py report"""
import json,math,subprocess,sys,tempfile,threading,time
from pathlib import Path
import llm9,llm11,llm13 as t,llm17
OUT=llm17.R17.parent/'results18';N='4b-think-alone'
def ready(ask,out):
    out.mkdir(parents=True,exist_ok=True);llm9.OUT=out;llm9.WORKERS=1;llm9.ask=ask;llm9.one=llm11.ONE;llm9.MODELS[N]=('Qwen3.5-4B',0,0)
    Q=[q for src in(llm11.easy,llm11.hard) for q in src() if q['pilot'] and q['id'] not in llm11.TWO];assert len(Q)==20,len(Q);llm9.questions=lambda:Q
    llm11.CTX=28000      # room for the talk; the server has 32768, the rest is spare because the count is an estimate
def dry():
    seen=[]
    def fake(model,msgs,tools,money,key,run):
        way=run.split('|')[2];names={x['function']['name'] for x in tools};k=sum(m['role']=='assistant' for m in msgs);t0=msgs[1]['content']
        if k==0:seen.append((way,tuple(sorted(names))))
        plan=([('search',{'query':'parse'})] if way=='scmt' else [('grep',{'pattern':'main'}),('list_files',{})])+[('answer',{'places':['a::b']})];n,g=plan[k]
        if msgs[-1]['role']=='tool':assert not msgs[-1]['content'].startswith('error'),msgs[-1]['content']
        return {'role':'assistant','content':'','tool_calls':[{'id':f'c{k}','type':'function','function':{'name':n,'arguments':json.dumps(g)}}]},1,1,0.,0,'dry'
    d=Path(tempfile.mkdtemp());ready(fake,d);llm9.run(N,'pilot',1,1,'');print(len(llm9.rows()),'runs',set(seen),'errors',sum(r['bad'] for r in llm9.rows()))
def queue():
    while subprocess.run(['systemctl','--user','is-active','-q','scmt-round17']).returncode==0:time.sleep(15)
    n=llm17.thinks(llm17.ON);print(time.strftime('%T'),'thinking text:',n,'characters',flush=True)
    if not n:print('thinking is not on, stopping here');return
    t.CTX=32768;ready(t.ask,OUT)
    p=subprocess.Popen([str(t.SERVER),'-m',str(t.FILES[llm17.ON]),'-ngl','99','-c','32768','-np','1','--host','127.0.0.1','--port','8080']+t.SETUPS[llm17.ON],stdout=(llm11.H/'work/server18.log').open('w'),stderr=subprocess.STDOUT)
    try:
        for _ in range(90):
            try:t.http(t.BASE+'/health',t=5);break
            except OSError:time.sleep(1)
        print(time.strftime('%T'),'== 40 runs',flush=True);llm9.run(N,'pilot',1,1,'');print(time.strftime('%T'),'card now',t.vram(),'MiB')
    finally:p.terminate();p.wait(30)
def report():
    llm9.OUT=OUT;R=llm9.rows();G={w:{r['q']:r for r in R if r['way']==w} for w in('scmt','text')};both=[q for q in G['scmt'] if q in G['text']];print(len(both),'of 20 questions done both ways')
    for w,name in(('scmt','SCMT tools'),('text','search and file reading')):
        g=[G[w][q] for q in both];c=[r for r in g if r['kind']=='callers'];k=len(g)
        if g:print(f"{name:24} right {sum(r['right'] for r in g)}/{k} | small projects {sum(r['right'] for r in g[:10])}/{len(g[:10])} large {sum(r['right'] for r in g[10:])}/{len(g[10:])} | callers found {sum(r['hit'] for r in c)}/{sum(r['need'] for r in c)} wrong {sum(r['wrong'] for r in c)} | no answer {sum(r['places'] is None for r in g)} | sec {sum(r['sec'] for r in g)/k:.1f} | tool calls {sum(r['calls']-r['used'].get('answer',0) for r in g)/k:.1f} (all {sum(r['calls']-r['used'].get('answer',0) for r in g)}, malformed {sum(r['bad'] for r in g)}) | read {sum(r['tin'] for r in g)/k:.0f} written {sum(r['tout'] for r in g)/k:.0f}")
    a=sum(G['scmt'][q]['right'] and not G['text'][q]['right'] for q in both);b=sum(G['text'][q]['right'] and not G['scmt'][q]['right'] for q in both);n=a+b
    if n:print(f'only SCMT right {a}, only search right {b}, chance of a split this uneven without a difference: {min(1,2*sum(math.comb(n,i) for i in range(max(a,b),n+1))/2**n):.3f}')
if __name__=='__main__':{'dry':dry,'queue':queue,'report':report}.get(sys.argv[1] if len(sys.argv)>1 else '',lambda:print(__doc__))()
