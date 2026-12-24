"""Draw the Low Water Ferry plates from original character drawings.
Run with Pillow and --font pointing at a monospace TTF. No game textures are inputs.
"""
import argparse
import math
import random
import struct
import subprocess
import tempfile
import wave
from pathlib import Path
from PIL import Image, ImageDraw, ImageFont

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--font", required=True)
parser.add_argument("--output", type=Path, default=Path(__file__).resolve().parents[1] / "assets" / "low_water_ferry")
args = parser.parse_args()
args.output.mkdir(parents=True, exist_ok=True)
CW, CH = 7, 11
W, H = 112*CW, 112*CH
font = ImageFont.truetype(args.font, 12)
rng = random.Random(5829)
NIGHT, INK, SLATE, REED = (13,20,29), (16,26,34), (93,111,118), (126,137,129)
SILVER, PEARL, GOLD = (169,178,169), (214,212,190), (235,169,86)
glyphs = {}


def mix(a, b, t):
    return tuple(round(x+(y-x)*t) for x,y in zip(a,b))


def mark(im, x, y, char, color):
    if char == " " or not char:
        return
    key = (char, tuple(color))
    if key not in glyphs:
        tile = Image.new("RGBA", (CW, CH))
        paint = ImageDraw.Draw(tile)
        if char == "_":
            paint.line((0,CH-2,CW-1,CH-2), fill=color)
        else:
            paint.text((CW/2, CH/2-1),char,font=font,fill=color,anchor="mm",stroke_width=0)
        glyphs[key] = tile
    im.alpha_composite(glyphs[key], (round(x*CW),round(y*CH)))


def stamp(im, x,y, drawing, color, accents=None):
    rows = drawing.strip("\n").splitlines()
    for j,row in enumerate(rows):
        for i,c in enumerate(row):
            mark(im,x+i,y+j,c,(accents or {}).get(c,color))


def polygon(im, points, color):
    ImageDraw.Draw(im).polygon([(round(x*CW),round(y*CH)) for x,y in points],fill=color)


def level(points, x):
    for (a,b),(c,d) in zip(points,points[1:]):
        if a<=x<=c and c>a:
            return b+(d-b)*(x-a)/(c-a)
    return points[-1][1]


def line(im, points, color, marks=None):
    for (x,y),(xx,yy) in zip(points,points[1:]):
        dx,dy=xx-x,yy-y
        steps=max(1,round(max(abs(dx),abs(dy))))
        sign = ("_" if abs(dy)<abs(dx)*.24 else "|" if abs(dx)<abs(dy)*.38 else "/" if dx*dy<0 else "\\")
        for i in range(steps):
            mark(im,x+dx*i/steps,y+dy*i/steps,marks[i%len(marks)] if marks else sign,color)


def grad(im,y0,y1,top,bottom):
    d=ImageDraw.Draw(im)
    for y in range(round(y0*CH),round(y1*CH)):
        d.line((0,y,im.width,y), fill=mix(top,bottom,(y/CH-y0)/(y1-y0)))


def ridge(im,points,base,light,hatch,bottom,facets):
    polygon(im,points+[(113,bottom),(-1,bottom)],base)
    for x in range(112):
        y=level(points,x)
        delta=level(points,x+0.9)-y
        c="/" if delta<-.35 else "\\" if delta>.35 else rng.choice("_.-")
        mark(im,x,y,c,mix(base,light,rng.uniform(.56,1)))
    for path in facets:
        for i in range(len(path)-1):
            line(im,path[i:i+2],mix(base,light,.72))
    # Linked strokes follow the hand-drawn structure of each ridge.
    for x in range(0,112):
        top=level(points,x)
        slope=level(points,min(112,x+1))-top
        for y in range(math.ceil(top+1),bottom):
            dist=y-top
            vein=math.sin(x*.37+dist*.48)+.6*math.sin(x*.72-dist*.19)
            if vein>.45 and rng.random()<.54*math.exp(-dist/12):
                mark(im,x,y,rng.choice(hatch) if abs(slope)<.4 else ("/" if slope<0 else "\\"),
                     mix(base,light,rng.uniform(.24,.67)))


