"""Copy the round 2 projects into work/new. Reads the originals only."""
import re,pathlib
src=(pathlib.Path(__file__).parent/'prepare.py').read_text().split("d=W/'dev/program01'")[0];exec(src)
for n,s in(('ttf','ttf-parser-0.25.1'),('quickxml','quick-xml-0.42.0'),('gif','gif-0.14.2'),('textwrap','textwrap-0.16.2')):rust('new',n,s)
for p in('werkzeug','serial','mako'):py('new',p)
