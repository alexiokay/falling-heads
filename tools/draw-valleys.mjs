// Eight original panoramas. Each is a stack of three independently repeating
// planes. Do not flatten these for the renderer. The two near planes use cutouts.
import { out, png, surface, themes, review } from "./pixel-paper.mjs";
import { join } from "node:path";
const W = 512, H = 256, turn = 2*Math.PI/W;
const proof = surface(2*W, 4*H);
const wrap = x => ((Math.round(x)%W)+W)%W;
const sat = f => Math.max(0, Math.min(1, f));
function mix(a,b,f) {
  return [0,2,4].map(i=>{
    const v=n=>parseInt(n.slice(i,i+2),16);
    return Math.round(v(a)+(v(b)-v(a))*sat(f)).toString(16).padStart(2,'0');
  }).join('');
}
function draw(index) {
  const [name,palette]=themes[index], [top,sky,haze,mist,white,ridge,slope,fir,ink,tip,leaf]=palette.split(' ');
  const [plain,wood,dune,alps,cave,lava,rift,ice]=themes.map((_,i)=>index===i);
  const crystalline = cave || lava || rift;
  const cold = ice||alps;
  let seed = 59+997*index;
  const roll = max => ((seed = (Math.imul(seed,1664525)+1013904223)>>>0) * max/4294967296)|0;
  let page=surface(W,H);
  function put(x,y,c){page.put(wrap(x),y,c)}
  function box(x,y,w,h,c){for(let i=0;i<w;i++)page.box(wrap(x+i),y,1,h,c)}
  function line(a,b,c,d,ink) {
    const n=Math.max(Math.abs(c-a),Math.abs(d-b),1);
    for(let i=0;i<=n;i++)put(a+i*(c-a)/n,b+i*(d-b)/n,ink);
  }
  function oval(x,y,w,h,c){
    for(let i=-Math.floor(w);i<=w;i++){
      const n=Math.round(Math.sqrt(1-i*i/w/w)*h);
      box(x+i,y-n,1,n*2+1,c);
    }
  }
  function save(n) {
    proof.paste(page,(index%2)*W,Math.floor(index/2)*H);
    png(join(out,name+"-"+n+".png"),page);
    page=surface(W,H);
  }
  function star(x,y,c,b){
    box(x-1,y,3,1,b);box(x,y-2,1,5,b);put(x,y,c);
  }
  function pine(x,y,k,dark,detail,snow=false){
    box(x,y-k,1,k+3,dark);
    let branch=1;
    for(let i=2;i<k-2;i++){
      if (i%6===0)branch=Math.max(1,branch-2);
      if (i%2===1&&branch<k*.22)branch++;
      const l=branch-roll(2),r=branch-roll(2);
      box(x-l,y-k+i,l+r+1,1,dark);
      if (detail!==dark&&i%5!==4)box(x+1,y-k+i,r,1,detail);
      if (snow&&i%6===1)box(x-roll(3),y-k+i,r+1,1,mist);
      if (i%6===5){put(x-l,y-k+i+1,dark);put(x+r,y-k+i+1,dark)}
    }
  }
  function crystal(x,y,k,c,tint,sign=1){
    const w=Math.ceil(k/6);
    for(let i=0;i<k;i++){
      const span=Math.min(w,Math.ceil(i*.54));
      box(x-span,y-sign*(k-i),2*span+1,1,c);
      box(x-span,y-sign*(k-i),Math.max(1,span),1,tint);
      if(i<2*w+2)put(x-span,y-sign*(k-i),white);
    }
  }
  function coppice(x,y,r,col,shine,glint){
    for(let i=0;i<8;i++){
      const v=x+roll(2*r+1)-r,u=y+roll(r+1);
      const w=2+roll(Math.floor(r*.55)+1),h=Math.ceil(w*.72);
      oval(v,u,w,h,col);
      oval(v+1,u-2,w-1,h-1,shine);
      for(let j=0;j<w*.7;j++){
        const a=v+roll(w*2)-w/2,b=u-h-roll(3);
        box(a,b,1+roll(3),1,glint);
        if (!roll(2)) put(a-1,b+1,shine);
      }
    }
  }
  const sunX= [287,271,282,285,287,278,281,284][index], sunY=[67,63,76,73,71,77,65,58][index];
  const gradient = (y,x) => {
    const noise=(((x&1)<<1)^(y&1))*0.72+((y%4)>=2?.7:0);
    const u = Math.floor((y+noise)*.28)/.28;
    return u<=68 ? mix(top,sky,(u-8)/58) : u<104 ? mix(sky,haze,(u-68)/36) : mix(haze,mist,(u-104)/17);
  };
  for(let y=0;y<H;y++){
    const row=Array.from({length:2},(_,x)=>gradient(y,x));
    for(let x=0;x<W;x++)put(x,y,row[x%2]);
  }
  if(ice||rift){
    for(let x=0;x<W;x++){
      const t=x*turn;
      const head=35+12*Math.sin(2*t+.45)+7*Math.cos(4*t)+3*Math.sin(9*t);
      const k=20+roll(18);
      for(let i=0;i<k;i++){
        const y=Math.round(head+i);
        const c=ice?"76eab6":"bf69d9";
        put(x,y,mix(gradient(y,x),c,(.28+.5*Math.sin(4*t)**2)*(1-i/k)));
      }
    }
  }
  for(let i=0;i<(cold||crystalline||wood?192:34);i++){
    const x=roll(W),y=roll(78);
    if(!roll(13))star(x,y,white,haze);else put(x,y,roll(2)?mist:sky);
  }
  if(!cave){
    for(let n=41;n>=17;n--){
      const c=mix(gradient(sunY,0),mist,Math.pow((42-n)/25,2)*.88);
      oval(sunX,sunY,n,n,c);
    }
    oval(sunX,sunY,18,18,mist);
    oval(sunX,sunY,16,16,white);
    if(rift){oval(sunX,sunY,14,14,ink);line(sunX-32,sunY+9,sunX+31,sunY-9,tip);line(sunX-30,sunY+10,sunX+30,sunY-7,mist)}
    if(ice)oval(sunX-5,sunY-6,13,13,mix(top,sky,.7));
  }
  if(!cave&&!rift){
    for(let i=0;i<21;i++){
      const x=roll(W),y=53+roll(47),n=18+roll(42),rim=mix(mist,white,.37);
      if(Math.abs(x-sunX)<35&&Math.abs(y-sunY)<8)continue;
      for(let j=0;j<6;j++){
        const v=x+roll(n)-n/2,u=y-roll(4),a=2+roll(8);
        oval(v,u,3+a,a,rim);oval(v-1,u+1,3+a,a,mix(gradient(u,v),mist,.66));
      }
      box(x-n*.55,y+3,n+9,3,rim);box(x-n*.55-9,y+7,n*.66,1,rim);
      box(x+n*.55+5,y+4,7,1,mist);
    }
  }
  if(crystalline){
    for(let i=0;i<46;i++){
      const x=roll(W),w=1+roll(6),t=50+roll(74);
      box(x,t,w,141,mix(haze,sky,.56));
      if(!roll(3))box(x+1,t,1,150,mist);
    }
  }
  const wave=(x,p)=>Math.sin(3*x*turn+p)*.58+Math.sin(7*x*turn+p)*.27+Math.sin(17*x*turn-p)*.15;
  for(let x=0;x<W;x++){
    const y=98+Math.round(wave(x,1)*19);
    box(x,y,1,56,ridge);
    if(!roll(5))box(x,y-roll(4),2,8,ridge);
  }
  if(dune){
    for(let x=0;x<W;x+=21+roll(34)){
      const y=70+roll(22),n=8+roll(25);
      box(x-2,y,n+4,3,ridge);box(x,y+3,n,60,ridge);box(x,y+3,n/2,60,slope);
      box(x-4,y+9,5,50,slope);box(x+n,y+13,5,50,ridge);box(x+n-3,y+1,1,31,mist);
    }
  }else if(!crystalline){
    for(let x=0;x<W;x+=27+roll(34)){
      const y=(cold?48:78)+roll(cold?32:17),n=48;
      if(Math.abs(x-sunX)<28&&cold)continue;
      for(let i=-n;i<=n;i++){
        const a=y+Math.round((cold?.94:.62)*Math.abs(i)+Math.sin(i*.62)*2+roll(2));
        const right=i>0||(!roll(5)&&i>-8);
        box(x+i,a,1,148-a,right?ridge:mix(ridge,slope,.53));
        if(cold&&a-y<19+roll(8)){
          const snow=right?mist:mix(ridge,mist,.51);
          box(x+i,a,1,Math.floor((23+y-a)*.64)+roll(5),snow);
          if(!roll(5))box(x+i,a+8,1,5+roll(7),snow);
        }
      }
    }
  }
  for(let x=0;x<W;x++){
    const y=111+Math.round(wave(x,4)*10);
    box(x,y,1,30,mix(slope,ridge,.66));
    if(!roll(5)&&!dune&&!crystalline)pine(x,y+4,6+roll(13),mix(slope,ridge,.66),ridge);
  }
  if(plain||wood||cold||dune){
    for(let i=0;i<7;i++){
      const x=207+roll(42),y=62+roll(9)+Math.abs(226-x)*.43;
      line(x-2,y,x,y+1,fir);line(x,y+1,x+2,y,fir);
    }
  }
  box(0,128,W,128,crystalline?sky:ridge);
  save('sky');

  for(let x=0;x<W;x++){
    const y=122+Math.round(wave(x,1.3)*15);
    box(x,y,1,53,slope);
    if(wood||cold||plain){
      if(!roll(4))pine(x,y+5,9+roll(wood?34:15),slope,mix(slope,ridge,.44),ice);
      if(plain&&!roll(38))coppice(x,y-8,5,slope,slope,ridge);
    }
    if(dune&&!roll(37)){
      box(x-1,y-17,3,18,slope);box(x-5,y-12,2,7,slope);box(x-5,y-5,6,2,slope);
    }
    if(cave&&!roll(11))crystal(x,y+3,11+roll(30),slope,ridge);
    if(lava&&!roll(39)){
      box(x-4,y-42,10,75,slope);box(x-3,y-42,4,75,leaf);box(x-2,y-41,1,65,mist);
    }
  }
  // Vista landmarks give each band a recognisable skyline.
  if(plain||wood||alps||ice){
    function cottage(x,y,s){
      box(x-s,y-s,2*s,s+2,slope);box(x-1,y-s,s,s+2,ridge);
      for(let i=0;i<=s;i++)box(x-i-1,y-s*2+i,i*2+3,2,fir);
      box(x+s-3,y-2*s,2,s,fir);
      box(x+1,y-5,2,3,white);put(x-3,y-4,mist);
    }
    for(const x of [49,230,419]){
      cottage(x+23,118,7);cottage(x+39,119,5);
      const y=plain?93:84;
      for(let i=0;i<=37;i++){
        const n=Math.floor(3+i/10);box(x-n,y+i,n*2+1,1,slope);box(x+1,y+i,n-1,1,ridge);
      }
      box(x-6,y-4,13,7,slope);box(x+2,y-3,3,3,white);
      for(let i=0;i<=7;i++)box(x-i,y-11+i,i*2+1,1,fir);
      if(plain){
        for(let i=0;i<4;i++){
          const a=Math.PI*(.17+.5*i),dx=Math.cos(a),dy=Math.sin(a);
          line(x,y,x+dx*18,y+dy*18,fir);
          for(let j=1;j<=3;j++)line(x+dx*6-dy*j,y+dy*6+dx*j,x+dx*18-dy*j,y+dy*18+dx*j,j===3?fir:mist);
        }
        box(x-1,y-1,3,3,white);
      }else{
        box(x,y-17,1,8,fir);box(x,y-17,7,3,mist);box(x-2,y+7,2,3,mist);
      }
    }
  }
  if(dune||lava){
    for(let x=20;x<W;x+=141){
      box(x-3,105,73,5,fir);box(x-3,105,73,1,mist);
      for(let i=0;i<3;i++)for(let k=-11;k<11;k++){
        const h=14-Math.floor(Math.sqrt(98-k*k)||0);
        box(x+11+22*i+k,107,1,Math.abs(k)>9?44:h,fir);
      }
    }
  }
  if(rift){
    for(const [x,y] of [[142,76],[243,91],[329,69],[379,100],[81,49],[35,82]]){
      box(x-17,y,35,3,leaf);box(x-16,y,33,1,tip);
      for(let i=0;i<10;i++)box(x-15+i,y+3+i,31-2*i,1,slope);
      for(let i=0;i<5;i++)box(x-8+roll(17),y+9,2,roll(15),ridge);
      crystal(x+5,y,16,slope,leaf);crystal(x-3,y,9,ridge,tip);
    }
  }
  if(cave||lava){
    for(let x=0;x<W;x++){
      const y=49+Math.round(wave(x,4)*22);
      box(x,0,1,y,slope);
      if(!roll(7))crystal(x,y-5,10+roll(30),slope,ridge,-1);
      if(!roll(57)){const k=20+roll(21);box(x,y-5,2,k,tip);box(x+1,y-4,1,k-6,white)}
    }
  }
  box(0,132,W,H,crystalline?sky:ridge);
  for(let i=0;i<540;i++){
    const x=roll(W),y=133+roll(65);
    box(x,y,1+roll(15),1,Math.abs(x-sunX)<roll(28)+8?mist:roll(2)?slope:haze);
  }
  save('ridge');

  function front(x){return 157+Math.floor(wave(x,1.85)*23+Math.sin(turn*4*x)*9)}
  for(let x=0;x<W;x++){
    const y=front(x);
    box(x,y-2,1,H,fir);box(x,y-3,1,2,mix(fir,slope,.5));
    box(x,front(x+22)+48,1,H,ink);
    if(!roll(5))box(x,y-roll(8),1,8,fir);
  }
  for(let x=0;x<W;x+=7+roll(24)){
    const y=front(x);
    if(x>210&&x<299)continue;
    if(wood||cold)pine(x,y,34+roll(wood?64:53),fir,slope,ice);
    if(dune){
      box(x-2,y-26,5,29,fir);box(x-8,y-18,3,11,fir);box(x-8,y-9,8,3,fir);box(x+1,y-24,1,12,ridge);
    }
    if(plain||(wood&&!roll(3))){
      const n=20+roll(23);
      box(x-2,y-n,5,n,fir);line(x,y-11,x+10,y-26,fir);
      coppice(x,y-n-17,14,fir,mix(slope,fir,.45),mix(leaf,ridge,.3));
      coppice(x-10,y-n,8,fir,mix(slope,fir,.6),slope);
    }
    if(crystalline)crystal(x,y+2,25+roll(38),fir,slope);
  }
  // Distant suspended railway with tiny lanterns. Break up the foreground
  // silhouette without putting interactive-looking objects near the avatar.
  for(const x of [0,135,328]){
    const len=113, y=141;
    for(let i=0;i<=len;i++){
      const z=4*i*(len-i)/len/len;
      box(x+i,y+7*z,1,4,ink);box(x+i,y+7*z,1,1,slope);
      if(!(i%5))box(x+i,y+7*z-2,1,4,fir);
      if(!(i%11))box(x+i,y-22+22*z,1,23-14*z,ink);
      put(x+i,y-22+22*z,ink);
    }
    for(const a of [x,x+len]){
      box(a-3,y-25,7,70,ink);box(a-3,y-23,1,60,slope);
      box(a-2,y-22,5,6,leaf);box(a-1,y-21,3,4,white);
    }
  }
  if(wood||cave||lava){
    for(let x=0;x<W;x++){
      const n=18+Math.round(wave(x,3)*21);
      box(x,0,1,n,fir);
      if(!roll(12)){
        const len=20+roll(24);box(x,0,1,n+len,fir);
        if(cave||lava)box(x-1,n+len-3,3,4,mist);
        else for(let j=0;j<6;j++)box(x-roll(3),n-2+roll(len),3,3,slope);
      }
    }
  }
  for(let i=0;i<87;i++){
    const x=roll(W),y=front(x)-8-roll(42);
    if(y>112||crystalline)put(x,y,roll(2)?tip:mist);
  }
  save('bank');
}
themes.forEach((_,i)=>draw(i));
png(join(review,"valleys.png"),proof);
