'use strict'
// Mirrors src/systems/progression/expedition/book.rs and power_cooldowns.rs.
// Plain scripts keep the reader fully functional under file://.
globalThis.FallingHeadsBook=(()=>{
 const equipment=[
  ['Impact bit','bit','Siła uderzenia przy pikowaniu',level=>'+'+(2+level)+' pkt'],
  ['Lodestone','magnet','Dodatkowy zasięg zbierania',level=>['bez premii','+1 pole','+2 pola','+3 pola'][level]],
  ['Coil boots','spring','Odnowienie pikowania',level=>((50-level*6)/10).toLocaleString('pl-PL')+' s']
 ]
 function cost(from,to){
   if(!Number.isInteger(from)||!Number.isInteger(to)||from<0||to<from||to>3)throw new RangeError('Sprawdź poziom od 0 do 3.')
   const total={seals:0,iron:0,gold:0}
   for(let rank=from;rank<to;rank++){
     total.seals+=rank+1
     total.iron+=rank*2
     total.gold+=Math.max(0,rank-1)*2
   }
   return total
 }
 function plan(rows){
   if(rows.length!==equipment.length)throw new RangeError('Wybierz poziomy trzech elementów wyposażenia.')
   const total={seals:0,iron:0,gold:0}
   for(const [from,to] of rows){
      const add=cost(from,to)
      for(const key of Object.keys(total))total[key]+=add[key]
   }
   return total
 }
 const groups=['Chaos','Crew','Travel']
 const powers=[
   ['bolt','Błyskawica trafia silnego przeciwnika w pobliżu.'],
   ['thunder','Burza rozbija okoliczne bloki.'],
   ['tnt','Wybuch kruszy bloki przy bohaterze.'],
   ['arrow','Wokół bohatera rozchodzi się krąg strzał.'],
   ['laser','Światło drąży pionowy szyb.'],
   ['burst','Promienie rozchodzą się we wszystkich kierunkach.'],
   ['ghast','Zjawia się latający przeciwnik.'],
   ['anvil','Z góry spadają trzy kowadła.'],
   ['quake','Wstrząs uwalnia rudę ze skał.'],
   ['wind','Podmuch zmienia tor lotu.'],
   ['blackhole','Na chwilę otwiera się wir.'],
   ['iceage','Podłoże staje się śliskie.'],
   ['bees','Rój pszczół rusza w pościg za jedną głową.'],
   ['dragon','Zaczyna się spotkanie ze smokiem.'],
   ['golem','Pojawia się przyjazny strażnik.'],
   ['villagers','Do ekipy dołącza pięciu mieszkańców.'],
   ['mirror','Lustro odbija nadlatujące pociski.'],
   ['magnet','Ruda leci w stronę bohatera.'],
   ['box','Obok bohatera wypadają cztery minerały.'],
   ['lootbox','Koło fortuny losuje nagrodę.'],
   ['randombox','Na planszę trafia tajemnicza skrzynka.'],
   ['grow','Bohater powiększa się.'],
   ['shrink','Małe głowy przestają wydobywać bloki.'],
   ['fast','Prędkość bohatera wzrasta dwukrotnie.'],
   ['slow','Bohater zwalnia.'],
   ['feather','Słabsza grawitacja wpływa na całą drużynę.'],
   ['pearl','Skok na pobliskie wolne pole.'],
   ['style','Postacie zmieniają sposób odbijania się.'],
   ['fuss','Kierunki sterowania zamieniają się miejscami.'],
   ['waterbucket','Na planszę spływa ściana wody.'],
   ['lavabucket','Pojawia się strumień lawy.'],
   ['teleport','Przeskok do następnej krainy.'],
   ['launcher','Bohater leci z pasażerem.'],
   ['prison','Zaczyna się próba ucieczki.']
 ].map(([code,desc],i)=>({command:'!'+code.toUpperCase(),desc,group:groups[Math.floor(i/12)]}))
 function normalize(text){
   return text.toLowerCase().replaceAll('ł','l').normalize('NFD').replace(/[\u0300-\u036f]/g,'').trim()
 }
 function filtered(group,phrase){
   const parts=normalize(phrase).split(/\s+/)
   return powers.filter(p=>(!group||p.group===group)&&parts.every(word=>normalize(p.command+' '+p.desc+' '+p.group).includes(word)))
 }
 return {equipment,cost,plan,groups,powers,filtered}
})()
