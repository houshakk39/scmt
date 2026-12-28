"""No model: every SCMT answer to the 58 caller questions, by file::name and by bare name, before and after a change.
fixcheck.py save FILE SCMT | fixcheck.py diff OLD NEW"""
import json,re,sys
import llm9,llm11
def save(out,exe):
    llm9.shutil.which=lambda _:exe;D={}
    for q in [q for q in llm11.hard() if q['id'] not in llm11.TWO]:
        n,f=llm11.split(q);T=llm9.Tools('scmt',llm9.W/q['dir'])
        try:D[q['id']]=dict(file=f,name=n,want=q['want'],exact=T.call('callers',{'name':f'{f}::{n}'}),bare=T.call('callers',{'name':n}))
        finally:T.close()
    json.dump(D,open(out,'w'),indent=1);print(len(D),'questions saved')
def diff(a,b):
    A,B=(json.load(open(x)) for x in(a,b));body=lambda o:[l for l in o.split('\n') if not l.startswith(('INCOMPLETE:','UNVERIFIED:'))]
    for k in('exact','bare'):
        same=[q for q in A if A[q][k]==B[q][k]];word=[q for q in A if q not in same and body(A[q][k])==body(B[q][k])];rest=[q for q in A if q not in same and q not in word]
        print(f'{k}: unchanged {len(same)}, only the warning line changed {len(word)}, otherwise changed {len(rest)}',rest if k=='exact' else '')
    for n,D in(('before',A),('after',B)):
        P=[llm9.score(dict(kind='callers',want=d['want']),llm11.program(d['exact'])) for d in D.values()];print(n,'program without a model: right',sum(p['right'] for p in P),'of',len(P),'found',sum(p['hit'] for p in P),'wrong',sum(p['wrong'] for p in P))
    L=[q for q in B if 'functions are called' in B[q]['bare']];print('bare name now gives a choice:',len(L),'| the asked function is on it:',sum(B[q]['file'] in B[q]['bare'] for q in L))
if __name__=='__main__':{'save':save,'diff':diff}[sys.argv[1]](*sys.argv[2:])
