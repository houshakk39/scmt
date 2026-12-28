"""Search questions already seen (questions.py): hits in 500 tokens. usage: seen.py BINARY [-v]"""
import subprocess,re,sys,os
sys.path.insert(0,os.path.dirname(os.path.abspath(__file__)));from questions import DEV,TEST
B=os.path.dirname(os.path.abspath(__file__));c={'code':[0,0],'doc':[0,0]};size=0
for s,Q in(('dev',DEV),('test',TEST)):
    for p,q,w in Q:
        o=subprocess.run([sys.argv[1],'search',q,'--root',f'{B}/work/{s}/{p}'],capture_output=True,text=True).stdout.replace(q,'');size+=len(o);t=o[:2000];k='code' if '::' in w[0] else 'doc'
        a=any((re.search(r'\b'+re.escape(x.split('::')[1])+r'\b',t) and x.split('::')[0].split('/')[-1] in t) if '::' in x else x in t for x in w)
        c[k][0]+=a;c[k][1]+=1
        if not a and '-v' in sys.argv:print('  miss',p,q,w)
print(c,'mean tokens',size//4//len(DEV+TEST))
