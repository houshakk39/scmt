"""Rank of the right section for the 25 document questions of round 8 (used up). usage, in bench/: faq10.py OLD NEW"""
import subprocess,re,sys
sys.path.insert(0,'.')
src=open('questions8.py').read();i=src.index("G,F,J,Z,A=");exec(src[i:])
W='work/r8/docs';R=[0,0]
def rank(b,q,ok):
    o=subprocess.run([b,'search',q,'--root',W],capture_output=True,text=True).stdout
    P=re.findall(r'^(\S+?):(\d+) ',o,re.M)
    for n,(f,l) in enumerate(P,1):
        if any(f==x and a<=int(l)<=z for x,a,z in ok):return n
    return None
for q,ok in DOCS:
    a,b=rank(sys.argv[1],q,ok),rank(sys.argv[2],q,ok);R[0]+=bool(a and a<4);R[1]+=bool(b and b<4)
    if a!=b or any(x[0]==F for x in ok):print(a,'->',b,'FAQ' if any(x[0]==F for x in ok) else '   ',q)
print('in first 3:',R,'of',len(DOCS))
