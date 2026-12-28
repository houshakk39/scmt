"""Round 10: the harder test on large projects. Rules: RULES10.md. Same engine, tools, limits and scoring as llm9.py.
llm10.py questions                                    show the 60 questions (* = pilot), costs nothing
llm10.py selftest                                     everything against a fake model on this PC, costs nothing
llm10.py run MODEL pilot|full --stop DOLLARS [--repeats N]     PAID; finished runs are skipped
llm10.py report                                       results so far"""
import argparse,json,math,random,sys
from collections import defaultdict
from pathlib import Path
H=Path(__file__).resolve().parent;sys.path.insert(0,str(H))
import llm9
llm9.OUT=H/'results10';FILE=H/'questions10.json';KINDS=('common','many')
def draw():
    """60 questions with a fixed seed: 30 of each kind, spread over the projects as evenly as the usable functions allow, one name once."""
    import pick10
    r=random.Random(10);U={p:pick10.usable(p) for p in pick10.PROJECTS};Q=[];used=set()
    for kind in KINDS:
        pool={p:r.sample(U[p][kind],len(U[p][kind])) for p in U};n=0
        while n<30:
            before=n
            for p in pool:
                while pool[p] and n<30:
                    t=pool[p].pop()
                    if t['name'] in used:continue
                    used.add(t['name']);n+=1
                    Q.append(dict(id=f'{kind}-{p}-{sum(q["id"].startswith(f"{kind}-{p}-") for q in Q)+1}',kind='callers',group=kind,dir=f'r10/{p}',q=f"{t['name']} ({t['file']}, line {t['line']})",want=['::'.join(c) for c in t['callers']]))
                    break
            assert n>before,f'too few usable functions: {kind}'
    for kind in KINDS:
        g=[q for q in Q if q['group']==kind]
        for i,q in enumerate(g):q['pilot']=i<5
    return Q
def questions():
    Q=json.loads(FILE.read_text());assert len(Q)==60 and sum(q['pilot'] for q in Q)==10 and len({q['id'] for q in Q})==60;return Q
llm9.questions=questions
# keys found wrong after the full test, by reading the source: dropped for both ways and both models, as RULES10.md says
DROPPED={'common-tokio-4':'connect_mio and poll_write do call it, inside a macro block the key missed','common-sqlalchemy-2':'testing.against does call it, under an import alias the key missed'}
def report():
    for drop in((),DROPPED):table(drop)
def table(drop):
    print(f"\n===== {'without the wrong keys: '+', '.join(drop) if drop else 'all 60 questions'} =====")
    R=[r for r in llm9.rows() if r['q'] not in drop];n=3*(60-len(drop));group={q['id']:q['group'] for q in questions()}
    for model in llm9.MODELS:
        G=defaultdict(list)
        for r in R:
            if r['model']==model:G[r['way']].append(r)
        both={(r['q'],r['rep']) for r in G['scmt']}&{(r['q'],r['rep']) for r in G['text']}
        if not both:continue
        print(f'\n{llm9.MODELS[model][0]}: {len(both)} pairs of runs');P={};K={};Tk={}
        for way in('scmt','text'):
            g=[r for r in G[way] if (r['q'],r['rep']) in both];pct=lambda v:100*sum(r['right'] for r in v)/len(v) if v else math.nan
            P[way]=pct(g);K[way]={k:pct([r for r in g if group[r['q']]==k]) for k in KINDS};Tk[way]=sum(r['tin']+r['tout'] for r in g)/len(g)
            need=sum(r['need'] for r in g);hit=sum(r['hit'] for r in g);wrong=sum(r['wrong'] for r in g)
            print(f"  {way}: exactly right {sum(r['right'] for r in g)}/{len(g)} ({P[way]:.0f} %), common {K[way]['common']:.0f} %, many {K[way]['many']:.0f} % | callers found {hit}/{need} ({100*hit/need:.0f} %), wrong {wrong} | no answer {sum(r['places'] is None for r in g)} | a run: {sum(r['steps'] for r in g)/len(g):.1f} steps, {Tk[way]:.0f} tokens, ${sum(r['cost'] for r in g)/len(g):.5f}, {sum(r['sec'] for r in g)/len(g):.0f} s")
        g=[r for w in G for r in G[w]];end=100*sum(r['places'] is not None for r in g)/len(g);bad=100*sum(r['bad'] for r in g)/max(1,sum(r['calls'] for r in g));cost=sum(r['cost'] for r in g)/len(g)*2
        print(f"  {end:.0f} % of runs answered, {bad:.1f} % malformed calls | expected cost: {n//3} questions once ${cost*n/3:.2f}, three times ${cost*n:.2f}")
        a=P['scmt']-P['text'];b=Tk['scmt']/Tk['text'];d=[K['scmt'][k]-K['text'][k] for k in KINDS];c=min((x for x in d if not math.isnan(x)),default=0)
        print(f"  marks ({'full test' if len(both)==n else 'NOT the full test: a first indication only'}): 1. right {a:+.1f} points {'pass' if a>=10 else 'fail'} | 2. tokens {b:.2f} times {'pass' if b<=.7 else 'fail'} | 3. worst kind {c:+.1f} points {'pass' if c>=-5 else 'fail'}")
    f=llm9.OUT/'money.jsonl'
    if f.exists():print(f"\nspent in round 10: ${llm9.Money(f,0).spent:.4f}")
llm9.report=report
if __name__=='__main__':
    A=argparse.ArgumentParser(description=__doc__,formatter_class=argparse.RawDescriptionHelpFormatter);U=A.add_subparsers(dest='do',required=True)
    for c in('draw','questions','selftest','report'):U.add_parser(c)
    r=U.add_parser('run');r.add_argument('model',choices=llm9.MODELS);r.add_argument('part',choices=['pilot','full']);r.add_argument('--stop',type=float,required=True);r.add_argument('--repeats',type=int,default=1);a=A.parse_args()
    if a.do=='draw':
        assert not FILE.exists(),'the questions are fixed already';FILE.write_text(json.dumps(draw(),indent=1)+'\n')
    elif a.do=='questions':
        for q in questions():print('*' if q['pilot'] else ' ',q['id'],'|',q['q'],'|',len(q['want']))
    elif a.do=='run':sys.exit(bool(llm9.run(a.model,a.part,a.stop,a.repeats,llm9.KEYFILE.read_text().strip())))
    elif a.do=='selftest':llm9.selftest()
    else:report()
