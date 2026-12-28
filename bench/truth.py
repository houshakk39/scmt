"""Answer key. usage: truth.py ROOT OUT.json rust:CRATE_DIR python:GLOB_DIR ...
Rust references come from rust-analyzer, Python references from pyright: neither is a tool under test.
callers = functions that call it directly (required)
allowed = functions that mention it without calling it (neither required nor wrong)
unknown = call sites of that name the language server cannot resolve at all (neither required nor wrong)
Functions nested in others count as their outermost function."""
import json,subprocess,os,sys,pathlib,ast,collections,re,threading,queue
R=pathlib.Path(sys.argv[1]).resolve()
class LS:
    def __init__(s,cmd,root,opts,cfg=None):
        s.p=subprocess.Popen(cmd,stdin=subprocess.PIPE,stdout=subprocess.PIPE,stderr=subprocess.DEVNULL,cwd=root);s.i=0;s.quiet=False;s.cfg=cfg;s.q=queue.Queue();threading.Thread(target=s.pump,daemon=True).start()
        s.req('initialize',{'processId':None,'rootUri':root.as_uri(),'workspaceFolders':[{'uri':root.as_uri(),'name':'x'}],'capabilities':{'workspace':{'configuration':not cfg,'workspaceFolders':True},'textDocument':{'documentSymbol':{'hierarchicalDocumentSymbolSupport':True}},'experimental':{'serverStatusNotification':True}},'initializationOptions':opts})
        s.send({'method':'initialized','params':{}})
        if s.cfg:s.send({'method':'workspace/didChangeConfiguration','params':{'settings':{'python':{'analysis':{'diagnosticMode':'openFilesOnly'}}}}})
    def send(s,o):
        b=json.dumps({'jsonrpc':'2.0',**o}).encode();s.p.stdin.write(b'Content-Length: %d\r\n\r\n'%len(b)+b);s.p.stdin.flush()
    def pump(s):
        while (r:=s.read()) is not None:s.q.put(r)
        s.q.put(None)
    def read(s):
        n=0
        while (l:=s.p.stdout.readline().strip()):
            if l.lower().startswith(b'content-length'):n=int(l.split(b':')[1])
        return json.loads(s.p.stdout.read(n)) if n else None
    def recv(s):
        r=s.q.get(timeout=120)
        if r is None:sys.exit('language server stopped')
        if r.get('method')=='experimental/serverStatus':s.quiet=r['params'].get('quiescent')
        if 'method' in r and 'id' in r:s.send({'id':r['id'],'result':[{'analysis':{'diagnosticMode':'openFilesOnly'}} if i.get('section')=='python' else {} for i in r['params'].get('items',[])] if s.cfg else [None]*len(r['params'].get('items',[])) if r['method']=='workspace/configuration' else None})
        return r
    def req(s,m,a):
        s.i+=1;me=s.i;s.send({'id':me,'method':m,'params':a})
        while True:
            r=s.recv()
            if r.get('id')==me and 'method' not in r:return r.get('result')
T=[];O={};texts={}
def text(f):
    if f not in texts:texts[f]=f.read_text().split('\n')
    return texts[f]
