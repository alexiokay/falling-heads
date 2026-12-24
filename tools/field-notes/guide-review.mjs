// Optional browser QA. Pass a project directory with Playwright and
// @axe-core/playwright installed. No networking or game window is needed.
import assert from 'node:assert/strict'
import {readFile,mkdir} from 'node:fs/promises'
import path from 'node:path'
import {fileURLToPath} from 'node:url'
import {createRequire} from 'node:module'

const load=createRequire(path.resolve(process.argv[2]||'.','package.json'))
const {chromium}=load('playwright')
const {AxeBuilder}=load('@axe-core/playwright')
const guide=new URL('../../docs/field-notes/',import.meta.url)
const output=fileURLToPath(new URL('../../target/expedition/guide/',import.meta.url))
await mkdir(output,{recursive:true})
const failures=[]
const browser=await chromium.launch()
try{
 const page=await browser.newPage({locale:'pl-PL',reducedMotion:'reduce'})
 const widths=[1440,1120,971,969,821,810,768,761,760,530,488,450,390,360,337,320]
 let external=0
 await page.route(/https?:.*/,r=>{external++;return r.abort()})
 page.on('pageerror',err=>failures.push(err.message))
 page.on('requestfailed',r=>failures.push(r.url()))
 page.setDefaultTimeout(7500)
 const printed={}
 async function check(id){
   for(const width of widths){
     await page.setViewportSize({width,height:width>=760?1000:840})
     const {hidden,extra,images,fonts}=await page.evaluate(async()=>{
       await document.fonts.ready
       await new Promise(resolve=>requestAnimationFrame(resolve))
       const hidden=[...document.querySelectorAll('button,dt,.total,select,.gear-row')].filter(el=>el.clientWidth&&el.scrollWidth>el.clientWidth+1).map(e=>e.innerText.slice(0,40))
       return {hidden,extra:document.documentElement.scrollWidth-innerWidth,images:[...document.images].filter(el=>!el.naturalWidth).length,fonts:[...document.fonts].filter(f=>f.status==='loaded').length}
     })
     if(hidden.length||extra>1||images||fonts<2)failures.push([id,width,{hidden,extra,images,fonts}])
     if([1440,390].includes(width)){
       await page.screenshot({path:output+id+'-'+width+'.png',fullPage:true})
       const audit=await new AxeBuilder({page}).setLegacyMode(true).withTags(['wcag2a','wcag2aa','wcag21a','wcag21aa','wcag22aa']).analyze()
       for(const v of audit.violations)failures.push([id,width,v.id,v.nodes.slice(0,2).map(n=>[n.target,n.failureSummary])])
     }
   }
   if(id!=='gallery'){
     const pdf=await page.pdf({path:output+id+'.pdf',format:'A4',printBackground:true,preferCSSPageSize:true})
     const count=pdf.toString('latin1').match(/\/Type\s*\/Page\b/g)?.length
     printed[id]=count
     if(count!==1)failures.push([id,'Expected one A4 page',count])
   }
   console.log(id,widths.length,JSON.stringify(failures.slice(0,3)))
 }
 await page.goto(new URL('index.html',guide).href)
 await check('gallery')
 await page.keyboard.press('ArrowLeft')
 assert.match(await page.locator('#index').innerText(),/14 \/ 14/)
 await page.getByRole('link',{name:'Karta wyprawy'}).click()
 await page.waitForURL(/karta\.html$/)
 // file:// restricts CSSOM, so let axe inspect an inline copy of these exact rules.
 const css=await readFile(new URL('karta.css',guide),'utf8')
 await page.addStyleTag({content:css})
 await page.evaluate(()=>document.querySelector('link[rel=stylesheet]').remove())
 await check('card')
 const amounts=()=>page.locator('.total b').allTextContents()
 assert.deepEqual(await amounts(),['1','0','0'])
 await page.getByRole('button',{name:'Maksimum'}).click()
 assert.deepEqual(await amounts(),['18','18','6'])
 const choose=(label,value)=>page.getByRole('combobox',{name:label}).selectOption(String(value))
 await choose('Impact bit · obecny poziom',2)
 await choose('Lodestone · obecny poziom',1)
 await choose('Coil boots · cel',2)
 assert.deepEqual(await amounts(),['11','12','4'])
 await choose('Coil boots · obecny poziom',3)
 assert.equal(await page.getByRole('combobox',{name:'Coil boots · cel'}).inputValue(),'3')
 await page.getByRole('button',{name:'Na start'}).click()
 assert.deepEqual(await amounts(),['0','0','0'])
 await page.getByRole('link',{name:'Moce widzów'}).click()
 await page.locator('#query').waitFor()
 await check('powers')
 assert.equal(await page.locator('#commands button').count(),34)
 await page.getByRole('button',{name:'Crew',exact:true}).click()
 assert.equal(await page.locator('#commands button').count(),12)
 await page.locator('#query').fill('!box')
 await page.evaluate(()=>{Object.defineProperty(navigator,'clipboard',{value:{writeText:async text=>{window.localCopy=text}},configurable:true})})
 const box=page.getByRole('button',{name:'Kopiuj !BOX',exact:true})
 await box.click()
 assert.equal(await page.evaluate(()=>window.localCopy),'!BOX')
 await page.evaluate(()=>Object.defineProperty(navigator,'clipboard',{value:undefined}))
 await box.click()
 assert.equal(await page.locator('#manual').inputValue(),'!BOX')
 await page.locator('#query').fill('<unknown>')
 assert.ok(await page.locator('#print').isDisabled())
 await page.locator('#reset').click()
 assert.equal(await page.locator('#commands button').count(),34)
 await page.goBack()
 await page.locator('#gear').waitFor()
 assert.deepEqual(await amounts(),['0','0','0'])
 console.log({external,printed,interactive:'OK'})
 assert.equal(external,0)
 assert.deepEqual(failures,[])
}finally{
 await browser.close()
}
