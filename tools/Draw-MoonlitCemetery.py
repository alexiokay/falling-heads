"""Build the Moonlit Cemetery pack from original character art. Requires Pillow."""
from pathlib import Path
from functools import lru_cache
import math
import json
import random
import zlib
from PIL import Image, ImageDraw, ImageFont

PACKS = Path(__file__).resolve().parents[1] / "assets/packs"
ROOT = PACKS / "moonlit-cemetery"
FREE = PACKS / "free"
glyph_paths = []
edition_paths = []
# One hexadecimal nibble per row, four columns wide. Spaces carry the plate's ink wash.
FONT = {
    ".":"000004", ",":"000046", ":":"040040", "'":"440000", "-":"000E00",
    "_":"00000F", "=":"00E0E0", "/":"112448", "\\":"884221", "|":"444444",
    "i":"404444", "!":"444404", "I":"E4444E", "j":"20222C", "v":"009964",
    "Y":"0AA444", "u":"009996", "n":"006999", "o":"006996", "O":"699996",
    "#":"0AFAFA", "+":"004E40", "*":"0A4EA0", "[":"644446", "]":"622226",
    "(":"244442", ")":"422224", "^":"004A00", "~":"0005A0", ";":"040046",
    "L":"88888F", "t":"44E444", "T":"E44444", "x":"009669", ">":"042124",
    "<":"024842", "V":"999964", "w":"0999F6", "0":"69BD96", "1":"4C444E",
    "R":"E99EA9", "P":"E99E88", "A":"699F99", " ": "000000",
}
def mix(a,b,t):
    return tuple(round(x+(y-x)*t) for x,y in zip(a,b))
@lru_cache(maxsize=256)
def mask(char, w, h):
    im=Image.new("L",(4,6))
    im.putdata([255 if int(n,16)&(8>>x) else 0 for n in FONT[char] for x in range(4)])
    im=im.resize((max(1,w-1),max(1,h-1)),Image.Resampling.NEAREST)
    return im

def glyph(im,p,c,color,w=5,h=7):
    m=mask(c,w,h)
    im.paste(color,(p[0],p[1],p[0]+m.width,p[1]+m.height),m)

def save_texture(rel,im):
    dest=ROOT/rel
    dest.parent.mkdir(parents=True,exist_ok=True)
    if dest.suffix==".jpg":
        im.convert("RGB").save(dest,quality=97,subsampling=0)
    else:
        im.save(dest)
    glyph_paths.append(rel)

