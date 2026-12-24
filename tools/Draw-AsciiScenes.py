"""Draw object-local type and uninterrupted regional skylines for Falling Heads."""
from pathlib import Path
import math
import random
from PIL import Image, ImageDraw, ImageFont
from functools import lru_cache

ASSETS = Path(__file__).resolve().parents[1] / "assets"
OUT = ASSETS / "ascii-scenes"
CEMETERY = ASSETS / "packs/moonlit-cemetery"
OUT.mkdir(exist_ok=True)
PAPER = (9, 16, 23)

@lru_cache(None)
def font(size):
    try:
        return ImageFont.truetype("consolab.ttf", size)
    except OSError:
        return ImageFont.truetype(str(ASSETS/"packs/free/fonts/PressStart2P-Regular.ttf"),size)

def mix(a,b,t):
    return tuple(round(x+(y-x)*t) for x,y in zip(a,b))

def lettering(name,rows,ink,accent,keys="",paper=PAPER):
    im=Image.new("RGB",(96,96),paper)
    d=ImageDraw.Draw(im)
    for j,row in enumerate(rows):
        for i,c in enumerate(row):
            if c!=" ":
                d.text(((i+.5)*96/max(map(len,rows)),(j+.5)*96/len(rows)),c,
                       font=font(min(21,round(138/max(map(len,rows))))),
                       fill=accent if c in keys else ink,anchor="mm")
    im.save(OUT/(name+".png"))
    return im

def silhouettes():
    # Marks follow the long axis of each mesh, so the ink bends with the limb.
    for name,paper,marks in [
        ("spider-shell",(32,31,37),[(11,21,"(",18),(24,17,"/",17),(41,19,";",16),(61,15,"^",20),(78,20,")",17),
            (13,38,"(",21),(30,36,"/",22),(47,35,"v",20),(63,35,"\\\\",22),(81,38,")",21),
            (20,56,"(",18),(36,55,"<",15),(49,58,"v",16),(63,54,">",15),(78,55,")",16),(44,75,".",11)]),
        ("spider-leg",(44,37,40),[(12,45,"(",40),(28,44,"/",40),(47,45,"=",30),(68,47,"/",38),(87,44,")",32)]),
        ("anvil",(39,49,59),[(x,y,c,s) for x,y,c,s in [(11,13,"_",24),(31,10,"=",24),(53,12,"_",24),(77,10,"=",22),
            (18,29,"/",22),(35,31,"-",19),(54,26,"'",19),(78,30,"/",17),(38,49,"(",24),(57,50,")",21),
            (36,72,"/",17),(58,69,"\\\\",16),(21,84,"_",20),(44,85,"=",22),(70,85,"_",22)]])]:
        im=Image.new("RGB",(96,96),paper); draw=ImageDraw.Draw(im)
        for i,(x,y,ch,size) in enumerate(marks):
            color=((153,162,165),(126,114,106),(188,181,160))[i%3]
            draw.text((x,y),ch,font=font(size),anchor="mm",fill=color)
        im.save(OUT/(name+".png"))
    im=Image.new("RGBA",(96,72)); draw=ImageDraw.Draw(im)
    draw.ellipse((6,6,90,59),fill=(34,29,34))
    for x,y,size,ch in [(20,20,13,"o"),(34,24,17,"O"),(59,24,17,"O"),(74,20,13,"o"),
                         (23,38,11,"."),(34,39,12,"."),(60,39,12,"."),(71,38,11,".")]:
        draw.text((x,y),ch,font=font(size),anchor="mm",fill=(247,124,83))
    for x,ch in [(27,"("),(63,")")]:
        draw.text((x,53),ch,font=font(29),anchor="mm",fill=(196,185,158))
    im.save(OUT/"spider-eyes.png")
    im=Image.new("RGBA",(80,64)); draw=ImageDraw.Draw(im)
    for i,(x,y,ch,size) in enumerate([(39,53,"/",20),(45,39,"Y",22),(52,24,"/",17),(61,13,"'",15),
         (32,38,"\\\\",18),(22,28,"v",18),(14,17,"'",16),(52,36,";",18),(65,25,"v",16),
         (38,27,"j",18),(33,15,"'",15),(18,35,",",12)]):
        draw.text((x,y),ch,font=font(size),anchor="mm",fill=[(138,153,119),(167,178,134),(106,139,129)][i%3])
    im.save(OUT/"canopy-sprig.png")

