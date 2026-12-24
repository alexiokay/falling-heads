// One transparent field. The mesh and the physical reach use the same radius.
// Keep the hero, headings and resources legible all the way through the middle.
import {mkdirSync} from 'node:fs'
import {fileURLToPath} from 'node:url'
import {join} from 'node:path'
import {png,surface} from './pixel-paper.mjs'

const texture=surface(256,256)
const center=127.5
const turn=Math.PI*2
for(let y=0;y<256;y++)for(let x=0;x<256;x++){
 const dx=x-center,dy=y-center
 const r=Math.hypot(dx,dy)
 if(r>126||r<97)continue
 const phi=(Math.atan2(dy,dx)/turn+1)%1
 const lobe=phi*16%1
 const wave=Math.cos(turn*lobe)
 const shape=121-r
 // Faded inside edge. No background layer or semi-transparent disc.
 let color=0x5ffad700|Math.round(52*Math.exp(-Math.abs(shape)/5))
 if(shape>=0&&shape<3)color=0x72ffd6a5
 if(shape>=3&&shape<4.2)color=0x23756e91
 if(lobe>.19&&lobe<.81&&shape>=0&&shape<1.6)color=0xfff9dbe6
 if(Math.abs(r-(110+wave*3))<1.3&&lobe>.28&&lobe<.72)color=0xfbc575a4
 texture.put(x,y,color)
}
for(let n=0;n<16;n++){
 const phi=turn*n/16,cs=Math.cos(phi),sn=Math.sin(phi)
 const point=(r,w)=>[center+r*cs-w*sn,center+r*sn+w*cs]
 // Inward chevrons alternate with jewel-shaped compass points.
 const gold=n%2===0
 for(let a=-7;a<=7;a++){
   const k=Math.abs(a)
   const start=gold?108+k:110+k
   texture.line(...point(start-1,a),...point(start+5,a),'51436dcc')
   texture.line(...point(start,a),...point(start+3,a),gold?'ffd46df0':'85f7d8d0')
   if(k<6)texture.put(...point(start+1,a),'fff7d3de')
 }
 if(gold){
    const [x,y]=point(120,0)
    for(let i=-5;i<=5;i++)for(let j=-5;j<=5;j++){
      const d=Math.abs(i)+Math.abs(j)
      if(d<6)texture.put(x+i,y+j,d<2?'fffbe8f9':d<5?'ffce51f2':'774249dc')
    }
 }
}
const dir=fileURLToPath(new URL('../assets/textures/effects/',import.meta.url))
mkdirSync(dir,{recursive:true})
png(join(dir,'magnet_field.png'),texture)
