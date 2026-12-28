// 고정 기준 파일과 현재 브라우저 결과는 따로 둔다.
import assert from 'node:assert/strict';
import {mkdirSync,readFileSync,writeFileSync} from 'node:fs';
import {join,resolve} from 'node:path';
import {findChromiumExecutable,runChromiumPage,sha256File} from '../chromium-session.mjs';

const out=resolve(process.argv[2]);
mkdirSync(out);
const base=new URL('../../../tests/fixtures/css/c08/',import.meta.url);
const inventory=JSON.parse(readFileSync(new URL('block-flow-inventory.json',base)));
const chromiumPath=await findChromiumExecutable();
const {captureResult,browserFlags}=await runChromiumPage({chromiumPath,onPage:async({page,browserVersion})=>{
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
  for(const deviceScaleFactor of [1,2]){
    await page.send('Emulation.setDeviceMetricsOverride',{width:320,height:240,deviceScaleFactor,
      mobile:false,screenWidth:320,screenHeight:240});
    const loaded=page.waitForEvent('Page.loadEventFired');
    await page.send('Page.navigate',{url:new URL('block-flow.html',base).href});
    await loaded;
    const data=await page.send('Runtime.evaluate',{returnByValue:true,
      expression:'document.getElementById("reference-result").textContent'});
    assert.ok(!data.exceptionDetails&&data.result.value);
    const record=JSON.parse(Buffer.from(data.result.value,'base64'));
    writeFileSync(join(out,deviceScaleFactor+'.json'),JSON.stringify(record,null,2)+'\n');
    const png=await page.send('Page.captureScreenshot',{format:'png',fromSurface:true});
    writeFileSync(join(out,deviceScaleFactor+'.png'),Buffer.from(png.data,'base64'));
  }
  return browserVersion;
}});
const sha256=await sha256File(chromiumPath);
writeFileSync(join(out,'browser.json'),JSON.stringify({captureResult,browserFlags,sha256},null,2)+'\n');
console.log(captureResult.product,sha256);