def objects():
    slate=(131,164,185); bone=(223,209,171); copper=(220,144,82)
    art={
      "dragon-hide":(["   /^^v_"," _/vvv>.","/<v><v>_"," vv><v> "," _v><v/ ","  /vv/  "],slate,(182,146,209),"v"),
      "dragon-wing":(["/      /","|\\    / ","| :  / .","|  \\/ .'","|  /\\ : ","| /  \\; ","|/    \\ "],(158,90,134),(233,155,187),"/\\|"),
      "dragon-scales":(["  /V\\ "," <vVv>","/vVvV\\"," vVvV ","  vV  "],slate,bone,"V"),
      "dragon-eye":(["    "," /\\ ","(<> )"," \\/ ","    "],(163,107,179),(254,202,255),"<>"),
      "dragon-belly":(["  __  "," (__) ","  )_( "," (___)","  )_( "],(183,153,129),bone,"_"),
      "dragon-bone":(["   /|","  / |"," /  |","/_.-'"],(147,131,125),bone,"/|"),
      "prison-wall":(["  _/7 . "," /   _/ ","'  _/ : "," _/  ,  ","/  .  _/"],slate,(168,184,184),"/7"),
      "prison-inside":([" .  . | ","   :  . ","_  ,  _ "," .  '   ","   -  . "],(42,59,68),(61,80,89),"|_"),
      "prison-door":(["+----+","| [ ]|","|====|","| [ ]|","+----+"],bone,copper,"+="),
      "switch-up":([" ____ ","/ -- \\","| !! |","\\____/"],slate,(255,106,82),"!"),
      "switch-down":([" ____ ","/ __ \\","| == |","\\____/"],slate,(127,210,171),"="),
      "warden":(["  ____  "," /====\\ ","[_+__+_]","| o  o |"," \\ -- / "," /[==]\\ "],(163,180,185),(135,185,235),"+=[]"),
      "captain":(["  /^^\\  "," [=**=] ","| o  o |"," \\ -- / "," /[##]\\ "],bone,copper,"*#"),
      "prison-fuel":(["  /\\  ","  ||  "," [==] "," |^^| "," |!!| ","  \\/  "],bone,copper,"^!"),
      "prison-key":(["  __  "," (oo) ","  ||  ","  |== ","  |=  "],bone,(251,203,89),"o="),
      "prison-shield":([" /--\\ ","[ ++ ]"," \\  / ","  \\/  "],slate,(105,224,237),"+\\/"),
      "rib":(["+--+--+","| /| /|","|/ |/ |","+--+--+"],slate,bone,"+"),
      "coil":([" /)))/","/)))/ ",")))/ (","))/ (("," / ((("],(157,98,67),copper,")"),
      "live-coil":([" /)))/","/)))/ ",")))/ (","))/ (("," / ((("],copper,(255,218,122),")"),
      "lamp":(["  /\\  "," <**> ","  \\/  "],copper,(157,246,234),"*"),
      "solar":(["+==+==+","|//|//|","+==+==+","|//|//|","+==+==+"],(84,123,169),slate,"+"),
      "hazard":([" //  //","//  // ","/  //  ","  //  /"],slate,copper,"/"),
    }
    for name,args in art.items():
        ground = {"dragon-hide":(38,42,61),"dragon-scales":(42,40,59),"dragon-belly":(61,46,46),
                  "dragon-bone":(62,55,53),"dragon-eye":(76,38,86)}.get(name,PAPER)
        lettering(name,*args,paper=ground)
    # Wing UVs start at the shoulder. Four fans of punctuation go from
    # that common joint to the scallops, with a second ink for the ribs.
    wing=Image.new("RGB",(144,144),(54,33,56));d=ImageDraw.Draw(wing)
    for k,(ex,ey) in enumerate([(0,141),(53,135),(102,120),(143,93),(142,39)]):
        for j in range(1,16):
            t=j/16
            x=ex*t+math.sin(t*math.pi)*4*k
            y=ey*t-3*math.sin(t*math.pi)
            d.text((x,y),"|/):"[k%4],font=font(13),anchor="mm",fill=(213,150,172))
            if j%2:d.text((x+7,y-3),"'",font=font(12),fill=(150,100,132))
    wing.save(OUT/"dragon-wing.png")
    # Large inset symbols keep the purpose readable on a rotating 48-unit pickup.
    def crate(title,color):
        im=Image.new("RGB",(96,96),PAPER); d=ImageDraw.Draw(im)
        for x in range(5,92,9):
            for y in (5,88): d.text((x,y),"=",font=font(13),anchor="mm",fill=color)
        for y in range(12,86,10):
            for x in (5,90): d.text((x,y),"|",font=font(14),anchor="mm",fill=color)
        for x,y in [(5,6),(90,6),(5,87),(90,87)]: d.text((x,y),"+",font=font(16),anchor="mm",fill=bone)
        if title=="?":
            d.text((48,46),"?",font=font(78),fill=(255,217,114),anchor="mm")
            for x,y,ch in [(17,25,"/"),(76,28,"\\"),(17,70,"\\"),(76,69,"/")]:
                d.text((x,y),ch,font=font(13),anchor="mm",fill=color)
        else:
            for x in range(14,86,12):
                for y in (14,79): d.text((x,y),"!",font=font(15),fill=color,anchor="mm")
            d.text((48,47),title,font=font(39),fill=bone,anchor="mm",stroke_width=1)
        return im
    mystery=crate("?",(227,165,63));mystery.save(OUT/"mystery-box.png")
    side=crate("TNT",(227,84,66));top=lettering("fuse",["  .*. ","  /~  ","( o ) "," (( ))"],copper,bone,"*o")
    atlas=Image.new("RGB",(384,96))
    for k,face in enumerate([top,top,side,side]):atlas.paste(face,(96*k,0))
    atlas.save(OUT/"tnt-atlas.png")
    for rel,face in [("randombox/randombox",mystery),("tnt/tnt_side",side),("tnt/tnt_top",top),("tnt/tnt_bottom",top)]:
        path=CEMETERY/("textures/effects/"+rel+".png");path.parent.mkdir(parents=True,exist_ok=True)
        face.resize((64,64),Image.Resampling.LANCZOS).save(path)