# Index zero is open sky/transparent; each silhouette pigment has a distinct
# dark ground, ink and alphabet. Gold is reserved for windows and lanterns.
PIGMENTS=[
    ((0,0,0),(0,0,0)," "),
    ((8,17,26),(55,82,102),"  .':"),
    ((14,27,39),(85,119,138),"  .:-i"),
    ((16,30,39),(128,154,166),"  /I[]."),
    ((29,41,49),(177,194,191),"nI[]="),
    ((15,19,23),(113,78,56),"i(/;"),
    ((41,30,26),(225,145,67),"i'!+"),
    ((20,26,23),(135,151,87),"vj;Y"),
    ((39,53,64),(154,181,190)," .:~-"),
    ((75,84,86),(233,224,184),"o*:;"),
    ((7,14,22),(25,40,52),"    ."),
    ((19,28,35),(182,198,193),"_i':'"),
    ((71,43,22),(251,195,112),"i!!"),
]
def scenery(w,h,layout):
    rng=random.Random(920 if layout=="wide" else 148)
    sky=Image.new("L",(w,h)); sd=ImageDraw.Draw(sky)
    near=Image.new("L",(w,h)); nd=ImageDraw.Draw(near)
    # A cratered, engraved moon partially crossed by long cloudbanks.
    mx,my=int(w*(.32 if layout=="wide" else .45)),int(h*.24)
    rr=int(min(w*.105,h*.164))
    sd.ellipse((mx-rr,my-rr*.72,mx+rr,my+rr*.72),fill=9)
    for _ in range(rr):
        x=mx+rng.randint(-rr,rr); y=my+rng.randint(-rr//2,rr//2)
        if ((x-mx)/rr)**2+((y-my)/(.72*rr))**2<.73:
            sd.line((x,y,x+rng.randint(1,3),y+1),fill=8)
    for _ in range(w//3):
        x=rng.randrange(-15,w); y=rng.randrange(6,int(h*.53))
        yd=y+int(2*math.sin(x*.05))
        ln=rng.randrange(3,19)
        if abs(yd-my)<rr*.4 and abs(x-mx)<rr: sd.line((x,yd,x+ln,yd),fill=2)
        elif rng.random()<.24: sd.point((x,yd),fill=8)
    # Broken banks of luminous punctuation follow the upper wind.
    clouds=[]
    for group in range(12):
        ox=rng.randint(-8,w-12); oy=rng.randint(9,int(h*.45))
        for band in range(rng.randint(2,4)):
            span=rng.randrange(8,max(10,w//6))
            for k in range(span):
                if rng.random()<.77:
                    clouds.append((ox+k,oy+band+int(math.sin(k/9+group)*1.5)))
    def castle(draw,x,ground,s):
        def p(a,b): return (round(x+a*s),round(ground+b*s))
        def poly(pts,c): draw.polygon([p(*v) for v in pts],fill=c)
        def line(pts,c): draw.line([p(*v) for v in pts],fill=c)
        # A sheer escarpment joins the foundation to the valley floor.
        poly([(-52,-3),(-38,-6),(-16,-11),(6,-14),(37,-9),(52,-5),(67,9),(72,22),(49,20),(25,16),(2,20),(-15,14),(-41,12),(-61,15)],1)
        for k in range(24):
            rx=-49+k*4
            line([(rx,4),(rx-2,7+k%4),(rx-4,9+k%3)],2)
        poly([(-52,3),(-52,-12),(-33,-21),(-11,-15),(15,-21),(52,-8),(52,3)],1)
        for tx,ht,span in [(-40,31,9),(-26,38,10),(28,33,10),(38,27,8),(-11,46,16),(8,52,15)]:
            poly([(tx-span/2,1),(tx-span/2,-ht),(tx+span/2,-ht),(tx+span/2,1)],2)
            line([(tx-span/2,-ht),(tx-span/2,-1)],3)
            for dx in [-span/2,span/2]:
                poly([(tx+dx-1,-ht+2),(tx+dx,-ht-9),(tx+dx+1,-ht+2)],3)
            for dx in [-3,0,3]:
                line([(tx+dx,-ht+8),(tx+dx,-ht+4),(tx+dx+1,-ht+3)],6 if tx in [-11,8] else 3)
            line([(tx-span/2,-ht+12),(tx+span/2,-ht+12)],3)
            for a in range(0,span,3):
                line([(tx-span/2+a,-ht),(tx-span/2+a,-ht-2)],2)
        poly([(-7,-27),(-2,-39),(3,-27)],3)
        for k in range(5):
            ox=17+k*5
            line([(ox,-24+k*2),(ox+4,-13+k),(ox+5,0)],3)
    # Distant hills. Sweep the lower slopes into bands of mist.
    for depth in range(3):
        pts=[(x,int(h*(.55+depth*.10)+6*math.sin(x*.038+depth*1.6)+3*math.sin(x*.091))) for x in range(-2,w+5,3)]
        sd.polygon(pts+[(w,h),(0,h)],fill=[1,2,10][depth])
    castle(sd,int(w*(.70 if layout=="wide" else .75)),int(h*.54),min(w/175,h/135))
    # Brighter tracery runs along the roofline. A rose window and a tall belfry
    # distinguish the nave from the two square flanking towers.
    cx=int(w*(.70 if layout=="wide" else .75)); cy=int(h*.54); unit=min(w/175,h/135)
    def cp(x,y):return (round(cx+x*unit),round(cy+y*unit))
    for ox,yy,bw in [(-26,-38,5),(-11,-46,7),(8,-52,6),(28,-33,5)]:
        peak=yy-(14 if ox==-11 else 7)
        sd.polygon([cp(ox-bw,yy),cp(ox,peak),cp(ox+bw,yy)],fill=2)
        sd.line([cp(ox-bw,yy),cp(ox,peak),cp(ox,peak-3)],fill=4)
        sd.line([cp(ox,yy-1),cp(ox,peak+1)],fill=3)
    sd.polygon([cp(-12,-19),cp(-1,-33),cp(10,-19)],fill=2)
    sd.line([cp(-12,-19),cp(-1,-33),cp(10,-19)],fill=4)
    sd.ellipse([cp(-5,-25),cp(3,-18)],outline=4)
    sd.line([cp(-1,-25),cp(-1,-18)],fill=6)
    sd.line([cp(-4,-21),cp(2,-21)],fill=6)
    def aqueduct(draw,x0,y0,x1,y1,n):
        for k in range(n):
            xa=x0+(x1-x0)*k/n; xb=x0+(x1-x0)*(k+1)/n
            a=y0+(y1-y0)*k/n; b=y0+(y1-y0)*(k+1)/n
            draw.polygon([(xa,a),(xb,b),(xb,b+3),(xa,a+3)],fill=2)
            draw.line([(xa,a),(xb,b)],fill=3)
            draw.polygon([(xa,a+2),(xa+4,a+2),(xa+2,a+15),(xa-1,a+16)],fill=2)
            draw.line([(xa+2,a+9),(xa+5,a+5),((xa+xb)/2,a+3),(xb-3,b+5),(xb,b+8)],fill=2,width=2)
    aqueduct(sd,-4,int(h*.66),int(w*.52),int(h*.47),max(5,w//28))
    # Wrought gate, eroded jambs and open pointed arch on the near layer.
    gx=int(w*(.77 if layout=="wide" else .76)); foot=int(h*.83)
    scale=min(w/152,h/91)
    def arch(x,y,s):
        def p(a,b):return (round(x+a*s),round(y+b*s))
        pts=[(-20,0),(-20,-28),(-13,-38),(-8,-39),(-7,-44),(-2,-43),(0,-47),(9,-41),(11,-41),(12,-37),(18,-34),(21,-26),(21,0)]
        nd.polygon([p(*v) for v in pts],fill=3)
        inner=[(-13,1),(-13,-23),(-11,-29),(-6,-34),(0,-38),(7,-33),(12,-28),(14,-22),(14,1)]
        nd.polygon([p(*v) for v in inner],fill=0)
        nd.line([p(*v) for v in inner[1:-1]],fill=4)
        nd.line([p(*v) for v in pts[:10]],fill=4)
        for cx in [-16,17]:
            for o in [-2,1,3]:
                nd.line([p(cx+o,-26),p(cx+o,-1)],fill=4 if o==-2 else 2)
            for cy in [-27,-25,-4,-1]:
                nd.line([p(cx-4,cy),p(cx+4,cy)],fill=4)
        for k in range(16):
            a=math.pi*(.05+k*.057)
            px=round(x+math.cos(a)*16*s); py=round(y-(23+math.sin(a)*16)*s)
            nd.line([(px,py),(px+int(math.cos(a)*2*s),py-int(math.sin(a)*2*s))],fill=11 if k%4==0 else 4)
        for _ in range(24):
            a=rng.uniform(-18,17); b=-40+abs(a)*.38+rng.uniform(-1,2)
            if (a+1)%11<6:
                q=p(a,b); nd.line([q,p(a-0.8,b+rng.uniform(1,7))],fill=7)
    arch(gx,foot,scale*.79)
    def tree(x,y,ln,ang,width,level):
        a=ang+rng.uniform(-.14,.14); end=(x+math.cos(a)*ln,y+math.sin(a)*ln*.80)
        mid=(x+math.cos(a+.20)*ln*.56,y+math.sin(a+.20)*ln*.48)
        nd.line([(x,y),mid,end],fill=5 if level>2 else 3,width=max(1,int(width)))
        if width>3: nd.line([(x-width*.27,y),mid,(end[0]-1,end[1])],fill=3,width=1)
        if level<=0:
            if rng.random()<.34: nd.point(end,fill=6)
            return
        tree(*end,ln*rng.uniform(.64,.84),a-rng.uniform(.28,.65),width*.68,level-1)
        tree(*end,ln*rng.uniform(.58,.8),a+rng.uniform(.31,.77),width*.68,level-1)
    tx=w*(.16 if layout=="wide" else .12)
    tree(tx,foot+3,h*.16,-1.69,scale*4,5)
    tree(tx-1,foot-5,h*.115,-1.15,scale*2.7,4)
    tree(w*.96,foot+5,h*.115,-1.86,scale*2,4)
    # Leaning individual grave markers and wrought iron crosses.
    for k in range(max(6,w//19)):
        x=int((k+.48)*w/max(6,w//19)); y=foot+rng.randrange(-1,3)
        if abs(x-gx)<13*scale: continue
        ht=rng.randint(3,7)*scale; bw=max(2,int(ht*.33))
        nd.polygon([(x-bw,y),(x-bw,y-ht*.7),(x-1,y-ht),(x+1,y-ht),(x+bw,y-ht*.75),(x+bw,y)],fill=2)
        nd.line([(x-bw,y-ht*.7),(x-1,y-ht),(x+1,y-ht)],fill=4)
        if k%3==0:
            nd.line((x+bw+3,y,x+bw+3,y-ht*1.4),fill=3)
            nd.line((x+bw+1,y-ht,x+bw+5,y-ht),fill=4)
    for x in range(w):
        y=foot+2+int(1.7*math.sin(x*.026))
        nd.line((x,y,x,h),fill=10)
        if rng.random()<.65: nd.point((x,y-rng.randrange(2)),fill=7)
    # Recessed crypt runs under the graveyard. Broken springers frame the
    # warm lancets; the playable foreground can occlude any part of the arcade.
    base=foot+4; vault_h=max(10,int((h-base)*.80))
    span=max(15,int(vault_h*.91))
    for k,c in enumerate(range(-span//3,w+span,span+4)):
        rad=span//2; y=base+vault_h
        pts=[(c-rad,y),(c-rad,base+vault_h//2),(c-rad+2,base+vault_h//3),(c-2,base+2),(c,base+1),
             (c+3,base+3),(c+rad-1,base+vault_h//3),(c+rad,base+vault_h//2),(c+rad,y)]
        nd.line(pts,fill=2,width=2)
        if k%3!=1:
            nd.line(pts[:5],fill=3,width=1)
            for dx in [-rad-1,rad+1]:
                nd.line([(c+dx,base+vault_h//2),(c+dx,y)],fill=2)
                nd.line((c+dx-1,y,c+dx+2,y),fill=4)
        if k%4==2:
            for a in [-2,1]:
                nd.line((c+a,y-4,c+a,y-7),fill=6)
                nd.point((c+a,y-8),fill=12)
        elif k%4==0:
            for a in range(-rad+3,rad-2,3):
                nd.line((c+a,base+int(vault_h*.54),c+a,y),fill=1)
    for x in range(w):
        if (x//7)%6<2:
            y=foot+2+int(1.7*math.sin(x*.026))
            nd.line((x,y,x,y+1+int(2.5*math.sin(x*.9)**2)),fill=7 if x%4==0 else 2)
    # Small votive by the arch, the only hot light in the near scenery.
    for x in [gx-int(22*scale), gx+int(22*scale)]:
        y=foot-2; nd.line((x,y,x,y-5),fill=4); nd.rectangle((x-1,y-8,x+1,y-6),fill=12)
        nd.point((x,y-9),fill=6)
    dest=ROOT/"scenery";dest.mkdir(parents=True,exist_ok=True)
    for name,ids in [("sky",sky),("ruins",near)]:
        ground=Image.new("RGBA",(w,h))
        for j in range(h):
            for i in range(w):
                idx=ids.getpixel((i,j))
                if idx:
                    ground.putpixel((i,j),(*PIGMENTS[idx][0],255))
                elif name=="sky":
                    haze=.6+.4*math.sin(i*.025+j*.12)
                    c=mix((6,12,20),(26,45,58),min(1,j/(h*.73))*haze)
                    ground.putpixel((i,j),(*c,255))
        im=ground.resize((w*5,h*7),Image.Resampling.BICUBIC)
        for j in range(h):
            for i in range(w):
                idx=ids.getpixel((i,j))
                if not idx:continue
                paper,ink,chars=PIGMENTS[idx]
                ch=rng.choice(chars)
                color=mix(paper,ink,rng.uniform(.55,1))
                glyph(im,(i*5+(j%3)-1,j*7+(i%3)-1),ch,color)
        if name=="sky":
            for i,j in clouds:
                if 0<=i<w and 0<=j<h and sky.getpixel((i,j)) in (0,1,2):
                    glyph(im,(i*5,j*7),rng.choice(".,_~"),rng.choice([(64,91,104),(80,109,128),(45,64,80)]))
        im.save(dest/f"{layout}-{name}.png")


# Four type columns fit both the gameplay camera and the renderer's
# quarter-face texture shifts. Keep descenders and punctuation on one baseline.
@lru_cache(maxsize=1)
def face_font():
    try:
        return ImageFont.truetype("consolab.ttf", 36)
    except OSError:
        return ImageFont.truetype(str(FREE / "fonts/PressStart2P-Regular.ttf"), 36)


@lru_cache(maxsize=2048)
def letter_mask(char, width, height):
    font = face_font()
    top, bottom = font.getbbox("Ag", anchor="ls")[1::2]
    canvas = Image.new("L", (math.ceil(font.getlength("M")) + 2, bottom - top + 2))
    ImageDraw.Draw(canvas).text((1, 1-top), char, font=font, anchor="ls", fill=255)
    return canvas.resize((width, height), Image.Resampling.LANCZOS).point(
        lambda value: 0 if value < 32 else min(255, round(value * 1.18)))


def letter(im, xy, char, ink, width, height):
    if char != " ":
        m = letter_mask(char, width, height)
        x, y = xy
        im.paste(ink, (x, y, x + width, y + height), m)


# Roots fork downwards, shale shears sideways and sand runs in ripples.
SCRIPTS = {
    "endstone": [(" o .", "(  o", "  c:", "o  ,"), ("c  o", " .. ", "(o  ", "  c'")],
    "purpur": [(" [_ ", "]  :", " _] ", ":[  "), (" _] ", "[  .", " ]_ ", "  [ ")],
    "obsidian": [(" /| ", "  / ", ":  |", " | /"), ("  / ", "|  .", " /| ", "  : ")],
    "dirt": [(" y ,", " {r ", ",}& ", "  j;"), ("r;  ", " f) ", ". \\y", "  },"), (" ,Y ", " r\\ ", "(; j", " &  "), ("    ", " ~r ", ",o_ ", "   ;")],
    "grass": [("vYw'", " j; ", "{ r ", " ,} "), ("'wVv", "; { ", " y, ", " j &")],
    "sand": [("~  .", " ,~ ", "~  ~", "  .,"), ("  ~~", ".,  ", " ~ .", "~ , ")],
    "stone": [(" /7 ", "_/ .", "  <\\", "z_  "), ("z_  ", "  /7", " <  ", ". \\_")],
    "brick": [("[=-]", "_]  ", "-[= ", "  ]_"), (" =]_", "[=  ", " _]-", " [= ")],
    "basalt": [(" |/ ", " k  ", " /| ", ":  K"), (" K |", " :/ ", " | k", " /  ")],
    "frost": [("  + ", "*  /", " x' ", "/  *"), ("x  +", " '* ", " / +", "*   ")],
    "ore": [("  / ", ".__ ", "   \\", "_  ."), (" _  ", "/  .", "  _ ", " ' \\")],
    "wood": [("| ( ", " )|i", "i(| ", ")  |"), (" (| ", "i) i", " ( (", "| i)")],
    "endgrain": [(" (  ", "( @)", "(o )", "  ) ")],
    "plant": [(" Y  ", "v|/ ", " Y v", " ;j ")],
    "leaves": [("v  Y", " Y; ", "'v w", "j ; "), (" 'w ", "vj Y", "; v ", " Y ;")],
    "cobweb": [("\\  /", " )/ ", " /) ", "/  \\")],
    "lantern": [(" /^\\", "(!!)", " )|(", " \\_/")],
}
# Group shape distinguishes minerals even without their accent colours.
MINERALS = {
    "coal": ("@%#", (158,175,182)), "iron": ("+tx", (219,211,188)),
    "gold": ("$*&", (251,197,92)), "diamond": ("<>^", (116,226,231)),
    "emerald": ("oO()", (111,201,158)), "redstone": ("!x+", (248,125,94)),
    "amethyst": ("^V*", (198,162,220)), "glowstone": ("*:+", (253,202,105)),
    "magma": ("~!%", (244,133,77)), "debris": ("%&@", (191,155,122)),
    "quartz": ("+/Y", (218,218,203)), "netherite": ("%#@", (169,151,177)),
}
INKS = {
    "dirt": (184,135,94), "grass": (176,187,115), "sand": (200,179,135),
    "stone": (158,181,192), "brick": (167,187,189), "basalt": (142,150,176),
    "frost": (173,210,220), "ore": (113,134,148), "wood": (167,129,97),
    "endstone": (233,224,153), "purpur": (197,154,197), "obsidian": (138,124,170),
    "endgrain": (179,144,106), "plant": (171,185,112), "leaves": (167,180,112),
    "cobweb": (168,183,187), "lantern": (234,175,97),
}


@lru_cache(maxsize=256)
def tile(name, mode, seed=0, edition=0):
    salt = zlib.crc32(name.encode()) + seed
    rng = random.Random(salt + edition*313)
    layouts = SCRIPTS[mode]
    layout = layouts[(salt + edition) % len(layouts)]
    if edition & 2:
        layout = tuple(row[2:]+row[:2] for row in layout)
    transparent = mode in ("leaves", "plant", "cobweb")
    paper = (0,0,0,0) if transparent else (12,19,25,255)
    paper = {"endstone": (151,153,100,255),"purpur": (53,43,65,255),"obsidian": (18,16,30,255)}.get(mode,paper)
    im = Image.new("RGBA", (64,64), paper)
    ink = INKS[mode]
    if mode == "leaves":
        # Branches connect clustered leaves, with negative space between sprays.
        d=ImageDraw.Draw(im)
        spruce = "spruce" in name
        birch = "birch" in name
        shade,mid,tip = (((49,80,74),(122,171,150),(190,210,177)) if spruce else
                         ((70,89,61),(153,176,112),(221,219,153)) if birch else
                         ((54,78,59),(136,168,109),(204,214,150)))
        for cx,cy in [(3,15),(22,18),(43,12),(61,27),(11,39),(33,40),(51,53),(15,62)]:
            dx = rng.choice([-1,1])
            cx += rng.randrange(-4,5); cy += rng.randrange(-3,4)
            for n in range(4):
                x,y = cx+dx*n*2,cy-n*3
                if spruce:
                    d.polygon([(x-5,y+5),(x+1,y-6),(x+5,y+3)],fill=shade)
                else:
                    d.ellipse((x-5,y-3,x+5,y+5),fill=shade)
                letter(im,(x-4,y-4),rng.choice("vY;w"),mid,9,10)
                if n%2==0:
                    letter(im,(x+dx*4-2,y-5),"'" if birch else "v",tip,8,9)
            letter(im,(cx-2,cy+4),"j",mid,7,9)
        return im
    if mode in ("wood", "endgrain"):
        for y in range(8):
            for x in range(8):
                k = rng.random()
                if mode == "wood":
                    ch = rng.choice("||i(j:)") if (x+y//4)%3 else " "
                    tint = mix((51,41,38),(165,119,81),.35+.6*k)
                elif mode == "endgrain":
                    ring = int(math.hypot((x-3.5)*1.1,y-3.0))
                    ch = "(" if x<4 else ")"
                    tint = mix((50,38,33),(165,119,81),.65 if ring%2 else .25)
                elif (x*2+y)%7 in (0,1) or k>.52:
                    ch = rng.choice("Yv;ji")
                    tint = mix((62,78,59),(173,178,98),.4+k*.55)
                else:
                    continue
                glyph(im,(x*8,y*8),ch,tint,8,8)
        return im
    if mode in ("dirt", "stone", "grass"):
        # Two beds continue at the same height on the next face. Their interiors
        # can bow and break independently. The larger strokes follow the beds.
        for band, level in enumerate((16, 44)):
            bend = rng.uniform(-9, 9)
            for x in range(-3, 64, rng.choice((5, 6, 7))):
                arc = math.sin(math.pi * (x+3)/67)
                y = level + bend*arc + 2.5*math.sin(3*math.pi*x/64)*arc
                if rng.random() < .18 and 4 < x < 58:
                    continue
                ch = rng.choice("_,.~") if mode=="stone" else rng.choice(",.-'")
                letter(im,(x,round(y)),ch,mix(paper[:3],ink,rng.uniform(.27,.53)),rng.randint(6,10),rng.randint(5,8))
        if mode in ("dirt","grass"):
            x=rng.randint(12,48); y=rng.randint(3,14)
            for i,ch in enumerate("j);,"):
                letter(im,(x+i*2,y+i*5),ch,mix(paper[:3],ink,.55-i*.08),8,10)
    for row, line in enumerate(layout):
        for col, char in enumerate(line):
            if char == " ":
                if not transparent and rng.random() < .32:
                    letter(im, (col*16+3,row*16+5), rng.choice(".,'"), mix(paper,ink,.42), 8, 9)
                continue
            pigment = INKS["dirt"] if mode=="grass" and row else ink
            strength = rng.uniform(.72,1.0) if char not in ".,;:'" else rng.uniform(.54,.77)
            if mode=="ore":
                strength *= .67
            if char=="!" and mode=="lantern":
                pigment = (255,207,112)
            if mode in ("stone","grass","dirt"):
                x=col*16+rng.randint(-2,4); y=row*16+rng.randint(-2,3)
                letter(im,(x,y),char,mix((26,33,38),pigment,strength*.82),rng.randint(8,13),rng.randint(10,17))
            else:
                letter(im, (col*16+2,row*16), char, mix((26,33,38),pigment,strength), 12, 16)

    if mode=="ore":
        signs, tint = next((value for key,value in MINERALS.items() if key in name),
                           ("+*o",(198,178,132)))
        veins = (
            [(0,2),(1,2),(2,1),(3,0)], [(1,0),(1,1),(2,1),(2,2)],
            [(0,1),(1,2),(2,2),(3,3)], [(2,0),(2,1),(1,2),(2,3)],
        )
        for n,(x,y) in enumerate(veins[edition]):
            im.paste(paper, (16*x,16*y,16*x+16,16*y+16))
            letter(im, (16*x+1,16*y), signs[n%len(signs)], mix(ink,tint,.76+.08*(n%3)), 14,16)
    return im


def material(name):
    if name == "end_stone": return "endstone"
    if name == "purpur_block": return "purpur"
    if name == "obsidian": return "obsidian"
    if any(w in name for w in ("ore","debris","gold","diamond","amethyst","glowstone","magma","netherite")):return "ore"
    if "brick" in name or "cobble" in name: return "brick"
    if "cobweb" in name:return "cobweb"
    if "leaves" in name:return "leaves"
    if any(w in name for w in ("grass_block","moss_block","farmland","nylium","mycel")):return "grass"
    if any(w in name for w in ("fern","bush","fungus","wheat","short_grass","dripstone","red_mushroom")):return "plant"
    if "log_top" in name:return "endgrain"
    if any(w in name for w in ("log","cactus","hay","stem","pillar")):return "wood"
    if any(w in name for w in ("snow","ice","calcite")):return "frost"
    if any(w in name for w in ("dirt","soul_sand","netherrack")):return "dirt"
    if "pumpkin" in name:return "lantern"
    if "sand" in name and "sandstone" not in name:return "sand"
    if any(w in name for w in ("obsidian","blackstone","basalt","nether")):return "basalt"
    return "stone"

def actor(rows, colors,back=None):
    im=Image.new("RGBA",(72,72),back or (0,0,0,0))
    d=ImageDraw.Draw(im)
    for y,row in enumerate(rows):
        for x,ch in enumerate(row):
            if ch==" ":continue
            base,ink=colors.get(ch,((23,38,47),(184,201,204)))
            d.rectangle((x*6,y*6,x*6+5,y*6+5),fill=(14,23,29))
            letter(im,(x*6,y*6),ch,ink,6,6)
    return im
HOOD=[
 "     /^\\    ","    /I:I\\   ","   /[:||]\\  ","  /I    :I\\ ",
 "  [  !!   ] ","  [  ..   ] ","   \\_  __/  ","  /[====]\\  ",
 " /I[[::]]I\\ "," /j|:[[]|j\\ "," /|/:ii:\\|\\ ","  /_/  \\_\\  "]
PILGRIM=[
 "    /^^\\    ","   /I::I\\   ","  /i __ i\\  ","  [ o  o ]  ",
 "  [  ..  ]  ","   \\_--_/   ","   /I==I\\   ","  /[|::|]\\  ",
 "  i [[ii]]  ","  /i|  |i\\  ","  /_:  :_\\  "]
SKULL=[
 "   /nnnn\\   ","  /[O00O]\\  ","  [::  ::]  ","  [OO  OO]  ",
 "   \\  ^ /   ","    ]II[    ","   /====\\   ","  /[i::i]\\  ",
 " / i[==]i \\ ","  /I:  :I\\  ","  /_    _\\  "]
def save_terrain(path):
    rel = path.relative_to(FREE).as_posix()
    name = path.stem.removesuffix("_atlas")
    mode = material(name)
    faces = 4 if path.stem.endswith("_atlas") else 1

    def draw_face_row(edition, density=0):
        row = Image.new("RGBA",(64*faces,64))
        for side in range(faces):
            face = tile(name, mode, side, edition)
            if density:
                # A continuous crop through multiple authored faces. Smaller
                # strokes cross the nominal cell spacing without painted squares.
                mosaic = Image.new("RGBA",(128,128))
                for iy in range(2):
                    for ix in range(2):
                        v = (edition + ix + iy*2) % 4
                        mosaic.paste(tile(name,mode,side,v),(ix*64,iy*64))
                span = 88 if density == 1 else 120
                off = (128-span)//2
                face = mosaic.crop((off,off,off+span,off+span)).resize((64,64),Image.Resampling.LANCZOS)
                rng = random.Random(zlib.crc32(name.encode()) + side*29+edition*97)
                motifs = {"endstone":"oc:,","purpur":"[]_","obsidian":"|/:","ore":"./'","dirt":"jr;,'","grass":"vy'","sand":"~,.",
                          "frost":"x+'","stone":"z/_","brick":"=-_","basalt":"|/:"}
                for mark in range(4+density*2):
                    x,y = rng.randrange(0,59),rng.randrange(0,59)
                    ch = rng.choice(motifs[mode])
                    letter(face,(x,y),ch,mix((12,19,25),INKS[mode],rng.uniform(.32,.68)),6,8)
            row.paste(face, (64*side,0))
        return row

    base = draw_face_row(0)
    save_texture(rel,base)
    if mode not in {"dirt","grass","sand","stone","brick","basalt","frost","ore","endstone","purpur","obsidian"}:
        return
    # Biome content binds ready-built four-face atlases, or a single plant.
    # Per-face inputs for generated directional meshes use native phase shifts.
    direct = path.parent.name in {"general","iceland","nether","desert","end"}
    if faces==1 and not direct:
        return
    sheet = Image.new("RGBA",(base.width,base.height*12))
    for density in range(3):
        for edition in range(4):
            sheet.paste(draw_face_row(edition,density), (0,(density*4+edition)*64))
    target = ROOT/"editions"/rel
    target.parent.mkdir(parents=True,exist_ok=True)
    sheet.save(target)
    edition_paths.append(rel)



def save_terrain_typeface():
    # Packed scanlines for the runtime ASCII renderer used by other packs.
    font = ImageFont.truetype(str(FREE / "fonts/PressStart2P-Regular.ttf"), 8)
    data = bytearray()
    for code in range(32, 127):
        # Use a common font baseline. Punctuation belongs at its normal height.
        face = Image.new("L", (8, 8))
        ImageDraw.Draw(face).text((0, 0), chr(code), font=font, fill=255)
        data.extend(sum((face.getpixel((x, y)) >= 96) << (7-x) for x in range(8)) for y in range(8))
    target = ROOT.parents[2] / "src/systems/ascii_mode/terrain-type.bin"
    target.write_bytes(data)


def build():
    save_terrain_typeface()
    for path in sorted((FREE/"textures/blocks").rglob("*.png")):
        save_terrain(path)
    terrain_names={p.stem.removesuffix("_atlas") for p in (FREE/"textures/biome_content").glob("*_atlas.png")}
    for path in sorted((FREE/"textures/biome_content").glob("*.png")):
        if path.stem.removesuffix("_atlas") in terrain_names:
            save_terrain(path)
    shades={"!":((50,34,19),(255,194,88)),"o":((47,42,35),(228,207,146)),
        "I":((27,40,47),(173,189,192)),":":((12,21,30),(79,101,119)),
        "[":((26,38,46),(120,142,149)),"]":((21,35,43),(106,127,138)),
        "O":((12,15,21),(100,88,82)),"i":((25,32,31),(130,137,93))}
    save_texture("textures/entities/hero.jpg",actor(HOOD,shades,(5,10,16,255)))
    save_texture("textures/entities/villager.png",actor(PILGRIM,shades))
    for f in ["skeleton","skeleton2"]:
        save_texture(f"textures/entities/enemy/{f}.png",actor(SKULL,shades))
    masks=[
        ("textures/entities/enemy/zombie.png", PILGRIM), ("textures/entities/enemy/creeper.webp", SKULL),
        ("textures/entities/enemy/pillager.png", PILGRIM), ("textures/entities/enemy/drowned.jpg",SKULL),
        ("textures/entities/enemy/slime.webp",SKULL), ("textures/entities/enemy/witch.png",HOOD),
        ("textures/biome_content/creeper.png",SKULL), ("textures/biome_content/husk.png",PILGRIM),
        ("textures/biome_content/stray.png",SKULL), ("textures/biome_content/bogged.png",SKULL),
    ]
    for rel,rows in masks:
        m=dict(shades)
        if "creeper" in rel or "bogged" in rel or "zombie" in rel:
            m["O"]=m["o"]=((33,50,37),(171,189,104))
            m["I"]=((35,44,37),(145,161,103))
        im=actor(rows,m,(5,10,16,255) if rel.endswith(".jpg") else None)
        save_texture(rel,im)
    slime=[
        "            ","    ____    ","  _/vvvv\\_  "," /v::::::v\\ "," [:.    .:] ",
        " [  o  o  ] "," [  .__ . ] "," \\;     ;/  ","  \\v___v/   "," _~____~_   "]
    green={ch:((20,34,32),(118,155,122)) for ch in FONT}
    green["o"]=((48,58,43),(217,209,138))
    save_texture("textures/biome_content/slime.png",actor(slime,green))
    coat=Image.new("RGBA",(64,64))
    for x,y,ch in [(0,1,"("),(0,3,";"),(1,6,"~"),(2,7,"v"),(6,7,"j"),(7,5,")"),(7,3,";"),(5,0,"~"),(2,0,".")]:
        glyph(coat,(x*8,y*8),ch,(153,181,125,230),8,8)
    save_texture("textures/biome_content/slime_block.png",coat)
    # The unmodified free pack supplies the silhouette for selectable faces and
    # lesser creatures. Preserve their identifying values and transparent areas.
    paths=list((FREE/"textures/entities/player").glob("*.png"))
    paths += [FREE/f"textures/biome_content/{n}.png" for n in ("breeze","silverfish","blaze","magma_cube","shulker")]
    paths += [FREE/f"textures/entities/enemy/{n}.png" for n in ("penguin","yeti","bat_face","CaveSpiderFace","EndermanFace")]
    for path in paths:
        rel=path.relative_to(FREE).as_posix()
        src = Image.open(path).convert("RGBA").resize((10,10),Image.Resampling.BOX)
        im = Image.new("RGBA",(80,100))
        draw = ImageDraw.Draw(im)
        for y in range(10):
            for x in range(10):
                r,g,b,a = src.getpixel((x,y))
                if a<90: continue
                l = (r*.28+g*.58+b*.14)/255
                end = (215,209,176) if max(r,g,b)-min(r,g,b)<35 else (
                    (233,159,83) if r>g*1.25 else (158,172,111) if g>r*1.2 and g>b*1.15 else (143,180,197))

                alphabet = " .:i+ox%@" if r>=b else " .'!vYwM#"
                letter(im,(x*8+((y*3+x)%5)-2,y*10+(x%3)-1),alphabet[min(8,int(l*9))],mix((50,61,65),end,l*.93),8,10)
        save_texture(rel,im)
    props_dir=ROOT/"scenery"; props_dir.mkdir(parents=True,exist_ok=True)
    props={
        "grave":[
            "    _nn_    ","   /I::I\\   ","  /I..::I\\  ","  [i:..:I]  ",
            "  [ R:P  ]  ","  [ .: . ]  ","  [II__I:]  ","  [:.::i:]  ",
            "  [I:.i.i]  ","  [I.:.::]  "," _I[jjjv]I_ ","[==_==__==_]"],
        "iron-cross":[
            "     /\\     ","     II     ","    [II]    "," _  [II]  _ ",
            "[=II0OO0II=]","    [II]    ","     II     ","     II     ",
            "    [II]    ","    [II]    ","   [====]   ","  [==__==]  "],
        "lantern":[
            "     +      ","    /I\\     ","   /===\\    ","  [=====]   ",
            "   I!!I!I   ","   I!!I!I   ","   I!!I!I   ","   [===]    ",
            "    \\I/     ","     I      ","    [I]     ","   [===]    "],
    }
    for name,rows in props.items():
        actor(rows,shades).save(props_dir/f"{name}.png")
    for version in range(3):
        rng=random.Random(44+version)
        im=Image.new("RGBA",(64,64))
        for x in range(6):
            pos = x*10+1
            ch = ("vYw;jV","Y;vwj'","'wVvj;")[version][x]
            letter(im,(pos,0),ch,rng.choice([(170,177,106),(131,149,91),(194,191,136)]),10,10)
            if (x+version)%3:
                letter(im,(pos,9),rng.choice("=-_"),(144,166,170),10,7)
            else:
                letter(im,(pos+1,8),"j",(123,142,79),9,12)
                letter(im,(pos,19),";",(97,116,75),7,8)
        im.save(props_dir/f"ledge-{version}.png")
    im=Image.new("RGBA",(72,72)); d=ImageDraw.Draw(im)
    d.polygon([(8,68),(8,31),(15,19),(30,10),(36,6),(44,12),(58,21),(64,33),(64,68)],fill=(10,18,24))
    opening=[
        "      ^     ","    _/ \\_   ","   /[: :]\\  ","  /I    :I\\ ",
        "  [I  +  I] ","  [i     i] ","  [i ||| i] ","  [i i!i i] ",
        "  [i i!i i] ","  [i ||| i] "," _[I_____I]_"," [====__===]"]
    im.alpha_composite(actor(opening,shades))
    im.save(props_dir/"ossuary.png")
    # The damage shaders read the alpha channel. Every stage extends the
    # preceding split so a healthier block cannot appear more damaged.
    cracks = Image.new("RGBA",(64,64))
    strokes = [(29,25,"/"),(37,14,"/"),(21,35,"{"),(15,46,"/"),
               (39,27,chr(92)),(42,5,"!"),(47,37,"}"),(8,54,","),(52,46,chr(92)),(11,30,"<")]
    for stage,(x,y,ch) in enumerate(strokes):
        letter(cracks,(x,y),ch,(209,211,198),10,13)
        save_texture(f"textures/effects/destroy/destroy_stage_{stage}.png",cracks)
    scenery(336,135,"wide")
    scenery(154,176,"tall")
    # Finish the authored portraits, symbols and regional plates after producing
    # the terrain sheets so these originals survive a full pack regeneration.
    import runpy
    runpy.run_path(str(Path(__file__).with_name("Draw-AsciiScenes.py")),run_name="__main__")
    glyph_paths.extend(["textures/entities/player/steve.jpg",
        "textures/entities/enemy/ghast/ghast.png","textures/entities/enemy/ghast/ghast_shooting.png",
        "textures/effects/randombox/randombox.png","textures/effects/tnt/tnt_side.png",
        "textures/effects/tnt/tnt_top.png","textures/effects/tnt/tnt_bottom.png"])
    glyph_paths.extend(p.relative_to(ROOT).as_posix() for p in (ROOT/"textures/entities").rglob("*") if p.is_file())
    manifest={"name":"Moonlit Cemetery","extends":"free","author":"Falling Heads",
        "license":"Original project artwork","credits":["Original glyph-drawn cathedral, aqueduct, cemetery gate, yews, terrain and travellers.", "Additional character silhouettes adapted from the Falling Heads Free pack; see its credits."],
        "glyph_textures":sorted(set(glyph_paths)), "glyph_editions":sorted(edition_paths)}
    (ROOT/"pack.json").write_text(json.dumps(manifest,indent=2)+"\n",encoding="utf-8")
if __name__=="__main__":
    build()
