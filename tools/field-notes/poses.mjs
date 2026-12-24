import sharp from 'sharp'
import {tile,cream,white,ink,sea,red,gold} from './studio.mjs'
import {crewFaces} from './faces.mjs'
import {penguin} from './creatures.mjs'

const cast=['classic','miner','ember','sunny','villager','penguin']
const faces=[...crewFaces,penguin()]
const skin=['ffc17c','f9b45c','d58555','ffc380','f6b574','fff4cf']
export const poses=new Map()
for(const move of ['blink','focus','happy']){
  for(const [i,id] of cast.entries()){
    const c=tile()
    c.paste(faces[i],0,0)
    const bird=i===5
    const woods=i===4
    const yy=bird?12:15
    c.twice(e=>{
      e.box(6,yy,7,bird?6:woods?5:6,skin[i])
      if(move==='blink'){
        e.box(7,yy+3,5,1,ink);e.put(6,yy+2,ink);e.put(12,yy+2,ink)
        if(woods)e.box(7,yy,5,1,skin[i])
      }else if(move==='focus'){
        e.box(7,yy+1,5,4,ink);e.box(8,yy+4,3,1,sea[3])
        e.put(9,yy+2,white)
        e.line(5,yy-2,13,yy+1,ink);e.line(6,yy-2,13,yy,ink)
        e.box(12,yy+1,2,1,ink)
      }else{
        e.box(7,yy+1,5,2,ink);e.box(6,yy+2,2,2,ink);e.box(11,yy+2,2,2,ink)
        e.box(6,yy+5,4,1,'ff8c56')
        if(!bird)e.put(7,yy+5,cream)
      }
    })
    if(move==='happy'){
      if(!bird&&!woods){
        c.bevel(11,22,10,5,'5d2239');c.box(12,22,8,2,white)
        c.box(14,25,4,2,red[3]);c.box(13,25,3,1,red[5])
      }else if(bird)c.box(13,19,6,1,gold[1])
      else {c.bevel(13,24,6,4,'5d2239');c.box(14,26,4,1,red[4])}
    }
    if(move==='focus'){
      if(!bird&&!woods){c.box(11,23,10,4,skin[i]);c.box(13,24,6,1,ink);c.put(12,25,ink)}
      if(!i){c.box(4,4,24,1,gold[5]);c.star(22,4,white,sea[6],3)}
    }
    const final=tile(null,64,64);final.paste(c,0,0,2)
    poses.set(id+'-'+move,final)
  }
}

// Multi-size Windows icon. The rim protects the goggles on light desktop themes.
export async function icon(){
  const c=tile(null,36,36)
  c.bevel(0,0,36,36,ink,3);c.bevel(1,1,34,34,sea[5],2);c.paste(faces[0],2,2)
  const raw=Buffer.alloc(c.colors.length*4)
  for(const [i,color] of c.colors.entries())raw.writeUInt32BE(color,i*4)
  const sizes=[16,24,32,48,64,128,256]
  const header=Buffer.alloc(6+16*sizes.length)
  header.writeUInt16LE(1,2);header.writeUInt16LE(sizes.length,4)
  let offset=header.length
  const files=[]
  for(const [i,size] of sizes.entries()){
    const img=await sharp(raw,{raw:{width:36,height:36,channels:4}}).resize(size,size,{kernel:size>32?'nearest':'lanczos3'}).png().toBuffer()
    const pos=6+i*16
    header[pos]=header[pos+1]=size===256?0:size
    header.writeUInt16LE(1,pos+4);header.writeUInt16LE(32,pos+6)
    header.writeUInt32LE(img.length,pos+8);header.writeUInt32LE(offset,pos+12)
    files.push(img);offset+=img.length
  }
  return Buffer.concat([header,...files])
}