bank=Image.new("RGBA",(W,H),NIGHT+(255,))
grad(bank,0,45,(11,18,29),(60,73,81))
grad(bank,45,75,(60,73,81),(107,118,116))
grad(bank,75,112,(45,61,68),NIGHT)
for i in range(131):
    x,y=rng.randrange(112),rng.uniform(1,38)
    if x<46 and y<13: continue
    mark(bank,x,y,rng.choice([".",".","'",".","+"]),mix((48,64,76),(181,187,172),rng.random()**2))
# A waning moon cut from a field of punctuation; the terminator is a ragged arc.
for y in range(6,29):
    for x in range(60,94):
        dx,dy=(x-77)/14,(y-17)/8.8
        r=dx*dx+dy*dy
        shadow=((x-83)/13.6)**2+((y-14.7)/8.7)**2
        if r<1 and shadow>1:
            edge=min(1.,(1-r)*8+.23, (shadow-1)*3.2+.22)
            mottled=.74+.20*math.sin(x*.8+y*.6)+rng.uniform(-.13,.13)
            mark(bank,x,y,rng.choice("o%8@#") if edge>.62 else rng.choice("+:.'"),
                 mix((81,96,103),PEARL,min(1,edge*mottled)))
# Fine cloud banks leave the moon visible through narrow gaps.
for x,y,n in [(53,15,12),(64,19,17),(80,20,19),(58,24,16),(2,29,25),(15,30,19),(80,28,12)]:
    for k in range(n):
        if rng.random()>.19:
            mark(bank,x+k,y,rng.choice("~--_."),mix((55,70,80),(109,123,126),math.sin(math.pi*k/n)*.65))
far=[(-1,43),(5,40),(11,38),(15,39),(23,34),(28,31),(32,34),(37,32),(43,38),(47,36),(54,42),(61,39),(69,34),(73,36),(78,32),(84,29),(88,31),(94,25),(97,28),(102,27),(108,34),(113,31)]
ridge(bank,far,(47,62,73),(134,147,145),"/:.-",67,[
    [(28,31),(28,35),(24,38),(22,42)],[(37,32),(36,36),(41,43)],[(84,29),(82,36),(78,38)],[(94,25),(92,31),(87,36)]])

def rock_face(im, outline, tint, gleam, strokes):
    # Lay in each shadow plane, then score it with short, linked type strokes.
    polygon(im,outline,tint)
    # Broken strips of exposed rock end against the edge of each plane.
    bounds=Image.new("1",(112,112))
    ImageDraw.Draw(bounds).polygon(outline,fill=1)
    marks=("/","//","/|","::","/.",":/")
    for cy in range(max(0,int(min(y for x,y in outline))),min(111,int(max(y for x,y in outline)))):
        for cx in range(max(0,int(min(x for x,y in outline))),min(111,int(max(x for x,y in outline)))):
            if bounds.getpixel((cx,cy)) and (cx+cy*2)%7 not in (0,1):
                mark(im,cx,cy,rng.choice(marks)[0],mix(tint,gleam,rng.uniform(.31,.77)))
    for path in strokes:
        line(im,path,gleam)
        for x,y in path[1:-1]:
            stamp(im,x+1,y+0.6,".:",mix(tint,gleam,.55))
    line(im,outline[:3],mix(tint,gleam,.65))

rock_face(bank,[(28,31.4),(27,35),(24,37),(24,40),(18,45),(26,41),(32,34)],(54,70,81),(143,155,152),
          [[(28,32),(25,35),(25,37),(21,41)],[(29,33),(28,36),(25,39)],[(30,34),(28,37)]])
rock_face(bank,[(94,25.4),(92,29),(87,34),(86,38),(78,44),(87,41),(97,29)],(56,73,83),(153,163,155),
          [[(94,26),(93,29),(90,31),(89,34)],[(95,28),(91,33),(92,34),(87,38)],[(95,30),(93,34),(90,37)]])
mid=[(-1,37),(5,39),(12,42),(17,42),(24,47),(29,48),(36,53),(41,54),(48,57),(55,56),(62,53),(68,54),(76,50),(81,49),(87,44),(91,45),(97,40),(103,40),(109,35),(113,34)]
ridge(bank,mid,(40,54,63),(112,131,129),":''/.",70,[
    [(0,39),(7,44),(10,46),(12,49)],[(18,43),(20,47),(28,51)],[(97,40),(97,46),(91,51)]])
