"""C++ answer key from the compiler, and the score against it (marks 11 and 12 of RULES5.md).
usage: cppkey.py PROJECT OUT.json g++ [flags]     g++ -O0 -fcallgraph-info on every .cpp/.cc file that compiles
       cppkey.py PROJECT OUT.json esp32 [flags]   the ESP32 compiler of PlatformIO, calls read from the object files
       cppkey.py --score PROJECT KEY.json BINARY [-v]
Direct calls between functions of the project. Left out on both sides: constructors, destructors and operators as the called
function (the compiler adds such calls itself), and begin/end of a `for (x : y)` loop. A lambda belongs to the function around it.
Functions are told apart by file and line; overloads of one qualified name are pooled, as SCMT pools them;
the question `f` is about every function whose qualified name ends in `f`, for the callers wanted and the callers given alike."""
STRICT=False # --strict: the scoring of rounds 5 and 6, code outside functions never counts
import json,re,subprocess,sys,pathlib,collections,tempfile,concurrent.futures as cf
def plain(s):
    """'void a::B<int>::f(int) const [with T = int]' -> 'a::B::f'"""
    s=s.split(' [with')[0]
    while True: # a class inside a function: 'main(int)::Local::f(int)'
        m=re.search(r'\((?:[^()]|\([^()]*\))*\)(?: const)?::',s)
        if not m or 'anonymous' in m[0]:break
        s=s[m.end():]
    s=re.sub(r'\(anonymous namespace\)::|\{anonymous\}::|<unnamed>::|\[abi:\w+\]','',s)
    m=re.search(r'\boperator\b',s)
    if m:return s[:m.start()].split(' ')[-1]+'operator'
    o='';d=0
    for i,c in enumerate(s):
        if c=='<':d+=1
        elif c=='>' and s[i-1]!='-':d-=1
        elif c=='(' and d==0:break
        elif d==0:o+=c
    return (o.strip().split() or [''])[-1].lstrip('*&')
def made(q):
    p=q.split('::');return p[-1].startswith(('~','operator')) or p[-1]=='operator' or len(p)>1 and p[-1]==p[-2]
def gpp(cc,s,flags,P,o):
    r=subprocess.run([cc,*flags,'-Dalways_inline=noinline','-w','-O0','-c','-fcallgraph-info','-o',o,s],cwd=P,capture_output=True,text=True)
    if r.returncode:return None,r.stderr
    N={};E=[];I=[];t=o.with_suffix('.ci').read_text()
    for m in re.finditer(r'node: \{ title: "(.*?)" label: "(.*?)\\n(.*?):(\d+):\d+(?:\\n[^"]*)?"( shape)?',t):
        if not m[5]:N[m[1]]=(m[2],m[3],int(m[4]))
    lab={m[1]:m[2] for m in re.finditer(r'node: \{ title: "(.*?)" label: "(.*?)\\n',t)}
    for m in re.finditer(r'edge: \{ sourcename: "(.*?)" targetname: "(.*?)" label: "(.*?):(\d+):\d+"',t):
        if m[2]=='__indirect_call':I.append((m[3],int(m[4])))
        elif m[1] in N:E.append((m[1],m[2].split(':',1)[-1] if m[2] not in lab else lab[m[2]],m[3],int(m[4])))
    return (N,E,I),''
def esp(cc,s,flags,P,o):
    r=subprocess.run([cc,*flags,'-w','-O0','-g1','-ffunction-sections','-c','-o',o,s],cwd=P,capture_output=True,text=True)
    if r.returncode:return None,r.stderr
    t=subprocess.run([cc.replace('g++','objdump'),'-drl','-C',o],capture_output=True,text=True,cwd=P).stdout;N={};E=[];I=[];f=None;at=None;last=None;names={}
    for l in t.split('\n'):
        m=re.match(r'[0-9a-f]+ <(.*)>:$',l)
        if m:f=m[1];at=None;continue
        m=re.match(r'(/?[^\s:]+\.\w+):(\d+)(?: \(discriminator \d+\))?$',l)
        if m:
            at=(m[1],int(m[2]))
            if f and f not in N:N[f]=(f,*at)
            continue
        if re.search(r'\tcallx\d+\t',l) and at:I.append(at)
        if re.search(r'\tcall\d+\t',l):last=at
        m=re.search(r'R_XTENSA_SLOT0_OP\s+(.*?)(?:\+0x[0-9a-f]+)?$',l)
        if m and last and f:
            y=m[1] # a static function: the relocation names its section
            if y.startswith('.text.'):y=names.setdefault(y,None) or names.__setitem__(y,subprocess.run([cc.replace('g++','c++filt'),y[6:]],capture_output=True,text=True).stdout.strip()) or names[y]
            if not y.startswith('.'):E.append((f,y,*last))
            last=None
    return (N,E,I),''
