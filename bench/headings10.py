"""Outlines of Markdown files in the cargo registry, old and new program. usage: headings10.py OLD NEW EMPTY_WORK_FOLDER"""
import subprocess,pathlib,re,shutil,sys
O,N,S=sys.argv[1:4];S=pathlib.Path(S)
R=pathlib.Path.home()/'.cargo/registry/src'
fs=[f for f in R.rglob('*.md') if f.is_file()][:3000]
H=re.compile(r'^ {0,3}<h[1-6][ \t>]|^ {0,3}<h[1-6]$',re.I|re.M)
c=S/'corp';shutil.rmtree(c,ignore_errors=True);(c).mkdir();(c/'a.py').write_text('def unrelated():\n    pass\n')
no=yes=bad=0;ch=[]
def out(b,f):return subprocess.run([b,'outline',f,'--root',str(c)],capture_output=True,text=True).stdout
seen=set()
for f in fs:
    t=f.read_bytes()
    if t in seen or len(seen)>=600 and not H.search(t.decode('utf8','replace')):continue
    seen.add(t);h=bool(H.search(t.decode('utf8','replace')));(c/'d.md').write_bytes(t);a,b=out(O,'d.md'),out(N,'d.md')
    if h:
        yes+=1
        if a==b:print("SAME",f.parent.name+"/"+f.name,H.search(t.decode("utf8","replace")).start(), repr(t.decode("utf8","replace")[H.search(t.decode("utf8","replace")).start():][:230]))
        if a!=b:ch.append((f,[l for l in b.split('\n') if l not in a.split('\n')][:2]))
    else:
        no+=1
        if a!=b:bad+=1;print('DIFF',f)
print('no html headings:',no,'files,',bad,'differ; with:',yes,'files,',len(ch),'changed')
for f,l in ch[:25]:print(f.parent.name,l)
