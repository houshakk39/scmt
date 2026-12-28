"""Round 19: five questions of round 18 again, SCMT way, after two changes to SCMT. Rules: RULES19.md.
llm19.py queue [REP] [QUESTION...]    checks thinking, then the runs | llm19.py report"""
import json,subprocess,sys,time
import llm9,llm11,llm13 as t,llm17,llm18
OUT=llm17.R17.parent/'results19';EXE=str(llm11.H.parent/'target/release/scmt')
FIVE=['common-naga-1','common-matplotlib-1','many-tokio-1','many-naga-1','many-matplotlib-1']
def queue(rep=0,only=()):
    llm9.shutil.which=lambda _:EXE
    n=llm17.thinks(llm17.ON);print(time.strftime('%T'),'thinking text:',n,'characters',flush=True)
    if not n:print('thinking is not on, stopping here');return
    t.CTX=32768;llm18.ready(t.ask,OUT);(OUT/'talk').mkdir(exist_ok=True);Q={q['id']:q for q in llm9.questions()};money=llm9.Money(OUT/'money.jsonl',1);done={r['run'] for r in llm9.rows()}
    p=subprocess.Popen([str(t.SERVER),'-m',str(t.FILES[llm17.ON]),'-ngl','99','-c','32768','-np','1','--host','127.0.0.1','--port','8080']+t.SETUPS[llm17.ON],stdout=(llm11.H/'work/server19.log').open('w'),stderr=subprocess.STDOUT)
    try:
        for _ in range(90):
            try:t.http(t.BASE+'/health',t=5);break
            except OSError:time.sleep(1)
        for i in only or FIVE:
            if f'{llm18.N}|{i}|scmt|{rep}' in done:continue
            try:r,M=llm9.one(llm18.N,Q[i],'scmt',rep,money,'')
            except llm9.Net as e:print('  not counted:',i,e,flush=True);continue
            with (OUT/'runs.jsonl').open('a') as o:o.write(json.dumps(r)+'\n')
            (OUT/'talk'/(r['run'].replace('|','_')+'.json')).write_text(json.dumps(M,indent=1));print(time.strftime('%T'),line(r),flush=True)
    finally:p.terminate();p.wait(30)
def line(r):return f"{r['q']:22} run {r['rep']} {'right' if r['right'] else 'wrong' if r['places'] is not None else 'NO ANSWER':9} found {r['hit']}/{r['need']} wrong {r['wrong']} | {r['sec']:.0f} s, steps {r['steps']}, tokens {r['tin']+r['tout']}, malformed {r['bad']}"
def report():
    llm9.OUT=llm18.OUT;old={r['q']:r for r in llm9.rows() if r['way']=='scmt'};llm9.OUT=OUT
    for r in sorted(llm9.rows(),key=lambda r:(FIVE.index(r['q']),r['rep'])):print('before',line(old[r['q']]));print('after ',line(r))
if __name__=='__main__':
    a=sys.argv[1:]
    if a[:1]==['queue']:queue(int(a[1]) if a[1:] else 0,a[2:])
    elif a[:1]==['report']:report()
    else:print(__doc__)
