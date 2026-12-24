// Optional biome content uses a prebuilt [top | bottom | front | other] layout.
import {tile,print,palette,sea,gold,violet,red,green,stone,white,cream,ink,random} from './studio.mjs'
import {copy,rock,brick,vein,soil,cutBlock,glacier,cliff,sand,ice,slate,chalk,pink,shale,earth,ore} from './quarry.mjs'
import {leaves,turf,meadow,rings,bark} from './groves.mjs'
const chalky=palette('604458 856267 ab8275 c9a180 e1c693 fde5ac fff6d6')
const ochre=palette('67303c 904236 b35335 d8693a e98b42 f9ab50 ffcd74')
const silver=palette('526065 667775 8ba09c a3b8ad cde3ce eaf7d4 feffdf')
const base=(id,c)=>print('biome_content/'+id,c)
function solid(id,side,top=side,bottom=top,other=side,save=true){
  if(save)base(id,side)
  const atlas=tile(null,128,32)
  ;[top,bottom,side,other].forEach((face,i)=>atlas.paste(face,32*i,0))
  base(id+'_atlas',atlas)
}
function sprigs(c,p,start,qty){
  const rand=random(637)
  for(let i=0;i<qty;i++){
    const x=rand(32), y=start+rand(10)
    c.box(x,y,3,3,p[1]);c.box(x+1,y+1,2,2,p[2]);c.box(x-1,y,2,1,p[3])
    c.box(x,y,2,1,p[4]);c.put(x+1,y,p[5])
  }
  return c
}
function magma(phase){
  const c=rock(pink)
  const rng=random(8031)
  for(const [x,y,a,b] of [[0,12,8,7],[8,7,9,0],[8,7,14,14],[14,14,10,25],[10,25,9,31],[10,25,0,20],[14,14,24,16],[24,16,31,12],[24,16,19,23],[19,23,24,31],[31,20,25,26],[24,0,26,6]]){
    c.line(x+1,y,a+1,b,red[3]);c.line(x,y+1,a,b+1,gold[2])
    c.line(x,y,a,b,gold[3+((x+phase)%3)])
    const f=(phase+1)/4
    c.box(Math.round(x*(1-f)+a*f),Math.round(y*(1-f)+b*f),2,2,gold[6])
  }
  for(let i=0;i<13;i++)c.put(rng(32),rng(32),red[2+(i+phase)%3])
  return c
}
const stack=tile(null,32,96)
for(let i=0;i<3;i++){const c=magma(i);solid('magma_'+i,c);stack.paste(c,0,32*i)}
base('magma',stack);solid('magma',magma(0),undefined,undefined,undefined,false)
solid('basalt_side',bark(slate),rings(slate));solid('basalt_top',rings(slate))
solid('blackstone',rock(shale));solid('blue_ice',glacier(ice))
solid('bone_block_side',bark(chalky),rings(chalky));solid('bone_block_top',rings(chalky))
solid('calcite',rock(chalky));solid('packed_ice',glacier(chalk));solid('powder_snow',soil(chalk))
solid('dirt',soil());solid('red_sand',soil(ochre));solid('terracotta',brick(ochre))
solid('tuff',rock(cliff));solid('deepslate',rock(slate));solid('deepslate_top',rock(slate))
solid('amethyst_block',vein('amethyst',shale));base('slime_block',cutBlock(green))
solid('purpur_pillar_side',bark(violet),rings(violet));solid('purpur_pillar_top',rings(violet))
solid('end_stone_bricks',brick(chalky));solid('mossy_stone_bricks',sprigs(brick(),green,1,25))
solid('mossy_cobblestone',sprigs(rock(),green,10,30));solid('moss_block',leaves(green))
for(const [id,p] of [['crimson',red],['warped',sea]]){
  solid(id+'_nylium_side',turf(p,pink),meadow(p),rock(pink))
  solid(id+'_nylium',meadow(p))
}
const cracked=brick(slate)
for(const [x,y,a,b] of [[17,0,11,6],[11,6,16,15],[16,15,12,19],[12,19,16,23],[16,23,11,31],[15,11,24,6]]){
  cracked.line(x+1,y,a+1,b,slate[4]);cracked.line(x,y,a,b,slate[0])
}
solid('cracked_deepslate_bricks',cracked)
const rooted=soil()
for(const x of [3,11,23]){
  rooted.line(x,0,x+1,10,earth[1]);rooted.line(x+1,10,x+6,17,earth[1])
  rooted.line(x+1,10,x-5,16,earth[1]);rooted.line(x,1,x+1,9,gold[2])
}
solid('rooted_dirt',rooted)
const hay=bark(gold)
for(const y of [5,24]){hay.box(0,y,32,4,red[1]);hay.box(0,y,32,2,red[3])}
solid('hay_block_side',hay,meadow(gold))
solid('hay_block_top',meadow(gold))
const farm=soil(earth)
for(let i=0;i<4;i++){farm.box(0,i*8,32,2,earth[1]);farm.box(1,i*8+2,29,1,earth[4])}
solid('farmland_moist',farm)
const blossom=leaves()
for(const [x,y] of [[8,6],[19,12],[25,23],[5,18],[12,26]]){
  for(const [a,b] of [[0,-2],[2,0],[0,2],[-2,0]])blossom.bevel(x+a-1,y+b-1,4,4,violet[5])
  blossom.box(x,y,2,2,cream)
}
solid('flowering_azalea_leaves',blossom)
function blade(c,x,top,width,height,p,dir){
  c.poly(p[2],[[x-width,top+height],[x-dir,top+3],[x+dir,top],[x+width,top+height-2],[x+width,top+height]])
  c.line(x+dir,top,x,top+height,p[4]);c.line(x+dir,top,x+width-1,top+height-4,p[5])
  c.line(x+dir,top,x-width,top+height-2,p[3]);c.put(x+dir,top,p[6])
}
function plants(wheat=false,fern=false){
  const c=tile(),p=wheat?gold:silver
  const rand=random(130)
  for(let i=0;i<8;i++){
    const x=3+i*3, t=7+rand(fern?7:13)
    c.line(x,31,x+1,t,p[2]);c.line(x+1,31,x+2,t,p[4])
    if(wheat){
      for(let j=0;j<4;j++){c.box(x-1,t+2*j-4,2,2,p[4]);c.box(x+2,t+2*j-5,2,2,p[5])}
    }else if(fern){
      for(let j=0;j<5;j++){c.line(x-2,t+4*j-1,x+2,t+4*j+2,p[3]);c.box(x+2,t+4*j,3,2,p[5])}
    }else blade(c,x,t,2,31-t,p,i%2?3:-2)
  }
  return c
}
solid('short_grass',plants());solid('fern',plants(false,true));solid('wheat_stage7',plants(true))
for(const [name,p] of [['crimson_fungus',red],['warped_fungus',sea]]){
  const c=tile()
  c.bevel(12,13,8,19,p[2]);c.bevel(13,15,4,17,p[4])
  c.bevel(3,10,26,9,p[1],3);c.bevel(4,8,24,8,p[3],3);c.ellipse(15,9,8,6,p[3])
  c.box(10,6,7,2,p[4]);c.box(20,10,4,3,p[5]);c.box(6,11,3,3,p[5]);c.star(16,7,white,p[6])
  solid(name,c)
}
function berry(c,x,y){
  c.line(x,y-5,x+4,y-8,green[3]);c.box(x+2,y-8,4,2,green[5])
  for(const [a,b] of [[x-3,y],[x+3,y],[x,y+5]]){
    c.bevel(a-4,b-4,8,8,red[0],2);c.bevel(a-3,b-4,6,7,red[3]);c.box(a-2,b-3,3,2,red[5]);c.put(a-1,b-3,cream)
  }
}
const bush=leaves();berry(bush,10,14);berry(bush,22,17);solid('sweet_berry_bush_stage3',bush)
const fruit=tile();berry(fruit,16,15);base('sweet_berries',fruit)
const crystal=tile()
for(const [x,y,w,d] of [[6,13,5,-4],[23,9,6,4],[17,2,6,-3],[11,16,4,3]]){
  blade(crystal,x,y,w,31-y,ore.amethyst,d)
}
crystal.star(17,9,white,violet[6]);solid('amethyst_cluster',crystal)
const shard=tile();blade(shard,13,1,8,26,ore.amethyst,7);shard.star(13,13,white,cream,3);base('amethyst_shard',shard)
const stalagmite=tile()
blade(stalagmite,15,2,9,29,sand,-1);blade(stalagmite,22,13,5,18,earth,1)
solid('pointed_dripstone_up_tip',stalagmite)
const stalactite=tile()
for(let i=0;i<1024;i++)stalactite.colors[i]=stalagmite.colors[1023-i]
solid('pointed_dripstone_down_tip',stalactite)
