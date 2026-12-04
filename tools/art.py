#!/usr/bin/env python3
"""Rasterize the original Kairox character poses and user interface type."""
from pathlib import Path
from PIL import Image, ImageDraw, ImageFont, ImageOps
from math import sin, cos, tau
import argparse

ROOT = Path(__file__).resolve().parents[1]
ASSETS = ROOT / "assets"
ASSETS.mkdir(exist_ok=True)
COLORS = ["#0c1828", "#123629", "#1a593c", "#1f8c4b", "#3bc743", "#8ce954",
          "#e3fa96", "#92634e", "#d89869", "#f2bd8d", "#ffe1ae", "#78859b",
          "#aebac9", "#ecf4f2", "#ffffff", "#424b60", "#263044", "#0f161d",
          "#a7eaff", "#f29391", "#65a0b8", "#295d75", "#fadb72"]
COUNTS = [4, 6, 8, 8, 6, 6, 8, 6, 2, 4, 8, 6, 4, 6, 6] + [4]*9 + [6,6]
SKINS = ["kairox", "super-kairox", "zyrox", "chaos-zyrox", "violetta", "super-violetta"]
FUR = [
    ["#102729","#06400b","#087612","#21a924","#62df1d","#b7fa61"],
    ["#092e33","#05514f","#087e60","#0fac86","#4fe1d2","#e5fff0"],
    ["#12121e","#221f31","#323047","#465061","#76db18","#d8ff83"],
    ["#151420","#252136","#343046","#536278","#91f023","#f0ffdb"],
    ["#221135","#3a125d","#7013a0","#9c18cf","#db39ee","#ffd6ff"],
    ["#2a0c3d","#4d1479","#8024b9","#b72ce2","#ed57f7","#fff2ff"],
]

def skin_palette(style):
    colors = COLORS.copy()
    colors[1:7] = FUR[style]
    colors[17] = ["#173b1d","#146db5","#39770c","#226db0","#244e9b","#2697d6"][style]
    if style in (2,3,4,5):
        colors[11] = "#a31936" if style<4 else "#a51965"
        colors[12] = "#ef454c" if style<4 else "#f2439b"
    return [tuple(bytes.fromhex(c[1:])) for c in colors]


