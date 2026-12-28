"""Development helper: rank of the accepted answer for each development question."""
import subprocess,re,os,sys
sys.path.insert(0,os.path.dirname(os.path.abspath(__file__)));from questions import DEV
B=os.path.dirname(os.path.abspath(__file__));r=[]
for p,q,w in DEV:
    o=subprocess.run([B+'/../target/release/scmt','search',q,'--limit','60'],cwd=f'{B}/work/dev/{p}',capture_output=True,text=True).stdout
    L=[l for l in o.split('\n') if l and l[0]!=' '];k=next((i+1 for i,l in enumerate(L) if any((x.split('::')[0]+':' in l and re.search(r'\b'+x.split('::')[1]+r'\b',l)) if '::' in x else x in l for x in w)),99);r.append(k)
print(r,'mean 1/rank %.2f'%(sum(1/k for k in r)/len(r)))
