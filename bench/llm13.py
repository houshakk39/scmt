"""Round 13: Qwen3.5-2B in llama-server with a TurboQuant cache against Ollama. Rules: RULES13.md. Questions, prompt and scoring come unchanged
from llm11.py; only the talk with the server differs.
llm13.py smoke SETUP...      uncounted demo question, card memory, speed
llm13.py run SETUP...        the 58 questions; finished ones are skipped
llm13.py report"""
import json,os,subprocess,sys,threading,time,urllib.request
from pathlib import Path
import llm9,llm11,llm12,soft11
OUT=llm11.H/'results13';AB=Path.home()/'llm-ab';SERVER=AB/'src/build/bin/llama-server';BIG=AB/'models/Qwen3.5-2B-Q4_K_M.gguf';SMALL=AB/'models/Qwen3.5-0.8B-Q4_K_M.gguf'
CTX=int(os.environ.get('CTX','32768'));TQ=['-ctk','q8_0','-ctv','turbo3']
SPEC=['-md',str(SMALL),'-ngld','99','--spec-type','draft-simple']+os.environ.get('SPEC','').split()
SETUPS={'solo':TQ,'spec':TQ+SPEC,'plain':['-ctk','f16','-ctv','f16'],'ollama':None}      # plain: same file and program without TurboQuant
FILES={}      # setups with another model file than BIG
BASE='http://127.0.0.1:8080';MODEL='local';PEAK=0;REP=0;WAY='scmt'      # WAY 'text': raw grep lines instead of SCMT's answer
def http(u,b=None,t=1800):
    with urllib.request.urlopen(urllib.request.Request(u,json.dumps(b).encode() if b else None,{'Content-Type':'application/json'}),timeout=t) as r:return json.load(r)
def vram():return int(subprocess.run(['nvidia-smi','--query-gpu=memory.used','--format=csv,noheader,nounits'],capture_output=True,text=True).stdout)
def ask(model,msgs,tools,money,key,run):
    """Same sampling as the Ollama run: temperature 0.3, top_k 20, top_p 0.95, no presence penalty, 2000 tokens a step."""
    M=[{k:v for k,v in x.items() if k in('role','content','tool_calls','tool_call_id')} for x in llm11.fit(msgs,tools)];t0=time.time()
    b=dict(model=MODEL,messages=M,tools=tools,temperature=llm9.TEMP,top_k=20,top_p=.95,min_p=0,presence_penalty=0,max_tokens=llm11.MAXOUT)
    for i in range(3):
        try:d=http(BASE+'/v1/chat/completions',b);break
        except (OSError,ValueError) as e:
            if i==2:raise llm9.Net(e.read().decode(errors='replace')[:200] if hasattr(e,'read') else type(e).__name__)
            time.sleep(3)
    c=d['choices'][0];m=c['message'];tc=[];text=0
    for x in m.get('tool_calls') or []:
        try:g=json.loads(x['function']['arguments'] or '{}')
        except ValueError:g={}
        tc.append((x['function']['name'],g if isinstance(g,dict) else {}))
    if not tc:tc=llm11.written(m.get('content') or '',{t['function']['name'] for t in tools});text=len(tc)
    u,T=d['usage'],d.get('timings') or {};a,o=u['prompt_tokens'],u['completion_tokens']
    with (llm9.OUT/'steps.jsonl').open('a') as f:f.write(json.dumps(dict(run=run,ctx=CTX,tin=a,tout=o,as_text=text,sec=round(time.time()-t0,1),write=round(T.get('predicted_per_second') or 0,1),drafted=T.get('draft_n'),kept=T.get('draft_n_accepted'),cut=c.get('finish_reason')=='length'))+'\n')
    out={'role':'assistant','content':(m.get('content') or '') if not text else ''}
    if tc:out['tool_calls']=[{'id':f'c{i}','type':'function','function':{'name':n,'arguments':json.dumps(g)}} for i,(n,g) in enumerate(tc)]
    return out,a,o,0.,0,'this PC'
def watch(stop):
    global PEAK
    while not stop.wait(1):PEAK=max(PEAK,vram())
