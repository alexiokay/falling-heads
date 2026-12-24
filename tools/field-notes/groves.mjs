// Spruce, silver birch and oak are separate grown materials in the game.
// The canopy and grass roof are multiplied by species tint in Bevy.
import {tile,print,palette,green,gold,sea,red,cream,white,ink,random} from './studio.mjs'
import {block,slab,soil,scatter,earth,pink,shale,ridge} from './quarry.mjs'
const wood=palette('351d2c 572b31 783b2f 91492f af643c cd8349 eba759')
const spruce=palette('231e31 422b37 5b3931 774634 965939 b57049 da9050')
const birch=palette('413343 715665 a38b84 c5b6a1 e4d8b5 f4edc9 fff8d8')
const silver=palette('485866 69717b 899598 a2b6b9 c6d7cd e7efe2 ffffe8')
const clover=palette('17343c 20564a 2d7844 519b43 89c54c b0e25c e4f886')
export function bark(p){
  const c=tile(p[2])
  const rand=random(8245)
  for(const [x,w] of [[0,5],[5,7],[12,4],[16,8],[24,4],[28,4]]){
    const y=rand(16)
    c.box(x,0,w-1,32,p[3]);c.box(x+1,y,1,18,p[4])
    c.box(x,y+3,1,7,p[5]);c.box(x+w-1,y,1,6,p[1])
    c.line(x+1,y+1,x+2,y,p[4]);c.box(x+w-2,0,1,y,p[4])
    c.box(x+2,23+rand(5),1,6,p[2])
  }
  c.bevel(17,7,6,9,p[4],2);c.bevel(18,9,4,6,p[2]);c.box(20,10,1,3,p[1])
  c.line(4,17,7,14,p[1]);c.line(7,14,7,9,p[2]);c.line(8,15,8,11,p[4])
  return c
}
function birchBark(){
  const c=tile(birch[4]);scatter(c,birch,25)
  c.box(1,1,30,30,birch[4]);c.box(2,0,3,32,birch[5])
  for(const [x,y,w] of [[0,2,9],[17,5,11],[7,10,6],[24,13,9],[0,17,8],[12,22,10],[3,28,8],[26,28,7]]){
    c.box(x,y,w,1,birch[1]);c.box(x,y+1,w-4,2,birch[0]);c.box(x+3,y-1,w,1,birch[5])
    c.box(x+2,y+2,w,1,birch[2]);c.box(x+4,y+3,w-3,1,birch[5]);c.put(x+w+1,y,birch[2])
  }
  return c
}
export function rings(p){
  const c=tile(p[0])
  for(const [i,t] of [2,3,3,5,4,3,5,5,4,5,4,3,4,5].entries()){
    c.bevel(i+1,i+1,30-i*2,30-i*2,p[t],Math.max(1,4-Math.floor(i/4)))
  }
  c.line(1,8,6,12,p[1]);c.line(6,12,10,12,p[2]);c.line(25,27,22,22,p[2]);c.line(22,22,20,19,p[3])
  c.box(4,2,9,1,p[4]);c.box(21,3,5,1,p[4])
  return c
}
function planks(p){
  const c=tile(p[0])
  for(let i=0;i<4;i++){
    const y=i*8,x=i%2?7:22
    c.box(0,y,32,7,p[3]);c.box(0,y,32,1,p[5]);c.box(0,y+6,32,1,p[1])
    c.box(x,y,1,7,p[1]);c.box(x+1,y+1,1,5,p[4])
    c.box(2+i*2,y+2,8,1,p[4]);c.box(14-i*2,y+3,8,1,p[2])
    c.box(18,y+4,10,1,p[4]);c.put(x-2,y+3,p[0]);c.put(x-2,y+4,p[4]);c.put(x+2,y+3,p[1])
  }
  return c
}
export function leaves(p=green,style=0){
  const c=tile(p[1]);const rand=random(9856+style)
  for(let j=7;j>=0;j--){
    for(let i=0;i<5;i++){
      const x=i*8-(j%2)*4,y=j*4+rand(3)-3
      const t=rand(3)+1+(j<3?1:0)
      if(style===2){
        c.poly(p[t-1],[[x,y],[x+5,y-2],[x+8,y+5],[x+5,y+4],[x+5,y+7],[x+1,y+3]])
        c.line(x+4,y,x+7,y+3,p[t+1]);c.line(x+4,y,x+1,y+3,p[t])
      }else{
        c.bevel(x,y,7,6,p[t],2);c.box(x+1,y,4,2,p[t+1]);c.box(x,y+2,2,1,p[t+1])
        c.box(x+2,y+4,4,1,p[t-1]);c.put(x+2,y+1,p[t+2]);c.put(x+6,y+4,p[1])
        if(style===1)c.line(x+3,y+1,x+5,y+3,p[t+2])
      }
    }
  }
  return c
}
export function turf(top=clover,bottom=earth){
  const c=soil(bottom); const rand=random(513)
  const heights=[7,7,9,9,10,10,9,8,7,6,6,6,8,8,10,12,11,9,8,8,7,7,8,8,8,10,11,10,9,8,7,7]
  for(const [x,h] of heights.entries()){
    c.box(x,0,1,h+3,bottom[2]);c.box(x,0,1,h+1,bottom[1]);c.box(x,0,1,h,top[1])
    c.box(x,0,1,h-2,top[2]);c.box(x,0,1,h-4+rand(2),top[3]);c.box(x,0,1,1+rand(3),top[4])
    c.put(x,0,top[5])
    if(x%4===0)c.put(x,1,top[6])
  }
  for(const [x,y] of [[3,5],[6,4],[10,3],[14,6],[18,4],[23,4],[26,7],[29,5]]){
    c.line(x,y,x+2,y-2,top[4]);c.put(x,y-1,top[5]);c.put(x+2,y+2,top[2])
  }
  return c
}
export function meadow(p=silver){
  const c=tile(p[4]),rand=random(800)
  for(let i=0;i<85;i++){
    const x=rand(32),y=rand(32),t=2+rand(4)
    c.line(x,y,x+1,y-1,p[t]);c.box(x-2,y,2,1,p[t+1]);c.put(x+2,y,p[t])
  }
  return c
}
const species=(id,c)=>block('forest/species/'+id,c)
for(const [i,id] of ['oak','birch','spruce'].entries()){
  const p=[wood,birch,spruce][i]
  species(id+'_log',i===1?birchBark():bark(p));species(id+'_log_top',rings(i===1?earth:p))
  species(id+'_leaves',leaves(silver,i))
}
species('dirt',soil());species('grass_block_side',turf());species('grass_block_top',meadow())
block('forest/oak_log/oak_log',bark(wood));block('forest/oak_log/oak_log_top',rings(wood))
block('forest/oak_leaves',leaves(silver))
slab('oak_planks',planks(wood));slab('dark_oak_planks',planks(spruce))
block('nether/crimson_nylium',meadow(red));block('nether/crimson_nylium_side',turf(red,pink))
function squash(p,face=false){
  const c=tile(p[0])
  for(const [x,w] of [[0,5],[5,7],[12,8],[20,7],[27,5]]){
    c.bevel(x,1,w-1,30,p[2],2);c.bevel(x+1,2,w-2,26,p[3],2)
    c.box(x+1,4,w-2,14,p[4]);c.box(x+1,6,1,5,p[5]);c.box(x+2,21,1,6,p[4])
  }
  if(face){
    c.twice(e=>{
      e.poly(ink,[[4,8],[13,13],[12,16],[5,16]])
      e.poly(gold[5],[[6,11],[11,14],[6,14]])
      e.box(4,20,12,4,ink);e.box(6,23,10,3,ink);e.box(6,21,8,2,gold[5]);e.box(9,20,2,2,ink)
    })
    c.box(14,15,4,3,ink)
  }
  return c
}
function rind(p){
  const c=tile(p[2]);c.bevel(1,1,30,30,p[3],4)
  for(let i=0;i<6;i++)c.twice(e=>{e.line(i*3,0,15,15,p[2]);e.line(1,i*3,15,15,p[4])})
  c.bevel(10,11,12,11,green[1],3);c.bevel(11,10,10,9,green[3],3);c.box(13,11,5,3,green[5])
  return c
}
block('forest/pumpkin/pumpkin_side',squash(gold));block('forest/pumpkin/pumpkin_front',squash(gold,true))
block('forest/pumpkin/pumpkin_top',rind(gold));block('forest/melon/melon_side',squash(green))
block('forest/melon/melon_top',rind(green))
function cactus(){
  const c=tile(green[1])
  for(let i=0;i<4;i++){
    const x=i*8;c.box(x+1,0,6,32,green[2]);c.box(x+2,0,3,32,green[3]);c.box(x+2,0,1,32,green[4])
    for(let y=i%2*4+2;y<31;y+=10){
      c.box(x+2,y+2,3,2,green[1]);c.line(x+3,y+2,x+1,y,cream);c.put(x+4,y+1,cream)
    }
  }
  return c
}
block('cactus/cactus_side',cactus());block('cactus/cactus_top',rings(green));block('cactus/cactus_bottom',rings(earth))
const web=tile()
for(let i=0;i<=31;i+=8){
  web.line(15,15,i,0,cream);web.line(15,15,31-i,31,cream)
  web.line(15,15,0,31-i,cream);web.line(15,15,31,i,cream)
}
for(const radius of [5,10,14]){
  const n=14
  const at=i=>[Math.round(15.5+radius*Math.cos(i*2*Math.PI/n)),Math.round(15.5+radius*Math.sin(i*2*Math.PI/n))]
  for(let i=0;i<n;i++)web.line(...at(i),...at(i+1),i%3?white:'a1dbda')
}
block('coweb/cobweb',web)
const mush=tile()
mush.bevel(12,14,8,13,birch[2]);mush.bevel(12,14,6,11,birch[6]);mush.bevel(4,10,24,9,red[1])
mush.ellipse(15,12,10,7,red[3]);mush.box(6,11,20,5,red[3]);mush.box(7,16,19,1,red[4])
for(const [x,y] of [[13,6],[8,11],[19,10]])mush.bevel(x,y,5,4,cream)
block('general/red_mushroom',mush)
const spots=tile(red[3])
for(const [x,y] of [[2,6],[19,3],[16,17],[24,24],[4,21]]){
  spots.bevel(x,y,7,7,red[1],2);spots.bevel(x,y,6,6,birch[4],1);spots.box(x+1,y,4,3,cream)
}
block('mushroomland/red_mushroom_block',ridge(spots,red))
block('mushroomland/brown_mushroom_block',soil(wood))
block('mushroomland/mushroom_stem',bark(birch));block('mushroomland/mushroom_block_inside',rings(birch))
