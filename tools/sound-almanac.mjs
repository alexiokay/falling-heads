// Make the expedition's original effects. No samples, no external calls.
// Node 24, FFmpeg with libvorbis. Input is mono 44.1 kHz PCM.
import {spawnSync} from "node:child_process"
import {join} from "node:path"
import {mkdirSync,writeFileSync} from "node:fs"
import {fileURLToPath} from "node:url"
import assert from "node:assert/strict"
const root=fileURLToPath(new URL("../assets/almanac/sound/",import.meta.url))
const test=fileURLToPath(new URL("../target/expedition/",import.meta.url))
mkdirSync(root,{recursive:true})
mkdirSync(test,{recursive:true})
let seed=17358171
const SR=44100, pi=Math.PI*2
const rand=()=>((seed=(Math.imul(seed,1664525)+1013904223)>>>0)/2147483648)-1
let v,report={}
function begin(seconds){ v=new Float32Array(Math.round(seconds*SR)) }
function mix(at,duration,fn){
  const first=Math.round(at*SR),n=Math.min(v.length-first,Math.floor(duration*SR))
  for(let i=0;i<n;i++){
    const t=i/SR
    const smooth=Math.min(1,i/85,(n-i)/540)
    v[first+i]+=fn(t,i/n)*smooth
  }
}
function strike(at,f0,gain,length=0.56){
  // Bar resonance and two shorter, slightly detuned overtones.
  mix(at,length,(t,x)=>gain*(Math.sin(pi*f0*t)*Math.exp(-5.4*x)
     +Math.sin(pi*f0*2.013*t)*0.27*Math.exp(-10*x)
     +Math.sin(pi*f0*3.93*t)*0.12*Math.exp(-16*x)
     +Math.sin(pi*f0*0.5*t)*0.15*Math.exp(-6*x)
     +rand()*.12*Math.exp(-55*x)))
}
function puff(at,duration,gain,fc){
  let slow=0,fast=0
  mix(at,duration,(_,x)=>{
    const sample=rand()
    slow+=(sample-slow)*fc*0.17
    fast+=(sample-fast)*fc
    return (fast-slow)*gain*Math.sin(x*Math.PI)**1.4
  })
}
function arc(at,duration,gain,start,finish){
  let phase=0
  mix(at,duration,(t,x)=>{
    phase+=pi/SR*(finish+(start-finish)*(1-x)**2)
    return gain*Math.sin(phase)*Math.min(t*70,1)*Math.exp(-2.2*x)
  })
}
function end(name,peak){
  let m=0
  for(const s of v)m=Math.max(m,Math.abs(s))
  assert(m>1e-4)
  for(let i=0;i<v.length;i++)v[i]*=peak/m
  const path=join(root,name+".ogg")
  const r=spawnSync("ffmpeg",["-hide_banner","-loglevel","error","-y","-f","f32le","-ar",SR+"","-ac","1","-i","pipe:0","-c:a","libvorbis","-q:a","5","-fflags","+bitexact",path],{windowsHide:true,input:Buffer.from(v.buffer)})
  if(r.status)throw Error(r.stderr.toString())
  const decoded=spawnSync("ffmpeg",["-v","error","-i",path,"-f","f32le","pipe:1"],{windowsHide:true})
  assert.equal(decoded.status,0)
  let signal=new Float32Array(decoded.stdout.buffer,decoded.stdout.byteOffset,Math.floor(decoded.stdout.byteLength/4))
  assert(Math.abs(signal.length-v.length)<1400)
  const rms=Math.sqrt(signal.reduce((s,x)=>s+x*x,0)/signal.length)
  const max=signal.reduce((s,x)=>Math.max(s,Math.abs(x)),0)
  assert(rms>0.008&&max<0.92,name)
  report[name]={seconds:v.length/SR,rms:+rms.toFixed(3),peak:+max.toFixed(3)}
}
begin(.4);arc(0,.35,.76,311,70);puff(.023,.29,1.3,.16);arc(.06,.19,.25,480,127);end("dive",.59)
begin(.39);arc(0,.29,.88,188,49);puff(0,.078,1,.48);puff(.028,.16,.74,.18)
for(let j=0;j<7;j++)strike(.03+rand()*.024+j*.009,527+rand()*218,.074,.102)
end("stone",.73)
begin(.54);strike(0,659.255,.88,.53);strike(.013,987.76,.36,.39);end("lantern",.61)
begin(.73);strike(0,440,.5,.5);strike(.07,659.255,.78,.6);strike(.164,987.76,.48,.52);end("stamp",.64)
begin(1.46);for(const [i,n] of [440,554.36,659.255,880,1108.73,1318.51].entries()){
  const t=[0,.092,.17,.3,.44,.47][i]
  strike(t,n,.69-i*.04,.76);strike(t+.114,n,.128,.86)
}
strike(.3,220,.49,1.1);end("finish",.64)
begin(.58);strike(0,440,.47,.42);strike(.13,329.63,.65,.42);end("rest",.48)
begin(.19);puff(.0,.105,1,.34);puff(.05,.13,.61,.25);arc(.066,.09,.16,220,110);end("paper",.40)
begin(.43);arc(0,.115,.52,522,185);strike(.033,880,.4,.32);strike(.105,1108.73,.27,.32);end("make",.55)
begin(.21);strike(0,329.63,.65,.19);arc(0,.065,.48,280,112);end("count",.42)
writeFileSync(join(test,"sfx.json"),JSON.stringify(report,null,2))
console.log(report)
