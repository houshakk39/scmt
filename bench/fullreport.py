"""Writes ../FULL-REPORT.md, FAILED.md, thinking-scmt-failures.md and thinking-text-failures.md from the raw runs. usage: fullreport.py
Every total of rounds 9 to 23 is counted here from runs.jsonl and money.jsonl and compared with the published figure; one difference stops the script.
The text around the numbers is in fullreport.md; {{name}} there is replaced by a table made here."""
import collections,json,math,re,statistics as st,sys
from pathlib import Path
H=Path(__file__).resolve().parent;sys.path.insert(0,str(H))
import llm9,llm11,llm10
EASY=llm11.easy();HARD=llm11.hard();Q={q['id']:q for q in EASY+HARD};SMALL={q['id'] for q in EASY};BAD=set(llm10.DROPPED)
load=lambda p:[json.loads(l) for l in (H/p).read_text().splitlines()]
R={r:load(f'results{r}/runs.jsonl') for r in ['9/void-grep-bug','9','10','11/easy','11/hard','11/handed']+[str(i) for i in range(12,21)]}
R['21']=load('results21/runs-scmt.jsonl')+load('results21/runs.jsonl')
R['22']=load('results22/runs.jsonl')
R['23']=load('results23/runs.jsonl')
CHECKS=0
def eq(what,a,b):
    global CHECKS;CHECKS+=1
    assert a==b,f'{what}: counted {a}, published {b}'
def table(head,rows):return '\n'.join(['| '+' | '.join(map(str,head))+' |','|'+'---|'*len(head)]+['| '+' | '.join(str(c).replace('|','\\|') for c in r)+' |' for r in rows])
def pick(r,**k):return [x for x in R[r] if all(x[a]==b for a,b in k.items())]
right=lambda g:sum(bool(x['right']) for x in g)
tot=lambda g,k:sum(x.get(k) or 0 for x in g)
none=lambda g:sum(x['places'] is None for x in g)
pct=lambda a,b:f'{100*a/b:.1f} %'
def wilson(k,n,z=1.96):
    p=k/n;d=1+z*z/n;c=(p+z*z/2/n)/d;h=z*math.sqrt(p*(1-p)/n+z*z/4/n/n)/d;return f'{100*(c-h):.0f} to {100*(c+h):.0f} %'
def sign(a,b):n=a+b;return min(1,2*sum(math.comb(n,i) for i in range(max(a,b),n+1))/2**n)
T={}
WAY={'scmt':'SCMT','text':'text search'}

# ---------- the scores must follow from the saved answers, not only from the saved verdicts
for r,rows in R.items():
    for x in rows:
        s=llm9.score(Q[x['q']],x['places'] or [])
        for k,v in s.items():eq(f"score {r} {x['run']} {k}",bool(x[k]) if k=='right' else x.get(k),bool(v) if k=='right' else v)
RESCORED=sum(map(len,R.values()))
eq('all runs different',RESCORED,sum(len({x['run'] for x in rows}) for rows in R.values()))

# ---------- published figures
P={('9','qwen4','scmt'):(10,10),('9','qwen4','text'):(10,10),('9','glimmer','scmt'):(10,10),('9','glimmer','text'):(10,10),
 ('11/easy','qwen3','scmt'):(1,10),('11/easy','qwen3','text'):(0,10),('11/easy','coder','scmt'):(2,10),('11/easy','coder','text'):(0,10),
 ('11/hard','qwen3','scmt'):(0,10),('11/hard','qwen3','text'):(0,10),('11/hard','coder','scmt'):(0,10),('11/hard','coder','text'):(0,10),
 ('11/handed','qwen3','scmt'):(14,58),('11/handed','coder','scmt'):(18,58),('11/handed','qwen3','text'):(0,58),('11/handed','coder','text'):(0,58)}
for (r,m,w),(a,n) in P.items():g=pick(r,model=m,way=w);eq(f'{r} {m} {w}',(right(g),len(g)),(a,n))
ok10=lambda m,w:[x for x in pick('10',model=m,way=w) if x['q'] not in BAD]
for m,w,a,h,bad,no in(('qwen4','scmt',167,1748,15,0),('qwen4','text',150,1572,26,10),('glimmer','scmt',174,1764,0,0),('glimmer','text',168,1747,3,1)):
    g=ok10(m,w);eq(f'10 {m} {w}',(right(g),len(g),tot(g,'hit'),tot(g,'need'),tot(g,'wrong'),none(g)),(a,174,h,1764,bad,no))
g20={w:pick('20',way=w) for w in WAY};s20,t20=g20['scmt'],g20['text']
for w,a,c in(('scmt',81,(512,549,7,4)),('text',59,(223,549,35,22))):
    g=g20[w];eq('20 '+w,(right(g),len(g)),(a,98));eq('20 callers '+w,(tot(g,'hit'),tot(g,'need'),tot(g,'wrong'),none(g)),c)
