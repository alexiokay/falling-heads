'use strict'
;(()=>{
const $=id=>document.getElementById(id)
const {equipment,plan,groups,powers,filtered}=globalThis.FallingHeadsBook
const presets={starter:[0,1,0],races:[0,0,3],all:[3,3,3]}
const controls=[]
const shortcuts=[...document.querySelectorAll('.presets button')]
function tag(type,text){
  const element=document.createElement(type)
  if(text!==undefined)element.textContent=text
  return element
}
function picker(name,kind){
  const field=tag('select')
  field.setAttribute('aria-label',name+' · '+(kind?'cel':'obecny poziom'))
  for(let n=0;n<4;n++)field.add(new Option(String(n),String(n)))
  field.addEventListener('change',()=>refresh())
  return field
}
for(const [name,icon,desc,effect] of equipment){
 const row=tag('div'), label=tag('div'), picture=tag('img'), copy=tag('div')
 row.className='gear-row'
 picture.alt=''
 picture.src='../../assets/almanac/'+icon+'.png'
 const preview=tag('b')
 copy.append(tag('h3',name),tag('span',desc+' '),preview)
 label.append(picture,copy)
 const from=picker(name,0),to=picker(name,1)
 row.append(label,from,to)
 $('gear').append(row)
 controls.push({from,to,preview,effect})
}
function refresh(presetName){
  const rows=controls.map(({from,to,preview,effect})=>{
    if(Number(from.value)>Number(to.value))to.value=from.value
    for(const option of to.options)option.disabled=Number(option.value)<Number(from.value)
    const a=Number(from.value),b=Number(to.value)
    preview.textContent=a===b?effect(b):effect(a)+' → '+effect(b)
    return [a,b]
  })
  const active=presetName||shortcuts.find(item=>rows.every(([,target],i)=>target===presets[item.value][i]))?.value
  for(const item of shortcuts)item.setAttribute('aria-pressed',String(active===item.value))
  const total=plan(rows)
  for(const [key,n] of Object.entries(total))$(key).textContent=n
  $('cost-tip').textContent=total.seals===0?'Masz już wszystkie wybrane poziomy.':'Zdobądź pieczęcie za zadania, pierwsze odkrycia i ukończone biegi.'
}
function preset(mode){
  controls.forEach(({from,to},i)=>{to.value=String(Math.max(Number(from.value),presets[mode][i]))})
  refresh(mode)
}
shortcuts.forEach(button=>button.onclick=()=>preset(button.value))
preset('starter')
const tabs=[...document.querySelectorAll('.filter button')]
let page=''
let copyToken=0
function clearCopy(){
 copyToken++
 $('copied').textContent=''
 $('manual').hidden=true
 $('manual').value=''
}
async function copy(command){
 clearCopy()
 const token=copyToken
 try{
  await navigator.clipboard.writeText(command)
  if(token===copyToken)$('copied').textContent='Skopiowano '+command
 }catch{
  if(token!==copyToken)return
  $('copied').textContent='Skopiuj zaznaczoną komendę klawiszami Ctrl + C.'
  $('manual').value=command
  $('manual').hidden=false
  $('manual').focus()
  $('manual').select()
 }
}
function filter(){
 clearCopy()
 const list=filtered(page,$('query').value)
 const count=list.length+' / '+powers.length
 $('found').textContent=list.length?'Znalezione moce · '+count:'Brak wyników. Zmień grupę albo wpisz krótsze hasło.'
 $('print-filter').textContent='Wybrane polecenia · '+count+' · Panel H pokazuje, kiedy możesz ponownie użyć mocy.'
 $('print').disabled=list.length===0
 tabs.forEach(b=>b.setAttribute('aria-pressed',String(b.value===page)))
 const cards=$('commands')
 cards.replaceChildren()
 for(const group of groups){
   const rows=list.filter(item=>item.group===group)
   if(!rows.length)continue
   const section=tag('section')
   const heading=tag('h2',group)
   section.append(heading)
   const ul=tag('ul')
   for(const {command,desc} of rows){
      const li=tag('li'),button=tag('button',command)
      button.type='button'
      button.setAttribute('aria-label','Kopiuj '+command)
      button.onclick=()=>copy(command)
      li.append(button,tag('span',desc))
      ul.append(li)
   }
   section.append(ul)
   cards.append(section)
 }
}
$('query').oninput=filter
tabs.forEach(b=>b.onclick=()=>{page=b.value;filter()})
$('reset').onclick=()=>{page='';$('query').value='';filter();$('query').focus()}
$('print').onclick=()=>window.print()
function sheet(){
 const show=location.hash==='#moce'
 $('guide').hidden=show
 $('powers').hidden=!show
 $('sheet').textContent=show?'02 / 02':'01 / 02'
 $('page-title').textContent=show?'Moce widzów':'Karta wyprawy'
 document.title=$('page-title').textContent+' · Falling Heads'
 $('subtitle').textContent=show?'34 polecenia z panelu H, w tej samej kolejności co w grze.':'Skróty, ekwipunek i towarzysze na pierwszą wyprawę.'
 $('scene').src='../../assets/almanac/'+(show?'lantern-valley':'plains')+'.png'
 $('foot').textContent=show?'Kliknij moc w panelu H, aby wypróbować ją bez czatu.':'Uruchom grę skrótem „Falling Heads - Field Notes”.'
 $('tab-powers').setAttribute('aria-current',show?'page':'false')
 $('tab-guide').setAttribute('aria-current',show?'false':'page')
 $('print').disabled=false
 if(show)filter()
}
window.addEventListener('hashchange',sheet)
sheet()
})()
