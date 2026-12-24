// Hand-authored HUD art for Falling Heads. Run node tools/draw-almanac.mjs
// with Node 22.15+ from anywhere. No theme files or third-party assets are read.
import { out, review, png, surface, themes } from "./pixel-paper.mjs";
import { join } from "node:path";
const reviewSheet=surface(1176,8*300+156);
reviewSheet.box(0,0,1176,reviewSheet.h,"0e1929");
function draw(id) {
  const name=themes[id][0],p=themes[id][1].split(" ");
  const canvas=surface(288,72),{w,h,box,line,ellipse,put}=canvas;
  let seed=id*593+17;
  function rand(n){seed=(Math.imul(seed,1664525)+1013904223)>>>0;return Math.floor(n*seed/4294967296);}
  const [plains,forest,desert,alps,cave,fire,voids,ice]=themes.map((_,n)=>n===id);
  const [a,b,c,d,light,far,mid,near,dark,hi,low]=p;
  const swing=(x,t)=>Math.sin(x*.056+t)*3+Math.sin(x*.145+t*3)*1.5;
  for(let y=0;y<h;y++)for(let x=0;x<w;x++){
    let yy=y+(((x%2)+(y%2)*2)*1.35);
    put(x,y,yy<13?a:yy<27?b:yy<39?c:d);
  }
  if(ice){
    for(let x=0;x<w;x++){
      const dy=Math.floor(swing(x,1)*2+x*.03);
      box(x,7+dy,1,7+rand(5),"358c9c");box(x,9+dy,1,2+rand(4),"52d6b3");
    }
  }
  function star(x,y,col){box(x,y-2,1,5,col);box(x-1,y,3,1,col)}
  for(let i=0;i<64;i++){let x=rand(w),y=rand(32);if(i%19===0)star(x,y,light);else put(x,y,i%3===0?light:c)}
  const sx=[170,152,183,146,153,158,151,179][id],sy=[21,20,26,22,25,24,20,19][id];
  if(!cave){
    ellipse(sx,sy,13,13,c);ellipse(sx,sy,10,10,d);ellipse(sx,sy,9,9,light);
    if(voids){ellipse(sx+1,sy,8,8,a);line(sx-19,sy+4,sx+20,sy-5,hi)}
    if(fire)ellipse(sx,sy,7,7,"fff8c0");
  }
  for(let i=0;i<12;i++){
    let x=rand(w),y=13+rand(18),l=7+rand(17);
    box(x,y,l,2,d);box(x+4,y-2,l-8,3,d);box(x+6,y-3,5,1,d);box(x+l+3,y+1,3,1,d);
  }
  function pine(x,y,height,col,fill,snow=false){
    box(x-1,y-height,2,height+1,col);
    for(let i=2;i<height-2;i++){
      const half=Math.floor(i*.245-(i%5)*.51)+1;
      box(x-half,y-height+i,2*half+1,1,col);
      if(half>1 && i%5>1)box(x-half,y-height+i,half-rand(2),1,fill);
      if(snow&&i%5==1)box(x-half,y-height+i,half+1,1,light);
    }
  }
  function tree(x,y,height){
    box(x-2,y-height,5,height,dark);box(x-2,y-height,1,height,near);
    for(let j=0;j<5;j++){
      let xx=x-7+rand(14),yy=y-height+rand(5);
      ellipse(xx,yy,7,6,near);ellipse(xx-1,yy-2,7,4,low);box(xx-4,yy-6,5,1,hi);
      put(xx-4,yy-5,hi);put(xx+1,yy,hi);
    }
  }
  function crystal(x,y,k,col,rim){
    let width=Math.ceil(k/5);
    for(let i=0;i<k;i++){
      const r=Math.min(width,Math.floor(i/2));
      box(x-r,y-k+i,2*r+1,1,col);
      box(x-r,y-k+i,Math.max(1,r),1,rim);
      if(i<width*2+2)put(x-r,y-k+i,light);
    }
  }
  function peak(x,y,r,col,shade){
    for(let i=-r;i<=r;i++){
      let m=y+Math.round(Math.abs(i)*.78+Math.sin(i*.53)+rand(2));
      box(x+i,m,1,h-m,(i%7===0?i<-2:i<0)?col:shade);
      if((alps||ice)&&m-y<9+rand(5)) box(x+i,m,1,Math.min(11,14+y-m),i<0?light:hi);
    }
  }
  for(let x=-28;x<w+25;x+=15+rand(25)){
    if(!desert)peak(x,((ice||alps)?10:24)+rand(14),34,far,mid);
    else {
      let y=17+rand(16),r=5+rand(11);
      box(x-r,y,2*r,38,mid);box(x-r,y,r-2,38,far);box(x-r-1,y,2*r+2,2,far);
      box(x-r-4,y+9,4,27,mid);box(x+r,y+5,4,30,mid);
    }
  }
  if(cave||fire){
    for(let x=0;x<w;x++){
      let k=6+Math.floor(swing(x,0));
      box(x,0,1,k+3,near);box(x,0,1,k,dark);
      if(rand(9)===0){let l=rand(16);box(x,k,2,l,dark);box(x,k,1,l+3,dark)}
      if(rand(48)===0){let l=8+rand(17);box(x,k,1,l,low);box(x-1,k+l,3,2,light)}
    }
  }
  if(voids) for(const [x,y] of [[74,21],[210,25],[116,32],[174,34]]){
    box(x-9,y,19,3,near);box(x-10,y,19,2,hi);box(x-7,y+3,12,4,near);box(x-6,y+7,4,3,near);
    box(x-8,y+1,1,10,low);box(x+3,y+1,1,15,low);crystal(x-3,y,10,low,hi);
  }
  for(let x=0;x<w;x++){
    let y=Math.floor(40+swing(x,1)*1.2);
    box(x,y,1,32,mid);
    if(!desert&&!fire&&!voids&&rand(5)===0) pine(x,y+3,7+rand(15),mid,far);
    if(cave&&rand(11)===0) crystal(x,y+2,6+rand(23),far,c);
    if(fire&&x%28===9){box(x,y-12,3,24,low);box(x,y-11,1,25,light)}
  }
  // Reflections alternate long and short runs, perfectly horizontal at pixel scale.
  box(0,45,w,25,cave||voids?far:fire?low:desert?d:mid);
  for(let i=0;i<185;i++){
    let x=rand(w),y=45+rand(23);
    box(x,y,1+rand(10),1,Math.abs(sx-x)<13+rand(13)?(i%2===0?light:d):i%2===0?far:c);
  }
  if(plains||forest||desert||alps||ice){
    for(let j=0;j<4;j++){
      let x=103+rand(33),y=9+rand(12);
      line(x-2,y,x,y+1,near);line(x,y+1,x+2,y,near);
    }
  }
  for(let x=0;x<w;x++){
    const y=Math.round(46+Math.sin(x*.039+2)*3+Math.min(x,w-x)*.12);
    if(x<112||x>207){
      box(x,y,1,h-y,near);
      if((ice||forest||alps)&&rand(3)===0)pine(x,y+3,14+rand(27),near,mid,ice);
      if(plains&&rand(22)===0)tree(x,y,9+rand(8));
    }
  }
  // The rope bridge and lanterns recur on each spread of the atlas.
  const cable=(x)=>Math.round(45+10*Math.sin((x-86)*Math.PI/124));
  for(let x=86;x<=210;x++){
    const y=cable(x);
    put(x,y-5,near);box(x,y,1,3,dark);if(x%6)put(x,y,low);
    if(x%8===0)box(x,y-5,1,7,dark);
  }
  for(const x of [103,193]){
    let y=cable(x);
    box(x-1,y-14,3,24,dark);box(x-2,y-14,5,2,hi);
    box(x-3,y-11,7,7,near);box(x-2,y-10,5,5,"e48042");box(x-1,y-10,3,4,"ffe197");box(x,y-9,1,2,"fffbcd");
  }
  if(forest||plains||ice||alps){
    const x=89,y=47;
    box(x-12,y-11,23,11,dark);box(x-9,y-9,5,5,"ffad58");box(x+4,y-9,3,4,"ffda71");
    box(x-7,y-9,1,5,near);box(x-9,y-7,5,1,near);box(x-2,y-9,4,9,mid);
    box(x-9,y-20,3,10,dark);
    for(let k=0;k<11;k++){box(x-k-3,y-22+k,k*2+5,2,near);box(x-k-3,y-22+k,3,1,ice?light:hi);}
    box(x-14,y-11,27,2,dark);
    box(x-12,y-25,5,2,c);box(x-16,y-28,6,2,c);
  }
  for(let x=0;x<w;x++){
    const y=Math.round(45+Math.min(x,w-x)*.18+swing(x,2));
    box(x,y,1,h-y,dark);box(x,y-2,1,3+rand(3),near);
    box(x,y-2,1,1,low);if(rand(4)===0)box(x,y-2-rand(3),1,2,hi);
    if(rand(5)===0)put(x,y+rand(10),mid);
    if(ice||forest||alps){
      if((x<68||x>w-60)&&rand(9)===0)pine(x,y,22+rand(34),dark,near,ice);
    }else if(desert){
      if((x===35||x===81||x===222||x===266)){
        box(x-2,y-21,5,21,dark);box(x-8,y-10,16,3,dark);box(x-8,y-18,3,10,dark);box(x+6,y-14,3,7,dark);
        box(x-2,y-21,1,21,low);box(x-7,y-19,2,2,hi);
      }
    } else if(plains){
      if(x===53||x===78||x===222||x===272)tree(x,y,17+rand(19));
    }else if((x<70||x>212)&&rand(7)===0)crystal(x,y,12+rand(22),mid,low);
    if(rand(8)===0)put(x,y-4-rand(14),light);
  }
  // A tiny original brass-helmet explorer with scarf walks the centre span.
  const x=141,y=cable(x);
  box(x-8,y-6,9,2,"dd5936");box(x-10,y-7,4,1,"fdb14e");box(x-2,y-4,4,3,dark);
  put(x-2,y-1,dark);put(x+2,y-1,dark);box(x-3,y-10,7,7,dark);box(x-2,y-8,5,4,"72dabd");
  box(x+1,y-8,1,2,dark);box(x-3,y-11,7,3,"df7b33");box(x-2,y-12,5,2,"ffc459");
  box(x-3,y-9,8,1,"ffd369");box(x+2,y-11,2,2,"fff5c3");box(x-3,y-5,5,1,"dd5936");
  return [name,canvas];
}
for(let n=0;n<themes.length;n++){
  let [name,art]=draw(n);png(join(out,name+".png"),art);
  reviewSheet.paste(art,12,6+n*300,4);
}
// Miniatures use an indexed 16 x 16 grid. The last pass inks outer edges only.
const inks={k:"121b2c",a:"ac552b",o:"e58739",y:"ffcb5b",w:"fff5c9",t:"206877",g:"3eb397",m:"92f1ca",
            r:"c4394c",s:"ff6952",l:"97cf56",u:"4d844d",b:"4270a2",c:"6acbe4",h:"b4f1ff",n:"30445c",v:"8965ad",p:"d8aff3"};
