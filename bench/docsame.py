"""Mark 7: are the first 3 document places the same with two programs? usage: docsame.py OLD NEW (18 questions of round 4, 10 new ones)"""
import subprocess,re,sys,pathlib
from docq import Q
W=pathlib.Path(__file__).resolve().parent/'work'
N=['connect the card reader wires','card will not mount','which pins have a pull up','create a new device in the cloud','send a value to the phone app','check the server certificate','use a shared key instead of a certificate','protect a variable used by two tasks','what happens without the lock','make a switch that can be turned on by voice']
def top(b,d,q):
    o=subprocess.run([b,'search',q,'--root',W/d],capture_output=True,text=True).stdout.split('\n');I=[i for i,l in enumerate(o) if re.match(r'\S+:\d+ ',l)]
    return '\n'.join(o[:I[3]] if len(I)>3 else o),I and len('\n'.join(o))//4
same=0;T=[0,0]
for d,q in [('docs4',x[0]) for x in Q]+[('docs5',q) for q in N]:
    a,b=[top(x,d,q) for x in sys.argv[1:3]];same+=a[0]==b[0];T[0]+=a[1] or 0;T[1]+=b[1] or 0
    if a[0]!=b[0]:print('differs:',q)
n=len(Q)+len(N);print(f'first 3 places the same: {same} of {n}; mean tokens {T[0]//n} -> {T[1]//n}')