# The drowned aqueduct: draw the void under every arch before its masonry.
def aqueduct(im,x,y,spans):
    # Abutments disappear into the two spurs. The inner piers descend to
    # different heights as the ravine deepens below the arches.
    for outline in [[(23,46),(29,46.6),(35,47.8),(37,48),(36,55),(30,52)],
                    [(75,50),(77,47.8),(83,46),(88,44),(87,50),(77,55)]]:
        polygon(im,outline,(42,55,61))
        line(im,outline[:4],(111,126,122))
    for k in range(spans):
        xx=x+k*7
        depth=[8,10,12,13,11,8][k]
        polygon(im,[(xx,y+4),(xx+1.35,y+4),(xx+1.6,y+depth),
                    (xx+2.2,y+depth+.6),(xx-.35,y+depth+.6),(xx,y+depth-.2)],(36,48,54))
        for j in range(5,depth):
            mark(im,xx,y+j,":" if j%3 else "|",mix((81,97,96),(55,71,74),(j-5)/depth))
        polygon(im,[(xx,y),(xx+7,y),(xx+7,y+6.6),(xx+6,y+6.6),
            (xx+6,y+3.4),(xx+5.0,y+2.6),(xx+3.5,y+2.2),(xx+2,y+2.6),
            (xx+1.3,y+3.5),(xx+1.3,y+6.6),(xx,y+6.6)],(39,51,58))
        stamp(im,xx,y, r"""
_._._._
[__][__
 .'^^'.
 /    \
|      |
|      |
:      :
""",(109,123,122),{"[":(119,134,129),"_":(136,146,137),"|":(84,101,104)})
aqueduct(bank,35,48,6)
# Fractured left bluff, behind the abandoned winch house.
near=[(-1,49),(4,48),(11,51),(14,54),(21,54),(23,57),(27,58),(29,62),(34,64),(40,65),(44,67),(56,68),(66,67),(74,66),(79,64),(83,59),(86,58),(89,51),(94,51),(100,46),(104,45),(108,43),(113,41)]
ridge(bank,near,(29,42,49),(105,123,119),"|:.x/",71,[
    [(3,50),(6,55),(5,58),(10,62)],[(20,55),(18,58),(23,62),(24,65)],
    [(89,52),(89,57),(85,61),(84,65)],[(101,47),(98,52),(99,55),(95,59)]])
rock_face(bank,[(91,51),(90,54),(87,58),(86,62),(82,66),(87,65),(92,58),(95,52)],(36,51,58),(112,131,125),
          [[(92,52),(90,56),(88,58),(88,60)],[(92,55),(91,59),(88,63)],[(90,60),(88,62)]])
# Original bent spruce silhouettes, at three distances.
pine=r"""
          ^
         /|
        ,/|\
        //| .
       // |\/
       / /|\
     _/ / | \.
       /./|\ \
     _//  | \_'
    .'/ _/|\  \
   _//-'  | \_ \.
      _.-/|\_ \'
   _.' _/ |  '-._
       /. | \_
    _.'  _|_  '-.
         /|
          |
         :|
"""
for x,y,col in [(-7,38,(26,38,46)),(0,42,(36,51,55)),(83,42,(29,43,48)),(92,36,(23,36,43)),(99,37,(24,37,44)),(106,33,(30,41,46))]:
    stamp(bank,x,y,pine,col,{"^":(107,121,118),"/":mix(col,(95,112,112),.35)})
# A collapsed belfry and its shattered window tracery, carefully drawn as a plate.
tower=r"""
           ,
           |
        _./|\._
       /_/ | \_\
      /_/__|__\_\
       | .'|'. |
       |/  |  \|
       |   '   |
       |  / \  |
      _|_/___\_|_
      [__:_:___:]
       |:   ' .|
       |> .-. :|
       | /   \ |
       | |   | |
      .|_|   | |.
      |:       :|
      | . :  .  |
     _|  _. --._|_
    /_][__][__][__\
"""
polygon(bank,[(6,58),(7,49),(7,44),(10,41),(11,39),(15.5,43),(15.5,49),(16.7,57),(18,58)],(20,31,37))
for x,y,c in [(8,48,":"),(12,50,"'-"),(13,52,";"),(8,53,"_."),(13,55,"[]"),(7,56,":."),(11,57,".,")]:
    stamp(bank,x,y,c,(86,99,97))
