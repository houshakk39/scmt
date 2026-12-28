"""After round 20: the 65 "who calls" questions, SCMT answer taken over without a model, nested functions named by the outer one. usage: all65.py SCMT-PROGRAM ..."""
import json,re,ast,sys,time
import llm9,llm11
from pathlib import Path
H=Path(__file__).resolve().parent
R=[json.loads(l) for l in open(H/'results20/runs.jsonl')];Q={q['id']:q for q in llm11.easy()+llm11.hard()}
def outer(file,line):
    best=None;st=[ast.parse(file.read_text())]
    while st:
        for c in ast.iter_child_nodes(st.pop()):
            if isinstance(c,(ast.FunctionDef,ast.AsyncFunctionDef)):
                if min([c.lineno]+[d.lineno for d in c.decorator_list])<=line<=c.end_lineno:return c.name
            else:st.append(c)
for exe in sys.argv[1:]:
    llm9.shutil.which=lambda _:exe;n=0;bad=[];t=time.time();inc=0
    for r in R:
        if r['way']!='scmt' or r['kind']!='callers':continue
        q=Q[r['q']];h=llm11.handed(q,'scmt');P=[];on=False;inc+='INCOMPLETE' in h
        for l in h.split('\n'):
            if re.search(r' — \d+ callers?$',l):on=True
            elif on and (m:=re.match(r'  (\S+?):(\d+)(?:,\d+)* (\S+)',l)):
                x=outer(llm9.W/q['dir']/m[1],int(m[2])) if m[1].endswith('.py') else m[3]
                if x and x[0]!='(':P.append(m[1]+'::'+x)
        s=llm9.score(q,P);n+=s['right']
        if not s['right']:bad.append((r['q'],s['hit'],s['need'],s['wrong']))
    print(exe[-30:],n,'of 65; with a warning',inc,bad,round(time.time()-t,1),'s')
