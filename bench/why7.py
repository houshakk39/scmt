"""Development only: every missed caller with the source line of the call.   why7.py PROJECT KEY.json BINARY [silent]"""
import json,sys,subprocess,ast,re
P,K,B=sys.argv[1:4];key=json.load(open(K));o=subprocess.run([sys.executable,'-I',__file__.replace('why7','cppkey'),'--score',P,K,B,'-v'],capture_output=True,text=True).stdout
for l in o.split('\n'):
    if not l.startswith('  miss'):continue
    w,q,ms=ast.literal_eval(l[7:])
    if w and 'silent' in sys.argv:continue
    m=ms[0];at=next((x for n,v in key['callers'].items() if n==q or n.endswith('::'+q) for x in v if x[0]==m),None)
    if at:print('W' if w else 'S',len(ms),q,'<-',f'{at[1]}:{at[2]}',open(f'{P}/{at[1]}',errors='replace').read().split('\n')[at[2]-1].strip()[:110])
