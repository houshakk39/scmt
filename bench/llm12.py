"""Round 12: three more tiny models on this PC, through Ollama. Rules: RULES12.md. Same questions, prompt and scoring as llm11.py.
llm12.py demo|run|all            demo: one uncounted question each; run: finished runs are skipped; all: demo and run, model by model
llm12.py report"""
import json,subprocess,sys,time,urllib.request
import llm9,llm11,soft11
OUT=llm11.H/'results12'
#       name        model            context  extra options
SET=[('qwen3.5-2b','qwen3.5:2b',16384,{'presence_penalty':0}),('granite-6k','granite4.2:3b',6144,{}),
     ('qwen3-1.7b','qwen3:1.7b',16384,{}),('granite-16k','granite4.2:3b',16384,{}),
     ('qwen3-4b','qwen3:4b',16384,{})]
STOPPED={'granite-16k','qwen3-4b'}      # stopped early by the owner, see RULES12.md; the report still shows what it finished
DEMO=dict(id='demo',kind='callers',dir='../../brag-output/work/demo',q='motor_stop (Core/Src/motor.c, line 9)',want=['Core/Src/battery.c::battery_check','Core/Src/fault.c::fault_report','Core/Src/stm32f4xx_it.c::EXTI0_IRQHandler'])
def api(p,b=None):
    r=urllib.request.Request('http://127.0.0.1:11434/api/'+p,json.dumps(b).encode() if b else None,{'Content-Type':'application/json'})
    with urllib.request.urlopen(r,timeout=120) as f:return json.load(f)
def empty():
    """Unload everything and wait for the card, or the next model gets less of it than it could."""
    for m in api('ps')['models']:api('generate',{'model':m['name'],'keep_alive':0})
    for _ in range(90):
        if int(subprocess.run(['nvidia-smi','--query-gpu=memory.used','--format=csv,noheader,nounits'],capture_output=True,text=True).stdout)<150:return
        time.sleep(1)
    print('warning: the card is not empty',flush=True)
def go(demo,count):
    OUT.mkdir(exist_ok=True);(OUT/'talk').mkdir(exist_ok=True);llm11.VERSION=llm11.version();F=OUT/'runs.jsonl'
    Q=[q for q in llm11.hard() if q['id'] not in llm11.TWO];assert len(Q)==58
    for name,model,ctx,extra in SET:
        done={r['run'] for r in rows()};J=[q for q in Q if f"{name}|{q['id']}|scmt|0" not in done]
        if not J or name in STOPPED:continue
        empty();llm11.MODELS[name]=model;llm11.CTX=ctx;llm11.EXTRA=extra
        if demo:
            llm9.OUT=OUT/'demo';llm9.OUT.mkdir(exist_ok=True);r,_=llm11.one_handed(name,DEMO,'scmt',0,None,'');x=api('ps')['models'][0]
            print(f"{time.strftime('%T')} == {name}: on the card {100*x['size_vram']/x['size']:.0f} %, demo {'right' if r['right'] else 'wrong'} {r['sec']} s {r['places']}",flush=True)
        llm9.OUT=OUT
        if not count:continue
        for q in J:
            try:r,M=llm11.one_handed(name,q,'scmt',0,None,'')
            except llm9.Net as e:print('  not counted:',name,q['id'],e,flush=True);continue
            with F.open('a') as o:o.write(json.dumps(r)+'\n')
            (OUT/'talk'/(r['run'].replace('|','_')+'.json')).write_text(json.dumps(M,indent=1))
            print(f"  {'right' if r['right'] else 'wrong' if r['places'] is not None else 'NO ANSWER':9} {name} {q['id']:22} found {r['hit']}/{r['need']} wrong {r['wrong']} steps {r['steps']} tokens {r['tin']+r['tout']} {r['sec']} s",flush=True)
    empty()
def rows():
    f=OUT/'runs.jsonl';return [json.loads(l) for l in f.read_text().splitlines()] if f.exists() else []
def report():
    Q={q['id']:q for q in llm11.hard()};S=[json.loads(l) for l in (OUT/'steps.jsonl').read_text().splitlines()] if (OUT/'steps.jsonl').exists() else []
    for name,*_ in SET:
        g=[r for r in rows() if r['model']==name];n=len(g)
        if n:s=[soft11.soft(Q[r['q']],r) for r in g];lim=len({x['run'] for x in S if x['run'].startswith(name+'|') and x['cut']});print(f"{name:12} right {sum(r['right'] for r in g)}/{n} | found {sum(r['hit'] for r in g)}/{sum(r['need'] for r in g)} wrong {sum(r['wrong'] for r in g)} | forgiving {sum(x['right'] for x in s)} | no answer {sum(r['places'] is None for r in g)} | output limit hit in {lim} runs | tokens {sum(r['tin']+r['tout'] for r in g)/n:.0f} sec {sum(r['sec'] for r in g)/n:.0f}")
if __name__=='__main__':
    d=sys.argv[1] if len(sys.argv)>1 else ''
    if d=='report':report()
    elif d in('demo','run','all'):go(d!='run',d!='demo')
    else:print(__doc__)
