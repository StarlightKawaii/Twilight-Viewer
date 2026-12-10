import {chromium, devices} from 'playwright-core';
import assert from 'node:assert/strict';
const base='https://www.starlightkawaii.com/twilight-viewer';
const browser=await chromium.launch({channel:'chrome',headless:true,args:['--no-sandbox']});
try {
 for(const [name,options] of [['desktop',{viewport:{width:1440,height:900}}],['mobile',{...devices['iPhone 13'],defaultBrowserType:undefined}]]){
  const ctx=await browser.newContext({...options,reducedMotion:'no-preference'});
  const page=await ctx.newPage();
  await page.goto(base+'#woodland-weather',{waitUntil:'domcontentloaded'});
  await page.waitForSelector('#tw-explore[data-photo-gallery] .tw-photo-track #woodland-weather',{state:'attached'});
  assert.equal(await page.locator('#tw-explore .tw-photo-track > figure').count(),9);
  assert.equal(await page.locator('.sk-section-links a[href="#woodland-weather"],.tw-preview-links a[href="#woodland-weather"],.tw-wood-grid').count(),0);
  assert.match(await page.locator('#tw-weather-city figcaption').textContent(),/Apply/);
  assert.match(await page.locator('#woodland-weather figcaption').textContent(),/Parcel/);
  assert.ok(await page.locator('#woodland-weather img').getAttribute('src').then(src=>src.endsWith('?build=36')));
  const cards=await page.locator('#tw-explore .tw-photo-track > figure').evaluateAll(nodes=>nodes.map(x=>x.id));
  assert.deepEqual(cards.slice(0,4),['tw-screen-01-main-menu','tw-screen-10-quick-preferences','woodland-weather','tw-weather-city']);
  for(const id of cards.slice(2)){
    const img=page.locator('#'+id+' img');
    const size=await img.evaluate(async x=>{x.loading='eager'; await x.decode(); return [x.naturalWidth,x.naturalHeight]});
    assert.deepEqual(size,[1672,941]);
  }
  async function jump(id){
    await page.evaluate(id=>{location.hash=id},id);
    await page.waitForFunction(id=>document.getElementById(id)?.inert===false,id,{timeout:12000});
    await page.waitForTimeout(450);
    return await page.evaluate(()=>scrollY);
  }
  const first=await jump('tw-screen-10-quick-preferences');
  const second=await jump('woodland-weather');
  const third=await jump('tw-weather-city');
  assert.ok(second>first&&third>second,JSON.stringify({first,second,third}));
  const points=await page.evaluate(async({second,third})=>{
    const frame=document.querySelector('#tw-explore .tw-photo-track > #woodland-weather');
    const stage=frame.closest('.sk-carousel-stage');
    const states=[];
    for(let n=0;n<=15;n++){
      scrollTo({top:second+(third-second)*n/15,behavior:'instant'});
      await new Promise(r=>setTimeout(r,80));
      const node=[frame,stage,stage.parentElement,frame.parentElement, ...stage.querySelectorAll('[style*="--tw-photo-opacity"]')].find(x=>x?.style.getPropertyValue('--tw-photo-opacity'));
      const css=getComputedStyle(frame);
      states.push([+(node?.style.getPropertyValue('--tw-photo-opacity')||css.getPropertyValue('--tw-photo-opacity')||1),getComputedStyle(frame.querySelector('img')).maskImage]);
    }
    return states;
  },{second,third});
  const fades=points.map(p=>p[0]);
  assert.ok(Math.min(...fades)<.95&&Math.max(...fades)>.95,JSON.stringify({name,fades}));
  await jump('tw-weather-snow');
  await page.screenshot({path:name+'-weather.png'});
  await page.emulateMedia({reducedMotion:'reduce'});
  await page.waitForFunction(()=>document.querySelector('#tw-explore').classList.contains('tw-photo-stacked'));
  console.log(name, 'passed: artwork, order, deep links, scroll fade and reduced motion',JSON.stringify(fades));
  await ctx.close();
 }
}finally{await browser.close()}
