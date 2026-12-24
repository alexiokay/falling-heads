// A dusk-lit quarry. Low-contrast geology, bright hand-cut mineral silhouettes.
import {tile,print,random,ink,cream,white,palette,gold,stone,red,green,violet,sea} from './studio.mjs'
export const earth=palette('542d37 723a36 8e4935 a55a39 bd7041 cf844b eca24f')
export const cliff=palette('2e2c42 404059 515269 5e6076 71748a 828798 a1b3b4')
export const slate=palette('142133 243046 344158 424d69 536684 6886a2 8dacc2')
export const sand=palette('95452d ad5d35 c87940 de9251 f5af60 ffcb78 ffeaa2')
export const pink=palette('411937 562843 703048 893345 b04543 de6747 ff924b')
export const ice=palette('143356 245379 327ea0 56aec7 86dadf b4eff4 e6fff1')
export const chalk=palette('355578 507f9f 77aac8 95c9d8 b2e2ed d5f3f0 fffef2')
export const shale=palette('19132a 281e3e 372954 45325c 583974 70518a 9470ac')
export const block=(path,c)=>print('blocks/'+path,c)
export const strata=(key,c)=>block('general/'+key,c)
export const slab=(key,c)=>print('structures/'+key,c)
export function copy(c){const v=tile();v.paste(c,0,0);return v}
export function ridge(c,p){
  // A single lower shadow separates adjacent blocks without a heavy grid.
  c.box(0,31,32,1,p[1]);c.box(31,2,1,29,p[2])
  c.box(1,0,27,1,p[4]);c.box(0,1,1,19,p[4])
  c.box(0,30,4,1,p[2]);c.box(22,30,5,1,p[2])
  return c
}
export function scatter(c,p,n,seed=11,low=0,high=31){
  const rand=random(seed)
  for(let i=0;i<n;i++){
    const x=1+rand(29),y=low+rand(high-low+1),size=rand(7)
    const col=2+rand(3)
    c.box(x,y,size>3?2:1,1,p[col])
    if(size===6)c.box(x-1,y+1,2,1,p[col-1])
    else if(size>4)c.put(x,y-1,p[col+1])
  }
}
export function soil(p=earth){
  const c=tile(p[3]),rand=random(8251)
  for(let i=0;i<14;i++){
    const x=1+rand(26),y=1+rand(27),r=2+rand(5)
    c.bevel(x,y,r,2+rand(4),p[rand(2)?2:4])
    if(i%3===0)c.box(x+1,y,r-2,1,p[5])
  }
  c.poly(p[2],[[0,21],[4,21],[6,19],[15,19],[18,21],[13,20],[9,21],[5,23],[0,23]])
  c.box(7,18,6,1,p[4]);c.box(8,19,3,1,p[5]);c.box(16,21,3,1,p[2])
  c.box(19,5,6,1,p[2]);c.box(16,6,4,1,p[2])
  scatter(c,p,37,105)
  // Chips of sediment.
  for(const [x,y,w] of [[4,7,5],[19,12,4],[12,26,5],[26,22,3]]){
    c.bevel(x,y,w,3,p[2]);c.box(x+1,y,w-2,1,p[5]);c.box(x+1,y+2,w-2,1,p[1])
  }
  return ridge(c,p)
}
export function rock(p=cliff){
  const c=tile(p[2])
  const stones=[
    [[0,0],[16,0],[16,5],[10,10],[3,10],[0,7]],
    [[18,0],[31,0],[31,13],[25,13],[18,6]],
    [[0,10],[3,12],[11,12],[15,17],[10,24],[0,24]],
    [[13,11],[17,7],[24,14],[24,19],[18,20]],
    [[12,24],[16,19],[19,22],[25,21],[29,30],[9,30]],
    [[26,15],[31,15],[31,29],[26,21]],
    [[0,26],[8,26],[6,30],[0,30]]
  ]
  stones.forEach((v,i)=>{
    c.poly(p[3],v)
    const [x,y]=v[0],[u,t]=v[1]
    c.line(x,y,u,t,p[4])
    if(i===2||i===0)c.line(v[3][0],v[3][1],v[4][0],v[4][1],p[2])
  })
  c.line(20,27,24,25,p[4]);c.box(4,4,6,1,p[4])
  scatter(c,p,24,841)
  return ridge(c,p)
}
export function brick(p=cliff,sizes=[13,9,10]){
  const c=tile(p[0]);let y=0
  for(const [i,h] of sizes.entries()){
    let x=0
    for(const w of i===0?[22,10]:i===1?[10,22]:[17,15]){
      c.bevel(x,y,w-1,h-1,p[2])
      c.bevel(x+1,y,w-3,h-3,p[3])
      c.box(x+2,y,w-5,1,p[5]);c.box(x+1,y+1,2,1,p[4])
      c.box(x+2,y+h-2,w-4,1,p[1]);c.box(x+w-4,y+1,1,h-5,p[4])
      c.box(x+4,y+h-4,3,1,p[2]);c.box(x+3,y+1,4,1,p[4]);c.put(x+2,y,p[6])
      x+=w
    }
    y+=h
  }
  return c
}
export function cutBlock(p){
  const c=tile(p[0])
  for(const [i,t] of [1,3,4,2,1,4,3].entries())c.bevel(i+1,i+1,30-i*2,30-i*2,p[t],2)
  c.box(3,2,24,1,p[5]);c.box(2,3,1,24,p[4]);c.box(7,6,17,1,p[5])
  for(const i of [9,10,11,15,16])c.line(7,16+i-9,16+i-9,7,p[4])
  c.star(6,5,white,p[6]);c.star(22,22,cream,p[5],1)
  return c
}
export const ore={
  coal:palette('130f22 1b162b 24223b 363448 545269 7d7a93 bab4b9'),
  iron:palette('472637 7c494a a36254 ca8064 f7b586 ffddac fff4de'),
  gold,diamond:palette('102142 134774 167dad 15bacc 5aefde acffef efffff'),
  emerald:palette('0c2e38 09534e 087461 12ad65 39e48a 96f877 d9ffbc'),
  redstone:palette('411632 720e34 a51339 e1233b ff4b40 ff914e ffe992'),
  netherite:palette('140e25 291933 4a2845 663457 9a5c70 ce8b89 ffd5ad'),
  amethyst:palette('35154d 5c2575 8d3eaf ad5de4 d685fc f0b2fd fff3ff'),
  quartz:palette('4b293f 784954 936869 c4907d f0c5ac ffe9bb ffffe5'),
}
const shapes=[
  [[-5,-2],[-1,-5],[4,-4],[6,0],[3,4],[-3,5],[-6,1]],
  [[-6,0],[-4,-4],[4,-4],[6,-1],[3,4],[-4,4]],
  [[0,-6],[5,-2],[5,2],[0,7],[-5,2],[-5,-2]],
  [[-4,-3],[0,-7],[4,-3],[4,4],[0,7],[-4,4]],
]
function nugget(c,p,x,y,shape,size){
  const points=shapes[shape]
  const pts=(n,offset=0)=>points.map(([u,v])=>[x+Math.round(u*n),y+offset+Math.round(v*n)])
  c.poly(p[0],pts(size+.18,1))
  const v=pts(size)
  c.poly(p[2],v)
  for(let i=0;i<v.length;i++){
    const a=v[i],b=v[(i+1)%v.length]
    c.poly(p[[4,5,3,2,1,3,4][i]],[[x,y],a,b])
  }
  c.poly(p[4],pts(size*.45,-1))
  c.line(...v[0],...v[1],p[6]);c.put(...v[2],p[5])
  c.put(x-1,y-1,p[5]);c.box(x,y+1,2,1,p[3])
}
const forms={coal:0,iron:1,gold:1,diamond:2,emerald:3,redstone:2,netherite:1,amethyst:3,quartz:3}
export function vein(type,host=cliff){
  const c=rock(host)
  const p=ore[type], shape=forms[type]
  c.bevel(3,15,26,4,host[1])
  c.line(2,24,17,15,host[1]);c.line(17,15,29,5,host[1])
  const pos=shape===3?[[8,18,.72],[23,19,.78],[16,11,1]]:shape===2?
       [[6,23,.5],[25,8,.53],[15,15,1.22]]:shape===1?
       [[8,20,.75],[13,9,.9],[23,18,1]]:[[8,11,.8],[18,22,.95],[23,9,.68]]
  for(const [x,y,s] of pos)nugget(c,p,x,y,shape,s)
  for(const [x,y] of [[5,5],[24,26],[26,24],[8,28]]){
    c.box(x,y,2,2,p[1]);c.put(x,y,p[4])
  }
  if(shape===2||shape===3)c.star(6,10,white,p[5],2)
  if(type==='gold')c.star(21,5,white,gold[5])
  return c
}
function drop(name){
  const c=tile(),p=ore[name]
  const cut=forms[name]
  if(cut===1){
    c.poly(ink,[[1,15],[8,8],[23,6],[30,12],[30,21],[23,25],[8,27],[1,23]])
    c.poly(p[2],[[3,16],[9,9],[22,8],[28,13],[28,20],[22,23],[8,25],[3,22]])
    c.poly(p[4],[[3,16],[9,9],[22,8],[28,13],[22,17],[8,19]])
    c.poly(p[3],[[3,16],[8,19],[8,24],[3,22]])
    c.poly(p[1],[[22,17],[28,13],[28,20],[22,23]])
    c.line(8,19,22,17,p[6]);c.line(4,16,8,18,p[5]);c.line(9,10,19,9,p[5])
    c.line(11,17,17,10,p[5]);c.line(12,17,18,10,p[5])
  }else nugget(c,p,16,15,cut,cut===0?2.16:1.75)
  if(name!=='coal')c.star(23,7,white,p[6],3)
  return c
}
strata('dirt',soil());strata('stone',rock())
for(const name of ['coal','iron','gold','diamond','emerald','redstone','netherite']){
  if(name!=='netherite')strata(name+'_ore',vein(name))
  const id=name+(['iron','gold','netherite'].includes(name)?'_ingot':'')
  print('resources/'+id,drop(name))
}
for(const type of ['gold','diamond'])strata(type+'_block',cutBlock(ore[type]))
slab('stone_bricks',brick())
slab('cut_sandstone',brick(sand))
slab('nether_bricks',brick(pink))
const relief=cutBlock(sand)
relief.poly(sand[1],[[8,17],[16,8],[23,15],[16,23]])
relief.poly(sand[5],[[10,17],[16,10],[21,15],[16,21]])
relief.star(16,15,sand[1],sand[2],4)
slab('chiseled_sandstone',relief)
block('desert/sand',soil(sand))
block('desert/sandstone/sandstone',brick(sand,[8,15,9]))
block('desert/sandstone/sandstone_top',rock(sand))
block('desert/sandstone/sandstone_bottom',soil(sand))
block('iceland/snow',soil(chalk))
export function glacier(p=ice){
  const c=rock(p)
  for(const i of [13,14,17,18,19,29,30,45,46])c.line(1,i-1,Math.min(30,i-1),i-Math.min(30,i-1),p[i%2?4:5])
  c.box(1,1,29,1,p[5]);c.box(4,2,13,1,p[6]);c.box(1,1,1,25,p[5])
  c.star(8,8,white,p[6],2);c.star(24,18,white,p[5],1)
  return c
}
block('iceland/ice',glacier());block('iceland/packed_ice',glacier(chalk))
block('end/end_stone',rock(palette('493750 73505c 9c7c75 b39b78 d6c791 e9deae fcf7c0')))
block('end/purpur_block',cutBlock(violet))
block('nether/netherrack',rock(pink));block('nether/obsidian',rock(shale))
block('nether/ancient_debris_side',vein('netherite',pink))
block('nether/ancient_debris_top',cutBlock(ore.netherite))
block('nether/netherite_block',cutBlock(ore.netherite))
block('nether/glowstone',vein('gold',gold))
block('nether/nether_quartz_ore',vein('quartz',pink))
block('nether/soul_sand',soil(shale));block('nether/nether',rock(pink))
