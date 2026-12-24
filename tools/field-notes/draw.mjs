// npm ci && npm run draw. All sources are local drawing instructions.
import {mkdirSync,existsSync,writeFileSync} from 'node:fs'
import {fileURLToPath} from 'node:url'
import {join,dirname} from 'node:path'
import sharp from 'sharp'
import {surface,review,png} from '../pixel-paper.mjs'
import {art} from './studio.mjs'
import './faces.mjs'
import './creatures.mjs'
import './quarry.mjs'
import './groves.mjs'
import './layers.mjs'
import {poses, icon} from './poses.mjs'

const base=fileURLToPath(new URL('../../assets/packs/',import.meta.url))
const out=join(base,'field-notes','textures')
for(const path of ['poses','icon'])mkdirSync(join(base,'field-notes',path),{recursive:true})
for(const [name,face] of poses)png(join(base,'field-notes','poses',name+'.png'),face)
writeFileSync(join(base,'field-notes','icon','falling-heads.ico'),await icon())
for(const [path,c] of art){
  if(!existsSync(join(base,'free','textures',path)))throw new Error('Unmatched override: '+path)
  const target=join(out,path)
  mkdirSync(dirname(target),{recursive:true})
  if(path.endsWith('.png'))png(target,c)
  else {
    const bytes=Buffer.alloc(c.colors.length*4)
    for(let i=0;i<c.colors.length;i++)bytes.writeUInt32BE(c.colors[i],i*4)
    const source=sharp(bytes,{raw:{width:c.w,height:c.h,channels:4}})
    const encoder=path.endsWith('.webp')?source.webp({lossless:true}):source.removeAlpha().jpeg({quality:100,chromaSubsampling:'4:4:4'})
    await encoder.toFile(target)
  }
}
function proof(list,name,n,zoom=2){
  const cell=zoom*64+12
  const p=surface(cell*n+12,cell*Math.ceil(list.length/n)+12)
  p.box(0,0,p.w,p.h,'18283c')
  list.forEach((v,i)=>p.paste(v,12+(i%n)*cell,12+Math.floor(i/n)*cell,zoom))
  png(join(review,name+'.png'),p)
}
const all=[...art.entries()].filter(([_,v])=>v.w===64&&v.h===64)
proof(all.slice(0,5).map(([,v])=>v),'crew',5,3)
proof(all.map(([,v])=>v),'field-notes',12,1)
proof(all.slice(5,26).map(([,v])=>v),'bestiary',7,2)
proof(all.slice(26,65).map(([,v])=>v),'quarry',7,2)
proof(all.slice(65,98).map(([,v])=>v),'groves',7,2)
proof(all.slice(98).map(([,v])=>v),'deep',9,1)
proof([...poses.values()],'poses',6,2)
console.log(art.size+' original texture files in '+out)
