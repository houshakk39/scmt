"""C answer key from gcc's own call graph, and the score against it.
usage: ckey.py PROJECT OUT.json          (PROJECT = a copy of a CubeIDE project folder)
       ckey.py --score PROJECT KEY.json BINARY [-v]"""
import json,re,subprocess,sys,pathlib,collections,shlex,concurrent.futures as cf
GCC=next(pathlib.Path('/opt/st').glob('stm32cubeide_*/plugins/*gnu-tools-for-stm32*/tools/bin/arm-none-eabi-gcc'),None)
CPU={'F0':'cortex-m0','G0':'cortex-m0plus','L0':'cortex-m0plus','F1':'cortex-m3','F2':'cortex-m3','L1':'cortex-m3','F3':'cortex-m4','F4':'cortex-m4','G4':'cortex-m4','L4':'cortex-m4','F7':'cortex-m7','H7':'cortex-m7','L5':'cortex-m33','U5':'cortex-m33','H5':'cortex-m33','C0':'cortex-m0plus'}
FPU={'cortex-m4':['-mfpu=fpv4-sp-d16','-mfloat-abi=hard'],'cortex-m33':['-mfpu=fpv5-sp-d16','-mfloat-abi=hard'],'cortex-m7':['-mfpu=fpv5-d16','-mfloat-abi=hard']}
def settings(P):
    """[(source, folder to run in, flags)]: from the generated makefiles, else from .cproject."""
    o=[]
    for m in sorted(P.rglob('subdir.mk')):
        t=m.read_text(errors='replace');r=re.search(r'arm-none-eabi-gcc "\$<" (.*)',t);b=m.parent
        while b!=P and not (b/'makefile').exists():b=b.parent
        if not r:continue
        f=[x for x in shlex.split(re.sub(r'-M[FT]"[^"]*"|-o "[^"]*"','',r[1]))if re.match(r'-(I|D|m|std)',x)]
        s=re.search(r'C_SRCS \+= \\\n((?:.*\\\n)*.*\n)',t);o+=[((b/x).resolve(),b,f) for x in re.findall(r'\S+\.c\b',s[1])] if s else []
    if o:return o,'makefiles'
    c=next(P.rglob('.cproject'));t=c.read_text();t=t[:t.find('configuration.release') if 'configuration.release' in t else None];r=c.parent
    get=lambda k:[re.sub('&quot;','',v) for b in re.findall(r'<option[^>]*%s[^>]*>(.*?)</option>'%k,t,re.S) for v in re.findall(r'listOptionValue[^>]*value="([^"]*)"',b)]
    d=[x for x in dict.fromkeys(get('definedsymbols')) if x];i=[x for x in dict.fromkeys(get('includepaths')) if x and '${' not in x]
    cpu=CPU[re.search(r'STM32([A-Z]\d)',' '.join(d)+t)[1]]
    f=['-mcpu='+cpu,'-mthumb','-std=gnu11',*FPU.get(cpu,[]),*['-D'+x for x in d],*['-I'+x for x in i]]
    (r/'Debug').mkdir(exist_ok=True);return [(x.resolve(),r/'Debug',f) for x in sorted(r.rglob('*.c'))],'.cproject'
