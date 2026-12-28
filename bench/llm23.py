"""Round 23: round 22's set-up on mistralai/mistral-5-nano (zero data retention). Rules: RULES23.md. usage: llm23.py first|all|kinds
The key is read at run time and never written."""
import json,sys,threading,time,urllib.error,urllib.request
from collections import Counter
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
sys.path.insert(0,str(Path(__file__).resolve().parent))
import llm9,llm11,llm20
OUT=Path(__file__).resolve().parent/'results23';NAME='mistralai/mistral-5-nano';ID='mn5';CAP=0.345;PI,PO=.0525,.15   # highest price accepted, $ per 1M tokens; CAP: what is left in the account
PROV=['mistral/zdr']
KEY=(Path.home()/'.config/openrouter/key').read_text().strip()
LOCK=threading.Lock();STEP=Counter()
def note(f,d):
    with LOCK,(OUT/f).open('a') as o:o.write(json.dumps(d)+'\n')
def ask(model,msgs,tools,money,key,run):
    M=[{k:v for k,v in x.items() if k in('role','content','tool_calls','tool_call_id')} for x in llm11.fit(msgs,tools)];t0=time.time()
    for x in M:
        if x['role']=='assistant' and not x.get('tool_calls') and not x.get('content'):x['content']='(no reply)'   # Mistral refuses an empty one
    body=dict(model=NAME,messages=M,tools=tools,presence_penalty=0,max_tokens=llm11.MAXOUT,
              reasoning={'enabled':True},usage={'include':True},
              provider={'order':PROV,'only':PROV,'allow_fallbacks':True,'require_parameters':True,'max_price':{'prompt':PI,'completion':PO}})
    raw=json.dumps(body).encode();worst=(len(raw)/2*PI+llm11.MAXOUT*PO)/1e6
    for i in range(5):
        money.hold(worst)
        try:
            with urllib.request.urlopen(urllib.request.Request('https://openrouter.ai/api/v1/chat/completions',raw,{'Authorization':'Bearer '+KEY,'Content-Type':'application/json'}),timeout=240) as r:d=json.load(r)
        except urllib.error.HTTPError as e:
            t=e.read().decode(errors='replace')[:300].replace(KEY,'***');money.book(worst,0,run=run,error=e.code);note('errors.jsonl',dict(run=run,code=e.code,text=t))
            if e.code in(408,429,500,502,503,504,520,524,529) and i<4:time.sleep(3*2**i);continue
            raise llm9.Net(f'HTTP {e.code}: {t}')
        except (OSError,ValueError) as e:
            money.book(worst,worst,run=run,error=type(e).__name__);note('errors.jsonl',dict(run=run,code=type(e).__name__))
            if i<4:time.sleep(3*2**i);continue
            raise llm9.Net(type(e).__name__)
        u=d.get('usage') or {};a,o=u.get('prompt_tokens',0),u.get('completion_tokens',0);c=u.get('cost')
        if c is None:c=(a*PI+o*PO)/1e6 if a else worst
        money.book(worst,c,run=run,tokens=[a,o],provider=d.get('provider'))
        ch=(d.get('choices') or [{}])[0]
        if ch.get('message') and not ch.get('error'):break
        note('errors.jsonl',dict(run=run,code='no reply',text=str(d.get('error') or ch.get('error'))[:300].replace(KEY,'***')))
        if i==4:raise llm9.Net('no usable reply')
        time.sleep(3*2**i)
    m=ch['message'];tc=[];ids=[];text=0
    for x in m.get('tool_calls') or []:
        try:g=json.loads(x['function']['arguments'] or '{}')
        except ValueError:g={};note('errors.jsonl',dict(run=run,code='bad json',text=x['function']['arguments'][:200]))
        tc.append((x['function']['name'],g if isinstance(g,dict) else {}));ids.append(x.get('id'))
    if not tc:tc=llm11.written(m.get('content') or '',{t['function']['name'] for t in tools});text=len(tc);ids=[None]*text
    with LOCK:n=STEP[run];STEP[run]+=1
    think=m.get('reasoning') or m.get('reasoning_content') or ''
    note('steps.jsonl',dict(run=run,step=n,tin=a,tout=o,rtok=(u.get('completion_tokens_details') or {}).get('reasoning_tokens'),cost=c,as_text=text,sec=round(time.time()-t0,1),finish=ch.get('finish_reason'),provider=d.get('provider')))
    note('thinking.jsonl',dict(run=run,thinking=think,text=m.get('content') or '',calls=tc))
    out={'role':'assistant','content':(m.get('content') or '') if not text else ''}
    if tc:out['tool_calls']=[{'id':ids[i] or f'c{n}_{i}','type':'function','function':{'name':f,'arguments':json.dumps(g)}} for i,(f,g) in enumerate(tc)]
    return out,a,o,c,(u.get('prompt_tokens_details') or {}).get('cached_tokens') or 0,d.get('provider')
def main():
    llm20.ready(OUT);llm9.ask=ask;llm9.MODELS[ID]=(NAME,PI,PO);(OUT/'talk').mkdir(exist_ok=True)
    Q=llm9.questions();mode=sys.argv[1];assert mode in('first','all','kinds') and len(Q)==98
    if mode=='first':Q=Q[:20]
    if mode=='kinds':
        C=[q for q in Q if q['kind']!='find'];S=[q for q in C if q['id'].startswith('callers-')];L=[q for q in C if q not in S]
        Q=Q[:20]+[G[i*len(G)//10] for G in(S,L) for i in range(10)]
    done={(r['q'],r['way']) for r in llm9.rows()};J=[(q,w) for q in Q for w in('scmt','text') if (q['id'],w) not in done];money=llm9.Money(OUT/'money.jsonl',CAP);halt=[];t0=time.time()
    print(f'{len(J)} of {2*len(Q)} runs to do | spent so far ${money.spent:.4f} of ${CAP:.2f}',flush=True)
    def go(job):
        q,way=job
        if halt:return
        try:r,M=llm9.one(ID,q,way,0,money,'')
        except llm9.Stop as e:halt.append(str(e));return
        except llm9.Net as e:
            print('  not counted:',q['id'],way,e,flush=True)
            if str(e).startswith('HTTP 40'):halt.append(str(e))
            return
        note('runs.jsonl',r);(OUT/'talk'/(r['run'].replace('|','_').replace('/','_')+'.json')).write_text(json.dumps(M,indent=1))
        print(f"  {'right' if r['right'] else 'wrong' if r['places'] is not None else 'NO ANSWER':9} {way:4} {q['id']:24} steps {r['steps']:2} out {r['tout']:6} bad {r['bad']} ${r['cost']:.4f} {r['sec']} s",flush=True)
    with ThreadPoolExecutor(3) as X:list(X.map(go,J))
    left=len({(q['id'],w) for q in Q for w in('scmt','text')}-{(r['q'],r['way']) for r in llm9.rows()})
    note('wall.jsonl',dict(n=len(J),sec=round(time.time()-t0,1)))
    if halt:print('STOPPED:',halt[0])
    print(f'missing {left} | spent in all ${money.spent:.4f} | wall {time.time()-t0:.0f} s | bad calls {sum(r["bad"] for r in llm9.rows())} | error lines {len((OUT/"errors.jsonl").read_text().splitlines()) if (OUT/"errors.jsonl").exists() else 0}')
if __name__=='__main__':main()
