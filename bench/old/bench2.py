import sys;S0,S=sys.argv[1:3];sys.path.insert(0,S0);sys.argv=['x',S]
import bench as B,glob
B.score('ripwire',B.ripwire())
for n,p in(('codegraph','/r-codegraph/.codegraph/codegraph.db'),('tokensave','/r-tokensave/.tokensave/tokensave.db')):
    B.score(n,B.rows(B.sq(S+p,B.Q.format(f='file_path',l='start_line',i='id',s='source',t='target',k='kind',v='calls'))))
B.score('code-review-graph',B.rows(B.sq(S+'/r-crg/.code-review-graph/graph.db',B.Q.format(f='file_path',l='line_start',i='qualified_name',s='source_qualified',t='target_qualified',k='kind',v='CALLS')),S+'/r-crg/'))
d=[x for x in glob.glob(S0+'/tools/home/.cache/codebase-memory-mcp/*.db') if S.rsplit('/',1)[1]+'-r-cbm' in x]
if d:B.score('codebase-memory',B.rows(B.sq(d[0],B.Q.format(f='file_path',l='start_line',i='id',s='source_id',t='target_id',k='type',v='CALLS'))))
