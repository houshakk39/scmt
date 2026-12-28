import json,subprocess,sys
O,N,P,K=sys.argv[1:5];f=sorted({n.split('|')[1] for n in json.load(open(K))['nodes']});d=[]
run=lambda b,n:subprocess.run([b,'callers',n,'--root',P,'--vendor','--limit','999'],capture_output=True,text=True).stdout.split('Note: SCMT')[0]
for n in f:
    a,b=run(O,n),run(N,n)
    if a!=b:d.append(n)
    if a!=b and len(d)<4:print(n,'\n--old\n',a[:500],'\n--new\n',b[:500])
print(len(f),'questions,',len(d),'different',d[:20])