def build(P,out,how,flags):
    P=P.resolve();src=sorted(p for e in ('*.cpp','*.cc','*.cxx') for p in P.rglob(e));tmp=pathlib.Path(tempfile.mkdtemp())
    cc='g++' if how=='g++' else str(pathlib.Path.home()/'.platformio/packages/toolchain-xtensa-esp32/bin/xtensa-esp32-elf-g++')
    def one(a):
        i,s=a;x,e=(gpp if how=='g++' else esp)(cc,str(s),flags,P,tmp/f'{i}.o');t=subprocess.run([cc,*flags,'-w','-E',s],cwd=P,capture_output=True,text=True,errors='replace').stdout if x else '';return s,x,e,t
    def rel(p):p=(P/p).resolve();return str(p.relative_to(P)) if p.is_relative_to(P) else None
    with cf.ThreadPoolExecutor(6) as x:res=list(x.map(one,enumerate(src)))
    nodes={};calls=set();ind=set();live=collections.defaultdict(set);fail=[]
    for s,x,e,t in res:
        if x is None:fail.append((str(s.relative_to(P)),e[:200]));continue
        f=None;n=0
        for l in t.split('\n'):
            m=re.match(r'# (\d+) "(.*?)"',l)
            if m:n=int(m[1]);f=rel(m[2]);continue
            if f and l.strip():live[f].add(n)
            n+=1
        N,E,I=x;ind|={(rel(p),l) for p,l in I if rel(p)};lam=[];here={}
        for k,(lab,p,l) in N.items():
            p=rel(p)
            if not p:continue
            if 'lambda' in lab:lam.append((k,p,l))
            else:here[k]=f'{p}|{l}';nodes[here[k]]=plain(lab)
        for k,p,l in lam:
            up=[int(v.split('|')[1]) for v in here.values() if v.split('|')[0]==p and int(v.split('|')[1])<=l]
            if up:here[k]=f'{p}|{max(up)}'
        for a,b,p,l in E:
            if a in here and rel(p):calls.add((plain(b),here[a],rel(p),l))
    names=set(nodes.values());text={}
    def loop(q,p,l):
        if q.split('::')[-1] not in ('begin','end'):return False
        L=text.setdefault(p,(P/p).read_text(errors='replace').split('\n'));return 'for' in L[l-1] and q.split('::')[-1] not in L[l-1]
    K=collections.defaultdict(set)
    for q,a,p,l in calls:
        if q in names and not made(q) and not loop(q,p,l):K[q].add((a,p,l))
    names={q for q in names if re.fullmatch(r'[\w:]+',q)}
    json.dump({'how':how,'files':len(src),'failed':fail,'nodes':nodes,'callers':{q:sorted(K[q]) for q in sorted(names) if not made(q)},'indirect':sorted(ind),'live':{f:sorted(v) for f,v in live.items()}},open(out,'w'))
    print(P.name,len(src),'files',len(fail),'failed;',len(names),'functions,',sum(len({a for a,_,_ in v}) for v in K.values()),'callers');[print('  failed',a,b[:150].replace('\n',' ')) for a,b in fail[:6]]
