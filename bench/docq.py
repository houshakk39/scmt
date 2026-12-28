"""Held-out document questions (RULES4.md). (question, file, heading line, last line of the accepted section)
usage: docq.py BINARY FOLDER"""
import subprocess,re,sys
Q=[
('read the clock on Windows','PLATFORM.md',286,290),
('how is the local zone found on Android','PLATFORM.md',254,283),
('where does the browser build get its zone database','PLATFORM.md',363,387),
('set the zone by hand with a variable when detection fails','PLATFORM.md',75,101),
('point the library to another copy of the zone files','PLATFORM.md',59,74),
('why are extra seconds inserted in UTC ignored','DESIGN.md',466,483),
('why does a zone have to be cloned instead of copied','DESIGN.md',421,456),
('reason for having both Span and SignedDuration','DESIGN.md',264,347),
('why was the project given its name','DESIGN.md',17,31),
('show how far loading has got','GUIDE.md',231,244),
('load a picture from memory instead of from a file','GUIDE.md',259,276),
('read only the red and green colour components','GUIDE.md',117,207),
('write mip maps','GUIDE.md',527,531),
('meaning of leftmost first and leftmost longest','AC_DESIGN.md',338,392),
('quickly skip to places where a match could start','AC_DESIGN.md',439,481),
('use the certificates of the operating system','README.md',278,303),
('go through a SOCKS server','README.md',411,457),
('give up when the server does not answer in time','README.md',80,117),
]
def rank(b,d,q,f,a,z):
    o=subprocess.run([b,'search',q,'--root',d],capture_output=True,text=True).stdout;L=[l for l in o.split('\n') if l and l[0]!=' ']
    return next((i+1 for i,l in enumerate(L) if (m:=re.match(r'(\S+?):(\d+)',l)) and m[1]==f and a<=int(m[2])<=z),99),len(o)//4
if __name__=='__main__':
    R=[rank(sys.argv[1],sys.argv[2],*x) for x in Q];r=[x[0] for x in R]
    if '-v' in sys.argv:
        for x,k in zip(Q,r):print(k,x[0])
    print('top1',sum(k<=1 for k in r),'top3',sum(k<=3 for k in r),'top5',sum(k<=5 for k in r),'of',len(Q),'mean tokens',sum(x[1] for x in R)//len(R))
