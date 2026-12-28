"""Round 8 part 2: 75 new questions, written by reading only, committed before the first search.
CODE: (project, may the question use words of the wanted name, question, accepted places; the first place is the wanted one)
DOCS: (question, accepted sections as (file, heading line, last line)).    questions8.py check | run OLD NEW"""
import json,re,subprocess,sys
from pathlib import Path
H=Path(__file__).resolve().parent;W=H/'work';P=W/'r8'/'p';D=W/'r8'/'docs'
def at(f,names):return [f+'::'+n for n in names.split()]
CODE=[
('walkdir',0,'do not go into folders that live on another disk',at('src/lib.rs','same_file_system is_same_file_system')+at('src/util.rs','device_num')),
('walkdir',0,'notice a symbolic link that points back to one of its own parents',at('src/lib.rs','check_loop')+at('src/error.rs','from_loop loop_ancestor')),
('walkdir',0,'yield the children of a folder before the folder itself',at('src/lib.rs','contents_first get_deferred_dir')),
('walkdir',1,'limit the number of open file descriptors',at('src/lib.rs','max_open push')),
('walkdir',1,'skip hidden directories with a filter',at('src/lib.rs','filter_entry skip_current_dir is_hidden FilterEntry')),
('hound',0,'fail when a sample is too large for the chosen number of bits',at('src/lib.rs','narrow_to_i16 narrow_to_i8 narrow_to_i24')),
('hound',0,'add more audio to the end of an existing file',at('src/write.rs','append new_append read_append')),
('hound',0,'choose the default loudspeaker positions, left, right and centre',at('src/write.rs','channel_mask')),
('hound',1,'seek to a point in time',at('src/read.rs','seek')),
('hound',1,'read the fmt chunk of a wave file',at('src/read.rs','read_fmt_chunk read_wave_format_pcm read_wave_format_ieee_float read_wave_format_extensible')),
('similar',0,'suggest the nearest known word for a misspelled one',at('src/text/mod.rs','get_close_matches')),
('similar',0,'how alike two texts are, as a number between 0 and 1',at('src/text/mod.rs','ratio')+at('src/common.rs','get_diff_ratio')+at('src/text/utils.rs','upper_seq_ratio calc')),
('similar',0,'give up on the exact comparison when it takes too long',at('src/text/mod.rs','timeout deadline iter_inline_changes_deadline')+at('src/common.rs','capture_diff_deadline capture_diff_slices_deadline')+at('src/algorithms/mod.rs','diff_deadline diff_slices_deadline')+at('src/algorithms/myers.rs','diff_deadline find_middle_snake conquer')+at('src/algorithms/lcs.rs','diff_deadline')+at('src/algorithms/patience.rs','diff_deadline')),
('similar',1,'split text into words',at('src/text/abstraction.rs','tokenize_words tokenize_unicode_words')),
('similar',1,'find the middle snake of two sequences',at('src/algorithms/myers.rs','find_middle_snake')),
('httpx',0,'do not leak the login when the server sends us to another website',at('httpx/_client.py','_redirect_headers')+at('httpx/_utils.py','same_origin')),
('httpx',0,'hide passwords when printing a request',at('httpx/_utils.py','obfuscate_sensitive_headers')+at('httpx/_urls.py','__repr__')+at('httpx/_models.py','__repr__')),
('httpx',0,'find out how many bytes an upload has without reading it',at('httpx/_utils.py','peek_filelike_length')+at('httpx/_multipart.py','get_length')),
('httpx',1,'build the digest authentication header',at('httpx/_auth.py','DigestAuth _build_auth_header')),
('httpx',1,'choose the transport for a url, such as a proxy',at('httpx/_client.py','_transport_for_url _get_proxy_map')),
('marshmallow',0,'write into a nested dictionary using a path with dots',at('src/marshmallow/utils.py','set_value')),
('marshmallow',0,'take one attribute out of a nested object instead of the whole object',at('src/marshmallow/fields.py','Pluck')),
('marshmallow',0,'combine two sets of problems found in the input',at('src/marshmallow/error_store.py','merge_errors store_error')),
('marshmallow',1,'create a schema class from a dictionary of fields',at('src/marshmallow/schema.py','from_dict')),
('marshmallow',1,'convert a unix timestamp to a datetime',at('src/marshmallow/utils.py','from_timestamp from_timestamp_ms')),
('sqlparse',0,'remove remarks from the query',at('sqlparse/filters/others.py','StripCommentsFilter')),
('sqlparse',0,'cut a script into separate queries at the right places',at('sqlparse/__init__.py','split')+at('sqlparse/engine/statement_splitter.py','StatementSplitter process _change_splitlevel')),
('sqlparse',0,'turn a query into a variable assignment for another programming language',at('sqlparse/filters/output.py','OutputPythonFilter OutputPHPFilter OutputFilter')),
('sqlparse',1,'get the type of a statement, such as SELECT or INSERT',at('sqlparse/sql.py','get_type')),
('sqlparse',1,'change the case of keywords',at('sqlparse/filters/tokens.py','KeywordCaseFilter _CaseFilter')),
('cjson',0,'decode a backslash u escape into real characters',at('cJSON.c','utf16_literal_to_utf8 parse_hex4')),
('cjson',0,'make the text smaller by dropping blanks and remarks',at('cJSON.c','cJSON_Minify skip_oneline_comment skip_multiline_comment minify_string')),
('cjson',0,'are two values equal, whatever the order of their members',at('cJSON.c','cJSON_Compare')+at('cJSON_Utils.c','compare_json')),
('cjson',1,'duplicate an item with all its children',at('cJSON.c','cJSON_Duplicate')),
('cjson',1,'generate a patch from the difference between two objects',at('cJSON_Utils.c','cJSONUtils_GeneratePatches cJSONUtils_GeneratePatchesCaseSensitive create_patches generate_merge_patch cJSONUtils_GenerateMergePatch cJSONUtils_GenerateMergePatchCaseSensitive')),
('zlib',0,'recover after damaged data by looking for the next good spot',at('inflate.c','inflateSync syncsearch')),
('zlib',0,'guess whether the input is text or binary',at('trees.c','detect_data_type')),
('zlib',0,'join the checksums of two pieces without reading them again',at('crc32.c','crc32_combine crc32_combine64 crc32_combine_gen crc32_combine_gen64 crc32_combine_op')+at('adler32.c','adler32_combine adler32_combine64 adler32_combine_')),
('zlib',1,'upper bound on the compressed size',at('compress.c','compressBound')+at('deflate.c','deflateBound')),
('zlib',1,'find the longest match in the window',at('deflate.c','longest_match')),
('fmt',0,'how many columns a text takes on the terminal, with wide Asian characters',at('include/fmt/format.h','compute_width count_code_points')),
('fmt',0,'print quotes and line breaks as backslash sequences',at('include/fmt/format.h','write_escaped_string write_escaped_cp write_escaped_char')),
('fmt',0,'put a comma between every three figures of a large number',at('include/fmt/format.h','digit_grouping group_digits group_digits_view thousands_sep thousands_sep_impl')+at('include/fmt/format-inl.h','thousands_sep_impl')),
('fmt',1,'count the digits of an integer',at('include/fmt/format.h','count_digits do_count_digits count_digits_fallback')),
('fmt',1,'write the ISO week of the year',at('include/fmt/chrono.h','on_iso_week_of_year tm_iso_week_of_year iso_year_weeks')),
('plog',0,'move older output aside once the current one has grown too big',at('include/plog/Appenders/RollingFileAppender.h','rollLogFiles buildFileName write RollingFileAppender')),
('plog',0,'show errors in red on the terminal',at('include/plog/Appenders/ColorConsoleAppender.h','setColor ColorConsoleAppender')),
('plog',0,'use CRLF on Windows and LF elsewhere',at('include/plog/Converters/NativeEOLConverter.h','fixLineEndings NativeEOLConverter')),
('plog',1,'convert a string to a severity',at('include/plog/Severity.h','severityFromString')),
('plog',1,'process the function name to remove the return type and arguments',at('include/plog/Util.h','processFuncName')),
]
G,F,J,Z,A='RG_GUIDE.md','RG_FAQ.md','JUST.md','ZSTD_FORMAT.md','FZF_ADVANCED.md'
DOCS=[
('search inside files that contain null bytes',[(G,713,782)]),
('files written in UTF-16 or an old Latin alphabet',[(G,628,712)]),
('run a tool over each file before it is searched, such as turning a PDF into text',[(G,783,988)]),
('save my favourite flags so I do not have to type them each time',[(G,541,627),(F,32,40),(F,765,841)]),
('swap the matched text for something else in the printed output',[(G,440,540),(F,842,906)]),
('results come out in a different order on every run',[(F,136,155)]),
('the terminal keeps the wrong colours after I interrupt a search',[(F,319,344)]),
('use look-ahead or refer back to a captured group in a pattern',[(F,185,222)]),
('find a pattern that spans more than one line',[(F,177,184),(G,989,1100)]),
('searching for thousands of words from a list is slow',[(F,392,409)]),
('ask "are you sure" before running a dangerous recipe',[(J,1920,1946)]),
('pick a recipe from an interactive menu',[(J,3186,3214)]),
('keep going when a command in the recipe fails',[(J,1457,1476)]),
('look for recipes in the folder above when they are not found here',[(J,3491,3519)]),
('write two curly braces literally in a recipe',[(J,1333,1358)]),
('embed my own data which the decoder ignores',[(Z,985,1027)]),
('use one of the last three match distances again',[(Z,920,984)]),
('sizes of the four streams so that they can be decoded in parallel',[(Z,582,612)]),
('layout of a file with a trained dictionary',[(Z,1443,1506)]),
('how much memory is needed to decompress a frame',[(Z,235,276)]),
('watch log lines of many pods as they arrive',[(A,503,556)]),
('open the finder in a floating popup window',[(A,106,160)]),
('refresh the list of processes with a key',[(A,161,195)]),
('browse commits and branches of a repository',[(A,557,589)]),
('change the colours of the finder',[(A,590,676)]),
]
def words(s):return [w.lower() for w in re.findall(r'[A-Z]+(?![a-z])|[A-Z]?[a-z]+',s) if len(w)>2]
def check():
    assert len(CODE)==50 and len(DOCS)==25;bad=0
    for p in {c[0] for c in CODE}:assert [c[1] for c in CODE if c[0]==p]==[0,0,0,1,1],p
    for p,use,q,w in CODE:
        for x in w:
            f,n=x.split('::')
            if not re.search(r'\b'+re.escape(n)+r'\b',(P/p/f).read_text(errors='replace')):print('MISSING',p,x);bad=1
            if not use:
                for a in words(q):
                    for b in words(n):
                        if a[:5]==b[:5] and b not in('the',):print('WORD','WANTED' if x==w[0] else 'also accepted',p,'|',q,'|',n,'|',a);bad|=x==w[0]
    for q,v in DOCS:
        for f,a,z in v:
            L=(D/f).read_text().split('\n');h=L[a-1]
            if not(h.startswith('#') or h.startswith('<h3') or L[a].startswith(('===','---')) or L[a-1].strip()) or z>len(L)+430:bad=1;print('HEAD',f,a)
            print(f,a,h[:50],'|',next((l[:40] for l in L[z:z+3] if l.strip()),''))
    print('bad' if bad else 'all accepted places exist, no wanted name uses a word of its question')
