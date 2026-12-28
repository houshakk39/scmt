import subprocess,os,sys,json
S,RW,CG,TS,CBM=sys.argv[1:6];N=['unshare','--map-current-user','-n']
Q=[["private question 01", ["fn0534"]], ["private question 02", ["fn0064", "fn0535"]], ["private question 03", ["fn0013", "fn0011", "fn0014", "fn0017", "fn0016"]], ["private question 04", ["fn0258", "fn0256"]], ["private question 05", ["fn0130"]], ["private question 06", ["fn0128", "fn0232", "fn0187"]], ["private question 07", ["fn0536", "fn0327", "fn0537", "fn0538", "fn0355", "fn0324"]], ["private question 08", ["fn0079", "fn0067", "fn0078", "fn0080"]]]
def r(c,d):
    try:return subprocess.run(N+c,cwd=d,capture_output=True,text=True,timeout=60).stdout
    except Exception as e:return 'ERR '+str(e)
for q,w in Q:
    A={'codegraph':r([CG,'explore',q],S+'/r-codegraph'),'ripwire':r([RW,S+'/r-ripwire','--for='+q],S),'tokensave':r([TS,'tool','context',q],S+'/r-tokensave'),'cbm':r([CBM,'cli','--quiet','search_graph',json.dumps({'project':'tmp-claude-1000-s-073280032569-scratchpad-r-cbm','query':q,'limit':10})],S)}
    print('##',q,'| want',w)
    import re
    for k,o in A.items():
        hit=[x for x in w if re.search(r'\b(fn|def)\s+'+x+r'\b|n="'+x+r'"|[:. "]'+x+r'["\s(,`]',o)]
        print(f'   {k:10s} {len(o)//4:6d} tokens  hit={hit}')
    if q=='private question 04':
        for k,o in A.items():print('---',k,'\n',o[:700])
