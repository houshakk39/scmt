"""Round 16: Qwen3.5-4B alone with thinking on, three runs. Rules: RULES16.md.
llm16.py queue     waits for round 15, checks that it fits and thinks, then runs
llm16.py report    all setups of rounds 13 to 16 together"""
import json,subprocess,sys,time
import llm11,llm13 as t,llm15,llm14      # llm15 first: it notes the folders of rounds 13 and 14 while loading
R15=t.OUT;R16=R15.parent/'results16';t.OUT=R16;N='4b-think';t.SETUPS[N]=list(t.TQ);t.FILES[N]=llm14.B4
def queue():
    while subprocess.run(['systemctl','--user','is-active','-q','scmt-round15']).returncode==0:time.sleep(20)
    for c in(32768,16384):
        print(time.strftime('%T'),'== check',N,c,flush=True)
        if llm14.smoke(N,c):break
    else:print('does not fit');return
    w=[json.loads(l)['tout'] for l in (R16/'smoke/runs.jsonl').read_text().splitlines()][-2:];print('written on the uncounted question (66 without thinking):',w,flush=True)
    if min(w)<100:print('thinking is not on, stopping here');return
    for t.REP in(0,1,2):
        t.CTX=c;llm11.ask=llm15.ASK;print(time.strftime('%T'),'== run',t.REP,N,c,flush=True);t.go(N,True)
def report():
    old=llm15.load;llm15.load=lambda d,f='runs.jsonl':old(d,f)+(old(R16,f) if d==R15 else []);t.OUT=R15;llm15.report()
if __name__=='__main__':{'queue':queue,'report':report}.get(sys.argv[1] if len(sys.argv)>1 else '',lambda:print(__doc__))()