def score(P,key,binary,V):
    K=json.load(open(key));live={f:set(v) for f,v in K['live'].items()};ind={tuple(x) for x in K['indirect']};cache={};long={};macros=set();by=collections.defaultdict(list)
    for p in P.rglob('*'):
        if p.suffix in ('.h','.hpp','.cpp','.cc','.c','.hh','.ipp'):macros|=set(re.findall(r'^[ \t]*#[ \t]*define[ \t]+(\w+)',p.read_text(errors='replace'),re.M))
    for k,q in K['nodes'].items():f,l=k.split('|');by[f,q.split('::')[-1]].append(int(l))
    def node(c):
        v=[l for l in by.get((c['file'],c['name']),()) if abs(l-c['line'])<4];k=f"{c['file']}|{c['line']}"
        if k in K['nodes']:return k # the function of a TEST(x) macro has another name for the compiler
        return f"{c['file']}|{min(v,key=lambda l:abs(l-c['line']))}" if v else None
    # code outside functions: for the compiler it is in a start-up function at the end of the file, or in the function that a macro makes on that line
    start=collections.defaultdict(set)
    for v in K['callers'].values():
        for a,p,l in v:
            if K['nodes'][a].endswith(')'): # '(static initializers for x.cc)'
                    start[p,l].add(a)
    def nodes(c):
        if c['name']!='<module>' or STRICT:k=node(c);return [k] if k else []
        return sorted({k for l in c['at'] for k in ([f"{c['file']}|{l}"] if f"{c['file']}|{l}" in K['nodes'] else start.get((c['file'],l),()))})
    pr=subprocess.Popen([binary,'batch','--vendor','--root',str(P)],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True)
    def ask(n):
        if n not in cache:pr.stdin.write(n+'\n');pr.stdin.flush();cache[n],long[n]=json.loads(pr.stdout.readline())
        return cache[n]
    lost=lambda a:str(a['warning'] or '').startswith('not ')
    tail=collections.defaultdict(list) # the question 'f' is about every function whose name ends in ::f
    for n in K['callers']:
        v=n.split('::');[tail['::'.join(v[i:])].append(n) for i in range(len(v))]
    need=found=given=wrong=dead=virt=silent=ans=warned=gone=needless=size=direct=0;M=[];W=[]
    for q,want in K['callers'].items():
        s=q;a=ask(q)
        if lost(a) and q.count('::')>1:
            b=ask('::'.join(q.split('::')[-2:]))
            if not lost(b):a=b;s='::'.join(q.split('::')[-2:])
        gone+=lost(a);got=collections.defaultdict(list);todo=[s];done=set()
        while todo:
            m=todo.pop()
            if m in done:continue
            done.add(m);r=ask(m)
            for c in r['callers']+(r['mentions'] if m!=s else []):
                for k in nodes(c):got[k]+=[(c['file'],l) for l in c['at']]
                if not nodes(c) and c['name'] in macros:todo.append(c['name'])
        w={x[0] for n in tail[s] for x in K['callers'].get(n,())};miss=w-set(got);need+=len(w);found+=len(w)-len(miss);ans+=1;warned+=bool(a['warning'])
        if miss:M.append((bool(a['warning']),q,sorted(miss)[:4]))
        silent+=bool(miss and not a['warning']);needless+=bool(a['warning'] and not miss and not lost(a));size+=len(long[s])
        direct+=len(w&{k for c in a['callers']+a.get('through',[]) for k in nodes(c)})
        for k,at in got.items():
            given+=1
            if k in w:continue
            if any(x in ind for x in at):virt+=1
            elif not any(l in live.get(f,()) for f,l in at):dead+=1
            else:wrong+=1;W.append((q,k,K['nodes'][k],at[:3]))
    print(f'answers {ans} (name not known {gone}) | found {found}/{need} = {100*found/max(need,1):.2f}% | wrong {wrong}/{given} = {100*wrong/max(given,1):.2f}% | virtual or pointer calls listed {virt} | other #if branch {dead} | silently incomplete {silent}/{ans} = {100*silent/max(ans,1):.2f}% | with a warning {warned} | needless warnings {needless}/{ans} = {100*needless/max(ans,1):.2f}% | in the answer itself {direct}/{need} = {100*direct/max(need,1):.2f}% | mean length {size/max(ans,1):.0f} characters')
    pr.stdin.close()
    if V:
        for x in sorted(M)[:400]:print('  miss',x)
        for x in W[:400]:print('  wrong',x)
if __name__=='__main__':
    STRICT='--strict' in sys.argv
    if sys.argv[1]=='--score':score(pathlib.Path(sys.argv[2]).resolve(),sys.argv[3],sys.argv[4],'-v' in sys.argv)
    else:build(pathlib.Path(sys.argv[1]),sys.argv[2],sys.argv[3],sys.argv[4:])