def u16(line,c):return len(line[:c].encode('utf-16-le'))//2
def back(line,c):return len(line.encode('utf-16-le')[:c*2].decode('utf-16-le','ignore'))
for arg in sys.argv[3:]:
    lang,d=arg.split(':');C=(R/d).resolve()
    if lang=='rust':
        files=sorted((C/'src').rglob('*.rs'));L=LS(['rust-analyzer'],C,{'checkOnSave':False,**json.loads(os.environ.get('RA','{}'))})
        while not L.quiet:L.recv()
    else:
        files=sorted(C.rglob('*.py'));L=LS(os.environ['PYRIGHT'].split(),R,{},{'python':{},'analysis':{'diagnosticMode':'openFilesOnly'}})
    for f in files:L.send({'method':'textDocument/didOpen','params':{'textDocument':{'uri':f.as_uri(),'languageId':lang,'version':1,'text':f.read_text()}}})
    spans=collections.defaultdict(list);fns=[]
    if lang=='rust':
        def walk(ss,f):
            for s in ss:
                a=s['range'];q=s['selectionRange']['start']
                if s['kind'] in(12,6,9):spans[f].append((a['start']['line'],a['end']['line'],s['name'],q['line']));fns.append((f,s['name'],q))
                walk(s.get('children') or [],f)
        for f in files:walk(L.req('textDocument/documentSymbol',{'textDocument':{'uri':f.as_uri()}}) or [],f)
    else:
        for f in files:
            try:t=ast.parse(f.read_text())
            except Exception:continue
            for n in ast.walk(t):
                if isinstance(n,(ast.FunctionDef,ast.AsyncFunctionDef)):
                    l=n.lineno-1;ln=text(f)[l];c=re.search(r'def\s+',ln).end()
                    spans[f].append((min([l]+[x.lineno-1 for x in n.decorator_list]),n.end_lineno-1,n.name,l));fns.append((f,n.name,{'line':l,'character':u16(ln,c)}))
    def owner(g,l):
        e=[x for x in spans.get(g,()) if x[0]<=l<=x[1]]
        if e:
            x=min(e,key=lambda x:(x[0],-x[1]));return (str(g.relative_to(R)),x[2])
    for f,sp in spans.items():
        for a,b,n,l in sp:O[f'{f.relative_to(R)}|{n}|{l+1}']=min([x for x in sp if x[0]<=a and b<=x[1]],key=lambda x:(x[0],-x[1]))[2]
    seen=set();mine=[]
    for f,n,q in fns:
        cs=set();al=set()
        for r in L.req('textDocument/references',{'textDocument':{'uri':f.as_uri()},'position':q,'context':{'includeDeclaration':False}}) or []:
            g=pathlib.Path(r['uri'][7:].replace('%2B','+'));l=r['range']['start']['line'];seen.add((g,l,r['range']['start']['character']))
            if g not in spans:continue
            ln=text(g)[l]
            if lang=='rust' and (ln.lstrip().startswith(('use ','pub use ')) or re.search(r'\bfn\s+$',ln[:back(ln,r['range']['start']['character'])])):continue
            k=owner(g,l)
            if k:
                al.add(k)
                if ln[back(ln,r['range']['end']['character']):].lstrip().startswith(('(','::<')):cs.add(k)
        t={'lang':lang,'file':str(f.relative_to(R)),'name':n,'line':q['line']+1,'callers':sorted(cs),'allowed':sorted(al),'unknown':[]};T.append(t);mine.append(t)
    names=collections.defaultdict(list)
    for t in mine:names[t['name']].append(t)
    unk=0
    for g in files:
        for l,ln in enumerate(text(g)):
            if os.environ.get('SKIP_COMMENTS') and ln.lstrip().startswith('//' if lang=='rust' else '#'):continue
            for m in re.finditer(r'\b([A-Za-z_]\w*)\s*(?:::<[^(]*>)?\(',ln):
                n=m[1];c=u16(ln,m.start(1))
                if n not in names or (g,l,c) in seen or re.search(r'\b(fn|def)\s+$',ln[:m.start(1)]):continue
                k=owner(g,l)
                if k and not L.req('textDocument/definition',{'textDocument':{'uri':g.as_uri()},'position':{'line':l,'character':c}}):
                    unk+=1
                    for t in names[n]:
                        if list(k) not in t['unknown']:t['unknown'].append(list(k))
    L.p.kill()
    print(arg,len(mine),'functions',sum(len(t['callers']) for t in mine),'required pairs',sum(not t['callers'] for t in mine),'without callers',unk,'unresolvable sites')
json.dump({'T':T,'outer':O},open(sys.argv[2],'w'))
