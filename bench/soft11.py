"""Second score of round 11, added after seeing part A of qwen3: the same places, but written as SCMT or grep print them also count
("src/a.rs:12 K::f", "src/a.rs:12,15 f", "src/a.rs f"). For both ways alike. The strict score stays the official one."""
import re,sys
import llm11,llm9
def fix(p):
    p=str(p).strip().strip('`')
    m=re.match(r'^(\S+?\.\w+)(?::\d+(?:,\d+)*)?:?(?:\s+|::)(?:\d+(?:,\d+)*\s+)?([\w~$][\w:.~$#]*)',p)
    return f'{m[1]}::{m[2]}' if m else p
def soft(q,r):return llm9.score(q,[fix(p) for p in r['places'] or []])
def questions(part):return {q['id']:q for q in (llm11.easy if part=='easy' else llm11.hard)()}
if __name__=='__main__':
    for a,b in {'src/a.rs:12 K::f':'src/a.rs::K::f','a.c:3,9 f':'a.c::f','a/x.py::f':'a/x.py::f','a/x.py::K.f':'a/x.py::K.f','a.rs:7::f':'a.rs::f','a.py:266':'a.py:266','f':'f'}.items():assert fix(a)==b,(a,fix(a))
    for part in('easy','hard','handed'):
        Q=questions(part)
        for m in llm11.MODELS:
            for w in('scmt','text'):
                g=[r for r in llm11.rows(part) if r['model']==m and r['way']==w]
                if not g:continue
                s=[soft(Q[r['q']],r) for r in g];h=lambda k,v:sum(x.get(k,0) for x in v)
                print(f"{part:7}{m:6}{w:5} n {len(g):3} | strict right {h('right',g)} found {h('hit',g)}/{h('need',g)} wrong {h('wrong',g)} | forgiving right {h('right',s)} found {h('hit',s)} wrong {h('wrong',s)}")
