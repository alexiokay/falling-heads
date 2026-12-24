// Field Notes bestiary. Each half is cut on integer coordinates. The asymmetric
// glints are painted last, so the sun feels consistent across the crew.
import {ink,cream,white,palette,gold,green,sea,stone,violet,red,tile,print} from './studio.mjs'
const frost=palette('102141 173560 32618a 54a2bd 81d5de c5f3e7 fffff0')
const bone=palette('241c32 433246 795264 a57973 cca88d f4d6aa fff4cf')
const night=palette('16152b 282047 49306b 75448b a8569b e885bf ffc4df')
const abyss=palette('171835 1c2a51 294579 316997 409ec2 60e3df d3fff8')
function form(p,bright=false){
  const c=tile(p[0])
  c.bevel(1,1,30,30,p[1],1)
  c.bevel(1,1,29,27,p[2],2)
  c.bevel(2,1,26,23,p[bright?4:3],3)
  c.box(5,1,19,1,p[bright?6:4]);c.box(2,4,1,6,p[bright?5:4])
  c.box(28,9,1,15,p[2]);c.box(8,28,17,1,p[1])
  return c
}
function tooth(e,x,y,length=3,color=cream){
  e.box(x,y,3,1,bone[3]);e.box(x,y+1,3,length-1,color);e.put(x+1,y+length,white)
}
function glaring(c,p,eye=frost,at=11){
  c.twice(e=>{
    e.poly(p[0],[[3,at-2],[7,at-2],[14,at+2],[14,at+6],[7,at+7],[3,at+4]])
    e.poly(eye[3],[[5,at],[12,at+3],[12,at+5],[7,at+5],[5,at+3]])
    e.box(7,at+3,5,2,eye[5]);e.box(8,at+3,2,2,white)
    e.line(4,at-3,13,at+1,p[5]);e.box(5,at-3,3,1,p[5])
  })
}
function mask(p,eye,crest=false){
  const c=form(p)
  c.bevel(2,9,28,18,p[1],4)
  c.bevel(3,10,26,15,p[0],4)
  c.twice(e=>{
    e.poly(p[2],[[1,6],[9,9],[13,13],[11,13],[3,11],[1,17]])
    e.box(4,18,4,1,p[2]);e.box(5,20,2,1,p[3])
    e.line(1,21,9,28,p[4]);e.line(1,23,9,30,p[3])
    e.poly(p[2],[[2,24],[9,20],[15,26],[15,30],[10,30]])
    e.poly(p[3],[[3,24],[8,21],[14,26],[8,25]])
    e.line(3,24,8,21,p[5])
  })
  glaring(c,p,eye)
  c.bevel(13,20,6,2,p[1])
  if(crest){
    c.poly(p[0],[[7,1],[24,1],[16,12]])
    c.poly(eye[3],[[9,1],[22,1],[16,10]])
    c.poly(eye[5],[[12,1],[19,1],[16,7]])
    c.star(15,3,white,eye[6],2)
  }else{
    c.star(22,5,white,eye[5]);c.put(19,3,cream);c.put(27,7,eye[4]);c.star(7,6,white,eye[4],1)
  }
  return c
}
export function penguin(){
  const c=form(abyss)
  c.twice(e=>{
    e.bevel(3,6,11,9,abyss[1],2)
    e.bevel(4,7,10,17,bone[4],3)
    e.bevel(4,7,10,15,bone[6],3)
    e.box(3,14,13,9,bone[5]);e.box(4,14,12,7,bone[6])
    e.box(11,10,3,4,bone[6]);e.box(13,13,3,6,bone[6])
    e.bevel(7,12,5,6,ink);e.box(8,16,3,1,sea[3])
    e.box(5,18,4,2,'f99d6d');e.put(6,18,'ffc78a')
  })
  for(const x of [8,21])c.box(x,13,2,2,white)
  c.poly(gold[1],[[10,18],[15,15],[17,15],[22,18],[16,23]])
  c.poly(gold[4],[[12,18],[15,16],[17,16],[20,18],[16,20]])
  c.box(14,17,4,1,gold[6])
  c.bevel(3,23,26,6,red[1]);c.box(5,23,23,4,red[3]);c.box(4,23,20,1,red[5])
  for(let i=7;i<=24;i+=5)c.line(i,24,i-2,26,cream)
  c.bevel(19,22,6,9,red[2]);c.box(20,23,3,6,red[4]);c.box(19,27,6,2,cream)
  c.box(9,3,8,1,abyss[4]);c.line(6,4,8,3,abyss[4])
  return c
}
function jelly(p,melting=false){
  const c=form(p,true)
  c.bevel(2,2,28,27,p[3],3)
  c.bevel(3,3,25,24,p[4],4)
  c.bevel(5,5,20,14,p[5],3)
  c.bevel(6,7,20,15,p[4],2)
  c.box(5,4,8,2,p[6]);c.box(4,6,3,3,p[6]);c.box(14,4,3,1,p[6])
  c.star(24,7,white,p[6]);c.box(27,19,1,4,p[5]);c.box(20,26,5,1,p[5])
  c.twice(e=>{
    e.bevel(5,12,7,7,p[2]);e.bevel(5,11,7,7,p[0])
    e.box(7,16,3,1,p[3]);e.box(4,19,5,1,p[5]);e.box(27,6,1,2,p[5])
    e.box(8,21,2,2,p[3]);e.put(9,21,p[6])
  })
  for(const x of [6,21])c.box(x,12,3,2,melting?gold[5]:white)
  c.bevel(12,19,8,5,p[1]);c.box(13,19,6,2,p[0]);c.box(14,22,4,1,red[4])
  if(melting){
    for(let i=0;i<4;i++){const x=3+7*i;c.box(x,1,4,4,gold[3]);c.box(x+1,2,2,4+i%3,gold[5])}
    glaring(c,p,gold,12);c.twice(e=>tooth(e,12,19,2))
  }else{
    c.line(12,2,18,4,p[5]);c.box(15,2,2,2,p[6])
  }
  return c
}
function bat(spider=false){
  const c=form(night)
  const p=night
  c.bevel(2,7,28,20,p[1],5)
  c.twice(e=>{
    if(!spider){
      e.poly(p[1],[[1,2],[5,1],[14,9],[6,17],[2,11]])
      e.poly(p[4],[[2,3],[4,2],[11,9],[5,11]])
      e.poly(p[5],[[3,3],[7,6],[5,10]])
      e.box(6,5,2,1,p[6])
    }else{
      for(const [x,y] of [[5,4],[12,6],[3,13]]){
        e.bevel(x-2,y-2,6,6,p[0]);e.bevel(x-1,y-1,4,4,red[3]);e.box(x,y,2,1,cream)
      }
    }
    e.bevel(5,10,10,10,p[0],2);e.bevel(7,11,7,8,spider?red[2]:gold[2],2)
    e.bevel(8,12,5,6,spider?red[4]:gold[4]);e.box(9,13,3,4,ink);e.box(8,12,2,2,cream)
    e.line(7,20,3,22,p[3]);e.line(7,21,5,23,p[3])
    e.line(5,25,9,28,p[4]);e.box(10,28,4,1,p[3])
  })
  c.bevel(9,21,14,6,ink,2);c.box(13,25,6,1,red[3])
  c.twice(e=>tooth(e,10,21,spider?6:3))
  if(!spider){c.bevel(13,17,6,4,p[3]);c.box(14,18,4,2,p[5]);c.box(15,9,2,3,p[4])}
  return c
}
function skull(armored=false){
  const c=form(bone,true)
  c.bevel(2,3,27,21,bone[5],4)
  c.bevel(3,2,20,12,bone[6],4)
  c.twice(e=>{
    e.bevel(3,10,11,11,bone[3],3)
    e.bevel(4,11,10,9,ink,2);e.box(6,17,6,2,stone[1])
    e.box(8,13,4,4,armored?red[3]:sea[4]);e.box(9,14,2,2,cream)
    e.box(1,21,4,2,bone[1]);e.box(3,20,5,1,bone[4]);e.box(6,21,2,2,bone[6])
    e.line(4,24,9,29,bone[3])
  })
  c.bevel(13,19,6,4,bone[2]);c.box(15,18,2,4,ink);c.box(14,21,4,1,ink)
  c.box(7,24,18,4,ink)
  for(let i=8;i<25;i+=4){c.box(i,24,3,2,bone[6]);c.box(i,27,3,2,bone[4]);c.box(i,27,3,1,bone[5])}
  if(armored){
    c.twice(e=>{
      e.poly(stone[1],[[1,1],[15,1],[15,11],[2,8],[2,18],[0,20]])
      e.poly(stone[3],[[2,1],[14,1],[14,9],[2,6]])
      e.line(2,6,14,9,stone[5]);e.bevel(4,3,4,4,gold[3]);e.box(5,4,2,1,cream)
    })
    c.box(14,1,4,10,gold[2]);c.box(15,1,2,9,gold[5])
  }else{
    c.line(20,1,17,5,bone[2]);c.line(17,5,19,6,bone[2]);c.line(19,6,15,10,bone[2])
    c.box(9,6,3,2,bone[4]);c.put(8,8,bone[3])
  }
  return c
}
function puff(yeti,shout){
  const p=yeti?frost:bone,c=form(p,true)
  c.bevel(2,2,27,23,p[5],4)
  c.twice(e=>{
    for(const x of [1,5,9,12]){
      const len=(3*x)%5
      e.box(x,1,4,5+len,p[6]);e.box(x+2,4,2,len+1,p[5])
      e.box(x,22,4,5+len,p[4]);e.box(x+1,23,2,2+len,p[5])
    }
    if(yeti){
      e.poly(p[2],[[2,12],[12,9],[15,12],[15,25],[8,23]])
      e.poly(gold[1],[[1,3],[7,8],[4,10],[1,9]])
      e.poly(gold[5],[[1,1],[6,7],[3,8],[1,6]])
    }else{
      e.box(6,14,3,9,'b3b0bb');e.box(7,16,1,5,'83cbdb')
      e.box(10,16,1,4,'79a8bc')
    }
  })
  if(shout||yeti){
    glaring(c,yeti?frost:bone,shout?red:gold,10)
    c.bevel(9,18,14,10,ink,3);c.bevel(11,19,10,8,red[1])
    c.bevel(12,23,8,4,red[3]);c.box(14,23,4,2,red[5])
    c.twice(e=>tooth(e,10,19,3))
  }else{
    c.twice(e=>{e.box(5,13,8,2,bone[1]);e.box(6,12,5,1,bone[2])})
    c.bevel(12,20,8,5,bone[2]);c.box(13,20,6,3,bone[0]);c.box(14,23,4,1,red[3])
  }
  return c
}
const mob=(name,c)=>print('entities/enemy/'+name,c)
const kind=(name,c)=>print('biome_content/'+name,c)
mob('penguin',penguin())
mob('bat_face',bat());mob('CaveSpiderFace',bat(true));mob('EndermanFace',mask(night,violet))
mob('skeleton',skull());mob('skeleton2',skull(true));mob('sentinel_face',mask(stone,gold,true))
mob('yeti',puff(true,true));mob('ghast/ghast',puff(false,false));mob('ghast/ghast_shooting',puff(false,true))
mob('witch',mask(violet,green,true))
kind('slime',jelly(green));kind('magma_cube',jelly(red,true))
for(const [id,p,e,brow] of [['bogged',green,red,false],['stray',abyss,frost,true],['husk',gold,red,false],
    ['breeze',frost,sea,false],['shulker',violet,gold,true],['blaze',red,gold,true],
    ['silverfish',stone,red,false],['creeper',sea,gold,false]]){
  const c=mask(p,e,brow)
  if(id==='bogged'){
    for(const [x,y] of [[3,5],[6,3],[10,6],[24,6],[28,4]]){
      c.box(x,y,2,5,green[2]);c.bevel(x-2,y-2,6,4,red[3]);c.box(x-1,y-2,3,1,cream);c.put(x+1,y,cream)
    }
  }else if(id==='creeper'){
    // A watchful lantern spirit. An amber seed occupies the centre of its mask.
    c.poly(gold[2],[[9,23],[16,18],[22,23],[16,29]])
    c.poly(gold[4],[[12,23],[16,19],[20,23],[16,27]])
    c.star(16,23,white,cream,2)
  }else if(id==='breeze'){
    for(const [x,y] of [[5,5],[17,4],[21,23]]){c.box(x,y,9,1,white);c.box(x-2,y+2,6,1,frost[5])}
  }else if(id==='silverfish'){
    for(let i=2;i<30;i+=5)c.line(i,2,i+3,7,stone[5])
    c.twice(a=>tooth(a,11,19,5))
  }else if(id==='blaze'){
    for(let i=4;i<30;i+=5)c.line(i,27,i-1,(i%9)+17,gold[3])
  }else if(id==='husk'){
    c.twice(a=>{a.line(11,19,4,26,gold[2]);a.line(9,19,3,25,gold[5])})
  }
  kind(id,c)
}
