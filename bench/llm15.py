"""Round 15: every setup of rounds 13 and 14 two more times. Rules: RULES15.md.
llm15.py queue     waits for round 14, then repeats
llm15.py report    all three runs together"""
import json,random,subprocess,sys,time
import llm11,llm13 as t
S13=dict(t.SETUPS);R13=t.OUT
import llm14
R14=t.OUT;t.SETUPS={**S13,**t.SETUPS};t.OUT=R13.parent/'results15';ASK=llm11.ask
def load(d,f='runs.jsonl'):
    p=d/f;return [json.loads(l) for l in p.read_text().splitlines()] if p.exists() else []
def queue():
    while subprocess.run(['systemctl','--user','is-active','-q','scmt-round14']).returncode==0:time.sleep(20)
    p=R14/'fits.json';C={**{n:32768 for n in S13},**(json.loads(p.read_text()) if p.exists() else {})}
    have=lambda n:len({r['q'] for r in load(R13)+load(R14) if r['model']==n})
    for t.REP in(1,2):
        for name,c in C.items():
            if have(name)<58:print('skipped, first run not complete:',name,flush=True);continue
            t.CTX=c;print(time.strftime('%T'),'== repeat',t.REP,name,c,flush=True);llm11.ask=ASK
            try:t.go(name,True)
            except (SystemExit,Exception) as e:print('  stopped:',name,e,flush=True)
def report():
    R=load(R13)+load(R14)+load(t.OUT);S=load(R13,'steps.jsonl')+load(R14,'steps.jsonl')+load(t.OUT,'steps.jsonl');A={}
    for name in t.SETUPS:
        g=[r for r in R if r['model']==name];n=len(g)
        if not n:continue
        k=[sum(r['right'] for r in g if r['rep']==i) for i in range(3)];s=[x for x in S if x['run'].startswith(name+'|')];d=[x for x in s if x.get('drafted')]
        A[name]={q:sum(r['right'] for r in g if r['q']==q)/3 for q in {r['q'] for r in g}} if n==174 else None
        print(f"{name:8} runs {n}/174 right {k} = {100*sum(k)/n:.0f} % | found {sum(r['hit'] for r in g)}/{sum(r['need'] for r in g)} wrong {sum(r['wrong'] for r in g)} | no answer {sum(r['places'] is None for r in g)} | sec {sum(r['sec'] for r in g)/n:.1f} | {sum(x['tout'] for x in s)/sum(x['sec'] for x in s):.1f} tok/s | written {sum(r['tout'] for r in g)/n:.0f} | card {max(r['vram'] for r in g)} MiB"+(f" | drafts kept {100*sum(x['kept'] for x in d)/sum(x['drafted'] for x in d):.0f} %" if d else ''))
    N=[a for a in A if A[a]];rnd=random.Random(15)
    for i,a in enumerate(N):
        for b in N[i+1:]:
            D=[A[a][q]-A[b][q] for q in A[a]];B=sorted(sum(rnd.choices(D,k=58))/58*100 for _ in range(5000))
            print(f"{a} - {b}: {sum(D)/58*100:+.0f} points, 95 % range {B[125]:+.0f} to {B[4874]:+.0f}{'  REAL' if B[125]>0 or B[4874]<0 else ''}")
if __name__=='__main__':{'queue':queue,'report':report}.get(sys.argv[1] if len(sys.argv)>1 else '',lambda:print(__doc__))()
