// Four travelling friends, drawn directly on a 32 x 32 grid.
// Run with Node 24. The in-game sprites never depend on the source contact sheet.
import {join} from "node:path"
import {surface,png,out,review} from "./pixel-paper.mjs"
import assert from "node:assert/strict"
import {crc32} from "node:zlib"
const night="10172e",plum="3d2345",peach="ffb38b",light="fff4c9",shine="ffffff"
const honey="ffbd45",rust="b65132",gold="ffe792",teal="0d4556"
function polygon(view,points,ink){
  const ys=points.map(p=>p[1])
  for(let y=Math.min(...ys);y<=Math.max(...ys);y++){
    const xs=[]
    for(let i=0;i<points.length;i++){
      const [x0,y0]=points[i], [x1,y1]=points[(i+1)%points.length]
      if((y0<=y&&y<y1)||(y1<=y&&y<y0))xs.push(x0+(y-y0)*(x1-x0)/(y1-y0))
    }
    xs.sort((a,b)=>a-b)
    for(let i=0;i+1<xs.length;i+=2)view.line(Math.round(xs[i]),y,Math.round(xs[i+1]),y,ink)
  }
  for(let i=0;i<points.length;i++){
    const a=points[i],b=points[(i+1)%points.length]
    if(a[0]!==b[0]||a[1]!==b[1])view.line(...a,...b,ink)
    else view.put(...a,ink)
  }
}
function eye(v,x,y,glint="75c9c4"){
  v.box(x,y,3,4,night);v.box(x-1,y+1,4,2,night)
  v.put(x,y,shine);v.put(x+1,y+2,glint)
}
function wing(v,side,marks,ink){polygon(v,marks.map(([x,y])=>[side?31-x:x,y]),ink)}
function gem(v,x,y,edge,base,flare){
  polygon(v,[[x-3,y],[x,y-3],[x+3,y],[x,y+3]],night)
  polygon(v,[[x-2,y],[x,y-2],[x+2,y],[x,y+2]],edge)
  v.line(x-1,y,x,y-1,flare);v.line(x,y,x+1,y,base);v.put(x,y-1,shine)
}
function pip(frame){
  const v=surface(32,32),{ellipse:e,put:d,box:b,line:l}=v
  const fire="e24236",red="952741",orange="ff7336",berry="632441"
  const up=[4,9,20,12][frame],tail=[0,-1,-2,0][frame]
  // Split tail feathers and little feet, behind a cream breast.
  polygon(v,[[3,20+tail],[17,19],[15,26],[4,28+tail],[7,24+tail]],night)
  polygon(v,[[5,21+tail],[13,21],[14,24],[7,26+tail],[9,24+tail]],red)
  l(6,22+tail,12,23,fire);d(6,22+tail,peach)
  for(const x of [15,20]){b(x,24,3,5,night);b(x+1,26,2,2,honey);b(x,28,5,1,night)}
  e(17,19,10,8,night);e(17,19,9,7,berry);e(18,18,8,7,fire)
  e(19,20,6,6,rust);e(20,20,5,5,gold);e(20,20,4,4,light)
  b(14,17,12,3,night);b(15,17,10,2,"17a79b");b(15,17,7,1,"8aefc5")
  // The wing bends at its elbow as the primaries change direction.
  polygon(v,[[14,17],[9,up+3],[1,up],[2,up+5],[4,up+5],[4,up+8],[7,up+8],[8,22],[13,22],[16,19]],night)
  polygon(v,[[14,18],[8,up+4],[3,up+2],[4,up+4],[6,up+5],[5,up+7],[8,up+7],[9,21],[13,21]],red)
  l(4,up+3,11,18,orange);l(6,up+6,10,19,fire);l(10,20,13,19,peach);d(5,up+4,gold)
  // Tuft, mask, short bill and brass clasp.
  polygon(v,[[14,9],[12,4],[17,5],[19,2],[23,7],[20,12]],night)
  polygon(v,[[15,8],[14,5],[18,6],[19,4],[22,9]],orange)
  e(19,12,8,7,night);e(19,12,7,6,red);e(19,11,6,5,fire)
  b(15,8,7,2,orange);b(16,7,4,1,peach)
  e(22,14,4,4,plum);e(22,15,3,2,light)
  e(16,14,4,3,plum);e(16,15,3,2,peach);b(13,15,3,1,orange)
  eye(v,16,11,"e95955");eye(v,23,11,peach)
  polygon(v,[[19,14],[22,14],[22,16],[20,17],[19,16]],night)
  b(19,14,4,2,honey);b(19,14,2,1,gold);b(20,16,2,1,rust)
  b(15,9,3,1,gold);b(22,9,2,1,orange)
  d(20,19,night);d(20,20,honey);d(20,21,night)
  return v
}
function clover(frame){
  const v=surface(32,32),{ellipse:e,put:d,box:b,line:l}=v
  const green="1f9a66",tint="92eb72",dark="14484b",leaf="5ece67",cream="fff3a7"
  const y=[1,4,10,6][frame]
  for(let side of [0,1]){
    const x=side?13:7
    l(x-1,y+5,side?17:11,18,night);l(x+1,y+5,side?19:13,18,night)
    l(x,y+5,side?18:12,18,"5cc7bc")
    e(x,y+5,5,5,night);e(x,y+5,4,4,"5cc7bc");e(x,y+4,3,3,"c8ffec")
    e(x,y+4,2,2,"83dfd9");b(x-2,y+2,3,2,shine)
    l(x,y+5,side?17:11,15,teal);d(x+1,y+3,light)
  }
  for(const x of [12,18]){b(x,25,3,4,night);b(x+1,26,1,2,honey)}
  e(13,20,10,8,night);e(13,20,9,7,dark);e(11,20,7,6,honey)
  b(7,15,3,11,plum);b(8,16,2,5,night)
  b(13,18,3,8,plum);l(6,23,11,26,rust)
  b(5,18,2,3,gold);d(6,18,light)
  e(19,16,10,9,night);e(19,16,9,8,dark);e(19,15,8,7,green)
  e(19,17,7,6,leaf);e(19,17,6,5,cream)
  e(16,15,3,4,cream);e(23,15,3,4,cream)
  eye(v,15,14,green);eye(v,22,14,green)
  b(13,18,3,1,peach);b(24,18,3,1,peach)
  d(18,18,plum);b(19,19,2,1,plum);d(21,18,plum)
  // A soft four-leaf cap with dewdrops.
  l(19,11,22,5,night);l(20,11,23,5,dark)
  for(const [x,cy] of [[22,4],[26,7],[22,10],[18,7]]){
    e(x,cy,3,3,night);e(x,cy,2,2,green);b(x-1,cy-1,3,2,tint);d(x-1,cy-1,light)
  }
  b(21,6,3,3,dark);d(22,7,gold)
  b(12,21,4,2,green);b(14,23,6,2,tint);b(19,24,4,1,green)
  gem(v,20,24,dark,green,tint)
  return v
}
function glint(frame){
  const v=surface(32,32),{ellipse:e,put:d,box:b,line:l}=v
  const ice="70fff3",rim="2594c2",blue="274b88",aqua="1dd5db",lavender="a58aeb"
  const y=[2,5,11,7][frame],width=[0,1,3,1][frame]
  for(const side of [0,1]){
    const m=x=>side?31-x:x
    // Lower swallowtails, crescent stripes and luminous eye-spots.
    wing(v,side,[[15,17],[9,14],[4,20],[5,25],[8,24],[6,30],[11,28],[14,23]],night)
    wing(v,side,[[14,17],[9,16],[5,21],[6,23],[10,22],[8,28],[12,24]],blue)
    l(m(8),21,m(10),24,rim);l(m(10),25,m(8),28,ice)
    b(m(7),21,1,2,lavender);d(m(8),21,light)
    wing(v,side,[[14,12],[8,y+2],[1+width,y],[1+width,y+8],[4+width,18],[13,21]],night)
    wing(v,side,[[13,13],[7,y+3],[2+width,y+2],[2+width,y+7],[5+width,17],[12,19]],blue)
    wing(v,side,[[13,14],[8,y+4],[3+width,y+3],[4+width,y+8],[6+width,16],[12,18]],rim)
    l(m(3+width),y+3,m(10),y+6,ice);l(m(4+width),y+7,m(11),16,aqua)
    e(m(6+width),y+7,2,2,blue);d(m(6+width),y+6,light);d(m(6+width),y+7,ice)
    d(m(6+width),16,ice);d(m(8+width),17,lavender)
    l(m(14),12,m(11),5,night);l(m(14),10,m(12),6,aqua)
    e(m(11),5,2,2,night);b(m(11),4,1,2,gold);d(m(11),4,shine)
  }
  e(16,19,5,7,night);e(16,19,4,6,blue);b(13,22,7,1,aqua)
  e(16,14,7,6,night);e(16,14,6,5,rim);e(16,15,5,4,teal)
  b(13,10,6,1,ice);d(15,11,shine);d(16,12,gold)
  eye(v,12,13,aqua);eye(v,18,13,aqua);b(15,16,2,1,light)
  b(11,18,9,2,ice);b(13,19,7,2,light);d(10,18,light);d(20,19,shine)
  gem(v,16,22,rim,ice,light)
  return v
}
function dusk(frame){
  const v=surface(32,32),{ellipse:e,put:d,box:b,line:l}=v
  const dark="392659",shade="604393",purple="9271cf",lilac="d396f0",coral="ff817b"
  const y=[4,8,15,9][frame]
  for(const side of [0,1]){
    const m=x=>side?31-x:x
    wing(v,side,[[14,18],[9,y+3],[3,y],[0,y+3],[1,y+12],[4,y+9],[6,y+13],[9,y+10],[11,23]],night)
    wing(v,side,[[13,18],[8,y+4],[3,y+1],[1,y+4],[2,y+9],[4,y+7],[6,y+11],[9,y+8],[10,20]],dark)
    l(m(2),y+4,m(3),y+2,purple);l(m(3),y+2,m(8),y+5,lilac)
    l(m(4),y+4,m(6),y+9,shade);d(m(3),y+3,peach)
    l(m(8),y+6,m(10),17,purple)
    // Tall ears with warm linings.
    wing(v,side,[[8,15],[7,4],[10,5],[15,11],[14,17]],night)
    wing(v,side,[[9,14],[8,6],[10,7],[14,12],[13,15]],purple)
    wing(v,side,[[10,13],[9,8],[12,10],[13,14]],coral)
    d(m(9),7,peach)
  }
  e(16,21,6,6,night);e(16,21,5,5,shade);b(12,23,8,2,dark)
  e(16,15,9,7,night);e(16,15,8,6,shade);e(16,14,7,5,purple)
  b(10,13,12,5,dark);e(16,17,4,3,lilac)
  b(12,10,6,1,lilac);b(12,11,3,1,peach)
  eye(v,11,13,coral);eye(v,19,13,coral)
  l(15,16,17,16,plum);d(16,17,night);d(18,18,light);d(14,18,light)
  b(12,20,8,3,plum);b(12,20,8,1,coral);l(11,19,9,22,rust)
  gem(v,16,24,rust,honey,gold);d(16,26,honey)
  return v
}
const sheet=surface(4*156,4*156)
sheet.box(0,0,sheet.w,sheet.h,"152735")
for(const [id,draw] of [pip,clover,glint,dusk].entries()){
  const poses=new Set()
  for(let frame=0;frame<4;frame++){
    const sprite=draw(frame)
    assert(sprite.colors.filter(c=>c!==0).length>260)
    poses.add(crc32(Buffer.from(sprite.colors.buffer)))
    sheet.paste(sprite,14+frame*156,14+id*156,4)
    png(join(out,'friend-'+id+'-'+frame+'.png'),sprite)
  }
  assert.equal(poses.size,4)
}
png(join(review,'friends.png'),sheet)