def sprite(pose, n, count, style=0):
    img = Image.new("L", (42, 44))
    d = ImageDraw.Draw(img)
    t = n / count * tau
    swing = sin(t)
    def poly(points, color, outline=None):
        d.polygon(points, fill=color+1, outline=None if outline is None else outline+1)
    def ellipse(box, color, outline=None):
        d.ellipse(box, fill=color+1, outline=None if outline is None else outline+1)
    def line(points, color, width=1):
        d.line(points, fill=color+1, width=width)
    if pose in (4, 5, 6):
        cx, cy = 21, 28+(pose==6)*3
        size = 11+(pose==6)
        ellipse((cx-size, cy-size, cx+size, cy+size), 1, 0)
        ellipse((cx-size+1, cy-size+1, cx+size-2, cy+size-2), 3)
        for index in range(5):
            a = t + index * tau / 5
            q = [(cx+int(cos(a+u)*dist), cy+int(sin(a+u)*dist))
                 for u,dist in [(0,4),(-0.4,8),(0.12,11),(0.56,10),(0.62,6)]]
            poly(q, 4 if index%2 else 5, 2)
        ellipse((cx-4,cy-5,cx+4,cy+3), 4)
        line([(cx-4,cy-4),(cx,cy-6),(cx+4,cy-4)], 6)
        if pose==6:
            line([(2+n,37),(8+n,37)], 22)
            line([(7+n,40),(17+n,40)], 5)
        return img
    run = pose in (2, 3)
    walk=pose==1
    flying=pose==10
    swimming=pose==11
    crouch=pose==8
    hurt=pose in (12,13)
    cast=15<=pose<24
    strike=pose==24
    transforming=pose==25
    violet=style>=4
    zyrox=style in (2,3)
    win=pose==14
    bob = (n%2 if run or walk else int(n==1)) + (5 if crouch else 0) + (2 if hurt else 0)
    hx=22+(3 if run else 0)-(2 if hurt else 0)
    hy=16+bob-(3 if flying else 0)
    lean=3 if run else 0

    def shoe(x,y,back=False):
        poly([(x-4,y-4),(x+1,y-5),(x+3,y-2),(x+8,y-1),(x+8,y+3),(x-5,y+3)],16,0)
        poly([(x-3,y-4),(x+1,y-4),(x+3,y-1),(x+6,y),(x+7,y+2),(x-4,y+2)],11 if back else 12)
        line([(x-3,y-3),(x+1,y-3),(x+2,y-2)],12 if back else 13)
        line([(x-4,y+2),(x+7,y+2)],15)
    def glove(x,y,up=False):
        poly([(x-3,y-2),(x-1,y-4),(x+2,y-4),(x+4,y-2),(x+4,y+2),(x+2,y+4),(x-2,y+4),(x-4,y+1)],13,0)
        line([(x-2,y+2),(x+2,y+3),(x+3,y+1)],11)
        line([(x+1,y-2),(x+3,y-1)],14)
        if up:
            poly([(x,y-3),(x+1,y-9),(x+3,y-9),(x+3,y-3)],13,15)
            line([(x+2,y-8),(x+2,y-5)],14)
    lx=int(swing*(8 if run else 5 if walk else 1))
    offset=4 if flying or swimming else 0
    legs=[(18-lx+lean,38-offset-abs(min(0,lx))//2),(22+lx-lean,38-offset-abs(max(0,lx))//2)]
    if hurt: legs=[(13,33),(27,36)]
    if flying or swimming: legs=[(11+int(swing*3),34),(16,36+int(swing*2))]
    if crouch: legs=[(16,38),(24,38)]
    if strike and violet: legs=[(17,38),(24+n,34-n)]
    if transforming: legs=[(16,38-n%2),(24,38-n%2)]
    for idx,(sx,sy) in enumerate(legs):
        line([(20,29+bob),(sx,sy-4)],0,5)
        line([(20,29+bob),(sx,sy-4)],2+idx,3)
        shoe(sx,sy,idx==0)
    if pose==3:
        for i in range(3):
            yy=34+i*3
            line([(2+i*2,yy),(9+i*3+n%3,yy)],4+i%2)
    poly([(14,24+bob),(8,31+bob),(18,31+bob),(22,27+bob)],2,0)
    ellipse((15+lean,22+bob,26+lean,34+bob),3,0)
    ellipse((20+lean,25+bob,26+lean,33+bob),9 if style<2 else (13 if zyrox else 4),7 if style<2 else 0)
    line([(25+lean,28+bob),(25+lean,30+bob)],10)
    bx=13+int(swing*(5 if run or walk else 1))-(3 if flying else 0)
    by=28+bob-(6 if hurt else 0)
    line([(18+lean,25+bob),(bx,by)],7,3)
    glove(bx,by)
    # Three distinct, backward-swept quills and a split eye shape.
    poly([(hx-3,hy-10),(hx-10,hy-12),(hx-17,hy-8),(hx-12,hy-7),
          (hx-17,hy-3),(hx-17,hy+1),(hx-12,hy),(hx-18,hy+7),(hx-14,hy+8),
          (hx-9,hy+5),(hx-12,hy+11),(hx-4,hy+10),(hx+2,hy+5)],2,0)
    poly([(hx-3,hy-9),(hx-11,hy-10),(hx-15,hy-8),(hx-8,hy-7),(hx-14,hy-2),(hx-6,hy-3),
          (hx-12,hy+5),(hx-4,hy+2),(hx+1,hy-1)],4)
    poly([(hx-9,hy-7),(hx-8,hy-14),(hx-1,hy-10),(hx+4,hy-11),(hx+10,hy-7),
          (hx+12,hy-3),(hx+11,hy+6),(hx+7,hy+11),(hx-2,hy+10),(hx-8,hy+7),(hx-9,hy+1)],3,0)
    poly([(hx-8,hy-7),(hx-8,hy-12),(hx-3,hy-8)],8)
    line([(hx-7,hy-10),(hx-6,hy-9)],10)
    if violet:
        poly([(hx-5,hy-9),(hx-13,hy-13),(hx-19,hy-10),(hx-15,hy-6),(hx-19,hy-2),
              (hx-20,hy+13),(hx-18,hy+20),(hx-13,hy+16),(hx-12,hy+9),(hx-7,hy+2)],2,0)
        line([(hx-14,hy-8),(hx-17,hy-1),(hx-17,hy+11),(hx-16,hy+15)],5,2)
        ellipse((hx-12,hy-10,hx-5,hy-4),12,0)
        ellipse((hx-11,hy-9,hx-6,hy-5),5)
        d.point((hx-9,hy-8), fill=15)
    if style in (1,3):
        poly([(hx-14,hy-10),(hx-11,hy-9),(hx-7,hy-7),(hx-16,hy-8)],13)
        poly([(hx-15,hy-1),(hx-12,hy-2),(hx-13,hy+2),(hx-18,hy+5)],13)
    if zyrox:
        line([(hx-15,hy-8),(hx-10,hy-8),(hx-8,hy-6),(hx-4,hy-8)],5,2)
    if style==3:
        poly([(hx-6,hy-11),(hx-2,hy-9),(hx+2,hy-13),(hx+4,hy-8),
              (hx+9,hy-8),(hx+6,hy-4),(hx+2,hy-4),(hx+2,hy-1),(hx-2,hy-5)],13,0)

    poly([(hx-6,hy-6),(hx-1,hy-9),(hx+5,hy-9),(hx+9,hy-6),(hx+10,hy-3),
          (hx+5,hy-6),(hx+1,hy-5),(hx-2,hy-2),(hx-7,hy+1)],4)
    line([(hx-5,hy-5),(hx-1,hy-7),(hx+3,hy-8)],5)
    blink = (pose==0 and n==3) or (pose==7 and n in (1,4)) or hurt
    poly([(hx-2,hy+4),(hx-1,hy),(hx+2,hy-3),(hx+5,hy-2),(hx+7,hy+1),(hx+9,hy-2),
          (hx+11,hy-1),(hx+12,hy+4),(hx+10,hy+6),(hx+2,hy+6)],13 if not blink else 4,2)
    if blink:
        line([(hx+1,hy+3),(hx+5,hy+4),(hx+9,hy+2)],0)
    else:
        ellipse((hx+4,hy, hx+6,hy+5),17)
        ellipse((hx+10,hy+1,hx+11,hy+4),17)
        d.point((hx+4,hy+1), fill=15)
    poly([(hx-2,hy+6),(hx+3,hy+4),(hx+10,hy+4),(hx+13,hy+6),(hx+12,hy+9),(hx+8,hy+11),
          (hx+3,hy+10)],9,7)
    line([(hx-1,hy+6),(hx+2,hy+5),(hx+5,hy+5)],10)
    ellipse((hx+11,hy+3,hx+14,hy+5),17)
    line([(hx+7,hy+9),(hx+10,hy+7)],7)
    handx=25-int(swing*(6 if walk or run else 1))
    handy=29+bob
    if pose==7: handx+=2; handy-=n%3
    if pose==9: handx+=8; handy-=4
    if win: handx=34; handy=18+n%2
    if flying or swimming: handx=32+int(swing*2); handy=23+int(swing*4)
    if hurt: handx=32; handy=21
    if strike:
        handx=26+(0,4,9,10,7,2)[n]
        handy=25+(n%2)
    if transforming:
        handx=33+n%2; handy=23
        for j in range(4):
            a=t+j*tau/4
            xx=21+int(cos(a)*16); yy=23+int(sin(a)*16)
            line([(xx-1,yy),(xx+1,yy)],6)
            line([(xx,yy-1),(xx,yy+1)],14)

    if cast: handx=27+((pose%3)*3)+n%2; handy=21+pose%4
    line([(23+lean,26+bob),(handx,handy)],7,3)
    line([(23+lean,25+bob),(handx,handy-1)],9)
    glove(handx,handy,win or (cast and pose%3==0))
    if cast:
        accent=[18,19,18,22,20,22,19,22,6][pose-15]
        d.point((min(40,handx+6+n%2),handy-3-n),fill=accent+1)
        d.point((min(41,handx+8),handy+1+n),fill=accent+1)
        if n%2==0:
            line([(handx-4,handy-7),(handx-2,handy-5)],accent)
    return img

def pack_heroes():
    atlases, palettes, cards = bytearray(), bytearray(), bytearray()
    for style, name in enumerate(SKINS):
        for pose, count in enumerate(COUNTS):
            for n in range(count):
                atlases.extend(sprite(pose, n, count, style).tobytes())
        palettes.extend(chan for color in skin_palette(style) for chan in color)
        artwork = Image.open(ASSETS/"characters"/(name+".png")).convert("RGBA")
        artwork = ImageOps.contain(artwork, (109, 132), Image.Resampling.LANCZOS)
        card = Image.new("RGBA", (112, 136))
        card.alpha_composite(artwork, ((112-artwork.width)//2, 134-artwork.height))
        cards.extend(card.tobytes())
    (ASSETS/"heroes.bin").write_bytes(atlases)
    (ASSETS/"hero_palettes.bin").write_bytes(palettes)
    (ASSETS/"hero_cards.bin").write_bytes(cards)

def font(font_path, size, stem):
    chars = "".join(chr(i) for i in range(32,127))+"ĄĆĘŁŃÓŚŹŻąćęłńóśźż→←"
    font=ImageFont.truetype(font_path,size)
    width=size+5
    height=size+5
    raw=bytearray()
    widths=bytearray()
    for ch in chars:
        im=Image.new("L",(width,height))
        ImageDraw.Draw(im).text((1,0),ch,font=font,fill=255,anchor="lt",stroke_width=0)
        # Use a single baseline so ascenders and descenders stay aligned.
        im=Image.new("L",(width,height))
        ImageDraw.Draw(im).text((1,0),ch,font=font,fill=255,anchor="la")
        raw.extend(im.tobytes())
        widths.append(round(font.getlength(ch)))
    (ASSETS/(stem+".bin")).write_bytes(raw)
    (ASSETS/(stem+"_width.bin")).write_bytes(widths)

if __name__=="__main__":
    parser=argparse.ArgumentParser()
    parser.add_argument("--mono",default="/usr/share/fonts/cascadia-mono-fonts/CascadiaMono-Bold.otf")
    parser.add_argument("--display",default="/usr/share/fonts/abattis-cantarell-fonts/Cantarell-ExtraBold.otf")
    args=parser.parse_args()
    pack_heroes()
    font(args.mono,10,"small")
    font(args.display,16,"medium")
    font(args.display,25,"large")
    font(args.display,49,"logo")
    tile=Image.new("RGBA",(192,192))
    mask=ImageDraw.Draw(tile)
    mask.rounded_rectangle((4,4,188,188),radius=40,fill="#142742",outline="#75c3c5",width=5)
    mask.polygon([(96,15),(169,56),(169,136),(96,177),(23,136),(23,56)],fill="#223d5c",outline="#e9c374",width=4)
    art=Image.open(ASSETS/"characters"/"kairox.png").convert("RGBA")
    art=art.crop((0,0,art.width,round(art.height*0.6)))
    art=ImageOps.contain(art,(166,151),Image.Resampling.LANCZOS)
    tile.alpha_composite(art,((192-art.width)//2,(192-art.height)//2))
    tile.resize((128,128),Image.Resampling.LANCZOS).save(ASSETS/"kairox.png")
    tile.resize((128,128),Image.Resampling.LANCZOS).save(ASSETS/"kairox.ico",sizes=[(16,16),(32,32),(48,48),(64,64),(128,128)])
