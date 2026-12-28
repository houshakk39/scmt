"""Copy the benchmark projects into work/. Reads the originals only."""
import shutil,subprocess,pathlib,re,sys,json
H=pathlib.Path.home();W=pathlib.Path(__file__).parent/'work'
REG=next((H/'.cargo/registry/src').iterdir())
SITES=[pathlib.Path(x) for x in sys.argv[1:]]+[pathlib.Path('/usr/lib/python3/dist-packages')]
def commit(d):
    for c in (['init','-q','.'],['add','-A'],['-c','user.name=b','-c','user.email=b@localhost','commit','-qm','x']):subprocess.run(['git',*c],cwd=d,check=True)
def rust(set_,name,src):
    d=W/set_/name;d.mkdir(parents=True);s=REG/src
    shutil.copytree(s/'src',d/'src')
    t=(s/'Cargo.toml').read_text()
    t=re.sub(r'(?ms)^\[\[(?:bench|test|example)\]\].*?(?=^\[|\Z)','',t);t=re.sub(r'(?ms)^\[(?:target\.[^\]]*\.)?dev-dependencies[^\]]*\].*?(?=^\[|\Z)','',t)
    (d/'Cargo.toml').write_text(t)
    for f in s.glob('README*'):shutil.copy(f,d)
    commit(d)
def py(set_,name):
    s=next(p/name for p in SITES if (p/name).is_dir());d=W/set_/name;d.mkdir(parents=True)
    shutil.copytree(s,d/name,ignore=shutil.ignore_patterns('__pycache__'));commit(d);print(name,s.parent.parts[-4:])
d=W/'dev/program01';d.parent.mkdir(parents=True);subprocess.run(['git','clone','-q','--no-hardlinks',H/'program01',d],check=True)
rust('dev','csv','csv-1.4.0');rust('dev','tar','tar-0.4.46');py('dev','click')
rust('test','fancy','fancy-regex-0.16.2');rust('test','elf','elf-0.8.0');rust('test','exif','kamadak-exif-0.6.2')
for p in('jinja2','requests','markdown'):py('test',p)
