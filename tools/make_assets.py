#!/usr/bin/env python3
"""Generate assets/print.png and assets/demo.gif with PIL (deterministic)."""
import os
from PIL import Image, ImageDraw, ImageFont
ROOT=os.path.join(os.path.dirname(os.path.abspath(__file__)),"..")
PAL="#fbbf24"; TITLE="ARA 1847 — Cable Car and Funicular Guide"; SLOGAN="Gradient, queues and viewpoints — is the climb worth it?"; N=1847
ITEMS=[["Old Town Funicular", 57.3, "140 m rise · 44% grade · €6"], ["Serra Gondola", 52.1, "540 m rise · 21% grade · €18"], ["Pico Alto Cable Car", 47.2, "820 m rise · 39% grade · €24"], ["Glacier Lift", 46.0, "1150 m rise · 34% grade · €39"], ["Harbour Sky Cabin", 12.6, "95 m rise · 11% grade · €15"]]
def hexc(h): return tuple(int(h[i:i+2],16) for i in (1,3,5))
def font(sz,bold=False):
    for p in ["/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf" if bold else "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"]:
        if os.path.exists(p): return ImageFont.truetype(p,sz)
    return ImageFont.load_default()
def motif(d,x,y,w,h,pal):
    if N==1844:
        d.rounded_rectangle([x,y,x+w,y+h],18,outline=pal,width=3)
        for i,yy in enumerate((y+55,y+125)):
            d.rounded_rectangle([x+30,yy,x+w-170,yy+24],10,fill=pal if i==0 else (90,80,140))
            d.rounded_rectangle([x+30,yy-18,x+95,yy+2],8,fill=(226,232,240))
        d.ellipse([x+w-105,y+28,x+w-65,y+68],fill=(253,230,138))
        d.rectangle([x+w-140,y+25,x+w-35,y+120],outline=(100,116,139),width=2)
    elif N==1845:
        d.polygon([(x+20,y+130),(x+w-160,y+70),(x+w-25,y+115),(x+w-60,y+145),(x+40,y+150)],fill=(42,18,24),outline=pal,width=3)
        for i in range(3): d.line([x+15,y+35+i*28,x+190-i*35,y+35+i*28],fill=pal,width=6)
        d.line([x+15,y+h-25,x+w-15,y+h-25],fill=(100,116,139),width=4)
    elif N==1846:
        d.arc([x-60,y+10,x+w+40,y+h+130],180,330,fill=pal,width=5)
        d.rounded_rectangle([x+150,y+45,x+360,y+150],18,fill=(42,26,14),outline=pal,width=3)
        for i in range(3): d.rounded_rectangle([x+168+i*62,y+62,x+215+i*62,y+102],7,fill=(186,230,253))
        d.rectangle([x+150,y+122,x+360,y+136],fill=pal)
        d.line([x+30,y+25,x+w-30,y+45],fill=(148,163,184),width=3)
    elif N==1847:
        d.polygon([(x,y+h),(x+170,y+80),(x+320,y+165),(x+450,y+60),(x+w,y+h)],fill=(28,26,16),outline=(100,116,139),width=3)
        d.line([x,y+25,x+w,y+120],fill=(226,232,240),width=4)
        d.rounded_rectangle([x+205,y+78,x+300,y+158],13,fill=(42,33,16),outline=pal,width=3)
        d.rounded_rectangle([x+218,y+90,x+287,y+126],7,fill=(186,230,253))
        d.ellipse([x+55,y+18,x+95,y+58],fill=pal)
    elif N==1848:
        d.polygon([(x+180,y+85),(x+215,y+25),(x+360,y+25),(x+395,y+85)],fill=(42,38,8),outline=pal,width=4)
        d.text((x+287,y+42),"TAXI",font=font(30,True),fill=pal,anchor="ma")
        d.rounded_rectangle([x+55,y+110,x+w-55,y+175],26,fill=(31,29,16),outline=(226,232,240),width=3)
        d.rectangle([x+55,y+145,x+w-55,y+163],fill=pal)
        for cx in (x+140,x+w-140): d.ellipse([cx-26,y+150,cx+26,y+202],fill=(15,23,42),outline=(148,163,184),width=5)
    else:
        d.rounded_rectangle([x+40,y+150,x+w-40,y+205],12,fill=(16,28,46),outline=pal,width=3)
        d.rectangle([x+40,y+138,x+w-40,y+156],fill=pal)
        d.ellipse([x+175,y+25,x+285,y+135],outline=(226,232,240),width=9)
        d.line([x+262,y+112,x+420,y+195],fill=pal,width=13)
        d.line([x+385,y+168,x+425,y+158],fill=pal,width=10)
def frame(progress=1.0):
    W,H=1200,760; pal=hexc(PAL)
    img=Image.new("RGB",(W,H),(7,11,20)); d=ImageDraw.Draw(img,"RGBA")
    for i in range(200): d.ellipse([W-420+i,-260+i,W+80,-260+i+500],fill=pal+(2,))
    d.text((48,38),TITLE,font=font(40 if len(TITLE)<=34 else 33,True),fill=(232,238,248))
    d.text((48,92),SLOGAN[:86],font=font(20),fill=(174,189,210))
    for i,lg in enumerate(("EN","PT","ES")):
        bx=980+i*62; d.rounded_rectangle([bx,42,bx+52,78],18,fill=pal if i==0 else (30,41,59))
        d.text((bx+26,51),lg,font=font(17,True),fill=(16,19,28) if i==0 else (232,238,248),anchor="ma")
    d.rounded_rectangle([48,140,640,445],24,fill=(17,24,39),outline=(51,65,85),width=2)
    motif(d,68,152,552,205,pal)
    best=ITEMS[0]; avg=sum(i[1] for i in ITEMS)/len(ITEMS)
    for j,(val,lab) in enumerate([(best[0][:14],"BEST PICK"),(str(len(ITEMS)),"OPTIONS"),("%.1f"%avg,"AVERAGE SCORE")]):
        bx=68+j*190; d.text((bx,372),str(val),font=font(20 if j==0 else 34,True),fill=pal)
        d.text((bx,414),lab,font=font(13),fill=(174,189,210))
    y=140
    for name,score,main in ITEMS[:4]:
        d.rounded_rectangle([672,y,1152,y+104],20,fill=(17,24,39),outline=(51,65,85),width=2)
        d.text((696,y+14),name[:34],font=font(21,True),fill=(232,238,248))
        d.text((696,y+44),main[:44],font=font(18),fill=(174,189,210))
        d.rounded_rectangle([696,y+76,1128,y+90],7,fill=(30,41,59))
        d.rounded_rectangle([696,y+76,696+int(432*score/100*progress),y+90],7,fill=pal)
        d.text((1128,y+14),"%.0f"%score,font=font(24,True),fill=pal,anchor="ra")
        y+=118
    d.text((48,712),"Local only - 127.0.0.1 - EN / PT / ES - deterministic demo",font=font(17),fill=(143,161,186))
    return img
os.makedirs(os.path.join(ROOT,"assets"),exist_ok=True)
frame(1.0).save(os.path.join(ROOT,"assets","print.png"))
frames=[frame(0.12+0.88*i/11).resize((800,507)) for i in range(12)]
frames[0].save(os.path.join(ROOT,"assets","demo.gif"),save_all=True,append_images=frames[1:],duration=140,loop=0)
print("wrote assets/print.png and assets/demo.gif")
