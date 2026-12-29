import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';

const base=new URL('../../../tests/fixtures/css/c08/',import.meta.url);
const inventory=JSON.parse(readFileSync(new URL('block-flow-inventory.json',base)));

export async function prepare(page,browserVersion){
  await page.send('Page.enable');
  await page.send('Runtime.enable');
  await page.send('Page.addScriptToEvaluateOnNewDocument',{source:
    'Object.defineProperty(globalThis,"__SPINON_C08_BLOCK_FLOW_INVENTORY__",{value:Object.freeze('+JSON.stringify(inventory)+')})'});
  await page.send('Emulation.setLocaleOverride',{locale:'en-US'});
  await page.send('Emulation.setTimezoneOverride',{timezoneId:'UTC'});
  await page.send('Emulation.setUserAgentOverride',{userAgent:browserVersion.userAgent,acceptLanguage:'en-US'});
  await page.send('Emulation.setTouchEmulationEnabled',{enabled:true,maxTouchPoints:1});
  await page.send('Emulation.setEmulatedMedia',{features:[
    {name:'prefers-color-scheme',value:'light'},{name:'forced-colors',value:'none'},
    {name:'pointer',value:'coarse'},{name:'hover',value:'none'}]});
}

export async function observe(page,deviceScaleFactor){
  await page.send('Emulation.setDeviceMetricsOverride',{width:320,height:240,deviceScaleFactor,
    mobile:false,screenWidth:320,screenHeight:240});
  const loaded=page.waitForEvent('Page.loadEventFired');
  await page.send('Page.navigate',{url:new URL('block-flow.html',base).href});
  await loaded;
  const data=await page.send('Runtime.evaluate',{returnByValue:true,
    expression:'document.getElementById("reference-result").textContent'});
  assert.ok(!data.exceptionDetails&&data.result.value);
  const record=JSON.parse(Buffer.from(data.result.value,'base64'));
  return record;
}
