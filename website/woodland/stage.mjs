import {chromium, devices} from 'playwright-core';
import assert from 'node:assert/strict';
const base='https://www.starlightkawaii.com/twilight-viewer';
const browser=await chromium.launch({channel:'chrome',headless:true,args:['--no-sandbox']});
try {
 for(const [name,options] of [['desktop',{viewport:{width:1440,height:900}}],['mobile',{...devices['iPhone 13'],defaultBrowserType:undefined}]]){
  const ctx=await browser.newContext({...options,reducedMotion:'no-preference'});
  const page=await ctx.newPage();
  // Local photo rehearsal. Public routes are not modified.
  const changes=[["Open Environment → Twilight Weather and choose ZIP Weather. Your selected place follows you across teleports. These previews pair Nightly 11 controls with an illustrated woodland backdrop.","In Twilight Weather, pick ZIP Weather. Twilight gives you its own sky. Parcel keeps the land’s sky with your personal weather. These previews show Nightly 11 controls on an illustrated woodland backdrop."],["Start typing a city, then choose its state, province or region and country. You can also choose a country and enter a supported postal code.","Type a city or postal code in the same field. Pick a city match or choose the postal country, then click Apply. Your choice follows you across teleports."],["The weather report drives snowfall, wind and cloud shade. Snow gathers on exposed ground and can melt as temperatures rise.","Falling snow and Snow on ground have separate switches. At or below freezing, light snow can leave a dusting on exposed land and decks. Twilight estimates depth from the report and elapsed time."],["A resident using Legacy Environment sees the parcel or region sky. Personal weather stays on your screen and sends no changes to the shared environment.","Other residents keep their own view. Twilight draws weather on your screen without creating objects or changing the parcel or region environment."],["Location time places the sun, moon and stars for the place you picked. Second Life time follows the parcel or region’s day. Both use that place’s weather.","Location time follows the sun, moon and stars at your chosen place. Second Life time follows the land’s day. Twilight adjusts haze, color and brightness with the weather and season."],["Choose Manual to set weather and wind yourself. Choose Legacy Environment to return to the shared sky.","Use Manual to set your own weather. Legacy Environment returns to the shared sky and turns personal weather off."]];
  await page.route('**/twilight-viewer', async route=>{
    const response=await route.fetch();
    let body=await response.text();
    for(const [old,text] of changes) {
      assert.ok(body.includes(old),old);
      body=body.replaceAll(old,text);
    }
    body=body.replace(/(nightly11-cottage-(?:setup|city|manual)\.webp)/g,'$1?build=36');
    await route.fulfill({response,body});
  });
  await page.route('**/media/nightly11-cottage-*.webp*',async route=>{
    const scene=/nightly11-cottage-(setup|city|snow|observer|rain|night|manual)\.webp/.exec(route.request().url())[1];
    await route.fulfill({path:'website/woodland/photos/'+scene+'.webp',contentType:'image/webp'});
  });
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
  await page.screenshot({path:name+'-setup-weather.png'});
  const third=await jump('tw-weather-city');
  await page.screenshot({path:name+'-city-weather.png'});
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
