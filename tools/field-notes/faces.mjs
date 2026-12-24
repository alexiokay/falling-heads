// An airborne field crew. Hair, headgear and expression are readable at one block.
import {ink,cream,white,palette,gold,sea,red,green,violet,tile,print} from './studio.mjs'
const skins=[
  palette('693040 a75343 d9724d ed9b68 ffc17c ffdb95 ffe8b4'),
  palette('542735 914332 c76232 e68a4b f9b45c ffd883 fce599'),
  palette('492034 743339 994738 ba6445 d58555 eda769 fcc78a'),
  palette('882f44 b75146 e77954 f69e68 ffc380 ffdb9a fff0c7'),
  palette('663341 994636 c66d4e de935e f6b574 ffd794 ffe5aa'),
]
const chestnut=palette('271e31 472632 713033 924331 bd602e e88538 ffc253')
const silver=palette('29243a 474057 726173 9f8890 c6ada8 ead5bf fff0ce')
function portrait(kind){
  const c=tile(ink)
  const {box:b,bevel:q,line:l,twice:pair,put:p,poly:poly}=c
  const pelt=skins[kind]
  const hair=[chestnut,chestnut,red,gold,silver][kind]
  const wool=[sea,gold,violet,green,green][kind]
  const scarf=[red,red,sea,red,sea][kind]
  const woodsman=kind===4
  const miner=kind===1
  const sun=kind===3
  const ember=kind===2
  // Hair, skin, ear padding and the shaded jaw.
  q(1,1,30,30,hair[1],1)
  q(2,4,28,25,underpainting(),4)
  q(3,5,26,23,pelt[2],4)
  q(4,6,24,21,pelt[4],3)
  q(5,8,19,15,pelt[5],4)
  b(7,18,18,6,pelt[4])
  q(10,21,12,4,pelt[5])
  pair(e=>{
    e.box(1,8,2,18,hair[2])
    e.box(3,9,2,9,hair[3])
    e.box(5,10,2,4,hair[2])
    e.box(4,14,1,5,hair[4])
    e.box(2,19,2,5,pelt[1])
    e.box(3,19,2,3,pelt[3])
    e.box(2,20,1,2,pelt[4])
    e.box(2,23,2,1,gold[4])
    e.box(5,21,4,2,pelt[2])
    e.box(6,21,4,1,ember?'ee8552':'ff875f')
    e.put(6,20,pelt[6])
    e.box(9,24,3,1,pelt[3])
  })
  // Eyes have a dark silhouette at 48px and identical catchlight direction.
  for(const x of [7,20]){
    q(x-1,15,7,6,pelt[3])
    q(x,15,5,6,ink)
    b(x+1,16,3,4,ember?'267979':woodsman?'583643':'274565')
    b(x+1,19,3,1,ember?'6ddf97':woodsman?'af6441':'4292ac')
    b(x+1,16,2,2,white);p(x+3,18,cream)
    if(sun||ember){b(x-1,15,7,1,hair[0]);p(x+3,20,ink)}
  }
  pair(e=>{
    if(kind===0||miner){
      e.box(7,12,4,1,hair[1]);e.box(10,13,3,1,hair[1])
      e.put(6,13,hair[2])
    }else{
      e.box(7,12,5,1,hair[1]);e.put(6,13,hair[1])
    }
    e.put(11,21,pelt[1]);e.put(9,22,pelt[2])
  })
  // Nose, grin and kerchief.
  b(14,19,3,3,pelt[3]);p(14,19,pelt[6]);b(15,21,2,1,pelt[2])
  q(12,23,8,3,pelt[0]);b(13,23,6,1,white);b(15,25,3,1,'f47658')
  if(miner){b(11,22,10,3,hair[1]);b(13,24,6,1,pelt[6]);b(14,25,4,2,hair[2])}
  poly(scarf[0],[[1,24],[9,27],[21,28],[30,24],[30,30],[1,30]])
  poly(scarf[3],[[2,25],[8,27],[16,29],[26,26],[29,25],[29,30],[2,30]])
  l(2,26,16,29,scarf[5]);l(10,30,20,28,scarf[4])
  l(19,30,29,26,scarf[1]);b(4,29,4,1,scarf[2])
  // Windblown side locks.
  if(!miner&&!woodsman){
    poly(hair[2],[[3,4],[22,4],[27,10],[23,9],[24,12],[18,10],[14,14],[14,11],[7,13],[9,10],[4,14]])
    poly(hair[3],[[4,4],[19,4],[21,8],[16,12],[17,9],[10,11],[11,8],[4,12]])
    l(6,10,11,8,hair[5]);b(19,9,3,1,hair[4])
  }
  if(woodsman){
    pair(e=>{
      e.poly(hair[3],[[3,22],[6,24],[12,24],[15,26],[15,30],[9,30],[4,27]])
      e.poly(hair[5],[[3,22],[7,24],[12,24],[15,26],[15,29],[13,28],[13,30],[10,28],[8,28],[5,26]])
      e.box(8,21,7,3,hair[4]);e.box(11,21,4,2,hair[6])
      e.box(7,23,7,1,hair[6]);e.box(6,24,4,1,hair[6])
      e.box(6,13,7,1,hair[0]);e.box(7,12,5,1,hair[5])
      e.box(7,16,5,5,pelt[4]);e.box(7,17,5,2,hair[0]);e.box(8,16,3,1,hair[0])
    })
    q(12,18,8,5,pelt[1]);q(12,18,7,4,'ef8059');b(14,18,3,1,'ffce82')
    b(14,24,4,2,hair[0]);b(15,25,2,1,red[4])
  }
  if(sun||ember){
    // Head-wrap and a flower or a burning copper crest.
    b(1,2,30,4,hair[3]);b(4,1,21,3,hair[4]);b(7,2,10,1,hair[5])
    poly(wool[1],[[1,6],[12,4],[27,4],[30,6],[30,11],[21,8],[10,8],[1,12]])
    poly(wool[3],[[1,6],[14,4],[25,4],[30,6],[30,8],[22,7],[9,7],[1,10]])
    l(2,6,12,4,wool[5]);b(12,4,9,1,wool[5]);b(12,7,11,1,wool[2])
    if(sun){
      for(const [x,y] of [[21,5],[25,2],[28,6],[26,10],[22,9]])q(x-2,y-2,5,5,cream)
      q(22,4,6,5,gold[2]);q(23,4,4,4,gold[4]);p(24,5,gold[6])
      pair(e=>{e.box(2,12,2,6,hair[4]);e.box(2,24,4,5,hair[3]);e.box(3,24,2,3,hair[5]);e.box(3,28,3,1,red[4])})
    }else{
      poly(gold[1],[[1,10],[3,4],[8,1],[9,7],[5,11]])
      poly(gold[4],[[2,9],[4,5],[8,2],[7,6],[5,8]])
      l(2,10,7,4,cream)
      b(26,12,3,7,hair[2]);b(27,10,1,5,hair[4])
      b(26,23,3,3,gold[2]);b(27,23,1,3,gold[5])
    }
  }else if(miner||woodsman){
    const hat=woodsman?green:gold
    q(1,1,30,9,hat[1],2);q(2,1,27,8,hat[3],2)
    q(4,1,19,7,hat[4],2);b(7,1,13,1,hat[5]);b(5,3,2,2,hat[5])
    b(1,8,30,3,hat[0]);b(1,8,30,2,hat[3]);b(2,8,20,1,hat[5]);b(24,8,4,1,hat[4])
    if(miner){
      pair(e=>{e.box(8,2,2,6,hat[2]);e.box(9,1,1,6,hat[5]);e.box(2,11,2,7,hat[3])})
      q(10,1,12,10,ink,2);q(11,2,10,8,sea[2],2)
      q(12,3,8,6,sea[5]);q(13,3,5,5,white);b(17,7,2,1,sea[4])
    }else{
      b(3,6,27,2,green[2]);b(4,6,18,1,green[3])
      q(5,6,6,5,gold[2]);q(6,6,4,4,gold[4]);p(7,7,cream)
      poly(cream,[[8,7],[10,2],[16,1],[11,6]]);l(8,7,14,2,gold[4])
    }
  }else{
    // Signature blue flight goggles with glazed lenses and a brass bridge.
    b(1,4,30,5,sea[0]);b(1,5,30,2,sea[3])
    b(14,5,4,4,gold[0]);b(14,5,4,2,gold[4])
    for(const x of [3,18]){
      q(x,1,11,10,ink,2);q(x+1,1,9,9,gold[3],1)
      b(x+2,1,7,1,cream);b(x+1,3,1,5,gold[5]);b(x+2,9,7,1,gold[2])
      q(x+2,2,7,7,sea[0]);q(x+2,3,7,5,sea[2])
      b(x+3,6,5,2,sea[3]);b(x+4,7,3,1,sea[5])
      l(x+3,5,x+5,3,white);l(x+4,5,x+6,3,sea[5]);p(x+7,5,'82e6fb')
    }
    pair(e=>{e.box(1,12,3,6,ink);e.box(1,13,2,4,gold[4]);e.box(2,14,1,2,sea[2])})
  }
  return c
  function underpainting(){return miner?'4c2832':hair[2]}
}
export const crewFaces=[]
for(const [i,name] of ['hero.jpg','player/steve.jpg','player/skinmc-avatar (3)','player/skinmc-avatar (4)','villager'].entries()){
  print('entities/'+name,portrait(i))
  crewFaces.push(portrait(i))
}