def space():
    rng=random.Random(8227); n=3072
    low=Image.new("RGB",(128,128))
    for y in range(128):
        for x in range(128):
            v=math.exp(-((y-53-13*math.sin(x/22)-x*.18)/17)**2)
            low.putpixel((x,y),mix((5,9,18),(26,26,48),v*(.65+.35*math.sin(x/11+y/9))))
    im=low.resize((n,n),Image.Resampling.BICUBIC)
    points=[(rng.randrange(n),rng.randrange(n),rng.uniform(.24,1),rng.choice(".,'+*")) for _ in range(14500)]
    for symbolic in (False,True):
        sky=im.copy();d=ImageDraw.Draw(sky)
        for x,y,a,ch in points:
            tint=mix((23,38,53),(211,214,223),a)
            if symbolic:d.text((x,y),ch,font=font(7 if a<.94 else 13),fill=tint,anchor="mm")
            else:d.ellipse((x,y,x+1+(a>.9),y+1+(a>.9)),fill=tint)
        sky.save(OUT/("space.png" if symbolic else "space-ordinary.png"))

BIOMES={
 "forest":((8,20,25),(72,108,97),(155,173,124)),
 "desert":((24,20,29),(133,91,82),(214,174,113)),
 "mountains":((12,18,34),(93,114,142),(186,201,211)),
 "underground":((7,13,22),(55,78,94),(108,205,186)),
 "nether":((24,10,20),(123,55,53),(238,143,77)),
 "end":((14,12,30),(74,62,107),(180,154,219)),
 "iceland":((8,23,37),(77,126,150),(180,223,227)),
}

