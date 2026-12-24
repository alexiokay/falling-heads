// Original cutout sprites for the two lantern courses. Run with Node 24.
import {join} from "node:path"
import {surface,png,out,review} from "./pixel-paper.mjs"
let seed=739461
const roll=n=>((seed=(Math.imul(seed,1664525)+1013904223)>>>0)>>>8)%n
const ink="0d162d", ivory="fff4bb", gold="ffbe4a", mint="90f7d8"
function star(view,x,y,c,d=1){
  view.box(x-d,y,2*d+1,1,c)
  view.box(x,y-d,1,2*d+1,c)
  view.put(x,y,"fffecf")
}
function lantern(storm,frame){
  const v=surface(48,48), {box,line,put,ellipse}=v
  const glow=storm?"50f8f2":"ffc148",bright=storm?"c2fff5":"fff2a1"
  const core=storm?"18a8d1":"f48430",edge=storm?"2b527d":"b8443e"
  const wing=storm?"c26fba":"3caca8",rim=storm?"ffbdda":"73efd0"
  const lift=[-9,-3,6,0][frame]
  const tassel=[0,1,2,-1][frame]
  // Transparent fringe uses a short stepped falloff to stay pixel crisp.
  for(const [rad,alpha] of [[22,"0a"],[18,"14"],[14,"24"]]){
    ellipse(24,25,rad,rad,glow+alpha)
  }
  for(const side of [-1,1]){
    let x=24
    for(let i=0;i<2;i++){
      const len=i?10:14, root=20+i*4
      for(let j=0;j<len;j++){
        const dy=Math.round((j/(len-1))*(lift+(i?6:-1)))
        const thick=Math.ceil(2+Math.sin(j/len*Math.PI)*4)
        const y=root+dy+(i?1:-thick)
        x=24+side*(7+j)
        box(x,y,1,thick+2,ink)
        if(j<len-1)box(x,y+1,1,thick,wing)
        if(j<len-2)box(x,y+1,1,Math.ceil(thick*0.49),rim)
        if(j>=3&&j<len-3)put(x,y+1,ivory)
      }
    }
    line(24+side*7,18,x+side*2,16+lift,ink)
    put(24+side*19,22+lift,bright)
  }
  // Arched bronze bail, vent and copper cap.
  box(20,6,9,10,ink); box(22,5,5,1,ink)
  box(21,7,7,8,gold);box(22,8,5,6,ink);box(22,6,5,1,ivory)
  box(19,11,11,4,ink);box(20,12,9,1,edge);box(21,12,4,1,gold)
  for(let i=0;i<5;i++){
    box(19-i,14+i,11+2*i,1,ink)
    if(i>0)box(20-i,14+i,9+2*i,1,i===1?gold:i===2?core:edge)
  }
  box(14,18,21,3,ink); box(15,18,19,1,gold);box(16,18,7,1,ivory)
  box(15,20,19,14,ink);box(16,20,17,13,edge);box(17,21,15,12,core)
  for(let i=-1;i<2;i++){
    box(18+i*5+5,21,4,11,glow)
  }
  ellipse(24,27,6,6,bright);ellipse(24,27,4,5,ivory)
  if(storm){
    for(let i=0;i<2;i++){
      line(19,22+i*4,24,26+i*4,ink)
      line(29,22+i*4,24,26+i*4,ink)
      line(19,23+i*4,24,27+i*4,ink)
      line(29,23+i*4,24,27+i*4,ink)
    }
  }else{
    for(let i=-3;i<=3;i++)box(24-i,23+Math.abs(i),1,7-2*Math.abs(i),core)
    star(v,24,26,"fffcdb",1)
  }
  box(14,33,21,3,ink);box(15,34,19,1,gold);box(16,34,8,1,ivory)
  box(17,36,15,2,ink);box(19,36,11,1,edge)
  box(22,38,5,3,ink);box(23,38,3,2,gold)
  line(24,40,24+tassel,44,ink)
  box(22+tassel,42,5,4,ink);box(23+tassel,42,3,3,wing);put(23+tassel,42,ivory)
  star(v,9,30+lift/2,bright,1)
  star(v,39,29-lift/2,bright,2)
  put(5,25+frame,bright)
  return v
}
const banner=surface(288,72)
{
  const {put,line,box,ellipse}=banner
  for(const [y,c] of [[0,"151537"],[10,"1d2352"],[20,"28336a"],[26,"424480"],[32,"79558c"],[38,"d76d86"],[43,"ff985d"],[52,"4e5982"],[57,"2b3b69"],[62,"1e2d55"],[67,"151b3b"]])box(0,y,288,72-y,c)
  for(let i=0;i<185;i++)put(roll(288),roll(35),["6865a0","6c74a7","ffd79b","a4cce1"][roll(4)])
  for(const [x,y] of [[18,9],[135,23],[175,6],[207,15],[276,12]])star(banner,x,y,ivory,1)
  for(const [x,y] of [[35,24],[226,28],[60,33],[210,38]]){
    for(let k=0;k<15;k++)box(x-12+roll(48),y+roll(5),6+roll(21),1,k%3?"a66892":"704d83")
  }
  for(let j=0;j<90;j++)box(85+roll(55),52+roll(19),2+roll(18),1,["846191","aa7593","ef9592","5e608c"][roll(4)])
  ellipse(116,23,16,16,"504178");ellipse(116,23,13,13,"a7658c")
  ellipse(116,23,11,11,"ffc480");ellipse(116,22,10,10,"ffedb1")
  ellipse(113,28,2,2,"ffdc99");box(117,16,4,1,"ffdc99");box(119,17,3,2,"ffdc99")
  box(90,26,24,1,"f6b998");box(99,28,13,1,"e5948b");box(120,31,20,1,"ea9a86")
  // The valley narrows toward the water, leaving a reflection through the gap.
  for(let j=0;j<2;j++){
    const c=j?"25355b":"4a497c"
    for(let x=0;x<288;x++){
      const y=Math.round(36+7*j+4*Math.sin(x/12)+3*Math.sin(x/7+j*2)+7*Math.cos(x/22)+roll(3))
      for(let k=y;k<=52;k++)put(x,k,c)
    }
  }
  function pine(x,y,len,c){
    box(x,y-len,1,len,c)
    for(let i=1;i<len-3;i++){
      const r=Math.floor(i*.245+i%4*.38)
      box(x-r,y-len+i,1+2*r,1,c)
    }
  }
  for(const side of [-1,1]){
    const x0=side<0?0:287
    for(let k=0;k<(side<0?88:132);k++){
      const x=x0-side*k
      const y=42+Math.floor(k*.13)+roll(2)
      if(!roll(4))pine(x,y+1,10+roll(12),"16264a")
      box(x,y,1,(side<0?63:68)-y,"16264a")
    }
  }
  function hut(x,y,width,height){
    box(x,y-height,width,height,ink)
    box(x+1,y-height+2,width-2,height-3,"623653")
    box(x+2,y-height+2,Math.floor(width/3),height-2,"372447")
    for(let k=2;k<width-2;k+=5){
      box(x+k,y-height+3,3,4,ink)
      box(x+k,y-height+3,2,3,roll(3)?gold:"dd703f")
      put(x+k,y-height+3,ivory)
    }
    for(let j=-2;j<width+2;j++){
      const d=Math.floor(Math.min(j+2,width+2-j)*.69)
      box(x+j,y-height-d,1,d+2,ink)
      put(x+j,y-height-d,"ed7850")
      put(x+j,y-height-d+1,"a74c58")
    }
  }
  for(let i=0;i<4;i++){hut(12+i*17,54+roll(3),15,9+roll(3));hut(165+i*19,57+roll(3),17,9+roll(5))}
  hut(208,57,15,29);hut(207,34,17,10)
  line(215,20,215,7,ink);box(216,8,10,4,"e95161");box(217,9,5,1,gold);box(223,10,4,1,"625184")
  for(let i=0;i<2;i++){
    const start=i?137:0
    const base=i?5:-5
    for(let j=0;j<151;j++){
      const x=j+start
      const y=Math.floor(base+Math.sin(j/150*Math.PI)*(i?16:21))
      put(x,y,ink)
      if(j%22===3&&x>2&&x<283&&y>1&&!(x>98&&x<128)){
        const len=2+roll(7)
        line(x,y,x,y+len,ink)
        ellipse(x,y+len+3,4,4,"a45864")
        box(x-2,y+len,5,7,ink);box(x-1,y+len+1,3,5,roll(3)?gold:mint)
        box(x,y+len+2,1,3,ivory);put(x,y+len+7,"e9695f")
      }
    }
  }
  for(let i=0;i<35;i++){
    const x=roll(2)?roll(64):240+roll(48)
    pine(x,69,18+roll(32),ink)
  }
  for(let x=0;x<288;x++){
    let y=Math.round(64+7*Math.cos((x-119)/49))+roll(2)
    box(x,y,1,72-y,ink)
    if(roll(3)===0)box(x,y-2,1,2,"26496a")
    if(!roll(8))put(x,y-3,roll(2)?gold:mint)
  }
  for(let i=0;i<61;i++)put(roll(288),38+roll(32),roll(2)?"ffe57b":"fa9052")
}
png(join(out,"lantern-valley.png"),banner)
const sheet=surface(864,360)
sheet.box(0,0,864,360,"152237")
sheet.paste(banner,0,0,3)
for(let i=0;i<8;i++){
  const glyph=lantern(i>3,i%4)
  png(join(out,"beacon-"+i+".png"),glyph)
  sheet.paste(glyph,2+i*108,235,2)
}
png(join(review,"lanterns.png"),sheet)