S20={x['q']:x for x in s20};X20={x['q']:x for x in t20};eq('20 same questions',set(S20),set(X20))
A20=sum(S20[q]['right'] and not X20[q]['right'] for q in S20);B20=sum(X20[q]['right'] and not S20[q]['right'] for q in S20);eq('20 split',(A20,B20),(28,6))
eq('18',[right(pick('18',way=w)) for w in WAY],[17,12])

# ---------- money
M={r:load(f'results{r}/money.jsonl') for r in('9','10')}
void={x['run'] for x in R['9/void-grep-bug']}
def who(x):return x['run'].split('|')[0]
rows=[];allc=0
for r in('9','10'):
    for m,name in(('qwen4','Qwen4 35B'),('glimmer','Muse Glimmer 1.5')):
        g=[x for x in M[r] if who(x)==m];c=sum(x['cost'] for x in g);allc+=c;tk=[x['tokens'] for x in g if x.get('tokens')]
        rows.append((r,name,len(g),f'{sum(a for a,_ in tk):,}',f'{sum(b for _,b in tk):,}',f'${c:.4f}'))
eq('money 9',round(sum(x['cost'] for x in M['9']),4),.1983);eq('money 10',round(sum(x['cost'] for x in M['10']),4),2.7590);eq('requests',(len(M['9']),len(M['10'])),(433,4984))
M21=load('results21/money-scmt.jsonl')+load('results21/money.jsonl');eq('money 21',(round(sum(x['cost'] for x in M21),4),len(M21)),(.1275,1082))
rows.append(('21','Qwen4 35B',f'{len(M21):,}',f"{sum(x['tokens'][0] for x in M21 if x.get('tokens')):,}",f"{sum(x['tokens'][1] for x in M21 if x.get('tokens')):,}",f"${sum(x['cost'] for x in M21):.4f}"));M['21']=M21;allc+=sum(x['cost'] for x in M21)
M22=load('results22/money.jsonl');eq('money 22',(round(sum(x['cost'] for x in M22),4),len(M22)),(.2961,1583))
rows.append(('22','DeepSeek V4.1 Flash 1214',f'{len(M22):,}',f"{sum(x['tokens'][0] for x in M22 if x.get('tokens')):,}",f"{sum(x['tokens'][1] for x in M22 if x.get('tokens')):,}",f"${sum(x['cost'] for x in M22):.4f}"));M['22']=M22;allc+=sum(x['cost'] for x in M22)
M23=load('results23/money.jsonl');eq('money 23',(round(sum(x['cost'] for x in M23),4),len(M23)),(.1408,569))
rows.append(('23','Mistral 5 Nano',f'{len(M23):,}',f"{sum(x['tokens'][0] for x in M23 if x.get('tokens')):,}",f"{sum(x['tokens'][1] for x in M23 if x.get('tokens')):,}",f"${sum(x['cost'] for x in M23):.4f}"));M['23']=M23;allc+=sum(x['cost'] for x in M23)
rows.append(('**9, 10, 21, 22, 23**','**all**',f"**{sum(map(len,M.values())):,}**",f"**{sum(x['tokens'][0] for r in M.values() for x in r if x.get('tokens')):,}**",f"**{sum(x['tokens'][1] for r in M.values() for x in r if x.get('tokens')):,}**",f'**${allc:.4f}**'))
T['money']=table(['Round','Model','Requests','Tokens read','Tokens written','Paid'],rows)
vc=sum(x['cost'] for x in R['9/void-grep-bug']);T['void_cost']=f'{vc:.4f}'
rows=[]
for m,name in(('qwen4','Qwen4 35B'),('glimmer','Muse Glimmer 1.5')):
    for w in WAY:
        g=ok10(m,w);c=tot(g,'cost');rows.append((name,WAY[w],f'{right(g)} of 174',f'${c:.4f}',f'${c/174:.5f}',f'${c/right(g):.5f}',f"{(tot(g,'tin')+tot(g,'tout'))/174:,.0f}"))
T['cost10']=table(['Model','Way','Right','Paid','A question','A right answer','Tokens a question'],rows)
M.pop('21');M.pop('22');M.pop('23')
T['providers']='; '.join(f"{n}: "+', '.join(f'{p} ({c:,})' for p,c in collections.Counter(x.get('provider') for r in M.values() for x in r if who(x)==m and x.get('provider')).most_common()) for m,n in(('qwen4','Qwen4'),('glimmer','Glimmer')))
errs=collections.Counter(str(x['error']) for r in M.values() for x in r if x.get('error'));T['neterr']=', '.join(f'{a} ({b} times)' for a,b in errs.items()) or 'none'

