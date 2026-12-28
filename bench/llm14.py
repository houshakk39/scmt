"""Round 14: Qwen3.5-4B, alone and with the 0.8B drafter, thinking off. Rules: RULES14.md. Everything else comes from llm13.py.
llm14.py queue     waits for round 13, downloads the file, checks what fits, runs the 58 questions
llm14.py report"""
import hashlib,json,os,subprocess,sys,time
import llm9,llm11,llm13 as t
OUT=t.OUT;t.OUT=OUT.parent/'results14';B4=t.AB/'models/Qwen3.5-4B-Q4_K_M.gguf';OFF=['--reasoning','off']
URL='https://huggingface.co/unsloth/Qwen3.5-4B-GGUF/resolve/main/Qwen3.5-4B-Q4_K_M.gguf';SHA='00fe7986ff5f6b463e62455821146049db6f9313603938a70800d1fb69ef11a4'
D=['-md',str(t.SMALL),'-ngld','99','--spec-type','draft-simple']
t.SETUPS={'2b-off':t.TQ+OFF,'4b-solo':t.TQ+OFF,'4b-spec':t.TQ+D+OFF};t.FILES={'4b-solo':B4,'4b-spec':B4}
STEPS={'2b-off':[32768],'4b-solo':[32768,16384],'4b-spec':[16384,8192]}
say=lambda *a:print(time.strftime('%T'),*a,flush=True)
def smoke(name,c):
    """Fits: the server starts with every layer on the card and answers the uncounted question twice."""
    t.CTX=c;f=t.OUT/'smoke/runs.jsonl';n=len(f.read_text().splitlines()) if f.exists() else 0
    try:t.go(name,False)
    except (SystemExit,Exception) as e:say(name,c,'does not fit or fails:',e);return False
    return len(f.read_text().splitlines())==n+2 if f.exists() else False
def queue():
    while subprocess.run(['systemctl','--user','is-active','-q','scmt-round13']).returncode==0:time.sleep(20)
    table=subprocess.run([sys.executable,'llm13.py','report'],capture_output=True,text=True).stdout;(OUT/'table.txt').write_text(table);print(table)
    if sum(x.count('\n') for x in[(OUT/'runs.jsonl').read_text()])<232:say('round 13 is not complete, stopping here');return
    say('disk free MB',os.statvfs('/').f_bavail*4096//10**6)
    if not B4.exists():
        if subprocess.run(['curl','-sfL','--retry','5','-C','-','-o',str(B4)+'.part',URL]).returncode:say('download failed');return
        h=hashlib.sha256()
        with open(str(B4)+'.part','rb') as f:
            while x:=f.read(1<<24):h.update(x)
        if h.hexdigest()!=SHA:say('checksum is wrong, file not used');return
        os.rename(str(B4)+'.part',B4)
    say('model ready, disk free MB',os.statvfs('/').f_bavail*4096//10**6);fits={}
    for name,C in STEPS.items():
        for c in C:
            say('== check',name,c)
            if smoke(name,c):fits[name]=c;break
    say('fits:',fits);(t.OUT/'fits.json').write_text(json.dumps(fits))
    for name,c in fits.items():
        t.CTX=c;say('== run',name,c,'load',os.getloadavg()[0]);t.go(name,True)
    say('== most context')
    for name in('4b-solo','4b-spec'):
        for c in(8192,16384,32768,65536,98304,131072,196608,262144):
            if c<=fits.get(name,0):continue
            if name not in fits or not smoke(name,c):break
            say(name,c,'fits, card',t.PEAK,'MiB')
def report():
    t.report();f=t.OUT/'steps.jsonl'
    S=[json.loads(l) for l in f.read_text().splitlines()] if f.exists() else [];g=[x for x in S if x['run'].startswith('4b-spec|') and x.get('drafted')]
    if g:print(f"4b-spec drafts kept {sum(x['kept'] for x in g)}/{sum(x['drafted'] for x in g)}")
if __name__=='__main__':
    {'queue':queue,'report':report}.get(sys.argv[1] if len(sys.argv)>1 else '',lambda:print(__doc__))()