def build(P,out):
    P=P.resolve();src,how=settings(P);edges=collections.defaultdict(set);nodes={};live=collections.defaultdict(set);fail=[]
    def one(a):
        i,(s,b,f)=a;t=pathlib.Path(__import__('tempfile').gettempdir())/f'ckey{__import__("os").getppid()}';t.mkdir(exist_ok=True);o=t/f'{i}.o'
        r=subprocess.run([GCC,s,*f,'-w','-O0','-c','-fcallgraph-info','-o',o],cwd=b,capture_output=True,text=True)
        if r.returncode:return s,b,None,r.stderr[:300]
        e=subprocess.run([GCC,s,*f,'-w','-O0','-E'],cwd=b,capture_output=True,text=True,errors='replace').stdout;return s,b,o.with_suffix('.ci').read_text(),e
    rel=lambda b,p:str((b/p).resolve().relative_to(P)) if (b/p).resolve().is_relative_to(P) else None
    with cf.ThreadPoolExecutor(6) as x:res=list(x.map(one,enumerate(src)))
    for s,b,ci,e in res:
        if ci is None:fail.append((str(s),e));continue
        f=None;n=0
        for l in e.split('\n'):
            m=re.match(r'# (\d+) "(.*?)"',l)
            if m:n=int(m[1]);f=rel(b,m[2]);continue
            if f and l.strip():live[f].add(n)
            n+=1
        here={}
        for m in re.finditer(r'node: \{ title: "(.*?)" label: "(.*?)\\n(.*?):(\d+):\d+(?:\\n[^"]*)?"( shape)?',ci):
            p=rel(b,m[3])
            if p and not m[5]:here[m[1]]=(m[1].split(':')[-1],p,int(m[4]));nodes['%s|%s'%(p,here[m[1]][0])]=int(m[4])
        for m in re.finditer(r'edge: \{ sourcename: "(.*?)" targetname: "(.*?)"(?: label: "(.*?):(\d+):\d+")?',ci):
            if m[1] in here and m[3]:edges[m[2].split(':')[-1],here[m[2]][1] if m[2] in here else ''].add((here[m[1]][1],here[m[1]][0],rel(b,m[3]) or '',int(m[4])))
    names=collections.defaultdict(set)
    for k in nodes:names[k.split('|')[1]].add(k.split('|')[0])
    E=collections.defaultdict(set)
    for (n,p),v in edges.items():
        if n in names:E[n]|=v
    json.dump({'how':how,'files':len(src),'failed':fail,'nodes':nodes,'callers':{n:sorted(E.get(n,())) for n in names},'live':{f:sorted(v) for f,v in live.items()}},open(out,'w'))
    print(how,len(src),'files',len(fail),'failed;',len(names),'functions,',sum(map(len,E.values())),'calls');[print('  failed',a[-60:],b[:160].replace('\n',' ')) for a,b in fail[:5]]
def score(P,key,binary,verbose):
    K=json.load(open(key));live={f:set(v) for f,v in K['live'].items()};cache={};macros=set()
    for p in P.rglob('*.[ch]'):macros|=set(re.findall(r'^[ \t]*#[ \t]*define[ \t]+(\w+)',p.read_text(errors='replace'),re.M))
    pr=subprocess.Popen([binary,'batch','--vendor','--root',str(P)],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True)
    def ask(n):
        if n not in cache:pr.stdin.write(n+'\n');pr.stdin.flush();cache[n]=json.loads(pr.stdout.readline())[0]
        return cache[n]
    found=need=wrong=given=dead=silent=ans=warned=0;W=[];M=[];S=[]
    for n,want in K['callers'].items():
        a=ask(n);got={};todo=[n];done=set()
        while todo:
            m=todo.pop()
            if m in done:continue
            done.add(m)
            r=ask(m)
            for c in r['callers']+(r['mentions'] if m!=n else []):
                if c['name'] in macros and f"{c['file']}|{c['name']}" not in K['nodes']:todo.append(c['name'])
                else:got.setdefault((c['file'],c['name']),[]).extend((c['file'],l) for l in c['at'])
        w={(f,c) for f,c,_,_ in want};miss=w-set(got);need+=len(w);found+=len(w)-len(miss);ans+=1;note=a['warning'];warned+=bool(note)
        if miss:M.append((n,sorted(miss),note))
        if miss and not note:silent+=1;S.append(n)
        for (f,c),at in got.items():
            if f'{f}|{c}' not in K['nodes']:continue
            given+=1
            if (f,c) in w:continue
            if not any(l in live.get(g,()) for g,l in at):dead+=1
            else:wrong+=1;W.append((n,f,c,at))
    print(f'answers {ans} | found {found}/{need} = {100*found/max(need,1):.2f}% | wrong {wrong}/{given} = {100*wrong/max(given,1):.2f}% | other #if branch {dead} | silently incomplete {silent}/{ans} = {100*silent/max(ans,1):.2f}% | with a warning {warned}')
    pr.stdin.close()
    if verbose:
        for x in M[:25]:print('  miss',x)
        for x in W[:25]:print('  wrong',x)
if sys.argv[1]=='--score':score(pathlib.Path(sys.argv[2]).resolve(),sys.argv[3],sys.argv[4],'-v' in sys.argv)
else:build(pathlib.Path(sys.argv[1]),sys.argv[2])