# ---------- every counted setup in one table
NAME={'qwen4':'Qwen4 35B (paid)','glimmer':'Muse Glimmer 1.5 (paid)','or35':'Qwen4 35B (paid, hosted)','ds41':'DeepSeek V4.1 Flash (paid, hosted)','mn5':'Mistral 5 Nano (paid, hosted)','qwen3':'qwen3:1.7b','coder':'qwen2.5-coder:3b','4b-think-alone':'Qwen3.5-4B, thinking'}
rows=[];hours=0
for r,l in R.items():
    k=collections.defaultdict(list)
    for x in l:k[x['model'],x['way'],x['rep']].append(x)
    for (m,w,rep),g in sorted(k.items(),key=lambda a:(a[0][0],a[0][1],str(a[0][2]))):
        need=tot(g,'need');sec=[x['sec'] for x in g];hours+=sum(sec)
        rows.append((r.replace('9/void-grep-bug','9, void'),NAME.get(m,m),WAY[w],rep,f'{right(g)} of {len(g)}',f"{tot(g,'hit')} of {need}" if need else '–',tot(g,'wrong') if need else '–',none(g),f"{(tot(g,'tin')+tot(g,'tout'))/len(g):,.0f}",f'{st.mean(sec):.0f} / {st.median(sec):.0f}'))
T['all']=table(['Round','Model or setup','Way','Repeat','Right','Callers found','Wrong callers','No answer','Tokens a question','Seconds, average / median'],rows)
T['runs']=f'{RESCORED:,}'
local=[x for r,l in R.items() if not r.startswith(('9','10','21','22','23')) for x in l];T['local_runs']=f'{len(local):,}';T['local_hours']=f"{tot(local,'sec')/3600:.1f}"

# ---------- round 10, question by question
rows=[]
for q in sorted({x['q'] for x in R['10']}):
    c=[]
    for m in('qwen4','glimmer'):
        for w in WAY:g=pick('10',model=m,way=w,q=q);c.append(f'{right(g)} of {len(g)}')
    if any(x!='3 of 3' for x in c):rows.append((f'`{q}`'+(' (wrong key, dropped)' if q in BAD else ''),*c))
T['r10']=table(['Question','Qwen4, SCMT','Qwen4, text','Glimmer, SCMT','Glimmer, text'],rows)

# ---------- rounds 11 to 17: answer handed over
cols=[('11/handed','qwen3','scmt'),('11/handed','coder','scmt')];rn=collections.defaultdict(list)
for r in('12','13','14','15','16'):
    for x in R[r]:rn[x['model']].append(x)
order=sorted(rn,key=lambda m:-right(rn[m])/len(rn[m]))
rows=[]
for q in sorted({x['q'] for x in R['11/handed']}):
    c=[]
    for m in order:
        g=[x for x in rn[m] if x['q']==q];c.append(f'{right(g)}/{len(g)}' if g else '–')
    for r,m,w in cols:g=pick(r,model=m,way=w,q=q);c.append(f'{right(g)}/{len(g)}' if g else '–')
    rows.append((f'`{q}`',*c))
T['handed']=table(['Question']+[f'{m}' for m in order]+['r11 qwen3:1.7b','r11 coder:3b'],rows)
f=[q for q in {x['q'] for x in rn['4b-think']} if not any(x['right'] for x in rn['4b-think'] if x['q']==q)];T['never4b']=', '.join(f'`{q}`' for q in sorted(f))
eq('4b-think',(right(rn['4b-think']),len(rn['4b-think'])),(149,174))

# ---------- round 18, 20
def cell(x):
    if x['places'] is None:return 'no answer'
    return ('right' if x['right'] else '**wrong**')+(f" {x['hit']}/{x['need']}"+(f", {x['wrong']} wrong" if x['wrong'] else '') if x['kind']=='callers' else '')
def pairs(r):
    a={x['q']:x for x in pick(r,way='scmt')};b={x['q']:x for x in pick(r,way='text')}
    return table(['Question','SCMT','sec','tokens','Text search','sec','tokens'],[(f'`{q}`',cell(a[q]),f"{a[q]['sec']:.0f}",f"{a[q]['tin']+a[q]['tout']:,}",cell(b[q]),f"{b[q]['sec']:.0f}",f"{b[q]['tin']+b[q]['tout']:,}") for q in a])
T['r18']=pairs('18');T['r20']=pairs('20')
part=lambda g,f:(right([x for x in g if f(x)]),sum(1 for x in g if f(x)))
rows=[];proj=lambda x:x['q'].split('-')[1] if x['q'] not in SMALL else 'small'
def line(n,f,pub):
    a,b=part(s20,f),part(t20,f);eq('20 '+n,(a,b),pub);rows.append((n,f'{a[0]} of {a[1]}',f'{b[0]} of {b[1]}'))
