"""Writes TEST-REPORT.md from the saved runs of rounds 9 and 10. Costs nothing."""
import json
from pathlib import Path
from collections import defaultdict
import llm10
H=Path(__file__).resolve().parent;Q=llm10.questions();DROP=llm10.DROPPED
R=[json.loads(l) for l in (H/'results10/runs.jsonl').read_text().splitlines()]
def led(f):return [json.loads(l) for l in f.read_text().splitlines()]
m9,m10=led(H/'results9/money.jsonl'),led(H/'results10/money.jsonl')
who=lambda M,m:sum(x['cost'] for x in M if x['run'].startswith(m))
G=defaultdict(list)
for r in R:G[r['model'],r['way'],r['q']].append(r)
N={'qwen4':'Qwen4 35B','glimmer':'Muse Glimmer 1.5'};W={'scmt':'SCMT','text':'Text search'}
def agg(m,w):
    g=[r for r in R if r['model']==m and r['way']==w and r['q'] not in DROP];n=len(g);s=lambda k:sum(r[k] for r in g)
    return dict(n=n,right=s('right'),pct=100*s('right')/n,hit=s('hit'),need=s('need'),wrong=s('wrong'),none=sum(r['places'] is None for r in g),tok=(s('tin')+s('tout'))/n,steps=s('steps')/n,sec=s('sec')/n,cost=s('cost')/n)
A={(m,w):agg(m,w) for m in N for w in W};C=[(m,w) for m in N for w in W]
def table(head,rows):return '\n'.join(['| '+' | '.join(head)+' |','|'+'---|'*len(head)]+['| '+' | '.join(map(str,r))+' |' for r in rows])
H4=['','Qwen4, SCMT','Qwen4, text','Glimmer, SCMT','Glimmer, text']
row=lambda t,f:[t]+[f(A[c]) for c in C]
def mark(m):
    a,b=A[m,'scmt'],A[m,'text'];d=a['pct']-b['pct'];t=a['tok']/b['tok'];k=[]
    for g in('common','many'):
        ids={q['id'] for q in Q if q['group']==g and q['id'] not in DROP};p=lambda w:100*sum(r['right'] for r in R if r['model']==m and r['way']==w and r['q'] in ids)/(3*len(ids));k.append(p('scmt')-p('text'))
    f=lambda v,ok:f'{v}, pass' if ok else f'**{v}, FAIL**'
    return f(f'{d:+.1f} points',d>=10),f(f'{t:.2f} times',t<=.7),f(f'{min(k):+.1f} points',min(k)>=-5)
M=[mark(m) for m in N];marks=[[t,M[0][i],M[1][i]] for i,t in enumerate(('Right answers: at least 10 points more with SCMT','Tokens: at most 0.7 times text search','Neither kind of question more than 5 points worse'))]
def qs(g):
    o=[]
    for q in Q:
        if q['group']==g:
            n,w=q['q'].split(' ',1);k=[sum(r['right'] for r in G[(*c,q['id'])]) for c in C]
            o.append([q['dir'][4:],f'`{n}`'+(' (dropped)' if q['id'] in DROP else ''),w.strip('()').replace(', line ',':'),len(q['want'])]+[f'{x}/3' if x==3 else f'**{x}/3**' for x in k])
    return table(['Project','Function','Where','Callers']+H4[1:],o)
a,b,c,d=(A[x] for x in C);s9,s10=sum(x['cost'] for x in m9),sum(x['cost'] for x in m10);pay=lambda t,*v:[t]+[f'${x:.2f}' for x in v]
NOTE='''> **Correction (2026-12-25, found after the test): the comparison with text search is not valid as it stands.** The `grep` tool of the test
> script answered "nothing found" whenever a model filtered by a path (`src/net/tcp/stream.rs`) instead of a plain file name, also when the
> text was there. This hit text search only: 303 searches in 105 of 174 runs with Qwen4, 70 searches in 32 of 174 runs with Glimmer. Those runs
> took more steps and tokens, and 18 of Qwen4's 24 and 5 of Glimmer's 6 wrong text answers are among them. In the pairs without the fault SCMT used
> 0.78 (Qwen4, 69 pairs) and 0.63 times (Glimmer, 142 pairs) the tokens, with +7.3 and +0.7 points right answers; those are probably the easier
> questions, so this is no fair result either. **Do not quote "less than half the tokens" or the gain in right answers.** The numbers of the SCMT runs
> themselves (96.0 % and 100 % right) are not affected. A fair number needs the text runs again with a repaired `grep`.

'''
page=f"""# SCMT test report

Does SCMT help an offline model find its way in code? Rounds 9 and 10, 25 December 2026.

{NOTE}**Result as measured, with the faulty `grep` (withdrawn, see the correction).** On large projects SCMT cut the tokens to less than half ({a['tok']/b['tok']:.2f} times with Qwen4, {c['tok']/d['tok']:.2f} times with Glimmer), and both models gave more right answers with it. The gain in right answers was {a['pct']-b['pct']:.1f} and {c['pct']-d['pct']:.1f} points. The mark set before the test was 10, so **the test as a whole is failed for both models**, narrowly for Qwen4. On small projects there was no gain.

## The three marks

All three were needed. They were fixed before any paid run.

{table(['','Qwen4 35B','Muse Glimmer 1.5'],marks)}

## The numbers

58 questions, 3 times each. "Exactly right" means every caller and no wrong one.

{table(H4,[row('Exactly right',lambda x:f"{x['right']} of {x['n']} ({x['pct']:.1f} %)"),row('Callers found',lambda x:f"{x['hit']} of {x['need']}"),row('Wrong callers given',lambda x:x['wrong']),row('Runs without an answer',lambda x:x['none']),row('Tokens a run',lambda x:f"{x['tok']:,.0f}"),row('Steps a run',lambda x:f"{x['steps']:.1f}"),row('Seconds a run',lambda x:f"{x['sec']:.0f}"),row('Cost a run',lambda x:f"${x['cost']:.4f}")])}

## What you paid for

{table(['','Qwen4 35B','Muse Glimmer 1.5','Together'],[pay('Round 9, small projects (pilot)',who(m9,'qwen4'),who(m9,'glimmer'),s9),pay('Round 10, large projects (full test)',who(m10,'qwen4'),who(m10,'glimmer'),s10),pay('All',who(m9+m10,'qwen4'),who(m9+m10,'glimmer'),s9+s10)])}

Round 9 includes $0.14 for a first pilot that was wasted: the text search tool in Claude's test script was broken, so it had to be run again.

## What to do with it

- **Large projects:** with SCMT both models answered 96 and 100 % right. How much better that is than text search is open until the text runs are repeated.
- **Qwen4 gains most.** With text search it ran out of steps {b['none']} times without an answer; with SCMT {a['none']} times.
- **Small projects:** plain text search is enough. Both models got 10 of 10 either way.

## How far the result goes

- All 60 questions were "which functions call this one?", on tokio, naga, matplotlib and sqlalchemy (105,000 to 231,000 lines). They were chosen to be hard for text search, which favours SCMT.
- Other questions, such as "where is the code that does this?", were not asked on large projects.
- Two questions were dropped because their answer key was wrong: {'; '.join(f'`{k}` ({v})' for k,v in DROP.items())}. With them the gains are +9.4 and +3.3 points, so the outcome is the same.
- Keys for shared names and for the Rust projects had only a rough check against the source.

## Every question: names shared by at least 4 functions

Right answers out of 3 tries; anything below 3 is bold.

{qs('common')}

## Every question: functions with 10 to 40 callers

{qs('many')}
"""
(H.parent/'TEST-REPORT.md').write_text(page)
