import { deflateSync, crc32 } from "node:zlib";
import { mkdirSync, writeFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { join } from "node:path";
const out = fileURLToPath(new URL("../assets/almanac/",import.meta.url));
const review = fileURLToPath(new URL("../target/expedition/",import.meta.url));
for(const dir of [out, review]) mkdirSync(dir,{recursive:true});
const bytes = n=>{const b=Buffer.alloc(4);b.writeUInt32BE(n);return b};
function chunk(id,data){
  const payload=Buffer.concat([Buffer.from(id),data]);
  return Buffer.concat([bytes(data.length),payload,bytes(crc32(payload))]);
}
function png(path,surface){
  const {w,h,colors}=surface, data=Buffer.alloc(h*(1+w*4));
  for (let i=0;i<colors.length;i++) data.writeUInt32BE(colors[i],i*4+Math.floor(i/w)+1);
  writeFileSync(path,Buffer.concat([Buffer.from("89504e470d0a1a0a","hex"),
    chunk("IHDR",Buffer.concat([bytes(w),bytes(h),Buffer.from([8,6,0,0,0])])),
    chunk("IDAT",deflateSync(data,{level:9})),chunk("IEND",Buffer.alloc(0))]));
}
function surface(w,h){
  const colors=new Uint32Array(w*h);
  const rgba=c=>typeof c==="string"?parseInt(c.length===6?c+"ff":c,16):c;
  function put(x,y,c){
    x=Math.round(x);y=Math.round(y);
    if(x>=0&&x<w&&y>=0&&y<h) colors[x+y*w]=rgba(c);
  }
  function box(x,y,dx,dy,c){
    for(let i=0;i<dx;i++)for(let j=0;j<dy;j++)put(x+i,y+j,c);
  }
  function line(x1,y1,x2,y2,c){
    let n=Math.max(Math.abs(x2-x1),Math.abs(y2-y1));
    for(let t=0;t<=n;t++)put(x1+(x2-x1)*t/n,y1+(y2-y1)*t/n,c);
  }
  function ellipse(x,y,rx,ry,c){
    for(let i=-rx;i<=rx;i++)for(let j=-ry;j<=ry;j++)if(i*i/(rx*rx)+j*j/(ry*ry)<=1.012)put(x+i,y+j,c);
  }
  function paste(source,x,y,scale=1){
    for(let i=0;i<source.w;i++)for(let j=0;j<source.h;j++){
      const c=source.colors[i+j*source.w]; if(c)box(x+i*scale,y+j*scale,scale,scale,c);
    }
  }
  return {w,h,put,box,line,ellipse,colors,paste};
}
const themes=[
  ["plains",      "467ca0 7fbbb5 dcd991 ffe5aa fff5c2 97b397 537e73 25545c 182f41 9dd269 659b51"],
  ["forest",      "183553 28607a 55a39b a1cc98 ffe599 42867c 205665 173652 111e36 72d084 33916d"],
  ["desert",      "74426b c16869 ec895d f9bd6c fff3af d27a5c 9a4f55 592f48 291e37 f9aa54 e36e49"],
  ["mountains",   "313e79 7366a1 eb91a1 f9bb90 ffe7b7 a57ba0 685886 353d68 1b2342 ccd5ee 6e9bad"],
  ["underground", "080e20 152644 285375 408e99 a5ffee 20516b 183657 101e38 090e20 75ebe2 32769c"],
  ["nether",      "281129 73213e d44039 fb7732 ffde72 c33f34 842440 511a37 1a1428 ff9533 e34d29"],
  ["end",         "160f38 452361 945594 c584a9 fff1c0 714691 4b357c 271e4e 120f29 d4a2ff 884ed4"],
  ["iceland",     "102349 19598a 4fadb1 99dcbc d6fff6 4988a2 2b557d 1b335c 121e3d d7f1ff 6eb1cc"],
];
export { out, review, png, surface, themes };