line('**All**',lambda x:1,((81,98),(59,98)));line('Small projects',lambda x:x['q'] in SMALL,((44,50),(44,50)));line('Large projects',lambda x:x['q'] not in SMALL,((37,48),(15,48)))
line('"Where is the code"',lambda x:x['kind']=='find',((28,33),(28,33)));line('"Who calls"',lambda x:x['kind']!='find',((53,65),(31,65)))
for p,v in(('naga',((15,16),(2,16))),('matplotlib',((8,11),(5,11))),('sqlalchemy',((9,12),(5,12))),('tokio',((5,9),(3,9)))):line(p,lambda x:proj(x)==p,v)
rows+=[('Callers found',f"{tot(s20,'hit')} of 549",f"{tot(t20,'hit')} of 549"),('Wrong callers',tot(s20,'wrong'),tot(t20,'wrong')),('No answer',none(s20),none(t20))]
mean=lambda g,f:st.mean(map(f,g));sec=lambda x:x['sec'];tk=lambda x:x['tin']+x['tout'];cl=lambda x:x['calls']-(x['used'].get('answer') or 0)
rows+=[('Seconds a question, average / median',f'{mean(s20,sec):.1f} / {st.median(map(sec,s20)):.1f}',f'{mean(t20,sec):.1f} / {st.median(map(sec,t20)):.1f}'),('Tokens a question',f'{mean(s20,tk):,.0f}',f'{mean(t20,tk):,.0f}'),
 ('Tool calls a question, without `answer`',f'{mean(s20,cl):.1f}',f'{mean(t20,cl):.1f}'),('Malformed tool calls',tot(s20,'bad'),tot(t20,'bad')),('95 % range of the share right (Wilson)',wilson(81,98),wilson(59,98))]
T['r20sum']=table(['','With SCMT','Text search and file reading'],rows);T['r20hours']=f"{(tot(s20,'sec')+tot(t20,'sec'))/3600:.1f}"
p20=sign(A20,B20);T['r20p']=f'{100*p20:.3f} %';eq('20 chance',round(p20,4),.0002)
WHY={'find-hound-3':'no answer within its 15 steps','find-zlib-1':'no answer within its 15 steps','find-similar-3':'named another place; text search missed it too','find-marshmallow-2':'named another place','find-fmt-3':'named another place',
 'common-tokio-5':"**gap in SCMT's list**: `is_finished` stood there only as UNVERIFIED (code inside a `cfg_rt!` block; fixed afterwards). The model found it all the same, but added `bind`, which is wrong",
 'many-tokio-4':"**gap in SCMT's list**, the same caller `is_finished`; the model left it out. Fixed afterwards",
 'common-sqlalchemy-3':"SCMT's list was right, the model added `to_metadata`",'many-tokio-3':"SCMT's list was right, the model left out `write_seek_flush_err`",'many-naga-8':"SCMT's list was right, the model left out `write_stmt`",'common-tokio-7':"SCMT's list was right, the model gave no answer within its 15 steps",
 'many-sqlalchemy-6':"SCMT's list names an inner function in full, the question asks for the outer one; the model gave no answer within its 15 steps"}
NEST="SCMT's list was right but names the inner function in full, the question asks for the outer one"
fail=[x for x in s20 if not x['right']];eq('SCMT misses',len(fail),17)
T['r20scmtfail']=table(['Question','Asked','Result','Text search','Why'],[(f"`{x['q']}`",Q[x['q']]['q'],cell(x),cell(X20[x['q']]),WHY.get(x['q'],NEST)) for x in fail])
eq('nested',sum(x['q'] not in WHY for x in fail),5)
fail=[x for x in t20 if not x['right']];eq('text misses',len(fail),39)
T['r20textfail']=table(['Question','Asked','Result','SCMT'],[(f"`{x['q']}`",Q[x['q']]['q'],cell(x),cell(S20[x['q']])) for x in fail])
T['r19']=table(['Question','Repeat','Result','Seconds'],[(f"`{x['q']}`",x['rep'],cell(x),f"{x['sec']:.0f}") for x in R['19']])

# ---------- round 21: the round 20 questions, a hosted 35B model
g21={w:{x['q']:x for x in pick('21',way=w)} for w in WAY};s21,t21=list(g21['scmt'].values()),list(g21['text'].values())
eq('21 same questions',(set(g21['scmt']),set(g21['text'])),(set(S20),set(S20)))
for w,g,a,c in(('scmt',s21,93,(546,549,3,0)),('text',t21,84,(482,549,22,3))):eq('21 '+w,(right(g),len(g)),(a,98));eq('21 callers '+w,(tot(g,'hit'),tot(g,'need'),tot(g,'wrong'),none(g)),c)
A21=sum(g21['scmt'][q]['right'] and not g21['text'][q]['right'] for q in S20);B21=sum(g21['text'][q]['right'] and not g21['scmt'][q]['right'] for q in S20);eq('21 split',(A21,B21,round(sign(A21,B21),4)),(11,2,.0225))
rows=[]
def line21(n,f,pub):
    a,b=part(s21,f),part(t21,f);eq('21 '+n,(a[0],b[0]),pub);rows.append((n,f'{a[0]} of {a[1]}',f'{b[0]} of {b[1]}'))