const icons={
  seal:[
    ".....oyyy.....","...oywwwyyo...","..oyyoooyyyo..",".oyotttttooyo.",".yotggmgggtoy.","oytgmmwmmggtyo","oytgmmwmmggtyo",
    "oytgmwkwmggtyo",".yotmwkwggtoy.",".oyottttttoyo.","..oyyoooyyyo..","...yoyyyyoy...","...rssonssr...","..rrsrrrsrrr..","..r...r.r..r.."],
  bit:[
    ".....hcc......","....hhcccby...", "...hwwhhccyyo.","..hwhccbbbooy.","..hcbttttayoy.","..cbtnk.oyaan.",
    "..cbn..oyaa...","..bn..oyaa....",".....oyaa.....","....oyaa......","...oyaa.......","..oyaa........",".otga.........","..tt.........."],
  magnet:[
    "....ssr..ssr..","...hwhn..hwhn.","...ccbn..ccbn.","...ssrn..ssrn.","...ssrn..ssrn.","...ssrn..ssrn.","...ssrrnnsrrn.",
    "....ssrrsrrn..",".....ssrrrn...","......nnn.....","..y........y..",".ywy......ywy.","..y....y...y..","......ywy.....",".......y......"],
  spring:[
    "....ttgggmm...", "....tmwwwgg...", "....tggggtt...", "....toyyooa...", "....tywwyyo...", "....ttggmggg..",
    "....tgggggggm.","....nnttttttn.","...ooyyyyyyoo.","....aaoyyaa...", "......oyyyo...", "....aoyyyaa...", "....oyyyooa...", "...oooyyyyyoo."],
  basket:[
    ".....oyyyo....", "....oo...yo...", "...oo...uloo..","...o...lu.an..","...ossr..ssr..","..swsrssswsrs.",
    ".oyyyyyyyyyyyo",".waoaoyyoaoayo","..aoyyooyyooa.","..ayyooyooyoa.","..aoyyoyyyooa.","...aoyyoyyya..","...aoooooooa..","....aaaaaaa..."],
  feast:[
    "......a...ll..","......a.ullu..",".......auu....","...oyyoooyyo..","..oywwyyyyyyo.",".oywyyyoyyyyy.",
    ".oyyyyoyoyyyo.",".oyyyoywyoyyo.",".oyyyyoyoyyyo.","..oyyyyoyyyo..","..ooyyyyyyoo..","...ooyyyyoo...","....ooyyoo....","....aa..aa...."],
  apple:[
    "......a..lll..","......a.lllu..",".......auu....","...rssrrrssr..","..rswwssssssr.",".rswssssssssr.",
    ".rssssssssssr.",".rssssssssssr.",".rssssssssrrr.","..rssssssrrr..","..rrssssrrrr..","...rrssrrrr...","....rr..rr...."],
  journal:[
    "...oooooooyy..","..oywwwwwwwo..",".oyyoooooooyo.",".oyntgggggnty.",".oytgggggggty.",".oytggywgggty.",
    ".oytgwwwwggty.",".oytggywgggty.",".oytgggggggty.",".oynggggggnty.",".oyoooooooooy.",".aowwwwwwwwya.",".aaooorraaooa.","......rr......"],
  chat:[
    "...mmmmmmmm...",".mmwwwwwwwwmm.",".mwwwwwwwwwwm.",".mwwwwwwwwwwm.",".mwttwttwttwm.",".mwttwttwttwm.",
    ".mwwwwwwwwwwm.",".mwwwwwwwwwwm.",".gmmmmmmmmmmg.","..ggmmgggggg..","...gmg........","...gg.........","...g.........."],
  dive:[
    "..m...w...m...","..m..ywy..m...","..g..ywy..g...","..g..ywy..g...","..t..ywy..t...","..yy.ywy.yy...",
    "..oyyyyyyyo...","...oyyyyyo....","....oyyyo.....",".....oyo......","..m...o...m...",".gg.......gg..","ggggttttttgggg"],
  star:[
    "......y.......", ".....ywy......", ".....ywy......", "....ywwyy.....",".yyyywwwyyyyy.","..oyywywyyyo..",
    "...oyyyyyyo...", "....oyyyyo....", "...oyyyyyyo...", "...yyyoooyo...", "..oyyo..oyo...", "..oo......oo.."],
};
Object.entries(icons).forEach(([name,grid],n)=>{
  let icon=surface(16,16);
  const pts=[];
  grid.forEach((row,j)=>[...row].forEach((letter,i)=>{
    if(letter===".")return;
    if(!inks[letter]||i>=14||j>=15) throw Error(name+" invalid sprite");
    pts.push([i+1,j+1,inks[letter]]);
  }));
  for (const [x,y] of pts) {icon.box(x-1,y,3,1,inks.k);icon.box(x,y-1,1,3,inks.k)}
  for(const [x,y,c] of pts)icon.put(x,y,c);
  png(join(out,name+".png"),icon);
  reviewSheet.paste(icon,12+n*105,8*300+18,6);
});
const linen=surface(180,48);
for(let y=0;y<48;y++)for(let x=0;x<180;x++){
  const grain=(x*173+y*317+x*y*3)%187;
  if((x+y)%11===0)linen.put(x,y,"88d8c509");
  if(grain<5)linen.put(x,y,"fff7cf0a");
  if((x%15===0&&y%12===0))linen.put(x,y,"85aaab20");
}
png(join(out,"linen.png"),linen);
png(join(review,"atlas.png"),reviewSheet);

// Each corner sits outside a 32 px face. The pointer works even when the
// corners disappear against the foam of a waterfall.
for (const [mode,bright,shade] of [["trail","a2fff1","20a793"],["drop","ffdf69","dd6629"]]) {
  const c=surface(48,60);
  const mirrored=(x,y,color)=>{
    for (const i of [x,47-x]) for (const j of [y,71-y]) c.put(i,j,color);
  };
  for(let i=0;i<8;i++)for(let j=0;j<4;j++){
    const color=i===0||i===7||j===0||j===3?"142434":j===1?bright:shade;
    mirrored(3+i,15+j,color);mirrored(3+j,15+i,color);
  }
  for(let y=0;y<8;y++){
    c.box(16+y,6+y,16-2*y,1,"142434");
    if(y>0&&y<6)c.box(18+y,6+y,12-2*y,1, y===1?"fff3c0":y<4?bright:shade);
  }
  if(mode==="drop") for(let x of [6,41]){
    c.box(x-1,4,2,9,bright);c.box(x+3,8,1,6,shade);
  }
  png(join(out,"cursor-"+mode+".png"),c);
}
