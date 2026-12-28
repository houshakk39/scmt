"""Round 10: copy four large projects that are already on this PC into work/r10. Reads the originals only."""
import re,shutil,subprocess
from pathlib import Path
W=Path(__file__).resolve().parent/'work'/'r10';REG=next((Path.home()/'.cargo/registry/src').iterdir())
AC=Path.home()/'anaconda3/Lib/site-packages';TNA=Path.home()/'tna/lib/python3.12/site-packages'
for n,v in(('tokio','tokio-1.55.0'),('naga','naga-30.0.2')):
    d=W/n
    if d.exists():continue
    d.mkdir(parents=True);s=REG/v;shutil.copytree(s/'src',d/'src');t=(s/'Cargo.toml').read_text()
    t=re.sub(r'(?ms)^\[\[(?:bench|test|example)\]\].*?(?=^\[|\Z)','',t);t=re.sub(r'(?ms)^\[(?:target\.[^\]]*\.)?dev-dependencies[^\]]*\].*?(?=^\[|\Z)','',t);(d/'Cargo.toml').write_text(t)
    for f in s.glob('README*'):shutil.copy(f,d)
for n,s in(('matplotlib',TNA),('sqlalchemy',AC)):
    d=W/n
    if d.exists():continue
    d.mkdir(parents=True);shutil.copytree(s/n,d/n,ignore=shutil.ignore_patterns('__pycache__','*.pyi','*.so','*.pyd','*.dll','mpl-data','*.png','*.pdf','*.svg'))
for d in sorted(W.iterdir()):print(d.name,subprocess.run(f"find {d} -name '*.rs' -o -name '*.py' | xargs cat | wc -l; du -sh {d} | cut -f1",shell=True,capture_output=True,text=True).stdout.split())
# optional dependencies that are not on this PC: left out, so code behind them is unresolved in the key and its functions are not asked about
def drop(n,pat,names):
    f=W/n/'Cargo.toml';t=f.read_text();t=re.sub(pat,'',t)
    t=re.sub(r'(?m)^(\s*)"(?:dep:)?(?:%s)(?:\??/[^"]*)?",?\n'%'|'.join(names),'',t) if names else t
    for x in names:t=re.sub(r'"(?:dep:)?%s(?:\??/[^"]*)?",?\s*'%re.escape(x),'',t)
    if '[workspace]' not in t:t+='\n[workspace]\n'
    f.write_text(t)
drop('tokio',r'''(?ms)^\[target\.(?:'cfg\(all\(tokio_unstable|'cfg\(target_os = "wasi"|"cfg\(tokio_unstable|"cfg\(windows)[^\n]*\n.*?(?=^\[|\Z)''',['io-uring','backtrace','windows-sys','windows-link','tracing','slab'])
drop('naga',r'(?ms)^\[dependencies\.(?:petgraph|pp-rs|arbitrary)\]\n.*?(?=^\[|\Z)',['petgraph','pp-rs','arbitrary'])
# never compiled, only named by the lock file: an empty stand-in
D=W.parent/'r10stub'/'derive_arbitrary';(D/'src').mkdir(parents=True,exist_ok=True);(D/'src/lib.rs').write_text('');(D/'Cargo.toml').write_text('[package]\nname="derive_arbitrary"\nversion="1.4.2"\nedition="2021"\n[lib]\nproc-macro=true\n')
f=W/'naga/Cargo.toml'
if '[patch' not in f.read_text():f.write_text(f.read_text()+f'\n[patch.crates-io]\nderive_arbitrary = {{ path = "{D}" }}\n')
# parts that cannot be built on this PC: Windows code, tests for the loom checker, the GLSL reader (needs pp-rs)
for g in('tokio/src/**/loom_*.rs','tokio/src/**/windows*','tokio/src/doc','naga/src/front/glsl'):
    for f in list(W.glob(g)):shutil.rmtree(f) if f.is_dir() else f.unlink()
# type stubs beside the source: pyright would send calls from other files to the stub, and the key would miss them
for f in list(W.rglob('*.pyi')):f.unlink()