line21('**All**',lambda x:1,(93,84));line21('Small projects',lambda x:x['q'] in SMALL,(49,46));line21('Large projects',lambda x:x['q'] not in SMALL,(44,38))
line21('"Where is the code"',lambda x:x['kind']=='find',(32,29));line21('"Who calls"',lambda x:x['kind']!='find',(61,55))
for p,v in(('naga',(16,10)),('matplotlib',(9,10)),('sqlalchemy',(11,10)),('tokio',(8,8))):line21(p,lambda x:proj(x)==p,v)
rows+=[('Callers found',f"{tot(s21,'hit')} of 549",f"{tot(t21,'hit')} of 549"),('Wrong callers',tot(s21,'wrong'),tot(t21,'wrong')),('No answer',none(s21),none(t21)),
 ('Seconds a question, average / median',f'{mean(s21,sec):.1f} / {st.median(map(sec,s21)):.1f}',f'{mean(t21,sec):.1f} / {st.median(map(sec,t21)):.1f}'),('Tokens a question',f'{mean(s21,tk):,.0f}',f'{mean(t21,tk):,.0f}'),
 ('Malformed tool calls',tot(s21,'bad'),tot(t21,'bad')),('Cost of the 98',f"${tot(s21,'cost'):.3f}",f"${tot(t21,'cost'):.3f}")]
T['r21sum']=table(['','With SCMT','Text search and file reading'],rows);T['r21p']=f'{sign(A21,B21):.3f}'
fail=[x for x in s21 if not x['right']];eq('21 SCMT misses',len(fail),5)
T['r21scmtfail']=table(['Question','Asked','Result','Text search'],[(f"`{x['q']}`",Q[x['q']]['q'],cell(x),cell(g21['text'][x['q']])) for x in fail])

# ---------- round 22: the same questions, DeepSeek
g22={w:{x['q']:x for x in pick('22',way=w)} for w in WAY};s22,t22=list(g22['scmt'].values()),list(g22['text'].values())
eq('22 same questions',(set(g22['scmt']),set(g22['text'])),(set(S20),set(S20)))
for w,g,a,c in(('scmt',s22,74,(313,549,1,21)),('text',t22,84,(374,549,2,11))):eq('22 '+w,(right(g),len(g)),(a,98));eq('22 callers '+w,(tot(g,'hit'),tot(g,'need'),tot(g,'wrong'),none(g)),c)
A22=sum(g22['scmt'][q]['right'] and not g22['text'][q]['right'] for q in S20);B22=sum(g22['text'][q]['right'] and not g22['scmt'][q]['right'] for q in S20);eq('22 split',(A22,B22,round(sign(A22,B22),3)),(4,14,.031))
rows=[]
def line22(n,f,pub):
    a,b=part(s22,f),part(t22,f);eq('22 '+n,(a[0],b[0]),pub);rows.append((n,f'{a[0]} of {a[1]}',f'{b[0]} of {b[1]}'))
line22('**All**',lambda x:1,(74,84));line22('Small projects',lambda x:x['q'] in SMALL,(43,49));line22('Large projects',lambda x:x['q'] not in SMALL,(31,35))
line22('"Where is the code"',lambda x:x['kind']=='find',(29,32));line22('"Who calls"',lambda x:x['kind']!='find',(45,52))
for p,v in(('naga',(10,8)),('matplotlib',(8,10)),('sqlalchemy',(8,9)),('tokio',(5,8))):line22(p,lambda x:proj(x)==p,v)
rows+=[('Callers found',f"{tot(s22,'hit')} of 549",f"{tot(t22,'hit')} of 549"),('Wrong callers',tot(s22,'wrong'),tot(t22,'wrong')),('No answer within 15 steps',none(s22),none(t22)),
 ('Tool calls a question, without `answer`',f'{mean(s22,cl):.1f}',f'{mean(t22,cl):.1f}'),('Seconds a question, average / median',f'{mean(s22,sec):.1f} / {st.median(map(sec,s22)):.1f}',f'{mean(t22,sec):.1f} / {st.median(map(sec,t22)):.1f}'),
 ('Tokens a question',f'{mean(s22,tk):,.0f}',f'{mean(t22,tk):,.0f}'),('Malformed tool calls',tot(s22,'bad'),tot(t22,'bad')),('Cost of the 98',f"${tot(s22,'cost'):.3f}",f"${tot(t22,'cost'):.3f}")]
