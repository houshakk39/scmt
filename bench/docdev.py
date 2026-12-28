"""Development document questions. (question, file, start of the accepted heading). usage: docdev.py BINARY [-v]"""
import subprocess,re,sys,pathlib
D=pathlib.Path(__file__).parent/'work/docdev'
Q=[('skip blanks around a token','nom_recipes.md','### Wrapper'),('ignore everything after two slashes','nom_recipes.md','### `// C++'),('parse base 8 numbers','nom_recipes.md','#### Octal'),('parse numbers written with 0x','nom_recipes.md','#### Hexa'),
('names of variables, letters digits and underscore','nom_recipes.md','### `Rust-Style'),('numbers with a decimal point and exponent','nom_recipes.md','### Floating'),('data that arrives in pieces over the network','nom.md','### Streaming'),('how do I add it to my project','nom.md','## Installation'),
('oldest compiler that still works','nom.md','## Rust version'),('who wrote it','nom.md','# Contributors'),('is it suited to reading binary files','nom.md','### Binary'),
('operations between arrays of unequal shape','ndarray.md','## Broadcasting'),('join two arrays','ndarray.md','### Stacking'),('cut an array in several pieces','ndarray.md','### Splitting'),('duplicate the data so that the original does not change','ndarray.md','### Deep Copy'),('multiply matrices','ndarray.md','### Matrix'),('turn a 3x4 array into 2x6','ndarray.md','### Changing'),('array filled with zeros','ndarray.md','### Some common'),
('are 16 byte atomics native on ARM','atomic.md','## 128-bit'),('single core chip without compare and swap','atomic.md','## <a'),
('private document question 1','program01_a.md','## private heading 1'),('private document question 2','program01_a.md','## private heading 2'),('private document question 3','program01_b.md','## private heading 3'),('private document question 4','program01_b.md','## private heading 4'),('private document question 5','program01_b.md','## private heading 5'),
('which languages can it not read','REPORT.md','## Where scmt'),('how fast is it','REPORT.md','## Speed'),('can I trust these numbers','REPORT.md','## How far')]
def span(f,h):
    L=(D/f).read_text().split('\n');a=next(i for i,l in enumerate(L) if l.startswith(h));n=len(h)-len(h.lstrip('#'));c=False
    for i in range(a+1,len(L)):
        if L[i].startswith('```'):c=not c
        m=re.match(r'(#+) ',L[i])
        if m and not c and len(m[1])<=n:return a+1,i
    return a+1,len(L)
sys.path.insert(0,str(pathlib.Path(__file__).parent));from docq import rank
r=[rank(sys.argv[1],str(D),q,f,*span(f,h))[0] for q,f,h in Q]
if '-v' in sys.argv:
    for k,q in zip(r,Q):
        if k>3:print('  ',k,q)
print('dev top1',sum(k<=1 for k in r),'top3',sum(k<=3 for k in r),'top5',sum(k<=5 for k in r),'of',len(Q),'mean 1/rank %.3f'%(sum(1/k for k in r)/len(r)))
