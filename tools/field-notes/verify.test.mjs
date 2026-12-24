// Static checks for the shipped overrides. The drawing code constructs
// the reference pixels in memory without writing or starting the game.
import assert from 'node:assert/strict'
import {test} from 'node:test'
import {fileURLToPath} from 'node:url'
import {join} from 'node:path'
import {readFileSync,readdirSync} from 'node:fs'
import sharp from 'sharp'
import {art} from './studio.mjs'
import './faces.mjs'
import './creatures.mjs'
import './quarry.mjs'
import './groves.mjs'
import './layers.mjs'
import {poses} from './poses.mjs'

const packs=fileURLToPath(new URL('../../assets/packs/',import.meta.url))
const out=join(packs,'field-notes')
const fields=['classic','miner','ember','sunny','villager','penguin']
function read(dir){return readdirSync(dir,{recursive:true}).map(p=>p.replaceAll('\\','/'))}
test('literal game assets exist at exact case in the installation or free pack',()=>{
  const src=fileURLToPath(new URL('../../src/',import.meta.url))
  const assets=fileURLToPath(new URL('../../assets/',import.meta.url))
  // Use directory listings rather than existsSync, which ignores case on Windows.
  const available=new Set(read(assets).filter(s=>!s.includes('/.git/')))
  const literals=new Set()
  for(const name of read(src).filter(s=>s.endsWith('.rs'))){
    const rust=readFileSync(join(src,name),'utf8').replace(/^\s*\/\/[^\n]*/gm,'')
    for(const [,key] of rust.matchAll(/"((?:textures|audio|shaders|fonts|almanac|effects|models|icons|sounds)\/[^"\\\n{}]*\.(?:jpg|jpeg|webp|png|ogg|mp3|wav|ttf|gltf|glb|wgsl|wesl|otf))"/g)){
      assert(available.has(key)||available.has('packs/free/'+key),name+' requires '+key)
      literals.add(key)
    }
  }
  assert(literals.has('textures/effects/magnet_field.png'))
  assert(literals.size>200,'Scan returned only '+literals.size+' names')
})
test('magnet field stays clear in the centre and marks the pull radius',async()=>{
  const file=join(packs,'..','textures','effects','magnet_field.png')
  const {data,info}=await sharp(file).ensureAlpha().raw().toBuffer({resolveWithObject:true})
  assert.deepEqual([info.width,info.height,info.channels],[256,256,4])
  let edge=0,total=0
  for(let y=0;y<256;y++)for(let x=0;x<256;x++){
    const r=Math.hypot(x-127.5,y-127.5),alpha=data[4*(y*256+x)+3]
    if(r<96||r>=127)assert.equal(alpha,0)
    if(r>118&&r<121){total++;if(alpha>=140)edge++}
  }
  assert(edge>total*.95)
})
test('fallback and case-sensitive paths match the portable release',()=>{
  const manifest=JSON.parse(readFileSync(join(out,'pack.json'),'utf8'))
  assert.equal(manifest.extends,'free')
  const fallback=new Set(read(join(packs,'free','textures')))
  const overrides=read(join(out,'textures')).filter(p=>/\.(png|webp|jpg)$/.test(p))
  assert.deepEqual(overrides.sort(),[...art.keys()].sort())
  for(const path of overrides)assert(fallback.has(path),path)
  assert(art.size>=190)
  assert.equal(poses.size,fields.length*3)
  for(const key of fields)for(const mood of ['blink','focus','happy'])assert(poses.has(key+'-'+mood))
})
async function verify(c,path){
  const {data,info}=await sharp(path).ensureAlpha().raw().toBuffer({resolveWithObject:true})
  assert.deepEqual([info.width,info.height],[c.w,c.h],path)
  assert.equal(c.colors.length,info.width*info.height)
  let max=0,painted=0
  for(const [i,pixel] of c.colors.entries()){
    if(pixel&255)painted++
    const decoded=data.readUInt32BE(i*4)
    if(pixel===decoded)continue
    for(let n=0;n<32;n+=8)max=Math.max(max,Math.abs((pixel>>>n&255)-(decoded>>>n&255)))
  }
  assert(painted>24,path)
  assert(max<=(path.endsWith('.jpg')?8:0),path+' colour error '+max)
}
test('all terrain, portrait and pose files decode back to their drawings',async()=>{
  for(const [path,c] of art){
    await verify(c,join(out,'textures',path))
    if(path.endsWith('_atlas.png'))assert.equal(c.w,c.h*4,path)
    if(path.startsWith('entities/')||path.startsWith('blocks/general/')&&!path.includes('mushroom')){
      assert(c.colors.every(p=>(p&255)===255),path)
    }
  }
  for(const [key,c] of poses)await verify(c,join(out,'poses',key+'.png'))
})
test('icon includes seven valid PNG sizes',async()=>{
  const ico=readFileSync(join(out,'icon','falling-heads.ico'))
  assert.equal(ico.readUInt16LE(2),1)
  assert.equal(ico.readUInt16LE(4),7)
  for(let i=0;i<7;i++){
    const p=6+16*i,start=ico.readUInt32LE(p+12)
    const size=ico[p]||256
    const info=await sharp(ico.subarray(start,start+ico.readUInt32LE(p+8))).metadata()
    assert.equal(info.width,size);assert.equal(info.height,size)
  }
})