# Distant landmarks are drawn into the sky plate in the same character set
# as the ridges. Their outlines stay readable when the viewport clips the ground.
LANDMARKS = {
    "forest": [
        "          Y        vY       ", "       yY/     v  /  Y      ",
        "    vY/   Y    Y\\/  y       ", "  Y/  \\   |  Y/   vY        ",
        "   \\v  \\  | /   y/          ", "    \\   \\ |/ _y/      y     ",
        "     \\___)||/    __yY/      ", "          |||___/           ",
        "         /|||               ", "        /j|||\\              "],
    "desert": [
        "           /\\                 ", "          /:'\\                ",
        "         /: __\\       /\\      ", "        /: /__ \\     / :\\     ",
        "       /: / __  \\   /  :.\\    ", "      /: /_____  \\ / __:._\\   ",
        "     /: /   __    \\ /   :  \\  ", "    /:_/___|  |____\\____:___\\ "],
    "mountains": [
        "            /\\                    ", "           /^ \\            /\\      ",
        "     /\\   / /\\ \\          /  \\     ", "    /  \\ / /  \\ \\  /\\    /^   \\    ",
        "   /^   V /\\   \\ \\/  \\  / /\\   \\   ", "  / /\\   /  \\   \\  /\\ \\/ /  \\   \\  ",
        " / /  \\ /    \\   \\/  \\  /    \\   \\ ", "/_/    V      \\_      \\/      \\___\\"],
    "underground": [
        "_____.________       _________", " \\  |  :  /   \\_____/  |  : / ",
        "  \\ |  | /    j  |  :  |   /  ", "   \\|  |/     |  :  |  |  /   ",
        "    |  j      |  j  |  j /    ", "    j  :      j     |   V     ",
        "       '         '  V         "],
    "nether": [
        "      '  .       ,           ", "    )   (   '                ",
        "      )   ;     (            ", "        (  ' )               ",
        "        _\\__/__               ", "      _/ /; \\  \\_             ",
        "    _/  / :  \\   \\__          ", " __/   /  ;   \\_    \\___      ",
        "/   __/   :     \\___    \\____ "],
    "end": [
        "         ______               ", "        /:::::/|              ",
        "       /_____/ |       /|     ", "       |:: : | /      /:|     ",
        "    ___|_::__|/___   /_:|_    ", "  _/ .    :.    . \\_/ .   \\_  ",
        "  \\____   __  ____/ \\______/  ", "    \\: \\ /: \\/   /    \\: /    ",
        "     \\: V:   \\  /      V     ", "      \\: /    V              ",
        "       V                     "],
    "iceland": [
        "   /|               /|       ", "  /:|       /|     /:|   /|  ",
        " /::|  /|  / |    / :|  / |  ", "/_::| / | / :|   /_ :| / :|  ",
        "\\ \\:|/ :|/_ :|  /  \\:|/  :|  ", " \\ \\|__:/  \\:|_/  . \\|__ :|  ",
        "  \\ |  /    \\|  :   /   \\:|  ", "___\\|_/ .   /|_____/    \\|__"],
}

def landmark(sky, name, colors):
    night, mist, light = colors
    rows = LANDMARKS[name]
    w,h = sky.size
    pitch = min(w*.83/max(map(len,rows)), h*.30/(len(rows)*1.3))
    baseline = h * (.045 if name == "underground" else .55)
    top = baseline if name == "underground" else baseline - len(rows)*pitch*1.3
    x0 = w*({"end":.41, "forest":.28, "nether":.43}.get(name,.36)) - pitch*max(map(len,rows))*.4
    pen = ImageDraw.Draw(sky); face = font(round(pitch*1.72))
    for j,row in enumerate(rows):
        for i,ch in enumerate(row):
            if ch == " ":continue
            highlight = ch in "/^Yv;'" or (i+j)%9==0
            colour = mix(night,light,.57) if highlight else mix(night,mist,.83)
            pen.text((x0+i*pitch,top+j*pitch*1.3),ch,font=face,anchor="mm",fill=colour)

