// Field Notes is drawn on a 32 x 32 grid. The game sees only static files.
import {surface} from '../pixel-paper.mjs'
export const ink='172139', cream='fff5c8', white='fffdf3'
export const palette=s=>s.split(' ')
export const gold=palette('552a32 91402c cb6129 f69229 ffc544 ffe788 fff4c7')
export const sea=palette('112342 19395c 215c77 248d92 42c8bb 8deaca e5ffc6')
export const violet=palette('201632 36234e 533467 804188 ad64ac d792d2 ffd2de')
export const stone=palette('181e32 2f364c 454f62 617084 8495a4 a9bbc3 d7e9dd')
export const red=palette('471e31 7f2233 b53435 e85238 ff824b ffaf62 ffe99f')
export const green=palette('142d3b 205047 348152 60a854 99ce58 c6e972 effdb4')

export function random(seed=0xfab31){
  return n=>{seed=(Math.imul(seed,1664525)+1013904223)>>>0;return Math.floor((seed/4294967296)*n)}
}
export function tile(background,w=32,h=32){
  const c=surface(w,h)
  if(background)c.box(0,0,w,h,background)
  // Symmetry applies to complete shapes, not individual light sources.
  c.twice=fn=>{
    fn(c)
    const mirror={
      box:(x,y,dx,dy,k)=>c.box(w-x-dx,y,dx,dy,k),
      put:(x,y,k)=>c.put(w-1-x,y,k),
      line:(x1,y1,x2,y2,k)=>c.line(w-1-x1,y1,w-1-x2,y2,k),
      ellipse:(x,y,rx,ry,k)=>c.ellipse(w-1-x,y,rx,ry,k),
      bevel:(x,y,dx,dy,k,r)=>c.bevel(w-x-dx,y,dx,dy,k,r),
      poly:(k,points)=>c.poly(k,points.map(([x,y])=>[w-1-x,y])),
    }
    fn(mirror)
  }
  c.bevel=(x,y,dx,dy,k,r=1)=>{
    for(let i=0;i<dy;i++){
      const cut=Math.max(0,r-i,r+1-dy+i)
      c.box(x+cut,y+i,dx-cut*2,1,k)
    }
  }
  c.poly=(k,points)=>{
    const edges=points.map(([x,y],i)=>[x,y,...points[(i+1)%points.length]])
    for(let y=0;y<h;y++){
      const xs=edges.filter(([,a,,b])=>(y>=a)!==(y>=b)).map(([x1,y1,x2,y2])=>x1+(y-y1)*(x2-x1)/(y2-y1)).sort((a,b)=>a-b)
      for(let i=0;i<xs.length-1;i+=2)c.box(Math.round(xs[i]),y,Math.round(xs[i+1])-Math.round(xs[i])+1,1,k)
    }
    for(const edge of edges)c.line(...edge,k)
  }
  c.star=(x,y,light,base=light,r=2)=>{
    c.box(x-r,y,r*2+1,1,base);c.box(x,y-r,1,2*r+1,base);c.put(x,y,light)
  }
  return c
}

export function print(path,c,scale=2){
  if(!/^[a-zA-Z0-9._ ()/-]+$/.test(path)||path.includes('..')||path.startsWith('/'))throw new Error(path)
  if(!path.match(/\.(png|webp|jpg)$/))path+='.png'
  if(art.has(path))throw new Error('Already drew '+path)
  let result=c
  if(scale!==1){
    result=surface(c.w*scale,c.h*scale)
    result.paste(c,0,0,scale)
  }
  art.set(path,result)
}
export const art=new Map()
