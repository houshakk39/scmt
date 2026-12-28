"""Copy the round 3 projects into work/new3. Reads the originals only."""
import re,pathlib
src=(pathlib.Path(__file__).parent/'prepare.py').read_text().split("d=W/'dev/program01'")[0];exec(src)
for n,s in(('roxmltree','roxmltree-0.21.3'),('plist','plist-1.11.0'),('handlebars','handlebars-6.3.0'),('png','png-0.18.1')):rust('new3',n,s)
for p in('bs4','pexpect','soupsieve','watchdog'):py('new3',p)