T['r22sum']=table(['','With SCMT','Text search and file reading'],rows)
C22=collections.defaultdict(list)
for x in load('results22/thinking.jsonl'):C22[x['run']]+=[c[0] for c in x['calls']]
fail=[x for x in s22 if not x['right']];eq('22 SCMT failures, with a caller list asked for',(len(fail),sum('callers' in C22[x['run']] for x in fail)),(24,22))
eq('22 no list_files in the SCMT tools',sum('list_files' in C22[x['run']] for x in s22),0)
after=[len([c for c in C22[x['run']][C22[x['run']].index('callers')+1:] if c!='answer']) for x in s22 if 'callers' in C22[x['run']]]
T['r22after']=f'{st.median(after):.0f}';T['r22lists']=str(len(after))
T['r22fail']=table(['Question','Asked','SCMT','Caller list asked for','Text search'],[(f"`{x['q']}`",Q[x['q']]['q'],cell(x),'yes' if 'callers' in C22[x['run']] else 'no',cell(g22['text'][x['q']])) for x in fail])

# ---------- round 23: 40 of the questions, Mistral 5 Nano
g23={w:{x['q']:x for x in pick('23',way=w)} for w in WAY};s23,t23=list(g23['scmt'].values()),list(g23['text'].values())
eq('23 same questions',(set(g23['scmt'])==set(g23['text']),set(g23['scmt'])<=set(S20),len(s23)),(True,True,40))
for w,g,c in(('scmt',s23,(90,128,0,5)),('text',t23,(90,128,1,2))):
    C=[x for x in g if x['kind']!='find'];eq('23 '+w,(right(g),(tot(C,'hit'),tot(C,'need'),tot(C,'wrong'),none(g))),(35,c))
rows=[]
def line23(n,f,pub):
    a,b=part(s23,f),part(t23,f);eq('23 '+n,(a,b),pub);rows.append((n,f'{a[0]} of {a[1]}',f'{b[0]} of {b[1]}'))
call=lambda x:x['kind']!='find'
line23('**All**',lambda x:1,((35,40),(35,40)));line23('"Where is the code", small projects',lambda x:x['kind']=='find',((19,20),(18,20)))
line23('"Who calls", small projects',lambda x:call(x) and x['q'] in SMALL,((9,10),(10,10)));line23('"Who calls", large projects',lambda x:call(x) and x['q'] not in SMALL,((7,10),(7,10)))
rows+=[('Callers found','90 of 128','90 of 128'),('Wrong callers',0,1),('No answer within 15 steps',none(s23),none(t23)),('Steps a question',f"{tot(s23,'steps')/40:.1f}",f"{tot(t23,'steps')/40:.1f}"),
 ('Seconds a question',f'{mean(s23,sec):.1f}',f'{mean(t23,sec):.1f}'),('Tokens a question',f'{mean(s23,tk):,.0f}',f'{mean(t23,tk):,.0f}'),('Malformed tool calls',tot(s23,'bad'),tot(t23,'bad')),('Cost of the 40',f"${tot(s23,'cost'):.3f}",f"${tot(t23,'cost'):.3f}")]
T['r23sum']=table(['','With SCMT','Text search and file reading'],rows)

# ---------- rounds 1 to 8: totals read out of the saved score files
def first(f,pre=''):return next(l for l in (H/f).read_text().splitlines() if l.startswith(pre))
def cl_(l):
    m=re.search(r'answers (\d+).*?found (\d+)/(\d+) = ([\d.]+%).*?wrong (\d+)/(\d+) = ([\d.]+%).*?silently incomplete (\d+)/(\d+) = ([\d.]+%)',l);return m.groups()
CPP=[('4, C','program03','results4/score_program03.txt','',('100.00%','1.08%','0.00%')),('4, C','program04','results4/score_program04.txt','',('100.00%','0.00%','0.00%')),('4, C','program05','results4/score_program05.txt','',('99.73%','0.00%','0.00%'))]
CPP+=[('5, C++',n,f'results5/step4-{f}-new5.txt','',v) for n,f,v in(('jsoncpp','jsoncpp',('91.00%','2.63%','5.88%')),('yaml-cpp','yamlcpp',('56.13%','0.09%','2.85%')),('leveldb','leveldb',('81.81%','0.40%','5.57%')),('ESP32 WiFi','WiFi',('98.91%','4.13%','1.15%')),('ESP32 Update','Update',('100.00%','0.00%','0.00%')),('ESP32 Preferences','Preferences',('100.00%','0.00%','0.00%')),('ESP32 HTTPClient','HTTPClient',('100.00%','1.56%','0.00%')))]
CPP+=[('6, C++',n,f'results6/heldout-{f}-new6.txt','',v) for n,f,v in(('re2','re2',('93.03%','1.53%','3.60%')),('SQLiteCpp','sqlitecpp',('99.81%','0.38%','1.12%')),('cxxopts','cxxopts',('87.77%','3.39%','1.16%')),('benchmark','benchmark',('50.42%','1.36%','5.08%')))]
CPP+=[('7, C++',n,'results7/heldout-new.txt',f+':',v) for n,f,v in(('snappy','snappy',('80.13%','0.39%','1.83%')),('double-conversion','dconv',('98.33%','8.26%','0.65%')),('CLI11','cli11',('96.01%','0.35%','3.50%')),('spdlog','spdlog',('77.23%','4.75%','0.92%')))]
rows=[]
for r,n,f,pre,v in CPP:
    a,h,q,hp,w,g,wp,s_,z,sp=cl_(first(f,pre));eq(f'round {r} {n}',(hp,wp,sp),v);rows.append((r,n,a,f'{h} of {q} = {hp}',f'{w} of {g} = {wp}',f'{s_} of {z} = {sp}'))
