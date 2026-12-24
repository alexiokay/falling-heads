import '../../docs/field-notes/plan.js'
import test from 'node:test'
import assert from 'node:assert/strict'
import {readFile} from 'node:fs/promises'

const {equipment,plan,cost,powers,filtered}=globalThis.FallingHeadsBook
const read=path=>readFile(new URL('../../'+path,import.meta.url),'utf8')

test('each chat button uses the same ID and order as the game',async()=>{
 const code=await read('src/systems/power_cooldowns.rs')
 const list=code.split('pub const POWERS:')[1].split('];')[0]
 const ids=new Map([...code.matchAll(/P::(\w+) => \("([a-z]+)",/g)].map(([,name,id])=>[name,'!'+id.toUpperCase()]))
 const ordered=[...list.matchAll(/P::(\w+),/g)].map(([,name])=>ids.get(name))
 const names=powers.map(p=>p.command)
 assert.deepEqual(names,ordered)
 assert.equal(new Set(names).size,34)
 assert.equal(filtered('Chaos','').length,12)
 assert.equal(filtered('Crew','').length,12)
 assert.equal(filtered('Travel','').length,10)
 assert.equal(filtered('Crew','  !box  ')[0].command,'!BOX')
 assert.equal(filtered('Chaos','bLYskawica')[0].command,'!BOLT')
 assert.equal(filtered('','ruda bohatera')[0].command,'!MAGNET')
 assert.equal(filtered('Travel','ruda').length,0)
})

test('workshop plan totals only missing ranks, including mixed targets',async()=>{
 const book=await read('src/systems/progression/expedition/book.rs')
 for(const code of ['cost.seals = rank + 1;', 'cost.iron = 2 * rank;', 'cost.gold = rank.saturating_sub(1) * 2;', '5.0 - 0.6 * f32::from(self.gear[2])'])assert.ok(book.includes(code),code)
 assert.match(await read('src/systems/progression/expedition/dive.rs'),/self.boost = 2 \+ u32::from\(book.gear\[0\]\)/)
 assert.deepEqual(plan([[0,1],[1,2],[2,3]]),{seals:6,iron:6,gold:2})
 assert.deepEqual(plan([[0,3],[0,3],[0,3]]),{seals:18,iron:18,gold:6})
 assert.deepEqual(plan([[3,3],[1,1],[0,0]]),{seals:0,iron:0,gold:0})
 for(let from=0;from<=3;from++)for(let to=from;to<=3;to++){
  const steps=[{seals:1,iron:0,gold:0},{seals:2,iron:2,gold:0},{seals:3,iron:4,gold:2}]
  for(const key of ['seals','iron','gold'])
   assert.equal(cost(from,to)[key],steps.slice(from,to).reduce((sum,c)=>sum+c[key],0))
 }
 for(const values of [[-1,2],[2,1],[0,4],[1.5,2],[0,NaN]])assert.throws(()=>cost(...values),RangeError)
 assert.throws(()=>plan([[0,2]]),RangeError)
 assert.equal(equipment[2][3](3),'3,2 s')
 assert.equal(equipment[0][3](3),'+5 pkt')
 assert.equal(equipment[1][3](2),'+2 pola')
})

test('the offline guide links only local files and uses available artwork',async()=>{
 for(const page of ['karta.html','index.html']){
  const html=await read('docs/field-notes/'+page)
  for(const [,path] of html.matchAll(/(?:src|href)="([^"#]+)/g)){
   assert.ok(!path.includes(':'),path)
   assert.ok((await read('docs/field-notes/'+path)).length>0,path)
  }
 }
 for(const [,icon] of equipment)assert.ok(await read('assets/almanac/'+icon+'.png'))
})