if __name__=='__main__' and sys.argv[1]=='check':check()
def run(old,new):
    from model8 import ask,has,mrr,place,three
    import docq
    LANG={'walkdir':'Rust','hound':'Rust','similar':'Rust','httpx':'Python','marshmallow':'Python','sqlparse':'Python','cjson':'C','zlib':'C','fmt':'C++','plog':'C++'}
    R={};N={};T={}
    for b in(old,new):
        o=[ask(b,P/p,q) for p,_,q,_ in CODE];c=[place(a,x[3]) for a,x in zip(o,CODE)];d=[];hit=[has(a[:2000],x[3]) for a,x in zip(o,CODE)];t=[len(a)/4 for a in o]
        for q,v in DOCS:
            a=ask(b,D,q);d.append(min(docq.rank(str(W/'bin'/b),str(D),q,*x)[0] for x in v));t.append(len(a)/4)
            hit.append(any(m[1]==f and s<=int(m[2])<=z for l in a[:2000].split('\n') if (m:=re.match(r'(\S+?):(\d+)',l)) for f,s,z in v))
        R[b]=c+d;N[b]=hit;T[b]=sum(t)/len(t)
        print(f'{b}: CODE first3 {three(c)}/50 1/rank {mrr(c):.3f} in 500 tokens {sum(hit[:50])} | DOCS first3 {three(d)}/25 1/rank {mrr(d):.3f} in 500 tokens {sum(hit[50:])} | TOTAL {three(c+d)}/75 | mean tokens {T[b]:.0f}')
        print('   first3 by language:',', '.join(f'{l} {three([k for k,x in zip(c,CODE) if LANG[x[0]]==l])}/{sum(LANG[x[0]]==l for x in CODE)}' for l in('Rust','Python','C','C++')),'| avoids the words',three([k for k,x in zip(c,CODE) if not x[1]]),'/30, may use them',three([k for k,x in zip(c,CODE) if x[1]]),'/20')
    print(f'answer length new/old {T[new]/T[old]:.3f}\n\nplace of the first right answer, 99 = not shown\n old new')
    for i,(q,a,b) in enumerate(zip([f'{x[0]}: {x[2]}' for x in CODE]+['docs: '+x[0] for x in DOCS],R[old],R[new])):print(f'{a:4}{b:4} ','+' if b<=3<a else '-' if a<=3<b else ' ',q)
if __name__=='__main__' and sys.argv[1]=='run':run(*sys.argv[2:4])