def go(name,count):
    global PEAK,BASE,MODEL
    llm12.empty();PEAK=0;srv=None;OUT.mkdir(exist_ok=True);(OUT/'talk').mkdir(exist_ok=True)
    if SETUPS[name] is None:
        llm11.MODELS[name]='qwen3.5:2b';llm11.CTX=16384;llm11.EXTRA={'presence_penalty':0};llm11.VERSION=llm11.version()      # exactly round 12
    else:
        llm11.ask=ask;llm11.CTX=min(16384,CTX)            # the room given to the prompt stays that of round 12
        srv=subprocess.Popen([str(SERVER),'-m',str(FILES.get(name,BIG)),'-ngl','99','-c',str(CTX),'-np','1','--host','127.0.0.1','--port','8080']+SETUPS[name],stdout=(llm11.H/f'work/server13-{name}.log').open('w'),stderr=subprocess.STDOUT)
    stop=threading.Event();threading.Thread(target=watch,args=(stop,),daemon=True).start()
    try:
        for i in range(180 if srv else 0):
            if srv.poll() is not None:raise SystemExit(f'{name}: the server stopped, see work/server13-{name}.log')
            try:http(BASE+'/health',t=5);break
            except OSError:time.sleep(1)
        if count:Q=[q for q in llm11.hard() if q['id'] not in llm11.TWO];assert len(Q)==58;D=OUT
        else:Q=[llm12.DEMO]*2;D=OUT/'smoke'
        D.mkdir(exist_ok=True);llm9.OUT=D;done={r['run'] for r in rows()} if count else set()
        for q in Q:
            if f"{name}|{q['id']}|{WAY}|{REP}" in done:continue
            try:r,M=llm11.one_handed(name,q,WAY,REP,None,'')
            except llm9.Net as e:print('  not counted:',name,q['id'],e,flush=True);continue
            r['ctx']=CTX if srv else 16384;r['vram']=PEAK
            with (D/'runs.jsonl').open('a') as o:o.write(json.dumps(r)+'\n')
            if count:(OUT/'talk'/(r['run'].replace('|','_')+'.json')).write_text(json.dumps(M,indent=1))
            s=json.loads((D/'steps.jsonl').read_text().splitlines()[-1])
            print(f"  {'right' if r['right'] else 'wrong' if r['places'] is not None else 'NO ANSWER':9} {name} {q['id']:22} found {r['hit']}/{r['need']} wrong {r['wrong']} written {r['tout']} {r['sec']} s, {s.get('write') or 0} tok/s, drafts kept {s.get('kept')}/{s.get('drafted')}, card {PEAK} MiB",flush=True)
    finally:
        stop.set()
        if srv:srv.terminate();srv.wait(30)
def rows():
    f=OUT/'runs.jsonl';return [json.loads(l) for l in f.read_text().splitlines()] if f.exists() else []
def report():
    Q={q['id']:q for q in llm11.hard()};S=[json.loads(l) for l in (OUT/'steps.jsonl').read_text().splitlines()]
    for name in SETUPS:
        g=[r for r in rows() if r['model']==name];n=len(g);t=[x for x in S if x['run'].startswith(name+'|')]
        if n:print(f"{name:7} right {sum(r['right'] for r in g)}/{n} | found {sum(r['hit'] for r in g)}/{sum(r['need'] for r in g)} wrong {sum(r['wrong'] for r in g)} | forgiving {sum(soft11.soft(Q[r['q']],r)['right'] for r in g)} | no answer {sum(r['places'] is None for r in g)} | sec {sum(r['sec'] for r in g)/n:.0f} | written/time {sum(x['tout'] for x in t)/sum(x['sec'] for x in t):.1f} tok/s | written per question {sum(r['tout'] for r in g)/n:.0f} | peak card {max(r['vram'] for r in g)} MiB")
if __name__=='__main__':
    a=sys.argv[1:]
    if a[:1]==['report']:report()
    elif a[:1] in(['smoke'],['run']) and all(x in SETUPS for x in a[1:]):
        for x in a[1:]:
            print(time.strftime('%T'),'==',x,'context',16384 if x=='ollama' else CTX,'load',os.getloadavg()[0],flush=True);k=llm11.ask;go(x,a[0]=='run');llm11.ask=k
    else:print(__doc__)
