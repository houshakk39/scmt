"""Round 17: Qwen3.5-4B alone WITHOUT SCMT, thinking off and on, one run each. Rules: RULES17.md.
llm17.py queue | llm17.py report"""
import json,os,subprocess,sys,time
import llm11,llm13 as t,llm15,llm14,llm16
R17=llm16.R16.parent/'results17';t.OUT=R17;t.WAY='text';OFF,ON='4b-off-noscmt','4b-think-noscmt'
t.SETUPS[OFF]=t.TQ+llm14.OFF;t.SETUPS[ON]=list(t.TQ);t.FILES[OFF]=t.FILES[ON]=llm14.B4
def thinks(name):
    """Length of the separate thinking text for a small direct request."""
    p=subprocess.Popen([str(t.SERVER),'-m',str(llm14.B4),'-ngl','99','-c','32768','-np','1','--host','127.0.0.1','--port','8080']+t.SETUPS[name],stdout=subprocess.DEVNULL,stderr=subprocess.DEVNULL)
    try:
        for _ in range(90):
            try:t.http(t.BASE+'/health',t=5);break
            except OSError:time.sleep(1)
        m=t.http(t.BASE+'/v1/chat/completions',dict(messages=[dict(role='user',content='What is 17*3?')],max_tokens=600))['choices'][0]['message'];return len(m.get('reasoning_content') or '')
    finally:p.terminate();p.wait(30);time.sleep(3)
def queue():
    t.CTX=32768;t.REP=0
    for name in(OFF,ON):
        n=thinks(name);print(time.strftime('%T'),name,'thinking text:',n,'characters',flush=True)
        if (n>0)!=(name==ON):print('thinking is not as wanted, stopping here');return
        if not llm14.smoke(name,32768):print('check failed, stopping here');return
        llm11.ask=llm15.ASK;print(time.strftime('%T'),'== run',name,'load',os.getloadavg()[0],flush=True);t.go(name,True)
def report():
    L=lambda d,m:[r for r in llm15.load(d) if r['model']==m];Q=[q for q in llm11.hard() if q['id'] not in llm11.TWO]
    hard={r['q'] for r in L(llm15.R13,'ollama')[38:]};assert len(hard)==20
    def line(n,g):
        if g:k=len(g);print(f"{n:32} right {sum(r['right'] for r in g)}/{k} = {100*sum(r['right'] for r in g)/k:.0f} % | hard {sum(r['right'] for r in g if r['q'] in hard)}/{sum(r['q'] in hard for r in g)} | found {sum(r['hit'] for r in g)}/{sum(r['need'] for r in g)} wrong {sum(r['wrong'] for r in g)}"+(f" | no answer {sum(r['places'] is None for r in g)} | sec {sum(r['sec'] for r in g)/k:.1f} | written {sum(r['tout'] for r in g)/k:.0f} | read {sum(r['tin'] for r in g)/k:.0f}" if 'sec' in g[0] else ''))
    line('program, no model, SCMT',[dict(llm11.llm9.score(q,llm11.program(llm11.handed(q,'scmt'))),q=q['id']) for q in Q])
    for n,ds,m in(('4B off + SCMT',(llm15.R14,llm16.R15),'4b-solo'),('4B thinking + SCMT',(llm16.R16,),'4b-think')):line(n+', 3 runs',sum((L(d,m) for d in ds),[]));line(n+', first run',[r for d in ds for r in L(d,m) if r['rep']==0])
    print('internal log only: raw single-pass grep lines, NOT a fair tool comparison:')
    line('4B off, RAW GREP LINES, 1 pass',L(R17,OFF));line('4B think, RAW GREP LINES, 1 pass',L(R17,ON))
if __name__=='__main__':{'queue':queue,'report':report}.get(sys.argv[1] if len(sys.argv)>1 else '',lambda:print(__doc__))()
