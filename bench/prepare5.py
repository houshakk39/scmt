"""Copy the round 5 downloads (work/r5/dl/s5) into work/new5. Nothing of them is executed."""
import re,pathlib
B=pathlib.Path(__file__).resolve().parent;src=(B/'prepare.py').read_text().split("d=W/'dev/program01'")[0];exec(src)
D=B/'work/r5/dl/s5'
for n,v in(('semver','1.0.28'),('hex','0.4.3'),('httparse','1.10.1'),('fastrand','2.5.0')):rust('new5',n,D/f'x-{n}-{v}/{n}-{v}')
for n,v,s in(('idna','3.22',''),('packaging','26.4','src'),('tomlkit','0.15.3',''),('tabulate','0.10.0','')):
    SITES=[D/f'x-{n}-{v}.tar/{n}-{v}'/s];print(n,[p.name for p in SITES[0].iterdir()][:14]);py('new5',n)