stamp(bank,0,39,tower,(144,151,140),{"|":(90,105,106),".":(81,96,99),":":(73,91,93),"_":(153,158,142)})
stamp(bank,8,56,"[__.]\n  [_:",(130,137,123))
# The water surface keeps a long, quiet middle distance below the cliffs.
grad(bank,69,106,(55,72,78),(19,34,45))
for x in range(112):
    for y in (68,69,70):
        if rng.random()<.54:
            mark(bank,x,y,rng.choice("_-~."),mix((52,70,76),(111,131,129),rng.uniform(.1,.75)))
for y in range(71,106):
    for j in range(20):
        x=rng.randrange(-2,111)
        if rng.random()<.5:
            stamp(bank,x,y,rng.choice(["..","__","-","'","--","._"]),(57,74,81) if y<86 else (45,62,70))
# Pier and mooring posts. The layered pilings continue under the water line.
for xa,xb in [(0,49),(88,111)]:
    polygon(bank,[(xa,77),(xb,77),(xb,79),(xa,80)],(29,38,40))
    for x in range(xa,xb):
        mark(bank,x,77,rng.choice("==_="),(160,158,138))
        mark(bank,x,78,":" if x%4==0 else rng.choice("-_."),(98,107,101))
    for x in range(xa+3,xb,10):
        for y in range(79,86):
            mark(bank,x,y,"|",(97-y//4,108-y//4,102-y//4))
            mark(bank,x+1,y,rng.choice("|:."),(59,72,74))
        line(bank,[(x+1,83),(x+8,78)],(83,93,89))
# Humped near bank, turf, gravel, shale and the buried stones under the bell.
bank_top=[(-1,66),(5,65),(10,67),(15,67),(20,70),(24,70),(28,73),(31,73),(34,75),(37,77),(40,77),(41,79)]
polygon(bank,bank_top+[(36,84),(30,85),(25,87),(20,87),(16,89),(8,89),(0,92),(-1,92)],(24,33,38))
for x in range(40):
    boundary=level(bank_top,x)
    mark(bank,x,boundary,rng.choice(",;'_/"),(123,135,125))
    for y in range(math.ceil(boundary+1),int(90-x*.22)):
        if rng.random()<.32:
            mark(bank,x,y,rng.choice(".,:=/"),mix((42,53,56),(103,111,101),rng.random()))
for x,y in [(2,69),(5,72),(10,74),(7,78),(16,76),(20,79),(24,78),(3,83)]:
    stamp(bank,x,y,rng.choice([r"_./--",r".___",r"/_._",r"\--'"]),(103,114,106))
# Timber bell frame and the old tide marks under its cross beam.
stamp(bank,26,58,r"""
     _.._______________.
    /_/_/______/___/___/;
    ||\ \          |/
    || \ \         '
    ||  \/
    ||  /
    || /
    ||/
    ||       .
    ||      .:
    ||      ||
    ||      ||
    ||      ||
   _||_     ||
  /_||_\    ||
 ___||______||__
""",(140,145,128),{"|":(113,125,118),"_":(162,162,140),".":SLATE})
stamp(bank,8,66,r"""
    .---.
   /__ /|
   |__|/|
   |__|/
  _|___
""",(111,119,107))
line(bank,[(37,60),(37,63)],(144,144,122),"|")
# Far landing: short bollard and loop of slack rope.
stamp(bank,97,72,r"""
       __
     .'__'.
       ||
  _.--'|:
__'____||__
""",(150,151,132))
# Very near black reeds frame the image without crossing the figure.
front=Image.new("RGBA",(W,H))
frontline=[(-1,96),(5,95),(9,97),(15,97),(20,99),(24,100),(29,102),(37,103),(44,106),(55,107),(61,105),(70,104),(80,101),(86,99),(94,98),(100,95),(105,94),(113,93)]
polygon(front,frontline+[(113,113),(-1,113)],(12,21,28))
for x in range(112):
    top=level(frontline,x)
    mark(front,x,top,rng.choice(".__/,"),(59,74,77))
    for y in range(int(top+1),108):
        if rng.random()<.17: mark(front,x,y,rng.choice(".:;-"),(41,54,59))
reeds=r"""
     /
  . /  .'
  |/  /
  /| /   ,
 / |/  ./
   / .//
  /| '/
   |//
   '/
"""
for x,y in [(-3,87),(3,89),(10,91),(22,95),(82,93),(94,88),(101,86),(107,84)]:
    stamp(front,x,y,reeds,(77,91,87),{".":(127,136,119),",":(124,130,114)})

# The old shore pine grows out of frame. Its windward boughs come back across
# the pale mountain, while the middle of the water stays clear around the boat.
def timber(points, radius):
    left=[(x-radius*(j+1)/len(points),y) for j,(x,y) in enumerate(points)]
    right=[(x+radius*(j+1)/len(points),y) for j,(x,y) in enumerate(points)]
    polygon(front,left+right[::-1],(13,23,29))
    line(front,left,(106,119,111))
    line(front,right,(32,46,49))
    for j in range(1,len(points)):
        x,y=points[j]
        stamp(front,x,y-1,"|:",(65,79,75))

timber([(93,28),(94,32),(98,34),(98,38),(101,41),(102,47),(106,53),(109,63),(114,68)],2.8)
timber([(78,34),(82,34),(86,32),(91,33),(94,33),(98,35)],1.0)
timber([(89,40),(92,40),(94,38),(98,39),(101,41)],1.0)
timber([(100,23),(101,26),(98,30),(98,34)],0.8)
for x,y,width in [(79,33,10),(84,31,9),(89,32,8),(89,39,7),(91,37,8),(92,27,6),(98,23,4)]:
    for i in range(width):
        rise=math.sin(math.pi*i/width)*2
        stamp(front,x+i,y-rise,rng.choice(["/|","/'","/|","/;"]),(93,108,102))
        stamp(front,x+i-1,y-rise+1,rng.choice(["/|/","//","//,","/|"]),(46,62,61))
# Small quiet title and a hairline rule, outside the terrain.
d=ImageDraw.Draw(bank)
title_font=ImageFont.truetype(args.font,24)
d.text((42,40),"LOW WATER FERRY",font=title_font,fill=(178,187,177))
d.line((43,81,120,81),fill=(83,101,103))
bank.convert("RGB").save(args.output/"bank.png")
front.save(args.output/"foreground.png",optimize=True)

for f in range(6):
    water=Image.new("RGBA",(W,36*CH))
    waves=random.Random(277)
    # Broken moon-road: contours taper towards the far shore and widen toward us.
    for j in range(34):
        cen=75+2.6*math.sin(j*.37)
        spread=2.1+j*.31
        for n in range(6+j//3):
            u=waves.uniform(-1,1)
            x=cen+u*spread+math.sin(j+f*math.tau/6+n*.6)*.9
            y=j+waves.choice([0,0,.2])
            brightness=(1-abs(u))*(.60+.35*math.sin(j*.64+n*1.6+f*math.tau/6))
            color=mix((49,67,78),(198,204,182),brightness*.88)
            stamp(water,x,y,waves.choice(["~-","_","-~","--","._","__~"]),color)
    for n in range(77):
        x,y=waves.randrange(110),waves.randrange(1,32)
        stamp(water,x+math.sin(n+f*math.tau/6)*.6,y,waves.choice(["~","-.","__"]),
              mix((43,62,71),(96,110,110),.5+.4*math.sin(f*math.tau/6+n)))
    # Only open water gets reflections; both piers and the ground stay in front.
    mask=ImageDraw.Draw(water)
    mask.polygon([(x*CW,(y-69)*CH) for x,y in bank_top+[(36,84),(30,85),(20,87),(8,89),(0,92),(-3,92),(-3,50)]],fill=(0,0,0,0))
    for xa,xb in [(0,50),(88,112)]:
        mask.rectangle((xa*CW,7.8*CH,xb*CW,10.3*CH),fill=(0,0,0,0))
    water.save(args.output/f"water-{f}.png",optimize=True)

# The opening hatch, keel, ferryman, long pole, and the lantern are separate ink colors.
for f in range(3):
    boat=Image.new("RGBA",(28*CW,14*CH))
    # A little field of warm type around the wick and a darker hull behind it.
    polygon(boat,[(14,3),(16,1),(18,2),(19,5),(21,8),(14,9)],(19,28,33))
    polygon(boat,[(1,8),(5,9),(24,9),(27,7),(24,10.7),(6,11.1)],(18,28,34))
    stamp(boat,0,6,r"""
                          ,/
 ._                     _//
  \\___________________/ /
   \=--===-----====--==./
    '.___._._____.___.-'
       '-._______.-'
""",(163,161,137),{"_":(150,153,132),"-":(114,125,117),"=":(180,171,139)})
    stamp(boat,13,1,r"""
   .-.
  /._.\
   >:'
  /|/\
 / /  \_
 \_| ' /
   |  |
  _/  |_
""",(157,160,142),{".":PEARL,":":PEARL,"_":(101,114,108)})
    line(boat,[(24+f*.8,0),(19,5),(12-f*1.1,13)],(139,143,124))
    # The oil lamp glows against the hull. A short wavering trail sits under it.
    stamp(boat,4,4,r"""
  __
 /  \
 |<>|
 '--'
  |
""",GOLD,{"<":(255,217,143),">":(255,217,143),"|":(169,127,81)})
    for xx,yy,c in [(4,4,"."),(8,5,"'"),(3,6,"."),(9,6,"."),(5,9,"-")]:
        mark(boat,xx,yy,c,(156,119,79))
    for k in range(3):
        stamp(boat,4+(k+f)%2,11+k,["-~","-","."][k],mix((68,68,61),GOLD,.36-.08*k))
    boat.save(args.output/f"ferry-{f}.png",optimize=True)
for f in range(3):
    walker=Image.new("RGBA",(8*CW,9*CH))
    polygon(walker,[(2,1),(4,0),(6,2),(5,4),(7,6),(5,7),(2,7),(0,6),(2,4)],(18,26,33))
    stamp(walker,0,0,r"""
   __
  / .\
 /_.:'
  /|\
 /:| \,
 /_/_/
  | : 
""",(184,184,160),{":":(206,179,128),"_":(123,139,133),"|":(107,125,124)})
    stamp(walker,1,7,[r" /  |",r"/  /",r" |  \ "][f],(149,158,143))
    stamp(walker,1,8,["_'  L","' _/"," L  '-"][f],(167,169,148))
    walker.save(args.output/f"walker-{f}.png",optimize=True)
for f in range(3):
    bell=Image.new("RGBA",(8*CW,8*CH))
    stamp(bell,[1,0,2][f],0,r"""
  |
 .^.
 /:\
/_:_\
  o
  |
  '
""",(170,153,116),{"^":(206,182,135),":":(105,103,87),"_":(200,177,132)})
    bell.save(args.output/f"bell-{f}.png",optimize=True)

# A struck bronze bell: an inharmonic attack hangs over the quieter hum note.
rate=44100
with tempfile.TemporaryDirectory() as temp:
    wav=Path(temp)/"ferry-bell.wav"
    partials=[(196,0.27,2.1),(392,0.32,2.4),(472,0.18,1.45),(583,0.14,1.1),(795,0.15,.88),(1088,.09,.55),(1537,.05,.22)]
    pcm=bytearray()
    for i in range(rate*6):
        t=i/rate
        s=sum(amp*math.exp(-t/decay)*math.sin(math.tau*hz*t) for hz,amp,decay in partials)
        pcm.extend(struct.pack("<h",round(23000*s*(1-math.exp(-t*205))*min(1.,6.-t))))
    with wave.open(str(wav),"wb") as file:
        file.setparams((1,2,rate,0,"NONE","not compressed"))
        file.writeframes(pcm)
    subprocess.run(["ffmpeg","-v","error","-y","-i",str(wav),"-c:a","libvorbis","-q:a","4",str(args.output/"bell.ogg")],check=True)