def landscape(name, colors, layout):
    rng=random.Random(147+list(BIOMES).index(name)*71+(layout=="tall"))
    w,h=(1250,560) if layout=="wide" else (640,830)
    night,mist,light=colors
    sky=Image.new("RGB",(w,h)); sd=ImageDraw.Draw(sky)
    for y in range(h): sd.line((0,y,w,y),fill=mix(night,mist,.49*(y/h)**1.5))
    front=Image.new("RGBA",(w,h)); fd=ImageDraw.Draw(front)
    for i in range(w//2):sd.text((rng.randrange(w),rng.randrange(int(h*.76))),rng.choice(".,'+"),font=font(rng.choice([6,8,11])),fill=mix(night,light,rng.uniform(.16,.53)))
    # Far and near strata have separate silhouettes and independent movement.
    for layer,d in enumerate((sd,fd)):
        base=.55 if layer==0 else .83
        peaks=[rng.uniform(-1,1) for _ in range(30)]
        next_tree=rng.randrange(-4,30)
        for x in range(-4,w+6,5):
            u=x/w
            sharp=abs((u*4.2+.22*layer)%1-.5)*2
            wave=math.sin(u*11+layer)+.38*math.sin(u*21+.9)
            crest=base+(.12*sharp if name in ("mountains","iceland") else .043*wave)
            if name in ("nether","end"):crest+=.09*peaks[min(29,max(0,int(u*18)))]
            if name=="end" and math.sin(u*26+layer)>.58:continue
            y0=int(h*crest); depth=int(h*(.08+.05*math.sin(u*7)**2)) if name=="end" else h-y0
            chars={"desert":"~,._","mountains":"/7^'","iceland":"*x/,'","underground":"|/j:","nether":"#/%!","end":"<>:,","forest":"Yv|;"}[name]
            for dy in range(0,depth,7):
                if rng.random() > (.75 if dy<10 else .23):continue
                ink=mix(night,light if dy<9 else mist,rng.uniform(.30,.73)*(1 if layer else .7))
                d.text((x+rng.randrange(-2,3),y0+dy),rng.choice(chars),fill=ink,font=font(rng.choice([8,10,13])),anchor="mm")
            if name=="forest" and x>=next_tree:
                next_tree = x + rng.choice((9,13,21,34,48,70))
                ht=rng.randrange(27,102); crown=rng.uniform(.13,.25)*ht
                bark=mix(night,mist,.56 if layer else .38)
                shade=mix(night,mist,.21 if layer else .14)
                d.line((x,y0+3,x+1,y0-ht),fill=bark,width=2)
                if rng.random()<.54:
                    # Three unequal whorls on a pine. Keep its silhouette solid
                    # enough that the farther ridge shows only through the gaps.
                    for k in (0,1,2):
                        v=(k+1)/3
                        ytop=y0-ht+ht*k*.16
                        ybase=ytop+ht*(.28+v*.23)
                        wide=crown*(.35+.65*v)
                        d.polygon([(x,ytop),(x-wide,ybase),(x+2,ybase-4),(x+wide,ybase+2)],fill=shade)
                        for side in (-1,1):
                            for j in range(1,5):
                                u=j/5
                                d.text((x+side*wide*u,ytop+(ybase-ytop)*u),"/" if side<0 else "\\",font=font(9),fill=bark)
                else:
                    for side in (-1,1,0):
                        tx=x+side*crown*.83; ty=y0-ht*(.72 if side else .94)
                        d.line((x,y0-ht*.34,tx,ty),fill=bark,width=2)
                        for _ in range(18):
                            theta=rng.random()*6.283;rad=rng.random()**.5
                            xx=tx+math.cos(theta)*crown*rad;yy=ty+math.sin(theta)*crown*.77*rad
                            d.text((xx,yy),rng.choice("vY;w'"),font=font(rng.randrange(8,13)),fill=mix(shade,mist,rng.uniform(.22,.72)))
            if name=="underground":
                tip=int(h*(.09+.17*(abs(math.sin(u*27+layer))**11)))
                for j in range(0,tip,8): d.text((x,j),rng.choice("|vj:"),font=font(10),fill=mix(night,mist,.6))
            if name=="nether" and (x+4)%95==0:
                for i in range(9):d.text((x+2*math.sin(i),y0-i*4),rng.choice("!'."),font=font(10),fill=mix(night,light,rng.uniform(.35,.8)))
    if name in ("iceland","end","desert"):
        for i in range(w*2):
            x=rng.randrange(w); y=int(h*(.24+.055*math.sin(x/w*9)+.028*math.sin(x/w*17))+rng.gauss(0,7))
            sd.text((x,y),rng.choice("~.'"),font=font(8),fill=mix(night,light,rng.uniform(.10,.30)))
    landmark(sky,name,colors)
    dest=CEMETERY/"scenery"
    sky.save(dest/f"{name}-{layout}-sky.png");front.save(dest/f"{name}-{layout}-ruins.png")

def portraits():
    # Place features on curves. Adjacent marks share a baseline only where
    # the drawing calls for a straight feature, such as a helmet brim.
    portraits = {"penguin":"enemy/penguin.png","classic":"hero.jpg","ember":"player/skinmc-avatar (3).png",
                 "sunny":"player/skinmc-avatar (4).png","miner":"player/steve.jpg","villager":"villager.png"}
    for name,rel in portraits.items():
        im=Image.new("RGBA",(112,112))
        d=ImageDraw.Draw(im)
        def mark(x,y,ch,sz,c):
            d.text((x,y),ch,font=font(sz),fill=c,anchor="mm")
        def curve(coords,chars,size,color):
            for i,(x,y) in enumerate(coords):mark(x,y,chars[i%len(chars)],size,color)
        blue=(102,145,167); ivory=(232,227,201); shadow=(18,30,39); gold=(245,173,74)
        if name=="penguin":
            d.ellipse((9,4,103,103),fill=(21,32,45))
            d.ellipse((19,22,93,96),fill=(208,211,198))
            d.polygon([(49,57),(55,53),(70,59),(58,67),(50,64)],fill=(217,140,58))
            curve([(13,49),(18,33),(28,21),(40,15),(54,12),(69,14),(83,21),(94,34),(99,49)],"(/^^~^^\\)",17,blue)
            curve([(24,49),(26,60),(30,70),(37,80),(48,87),(62,88),(74,81),(84,72),(90,57)],"(:,'~_,')",14,(106,140,146))
            for x in (38,74):
                mark(x,48,"o",24,shadow);mark(x+2,46,".",12,(252,244,204))
            for x,y,ch in [(28,39,"'"),(49,33,"~"),(62,30,"'"),(80,39,"."),(34,62,";"),(39,70,"v"),(46,75,","),(66,73,";"),(78,66,"v")]:
                mark(x,y,ch,13,(153,165,157))
            mark(60,60,">",20,(117,76,41))
            curve([(21,76),(29,87),(42,96),(55,100),(70,97),(82,89),(92,77)],"v\\_~_/v",15,blue)
        else:
            hair,skin={"classic":(blue,(179,172,146)),"miner":((120,88,69),(194,151,115)),
                "ember":((178,83,56),(210,150,110)),"sunny":((214,173,88),(208,168,127)),
                "villager":((128,128,112),(185,157,120))}[name]
            d.polygon([(12,49),(19,29),(37,15),(64,12),(87,24),(99,48),(94,77),(74,96),(42,98),(21,81)],fill=shadow)
            d.polygon([(23,43),(48,31),(80,34),(92,47),(84,76),(66,88),(47,88),(30,72)],fill=mix(shadow,skin,.59))
            curve([(16,48),(22,32),(33,23),(48,18),(63,17),(80,24),(91,33),(97,46)],"/(v^~v)\\",20,hair)
            brow="===" if name=="miner" else "v~^"
            curve([(25,40),(36,37),(49,34),(63,34),(78,37),(87,42)],brow,18,hair)
            for x in (39,73):mark(x,53,"o",21,ivory)
            mark(56,65,"J" if name=="villager" else ">",20,gold)
            curve([(30,68),(36,77),(46,84),(61,85),(73,80),(84,70)],"\\'_,./",15,skin)
            mark(59,76,"~",17,shadow)
            if name=="miner":mark(57,26,"*",21,ivory)
            if name=="ember":curve([(18,62),(20,79),(25,87)],"vwj",18,hair)
        im.save(OUT/f"hero-{name}.png")
        path=CEMETERY/"textures/entities"/rel
        path.parent.mkdir(parents=True,exist_ok=True)
        if path.suffix==".jpg":
            canvas=Image.new("RGB",im.size,PAPER);canvas.paste(im,mask=im.getchannel("A"));canvas.save(path,quality=95)
        else:im.save(path)
    for angry in (False,True):
        im=Image.new("RGBA",(104,104));d=ImageDraw.Draw(im)
        d.rounded_rectangle((8,7,96,96),radius=15,fill=(122,143,147))
        for x,y,ch in [(14,25,"/"),(29,14,"~"),(49,12,"_"),(73,14,"~"),(89,22,"\\"),(15,68,";"),(85,71,":"),(29,82,"j"),(71,83,"j")]:
            d.text((x,y),ch,font=font(19),anchor="mm",fill=(197,205,193))
        for x in (32,72):
            d.text((x,49),"<" if angry else "-",font=font(27),anchor="mm",fill=(72,35,43) if angry else (26,36,48))
        d.text((52,70),"O" if angry else "~",font=font(24),anchor="mm",fill=(42,41,53))
        name="ghast_shooting" if angry else "ghast"
        path=CEMETERY/f"textures/entities/enemy/ghast/{name}.png"
        path.parent.mkdir(parents=True,exist_ok=True);im.save(path)


def extra_entities():
    dest = CEMETERY / "textures/entities"
    # Alternate face filenames are used by older content and the asset browser.
    for target, original in {
        "VillagerFace.webp":"entities/villager.png",
        "enemy/EndermanFace.webp":"entities/enemy/EndermanFace.png",
        "enemy/witch.webp":"entities/enemy/witch.png",
        "enemy/blaze.webp":"biome_content/blaze.png",
    }.items():
        Image.open(CEMETERY/"textures"/original).save(dest/target, lossless=True)

    cow = [r"Y     Y",r" \vvv/ ",r"( )^( )",r" |o o| ",r" /---\ ",r" (o o) ",r"  \_/  "]
    heads = {
        "CowFace.webp": (cow, (166,145,124), (238,205,158)),
        "MooshroomFace.png": ([r" ^ ^  ^",r"(_)(_)Y",*cow[2:]], (186,107,88), (236,207,172)),
        "enemy/chicken.webp": ([r"   v^  ",r"  ^W\  ",r" /' '\ ",r" (o o) ",r"  \V/  ",r"   j   "], (191,199,177), (230,173,85)),
        "enemy/sentinel_face.png": ([r"  /^\/^  ",r" /[===]\ ",r"<(( O ))>",r" \[===]/ ",r"  v | v  "], (119,165,157), (241,188,119)),
        "enemy/ghast/happy_ghast.png": ([r" /~~~~\ ",r"/:    :\\",r"| ^  ^ |",r"| \__/ |",r" \_  _/ ",r"  jvvj  "], (176,187,190), (236,222,193)),
    }
    for path, (rows, ink, light) in heads.items():
        im = Image.new("RGBA",(112,112))
        draw = ImageDraw.Draw(im)
        for y, row in enumerate(rows):
            for x, ch in enumerate(row):
                if ch != " ":
                    draw.text((10+12*x+(y%3-1),14+14*y),ch,font=font(20),
                              anchor="mm",fill=light if ch in "oOV^" else ink)
        im.save(dest/path,lossless=True)

    # Keep atlas UVs and the transparent wing cutout intact on animated models.
    free = ASSETS / "packs/free/textures/entities/enemy"
    for name in ("bat_atlas","enderman_atlas","bat_wing"):
        source = Image.open(free/(name+".png")).convert("RGBA")
        scale = 8
        target = Image.new("RGBA",(source.width*scale,source.height*scale))
        draw = ImageDraw.Draw(target)
        for y in range(source.height):
            for x in range(source.width):
                r,g,b,a = source.getpixel((x,y))
                if not a:
                    continue
                violet = r > g*1.6 and b > g*1.6 and max(b,r)>80
                tone = min(1., (r+g+b)/240.)
                paper = (26,19,39) if violet else mix((12,19,24),(41,47,49),tone)
                ink = (205,145,220) if violet else mix((83,94,100),(180,163,140),tone)
                left,top = x*scale,y*scale
                draw.rectangle((left,top,left+scale-1,top+scale-1),fill=(*paper,a))
                ch = ("oO"[x%2] if violet else "/;v\\"[(x+3*y)%4])
                draw.text((left+4,top+4),ch,font=font(8),anchor="mm",fill=(*ink,a))
        target.save(dest/"enemy"/(name+".png"))

if __name__=="__main__":
    silhouettes();objects();portraits();extra_entities();space()
    for biome,colors in BIOMES.items():
        for layout in ("wide","tall"):landscape(biome,colors,layout)
