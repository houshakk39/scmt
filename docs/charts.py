"""Draws the README charts. Numbers are copied from FULL-REPORT.md. Run: python3 docs/charts.py"""
from pathlib import Path
from html import escape
HERE=Path(__file__).parent
BLUE,ORANGE,INK,GREY='#2a78d6','#eb6834','#1f2328','#59636e'

def chart(name,title,sub,series,groups,top,fmt=str):
    W,L,R,BAR=760,210,90,18
    y=62;body=''
    if len(series)>1:
        x=20
        for label,col in series:
            body+=f'<rect x="{x}" y="{y-10}" width="12" height="12" rx="3" fill="{col}"/><text x="{x+18}" y="{y}" fill="{INK}">{escape(label)}</text>';x+=40+len(label)*7.4
        y+=22
    for label,values in groups:
        h=len(values)*(BAR+2)
        body+=f'<text x="{L-10}" y="{y+h/2+3}" text-anchor="end" fill="{INK}">{escape(label)}</text>'
        for i,v in enumerate(values):
            w=max(4,(W-L-R)*v/top);by=y+i*(BAR+2)
            body+=f'<path d="M{L} {by}h{w-4}q4 0 4 4v{BAR-8}q0 4-4 4h{-(w-4)}z" fill="{series[i][1]}"/><text x="{L+w+6}" y="{by+13}" fill="{INK}">{escape(fmt(v))}</text>'
        y+=h+16
    svg=(f'<svg xmlns="http://www.w3.org/2000/svg" width="{W}" height="{y}" viewBox="0 0 {W} {y}" font-family="system-ui,-apple-system,Segoe UI,Helvetica,Arial,sans-serif" font-size="13">'
         f'<rect width="{W}" height="{y}" rx="8" fill="#ffffff" stroke="#d1d9e0"/><text x="20" y="26" font-size="16" font-weight="600" fill="{INK}">{escape(title)}</text>'
         f'<text x="20" y="44" fill="{GREY}">{escape(sub)}</text>{body}</svg>')
    (HERE/name).write_text(svg)

TWO=[('With SCMT',BLUE),('Text search (grep and file reading)',ORANGE)]
ROUNDS=['4B local (round 20)','Qwen 35B (round 21)','DeepSeek V4.1 Flash (22)','Mistral 5 Nano (23, 40 q.)']
chart('accuracy.svg','Questions answered right','Every model round with both ways. 98 questions; round 23 has only 40.',TWO,
      list(zip(ROUNDS,[(82.7,60.2),(94.9,85.7),(75.5,85.7),(87.5,87.5)])),100,lambda v:f'{v:.0f}%')
chart('tokens.svg','Tokens a question (lower is better)','SCMT used fewer in rounds 20 and 21, more in rounds 22 and 23.',TWO,
      list(zip(ROUNDS,[(12837,43928),(18458,33898),(66213,53965),(56237,37494)])),66213,lambda v:f'{v:,}')
chart('by-size.svg','Round 20: small and large projects','Local 4B model. The whole gain was on large projects.',TWO,
      [('Small projects (of 50)',(44,44)),('Large projects (of 48)',(37,15))],50)
chart('callers.svg','Real callers found, without a model','Round 1: six new projects, Rust and Python, one run.',[('found',BLUE)],
      [('SCMT',(97.5,)),('ripwire 0.7.3',(90.8,)),('codegraph 1.6.7',(89.3,))],100,lambda v:f'{v}%')
chart('wrong-callers.svg','Wrong callers listed (lower is better)','Round 1: same projects. SCMT is "under 0.1%".',[('wrong',BLUE)],
      [('SCMT',(0.1,)),('codegraph 1.6.7',(2.5,)),('ripwire 0.7.3',(10.1,))],11,lambda v:'< 0.1%' if v==0.1 else f'{v}%')
