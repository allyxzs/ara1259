#!/usr/bin/env python3
"""Generate print.png, demo.gif and logo.svg (PIL). Deterministic."""
import os
from PIL import Image, ImageDraw, ImageFont
ROOT=os.path.join(os.path.dirname(os.path.abspath(__file__)),"..")
ACC="#ff8a1e"; ACC2="#ffc46b"
def hx(c): return tuple(int(c[i:i+2],16) for i in (1,3,5))
def font(s,bold=False):
    for p in ["/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf" if bold else "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"]:
        if os.path.exists(p): return ImageFont.truetype(p,s)
    return ImageFont.load_default()
def frame(t=0.0):
    W,H=1280,760; im=Image.new("RGB",(W,H),(11,14,20)); d=ImageDraw.Draw(im,"RGBA")
    for i in range(28): d.ellipse([900-i*14,-260+i*8,1500-i*10,340-i*6],fill=hx(ACC)+(7,))
    d.rounded_rectangle([48,44,150,84],20,outline=hx(ACC),width=2)
    d.text((66,56),"ARA 1259",font=font(20,True),fill=hx(ACC))
    d.text((48,104),"Cash Flow Simulator",font=font(52,True),fill=(238,242,247))
    d.text((48,172),"Scenario sliders for cash in, cash out and shocks — before the month bit",font=font(24),fill=(170,182,198))
    for j,(lab,val) in enumerate([('Closing', '48,210'), ('Minimum', '6,140'), ('Runway', '12 mo'), ('Scenarios', '3')]):
        x=48+j*302; d.rounded_rectangle([x,240,x+282,420],24,fill=(255,255,255,18),outline=(255,255,255,42))
        d.text((x+24,268),lab,font=font(20),fill=(170,182,198))
        d.text((x+24,306),val,font=font(46,True),fill=hx(ACC))
    bars=[42, 55, 48, 66, 74, 69, 88, 96]
    for j,v in enumerate(bars):
        x=70+j*150; h=int((v/max(bars))*190*(0.55+0.45*min(1,t+j/9)))
        d.rounded_rectangle([x,700-h,x+92,700],14,fill=hx(ACC) if j%2==0 else hx(ACC2))
    return im
os.makedirs(os.path.join(ROOT,"assets"),exist_ok=True)
frame(1.0).save(os.path.join(ROOT,"assets","print.png"))
frames=[frame(i/11) for i in range(12)]
frames[0].save(os.path.join(ROOT,"assets","demo.gif"),save_all=True,append_images=frames[1:],duration=110,loop=0)
logo=f'''<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 240 240"><rect width="240" height="240" rx="52" fill="#0b0e14"/><circle cx="120" cy="104" r="58" fill="none" stroke="#ff8a1e" stroke-width="14"/><path d="M62 176 Q120 128 178 176" fill="none" stroke="#ffc46b" stroke-width="14" stroke-linecap="round"/><text x="120" y="118" text-anchor="middle" font-family="sans-serif" font-size="34" font-weight="700" fill="#eef2f7">1259</text></svg>'''
open(os.path.join(ROOT,"assets","logo.svg"),"w").write(logo+"\n")
print("assets ok")