T['cpp']=table(['Round','Project, not used while building','Answers','Callers found','Wrong callers','Silently incomplete answers'],rows)
rows=[]
for r,f,v in(('2','results2/old.txt',('98.2','1.10','35')),('2','results2/new.txt',('98.5','1.09','23')),('3','results3/old.txt',None),('3','results3/new.txt',('97.8','0.69','20')),('5','results5/step5-old5.txt',None),('5','results5/step5-new5.txt',('98.8','1.43','10'))):
    m=re.search(r'found ([\d.]+)% wrong ([\d.]+)% silent misses (\d+)',first(f,'found'));eq(f,m.groups(),v or m.groups());rows.append((r,'before' if 'old' in f else '**after**',m[1]+' %',m[2]+' %',m[3]))
T['early']=table(['Round','Version','Callers found','Wrong callers','Callers missed without a warning'],rows)
for l,v in(('codegraph',('89.3','2.5','39','39')),('ripwire',('90.8','10.1','32','31')),('codemap',('97.5','0.0','15','2'))):
    eq('round 1 '+l,re.search(r'found +([\d.]+)% +wrong +([\d.]+)%.*blind +(\d+) +silent +(\d+)',next(x for x in (H/'RESULTS-heldout.txt').read_text().splitlines() if x.startswith(l) and 'TOTAL     all' in x)).groups(),v)
p8=[(int(m[2]),m[3]) for l in (H/'results8/part2.txt').read_text().splitlines() if (m:=re.match(r'\s+(\d+)\s+(\d+)\s+(.*)',l))];eq('round 8',(sum(a<=3 for a,_ in p8),len(p8)),(47,75))

# ---------- the other figures quoted in the older reports
def reps(m,rounds):return [right(g) for r in rounds for rep in sorted({x['rep'] for x in R[r]},key=str) if (g:=[x for x in R[r] if x['model']==m and x['rep']==rep])]
for m,rr,v in(('solo',('13','15'),[43,39,43]),('plain',('13','15'),[42,40,43]),('4b-solo',('14','15'),[42,40,40]),('spec',('13','15'),[38,40,35]),('ollama',('13','15'),[31,39,41]),('2b-off',('14','15'),[31,26,25]),('4b-think',('16',),[50,50,49])):eq('repeats '+m,reps(m,rr),v)
big=lambda x:x['q'] not in SMALL
eq('text, large, no answer',(none([x for x in t20 if big(x)]),sum(not x['right'] for x in t20 if big(x))),(21,33));eq('SCMT faster',sum(S20[q]['sec']<X20[q]['sec'] for q in S20),79)
eq('without naga',(part(s20,lambda x:proj(x)!='naga'),part(t20,lambda x:proj(x)!='naga')),((66,82),(57,82)));eq('small, seconds',[round(st.mean(x['sec'] for x in g if not big(x))) for g in(s20,t20)],[40,77])
for w,v in(('scmt',(10,7)),('text',(9,3))):eq('18 '+w,(part(pick('18',way=w),lambda x:not big(x))[0],part(pick('18',way=w),big)[0]),v)

# ---------- every failed run, by name
def lists(x):
    A=list(dict.fromkeys(map(llm9.norm,x['places'] or [])));V=list(map(llm9.norm,Q[x['q']]['want']));j=lambda L:'; '.join('::'.join(y) for y in L) or '–'
    if x['kind']=='find':return 'one of: '+j(V),j(A)
    return j([w for w in V if not any(llm9.same(a,w) for a in A)]),j([a for a in A if not any(llm9.same(a,w) for w in V)])
o=['# Every failed test, by name','Made by `fullreport.py` from the raw results. What was asked is in the last part; a caller is written as file::function.\n']
o+=['## Rounds 1 to 8: SCMT itself, without a model','What the scorers wrote down, unchanged. Round 1 and the documents of round 4 kept only totals; their names were listed again on 2026-12-26 with the frozen',
 'builds of that time, and all totals came out the same. Rounds 5 and 6 list at most 40 functions a C++ project (silent misses first), rounds 2, 3 and 5 at most 3 callers a function, round 7 at most 400 functions.',
 'In the C++ lists `False` means no warning, `True` means the answer had a warning.\n']
def raw(title,file,keep):
    L=[l for l in (H/file).read_text().splitlines() if keep(l)];o.extend([f'### {title}',f'`bench/{file}`, {len(L)} lines','```text',*L,'```\n'])
gap=lambda l:'| MISS' in l and not('| MISS 0 [] | BAD [] |' in l)
raw('Round 1, held out','names/round1.txt',lambda l:'MISS' in l);raw('Round 2, held out','results2/new.txt',gap);raw('Round 3, held out','results3/new.txt',gap)
raw('Round 4, documents (right place not among the first 3)','names/round4-documents.txt',lambda l:l.startswith('==') or (l[:2].strip().isdigit() and int(l.split()[0])>3))
for p in('program03','program05','program04'):raw(f'Round 4, C, {p}',f'results4/score_{p}.txt',lambda l:l.startswith('  '))
raw('Round 5, Rust and Python','results5/step5-new5.txt',gap)
for p in('jsoncpp','yamlcpp','leveldb','WiFi','HTTPClient'):raw(f'Round 5, C++, {p}',f'results5/step4-{p}-new5.txt',lambda l:l.startswith('  '))
for p in('re2','sqlitecpp','cxxopts','benchmark'):raw(f'Round 6, C++, {p}',f'results6/heldout-{p}-new6.txt',lambda l:l.startswith('  '))
raw('Round 7, C++, four projects','results7/heldout-new.txt',lambda l:True)
raw('Round 8, search (place of the first right answer, old and new model; 99 = not shown; more than 3 is a miss)','results8/part2.txt',lambda l:(m:=re.match(r'\s+(\d+)\s+(\d+)\s',l)) and int(m[2])>3)
NF=0
for r,l in R.items():
    F=[x for x in l if not x['right']];NF+=len(F);o.append(f"## Round {r.replace('9/void-grep-bug','9, first pilot (void: grep was broken)')}: {len(F)} of {len(l)} runs failed\n")
    if F:o.append(table(['Question','Model or setup','Way','Repeat','Result','Missing','Named wrongly'],[(f"`{x['q']}`"+(' (wrong key, dropped)' if r=='10' and x['q'] in BAD else ''),x['model'],WAY[x['way']],x['rep'],cell(x).replace('**',''),*lists(x)) for x in sorted(F,key=lambda x:(x['model'],x['way'],x['q'],str(x['rep'])))])+'\n')
o+=['## What was asked',table(['Question','Kind','Project','Text'],[(f'`{q}`',{'find':'where is the code'}.get(x['kind'],'who calls'),x['dir'].split('/')[-1],x['q']) for q,x in sorted(Q.items())])]
(H/'FAILED.md').write_text('\n'.join(o)+'\n');T['nfail']=f'{NF:,}'

# ---------- the thinking of round 20's failed questions, readable
TH=collections.defaultdict(list)
for x in load('results20/thinking.jsonl'):TH[x['run']].append(x)
eq('thinking steps',sum(map(len,TH.values())),1323);T['thchars']=f"{sum(len(x['thinking']) for l in TH.values() for x in l):,}"
for w,file in(('scmt','thinking-scmt-failures.md'),('text','thinking-text-failures.md')):
    F=[x for x in g20[w] if not x['right']]
    o=[f'# Round 20: what the model thought in the {len(F)} questions it failed with {WAY[w]}','Unchanged text from `results20/thinking.jsonl`, made readable by `fullreport.py`. The tool results are in `logs/results20-talk.tar.zst`.\n']
    for x in F:
        m,b=lists(x);o+=[f"## {x['q']}",f"Asked: {Q[x['q']]['q']}  ",f"Result: {cell(x).replace('**','')}, {x['sec']:.0f} s  ",f'Missing: {m}  ',f'Named wrongly: {b}\n']
        for i,s in enumerate(TH[x['run']],1):
            fence='`'*max(3,1+max((len(z) for z in re.findall('`+',s['thinking']+s['text'])),default=0))
            o+=[f"**Step {i}** (ended by: {s['end']})",fence+'text',s['thinking'].strip() or '(no thinking text)',fence]
            if s['text'].strip():o+=['Said:',fence+'text',s['text'].strip(),fence]
            for c in s['calls']:a=c['arguments'];o.append(f"Called: `{c['name']} {a if isinstance(a,str) else json.dumps(a)}`\n")
    (H/file).write_text('\n'.join(o)+'\n')

T['checks']=f'{CHECKS:,}'
t=(H/'fullreport.md').read_text()
used=set(re.findall(r'\{\{(\w+)\}\}',t));assert used<=set(T),used-set(T);print('not used:',set(T)-used)
for k in used:t=t.replace('{{%s}}'%k,T[k])
(H.parent/'FULL-REPORT.md').write_text(t);print(CHECKS,'checks passed,',RESCORED,'runs scored again,',NF,'failed runs listed')
